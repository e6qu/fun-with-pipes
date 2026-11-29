#!/usr/bin/env python3
"""Reconstruct current CPU attribution on a runner without executing workloads."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'scripts'))
from service_cpu_text import review
from cpu_samples import stacks, unknown_frame

SOURCE = 'ee34aa55306e6a095538375a5c70ca1842223e9d'
RUN = 46210847850


def main():
    assert os.environ.get('GITHUB_ACTIONS') == 'true', 'run the retained CPU audit on a GitHub runner'
    here = Path(__file__).resolve().parent

    def metadata(name):
        return json.loads(gzip.decompress((here / (name + '.json.gz')).read_bytes()))

    state, artifacts, jobs, files = (metadata(name) for name in ('run', 'artifacts', 'jobs', 'files'))
    assert state['id'] == RUN and state['head_sha'] == SOURCE and state['conclusion'] == 'success'
    selected = {row['name']: row for row in artifacts['artifacts']}
    assert set(selected) == {'service-cpu-aarch64', 'service-cpu-x86_64'}
    active = [row for row in jobs['jobs'] if row['conclusion'] != 'skipped']
    assert len(active) == 2 and all(row['conclusion'] == 'success' for row in active)
    for artifact in selected.values():
        assert artifact['workflow_run']['head_sha'] == SOURCE and artifact['workflow_run']['id'] == RUN
    with tempfile.TemporaryDirectory() as temporary, zipfile.ZipFile(here / 'reports.zip') as archive:
        root = Path(temporary)
        assert len(archive.namelist()) == len(set(archive.namelist()))
        assert set(archive.namelist()) == set(files)
        assert sum(row.file_size for row in archive.infolist()) < 512 * 1024 * 1024
        for entry in archive.infolist():
            path = root / entry.filename
            assert path.resolve().is_relative_to(root)
            expected = files[entry.filename]
            assert entry.file_size == expected['bytes']
            path.parent.mkdir(parents=True, exist_ok=True)
            digest = hashlib.sha256()
            with archive.open(entry) as source, path.open('wb') as destination:
                while block := source.read(1024 * 1024):
                    destination.write(block)
                    digest.update(block)
            assert digest.hexdigest() == expected['sha256'], entry.filename
        for name, artifact in sorted(selected.items()):
            actual = review(root / name, SOURCE)
            assert actual == json.loads((root / name / 'reconstructed.json').read_text())
            assert actual == json.loads((here / (actual['arch'] + '-summary.json')).read_text())
            assert actual['nativeAuditReceipt']['originalArtifactDigest'] == artifact['digest']
            assert actual['verification']['cases'] == 32 and len(actual['profiles']) == 16
            print(name, '32 cases and 16 profiles reconstruct; native identity is a runner receipt')
            for key, profile in sorted(actual['profiles'].items()):
                samples = stacks((root / name / 'service-cpu-evidence' / key /
                                  'user-stacks.demangled.txt').read_text())
                ancestors = sum(any(unknown_frame(frame) for frame in sample['frames'][1:])
                                for sample in samples)
                print(key, 'samples:', profile['samples'], 'unknown leaf %:', profile['unknownLeafPercent'],
                      'samples with unknown ancestors:', ancestors, 'without frames:', profile['samplesWithoutFrames'],
                      'ownership %:', profile['operationPercent'].get('ownership', 0),
                      'cleanup leaf %:', profile['cleanupPushPopLeafPercent'])
    for job in active:
        assert gzip.decompress((here / f'job-{job["id"]}.log.gz').read_bytes())
    print('All 64 current cases and 32 profiles reconstruct; no new timing or memory acceptance')


if __name__ == '__main__':
    main()
