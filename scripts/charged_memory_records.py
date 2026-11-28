"""Reconstruct charged peaks and their membership, limits and release evidence."""
import hashlib
import json
from pathlib import Path
import re

FILES = {'memory.current', 'memory.peak', 'memory.stat', 'memory.events',
         'memory.swap.current', 'memory.swap.peak', 'memory.max', 'memory.high',
         'memory.swap.max', 'pids.max', 'pids.events', 'cgroup.events', 'cgroup.procs', 'cgroup.threads'}
LIMIT = 256 * 1024 * 1024


def pairs(text):
    rows = [line.split() for line in text.splitlines()]
    assert all(len(row) == 2 for row in rows) and len({row[0] for row in rows}) == len(rows)
    result = {key: int(value) for key, value in rows}
    assert all(value >= 0 for value in result.values())
    return result


def review(folder, *, require_release=True, require_settled=True):
    record = json.loads((folder / 'observation.json').read_text())
    assert record['failure'] is None and record['status'] == 0 and not record['cleanup'], 'execution failed'
    assert record['emptyAfterCleanup'], 'incomplete cleanup'
    assert record['prechargeBytes'] in (0, 32 * 1024 * 1024)
    assert re.fullmatch(r'/sys/fs/cgroup/(?:[^/]+/)*fwp-charge-[0-9a-f]{32}', record['group'])
    assert record['entryWaitStatus'] == (19 << 8) | 0x7f, 'invalid entry stop'
    membership = (folder / 'membership.txt').read_text()
    assert membership == '0::' + record['group'].removeprefix('/sys/fs/cgroup') + '\n', 'membership mismatch'
    status = (folder / 'entry-status.txt').read_text()
    assert re.search(r'^Pid:\s+' + str(record['pid']) + '$', status, re.M), 'process identity mismatch'
    assert re.search(r'^State:\s+T\b', status, re.M), 'entry process not stopped'
    names = set(record['snapshots'])
    assert names in ({'empty', 'entry', 'final'}, {'empty', 'entry', 'final', 'settled'})
    assert not require_settled or 'settled' in names, 'missing settled observation'
    terminal = 'settled' if 'settled' in names else 'final'
    if terminal == 'settled':
        assert record['settledAtNs'] - record['finalAtNs'] >= 3_000_000_000, 'missing settlement interval'
    snapshots = {}
    for label, files in record['snapshots'].items():
        assert set(files) == FILES
        raw = {}
        for name, meta in files.items():
            assert meta['file'] == f'{label}-{name}.txt'
            data = (folder / meta['file']).read_bytes()
            assert len(data) == meta['bytes'] and hashlib.sha256(data).hexdigest() == meta['sha256'], 'raw record mismatch'
            raw[name] = data.decode()
        assert int(raw['memory.max']) == LIMIT and raw['memory.high'].strip() == 'max'
        assert int(raw['memory.swap.max']) == 0 and int(raw['pids.max']) == 32, 'resource limits changed'
        assert int(raw['memory.swap.current']) == int(raw['memory.swap.peak']) == 0, 'swap used'
        memory_events = pairs(raw['memory.events'])
        assert {'low', 'high', 'max', 'oom', 'oom_kill', 'oom_group_kill'} <= set(memory_events), 'missing memory events'
        assert all(value == 0 for value in memory_events.values()), 'memory limit event'
        task_events = pairs(raw['pids.events'])
        assert 'max' in task_events, 'missing task events'
        assert all(value == 0 for value in task_events.values()), 'task limit event'
        peak, current = int(raw['memory.peak']), int(raw['memory.current'])
        assert 0 <= current <= peak < LIMIT, 'charged peak inconsistent'
        events = pairs(raw['cgroup.events'])
        procs, threads = raw['cgroup.procs'].split(), raw['cgroup.threads'].split()
        if label == 'entry':
            assert procs == threads == [str(record['pid'])] and events['populated'] == 1, 'entry membership mismatch'
        else:
            assert not procs and not threads and events['populated'] == 0, 'group not empty'
        stat = pairs(raw['memory.stat'])
        assert {'anon', 'file', 'kernel'} <= set(stat)
        if label == terminal and require_release:
            assert stat['anon'] == 0, 'anonymous storage did not release'
        snapshots[label] = dict(peakBytes=peak, currentBytes=current, stat=stat)
    assert snapshots['empty']['peakBytes'] == snapshots['empty']['currentBytes'] == 0, 'group was reused'
    assert snapshots['entry']['peakBytes'] <= snapshots['final']['peakBytes'], 'peak went backwards'
    assert snapshots['final']['peakBytes'] == snapshots[terminal]['peakBytes'], 'peak changed after exit'
    rss = int((folder / 'rss.txt').read_text())
    assert rss > 0
    assert not (folder / 'stderr.txt').read_text(), 'unexpected command diagnostics'
    return dict(chargedPeakBytes=snapshots['final']['peakBytes'], gnuTimePeakKiB=rss,
                entryChargedBytes=snapshots['entry']['currentBytes'],
                finalChargedBytes=snapshots[terminal]['currentBytes'], finalStat=snapshots[terminal]['stat'])


def require_touched(result, size):
    assert result['chargedPeakBytes'] >= size, 'touched charge missing'
