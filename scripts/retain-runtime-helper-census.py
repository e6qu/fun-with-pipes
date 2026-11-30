#!/usr/bin/env python3
"""Retain runner-verified census bytes without a large local artifact download."""
import gzip
import json
import os
from pathlib import Path
import shutil
import zipfile

from runtime_helper_lookups import assembly_excerpt

ROOT = Path(__file__).resolve().parent.parent
SOURCE = 'a6df5fe129888dfd387c4297a4e7437ace0d6b21'
RUN = 46459949620


def main():
    assert os.environ.get('GITHUB_ACTIONS') == 'true'
    assert os.environ['GITHUB_REF'] == 'refs/heads/runtime-helper-census'
    source = ROOT / 'resource-value-review'
    destination = ROOT / 'docs/measurements/runtime-helper-census-2026-11-30'
    state = json.loads((source / 'run.json').read_text())
    assert state['id'] == RUN and state['head_sha'] == SOURCE and state['conclusion'] == 'success'
    jobs = json.loads((source / 'jobs.json').read_text())
    active = [row for row in jobs['jobs'] if row['conclusion'] != 'skipped']
    assert len(active) == 2 and all(row['conclusion'] == 'success' for row in active)
    names = ['reports.zip', *(f'job-{row["id"]}.log.gz' for row in active)]
    for name in names:
        assert not (destination / name).exists(), 'do not overwrite retained evidence'
        shutil.copyfile(source / name, destination / name)
    for name in ('run', 'artifacts', 'jobs', 'files'):
        target = destination / (name + '.json.gz')
        assert not target.exists(), 'do not overwrite retained metadata'
        target.write_bytes(gzip.compress((source / (name + '.json')).read_bytes(), mtime=0))
    with zipfile.ZipFile(destination / 'reports.zip') as archive:
        assembly = []
        for arch in ('aarch64', 'x86_64'):
            name = f'reference-count-lookups-{arch}/reconstructed.json'
            result = json.loads(archive.read(name))
            assert result['source'] == SOURCE and result['arch'] == arch
            counts = result['verification']
            assert counts['cases'] == 30 and counts['controls'] == 8
            print(arch, json.dumps(counts['runtimeHelpers'], sort_keys=True))
            for app in ('service', 'http'):
                prefix = f'reference-count-lookups-{arch}/reference-count-lookups/{app}'
                assembly.append(f'\n=== {arch} {app}: ordinary O2 ===\n' + assembly_excerpt(
                    archive.read(prefix + '-original.c').decode(),
                    archive.read(prefix + '-ordinary.asm.txt').decode()))
        (destination / 'assembly-review.txt').write_text(''.join(assembly))


if __name__ == '__main__':
    main()
