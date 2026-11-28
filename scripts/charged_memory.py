"""Bounded, untraced execution in a fresh Linux memory cgroup."""
import ctypes
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import time
import uuid

FILES = ('memory.current', 'memory.peak', 'memory.stat', 'memory.events',
         'memory.swap.current', 'memory.swap.peak', 'memory.max', 'memory.high',
         'memory.swap.max', 'pids.max', 'pids.events', 'cgroup.events', 'cgroup.procs', 'cgroup.threads')
LIMIT = 256 * 1024 * 1024
LIBC = ctypes.CDLL(None, use_errno=True)
LIBC.prctl.argtypes = (ctypes.c_int, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong)
LIBC.prctl.restype = ctypes.c_int


def snapshot(group, folder, label):
    result = {}
    for name in FILES:
        data = (group / name).read_bytes()
        assert len(data) < 65536, 'controller record too large'
        path = folder / f'{label}-{name}.txt'
        path.write_bytes(data)
        result[name] = dict(file=path.name, bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
    return result


def populated(group):
    return dict(line.split() for line in (group / 'cgroup.events').read_text().splitlines())['populated'] != '0'


def observe(launcher, command, environment, folder, parent, timeout=30, precharge=0):
    assert 0 < timeout <= 30 and precharge in (0, 32 * 1024 * 1024)
    assert parent.resolve().is_relative_to(Path('/sys/fs/cgroup'))
    assert {'memory', 'pids'} <= set((parent / 'cgroup.subtree_control').read_text().split())
    assert LIBC.prctl(36, 1, 0, 0, 0) == 0, 'cannot establish child subreaper'
    folder.mkdir(parents=True, exist_ok=False)
    group = parent / ('fwp-charge-' + uuid.uuid4().hex)
    group.mkdir()
    record = dict(command=list(map(str, command)), group=str(group), prechargeBytes=precharge,
                  failure=None, cleanup=[], snapshots={})
    child = None
    deadline = time.monotonic() + timeout
    try:
        for name, value in (('memory.max', LIMIT), ('memory.high', 'max'),
                            ('memory.swap.max', 0), ('pids.max', 32), ('memory.oom.group', 1)):
            (group / name).write_text(str(value))
        record['snapshots']['empty'] = snapshot(group, folder, 'empty')
        with (folder / 'stdout.txt').open('wb') as output, (folder / 'stderr.txt').open('wb') as errors:
            child = subprocess.Popen([str(launcher), str(os.getpid()), str(group / 'cgroup.procs'),
                                      str(precharge), *record['command']], env=environment,
                                     stdin=subprocess.DEVNULL, stdout=output, stderr=errors,
                                     start_new_session=True)
            record['pid'] = child.pid
            while True:
                assert time.monotonic() < deadline, 'charged memory deadline before entry'
                pid, status = os.waitpid(child.pid, os.WNOHANG | os.WUNTRACED)
                if pid:
                    if os.WIFEXITED(status) or os.WIFSIGNALED(status):
                        child.returncode = os.waitstatus_to_exitcode(status)
                    assert os.WIFSTOPPED(status) and os.WSTOPSIG(status) == signal.SIGSTOP, 'launcher did not enter group'
                    record['entryWaitStatus'] = status
                    break
                time.sleep(.001)
            membership = Path(f'/proc/{child.pid}/cgroup').read_text()
            expected = str(group.relative_to('/sys/fs/cgroup'))
            assert membership == f'0::/{expected}\n', 'launcher membership mismatch'
            (folder / 'membership.txt').write_text(membership)
            (folder / 'entry-status.txt').write_text(Path(f'/proc/{child.pid}/status').read_text())
            assert (group / 'cgroup.procs').read_text().split() == [str(child.pid)]
            record['snapshots']['entry'] = snapshot(group, folder, 'entry')
            os.kill(child.pid, signal.SIGCONT)
            child.wait(timeout=max(.001, deadline - time.monotonic()))
            record['status'] = child.returncode
            assert child.returncode == 0, 'charged command failed'
            assert not populated(group), 'command left live descendants'
            record['snapshots']['final'] = snapshot(group, folder, 'final')
            record['finalAtNs'] = time.monotonic_ns()
            # memory.stat aggregates per-CPU counters periodically. Preserve
            # the immediate read, then take one fixed post-exit observation.
            assert time.monotonic() + 3 < deadline, 'no time for settled counters'
            time.sleep(3)
            record['snapshots']['settled'] = snapshot(group, folder, 'settled')
            record['settledAtNs'] = time.monotonic_ns()
    except BaseException as error:
        record['failure'] = str(error) or type(error).__name__
        raise
    finally:
        if populated(group):
            (group / 'cgroup.kill').write_text('1')
        if child is not None:
            # An entry deadline can fire before the launcher joins the cgroup.
            # Its new process group is ours even in that failure path.
            if child.returncode is None:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            child.wait(timeout=5)
        cleanup_deadline = time.monotonic() + 5
        while True:
            try:
                pid, status = os.waitpid(-1, os.WNOHANG)
            except ChildProcessError:
                break
            assert time.monotonic() < cleanup_deadline, 'descendant cleanup deadline'
            if pid:
                record['cleanup'].append(dict(pid=pid, status=status))
            else:
                time.sleep(.001)
        record['emptyAfterCleanup'] = not populated(group)
        if record['failure']:
            try:
                record['snapshots']['cleanup'] = snapshot(group, folder, 'cleanup')
            except OSError as error:
                record['cleanupReadFailure'] = str(error)
        (folder / 'observation.json').write_text(json.dumps(record, indent=2) + '\n')
        assert record['emptyAfterCleanup'], 'cgroup cleanup left a process'
        group.rmdir()
    return record
