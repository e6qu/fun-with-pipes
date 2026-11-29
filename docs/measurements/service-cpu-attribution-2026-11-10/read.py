#!/usr/bin/env python3
"""Reconstruct the original CPU summaries without executing native programs."""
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
from cpu_samples import stacks
from service_cpu_audit import audit_replay
from service_cpu_samples import fwp_functions, summarize


def main():
    # The retained ARM text expands to 104 MiB. Keep full reconstruction on CI.
    assert os.environ.get('GITHUB_ACTIONS') == 'true', 'run the retained CPU audit on a GitHub runner'
    here = Path(__file__).resolve().parent
    hashes = json.loads((here / 'files.json').read_text())
    for name, expected in hashes.items():
        assert hashlib.sha256((here / name).read_bytes()).hexdigest() == expected, name
    names = json.loads((here / 'function-names.json').read_text())
    assert names == fwp_functions(gzip.decompress((here / 'original.c.gz').read_bytes()).decode())
    source = 'fac4a47440fb02667ddbf385dba959ae8f91a310'
    decoder = '65719f7fc2277a5b97c5a790df941fea6c5eb4d7'
    for label, arch in (('arm', 'aarch64'), ('amd', 'x86_64')):
        expected = json.loads((here / f'{label}-summary.json').read_text())
        with tempfile.TemporaryDirectory() as temporary, zipfile.ZipFile(here / f'{label}-replay.zip') as archive:
            root = Path(temporary)
            assert len(archive.namelist()) == len(set(archive.namelist()))
            assert sum(row.file_size for row in archive.infolist()) < 128 * 1024 * 1024
            assert all((root / name).resolve().is_relative_to(root) for name in archive.namelist())
            assert archive.testzip() is None
            archive.extractall(root)
            folder = root / 'service-cpu-replayed'
            verification = audit_replay(folder, source, decoder, arch, names)
            report = json.loads((folder / 'summary.json').read_text())
            profiles = {key: summarize(row['attribution'],
                stacks((folder / key / 'user-stacks.demangled.txt').read_text()))
                for key, row in report['profiles'].items()}
            assert expected == dict(recordingSource=source, decoderSource=decoder,
                                    arch=arch, verification=verification, profiles=profiles)
            print(arch, 'all 32 original cases and 16 profile summaries reconstruct unchanged')


if __name__ == '__main__':
    main()
