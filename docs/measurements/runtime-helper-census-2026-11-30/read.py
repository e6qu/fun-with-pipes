#!/usr/bin/env python3
"""Reconstruct saved helper observations; native execution remains a runner receipt."""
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
from runtime_helper_lookups import BASELINE, assembly_excerpt

SOURCE = 'a6df5fe129888dfd387c4297a4e7437ace0d6b21'
RUN = 46459949620


def main():
    assert os.environ.get('GITHUB_ACTIONS') == 'true', 'reconstruct retained evidence on a GitHub runner'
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
        assembly = []
        for name, artifact in sorted(selected.items()):
            actual = review(root / name, SOURCE)
            assert actual == json.loads((root / name / 'reconstructed.json').read_text())
            assert actual['nativeAuditReceipt']['originalArtifactDigest'] == artifact['digest']
            result = actual['verification']
            report = json.loads((root / name / 'reference-count-lookups/report.json').read_text())
            assert report['profileSource'] == BASELINE
            assert result['cases'] == 30 and result['controls'] == 8
            assert len(result['runtimeHelpers']) == len(result['observed']) == 20
            for key, row in sorted(result['runtimeHelpers'].items()):
                print(actual['arch'], key, json.dumps(row, sort_keys=True))
            print(name, '30 cases and eight controls reconstruct')
            for app in ('service', 'http'):
                prefix = root / name / 'reference-count-lookups' / app
                assembly.append(f'\n=== {actual["arch"]} {app}: ordinary O2 ===\n' + assembly_excerpt(
                    prefix.with_name(app + '-original.c').read_text(),
                    prefix.with_name(app + '-ordinary.asm.txt').read_text()))
        assert (here / 'assembly-review.txt').read_text() == ''.join(assembly)
    for job in active:
        assert gzip.decompress((here / f'job-{job["id"]}.log.gz').read_bytes())
    print('60 native cases and sixteen controls reconstruct; no speedup is inferred')


if __name__ == '__main__':
    main()
