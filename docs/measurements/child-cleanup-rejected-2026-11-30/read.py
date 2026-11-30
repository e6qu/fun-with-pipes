#!/usr/bin/env python3
"""Reconstruct the rejected experiment without rerunning its workloads."""
import gzip
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def main():
    assert os.environ.get('GITHUB_ACTIONS') == 'true', 'full evidence reconstruction belongs on GitHub'
    folder = Path(__file__).resolve().parent
    root = folder.parents[2]
    with tempfile.TemporaryDirectory() as temporary:
        retained = Path(temporary)
        for path in folder.glob('*.json.gz'):
            (retained / path.stem).write_bytes(gzip.decompress(path.read_bytes()))
        run = json.loads((retained / 'run.json').read_text())
        assert run['id'] == 46394627170 and run['conclusion'] == 'failure'
        jobs = json.loads((retained / 'jobs.json').read_text())
        active = [row for row in jobs['jobs'] if row['conclusion'] != 'skipped']
        assert {row['id']: row['conclusion'] for row in active} == {
            141765386653: 'failure', 141765386704: 'success',
        }
        for job in active:
            assert gzip.decompress((folder / f'job-{job["id"]}.log.gz').read_bytes())
        shutil.copyfile(folder / 'reports.zip', retained / 'reports.zip')
        result = subprocess.run([
            sys.executable, str(root / 'scripts/read-proved-last-owner-free.py'),
            '--input', str(retained), '--source', '98f062f573b273f439c75050fba1880ebcb26764',
        ], capture_output=True, text=True, check=True)
        summary = json.loads(result.stdout)
        assert summary['qualifiedSpeedups'] == [], summary
        assert summary['regressions'] == {
            'aarch64': ['stack/http/fwp_drop65', 'stack/http/fwp_drop37'], 'x86_64': [],
        }, summary
        assert summary['unresolved'] == {
            'aarch64': ['http/session-1/64-0'],
            'x86_64': ['service/session-2/64-1', 'http/session-1/64-0'],
        }, summary
        print(result.stdout, end='')
        print('Original frame failures, unmet benefit and noisy comparisons remain rejected.')


if __name__ == '__main__':
    main()
