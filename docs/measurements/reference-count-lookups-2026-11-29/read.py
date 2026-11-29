#!/usr/bin/env python3
"""Reconstruct the retained lookup census without executing native workloads."""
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
from reference_count_audit import review

SOURCE = 'edafeef4d1f9b02105cc3b1f4fc87e16a9f1ac6a'
RUN = 46215883560


def main():
    assert os.environ.get('GITHUB_ACTIONS') == 'true', 'run the retained census audit on a GitHub runner'
    here = Path(__file__).resolve().parent

    def metadata(name):
        return json.loads(gzip.decompress((here / (name + '.json.gz')).read_bytes()))

    state, artifacts, jobs, files = (metadata(name) for name in ('run', 'artifacts', 'jobs', 'files'))
    assert state['id'] == RUN and state['head_sha'] == SOURCE and state['conclusion'] == 'success'
    selected = {row['name']: row for row in artifacts['artifacts']}
    assert set(selected) == {'reference-count-lookups-aarch64', 'reference-count-lookups-x86_64'}
    active = [row for row in jobs['jobs'] if row['conclusion'] != 'skipped']
    assert len(active) == 2 and all(row['conclusion'] == 'success' for row in active)
    for artifact in selected.values():
        assert artifact['workflow_run']['head_sha'] == SOURCE and artifact['workflow_run']['id'] == RUN
    with tempfile.TemporaryDirectory() as temporary, zipfile.ZipFile(here / 'reports.zip') as archive:
        root = Path(temporary)
        assert len(archive.namelist()) == len(set(archive.namelist()))
        assert set(archive.namelist()) == set(files)
        assert sum(row.file_size for row in archive.infolist()) < 128 * 1024 * 1024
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
            result = actual['verification']
            assert result['cases'] == 30 and result['controls'] == 4 and len(result['observed']) == 20
            print(name, '30 cases and four controls reconstruct; native identity is a runner receipt')
            for key, row in sorted(result['observed'].items()):
                simple = sum(item['executions'] for item in row['byFunction'] if not item['childCalls'])
                print(key, 'logical lookups:', row['allLookups'], 'typed rechecks:', row['typedRechecks'],
                      'rechecks in bodies without child calls:', simple)
    for job in active:
        assert gzip.decompress((here / f'job-{job["id"]}.log.gz').read_bytes())
    print('All 60 cases and eight controls reconstruct; counts do not establish a speedup')


if __name__ == '__main__':
    main()
