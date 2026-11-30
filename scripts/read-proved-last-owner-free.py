#!/usr/bin/env python3
"""Reconstruct retained final-free records; native identity remains a runner receipt."""
import argparse
import hashlib
import json
from pathlib import Path
import tempfile
import zipfile

from proved_free_audit import audit


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', required=True, type=Path)
    parser.add_argument('--source', required=True)
    args = parser.parse_args()
    run = json.loads((args.input / 'run.json').read_text())
    assert run['status'] == 'completed'
    source = args.source
    assert run['head_sha'] == source
    listing = json.loads((args.input / 'artifacts.json').read_text())
    files = json.loads((args.input / 'files.json').read_text())
    expected = json.loads((args.input / 'summary.json').read_text())
    artifacts = {row['name']: row for row in listing['artifacts'] if row['name'].startswith('proved-free-')}
    assert set(artifacts) == {'proved-free-aarch64', 'proved-free-x86_64'}
    reconstructed = {}
    assert (args.input / 'reports.zip').stat().st_size < 32 * 1024 * 1024
    with zipfile.ZipFile(args.input / 'reports.zip') as archive, tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        assert len(archive.namelist()) == len(set(archive.namelist()))
        assert set(archive.namelist()) == set(files)
        assert sum(row.file_size for row in archive.infolist()) < 192 * 1024 * 1024
        for row in archive.infolist():
            assert (root / row.filename).resolve().is_relative_to(root)
            assert row.file_size == files[row.filename]['bytes']
            with archive.open(row) as stream:
                assert hashlib.file_digest(stream, 'sha256').hexdigest() == files[row.filename]['sha256']
        archive.extractall(root)
        for arch in ('aarch64', 'x86_64'):
            name = 'proved-free-' + arch
            folder = root / name
            receipt = json.loads((folder / 'native-audit.json').read_text())
            artifact = artifacts[name]
            assert artifact['workflow_run']['head_sha'] == source
            assert artifact['workflow_run']['id'] == run['id']
            assert receipt['originalArtifactDigest'] == artifact['digest']
            result = audit(folder, source, arch, native=False)
            assert result == expected[arch] == receipt['result']
            reconstructed[arch] = result
    # A speed claim needs the same input to qualify and improve in all four views.
    qualified_speedups = []
    for key in reconstructed['aarch64']['timings']:
        application, session, case = key.split('/')
        if session != 'session-1':
            continue
        views = [result['timings'][f'{application}/session-{session_number}/{case}']
                 for result in reconstructed.values() for session_number in (1, 2)]
        if all(view['qualified'] and view['candidateOverReference'] <= .99 for view in views):
            qualified_speedups.append(f'{application}/{case}')
    print(json.dumps(dict(source=source, nativeIdentity='verified on the export runner',
        qualifiedSpeedups=qualified_speedups,
        regressions={arch: row['regressions'] for arch, row in reconstructed.items()},
        unresolved={arch: row['unresolved'] for arch, row in reconstructed.items()}), indent=2))


if __name__ == '__main__':
    main()
