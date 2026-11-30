#!/usr/bin/env python3
"""Verify original native artifacts on GitHub and retain bounded text evidence."""
import argparse
import gzip
import json
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

from proved_free_audit import audit, digest, pack_responses, pack_sources

TEXT_LIMIT = 96 * 1024 * 1024
ZIP_LIMIT = 32 * 1024 * 1024


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    assert os.environ.get('GITHUB_ACTIONS') == 'true'
    output = args.output.resolve()
    output.mkdir()
    repository = 'repos/' + os.environ['GITHUB_REPOSITORY']

    def api(path):
        return json.loads(subprocess.check_output(['gh', 'api', repository + path]))

    run = api(f'/actions/runs/{args.run}')
    assert run['head_sha'] == args.source and run['status'] == 'completed'
    listing = api(f'/actions/runs/{args.run}/artifacts?per_page=100')
    assert listing['total_count'] == len(listing['artifacts'])
    jobs = api(f'/actions/runs/{args.run}/jobs?per_page=100')
    page = 2
    while len(jobs['jobs']) < jobs['total_count']:
        more = api(f'/actions/runs/{args.run}/jobs?per_page=100&page={page}')
        assert more['jobs'] and more['total_count'] == jobs['total_count']
        jobs['jobs'].extend(more['jobs'])
        page += 1
    for name, row in (('run', run), ('artifacts', listing), ('jobs', jobs)):
        (output / f'{name}.json').write_text(json.dumps(row, indent=2) + '\n')
    for job in jobs['jobs']:
        if job['conclusion'] == 'skipped':
            continue
        data = subprocess.check_output(['gh', 'api', '--allow-escape-sequences', repository + f"/actions/jobs/{job['id']}/logs"])
        (output / f"job-{job['id']}.log.gz").write_bytes(gzip.compress(data, mtime=0))
    artifacts = [row for row in listing['artifacts'] if row['name'].startswith('proved-free-')]
    assert {row['name'] for row in artifacts} == {'proved-free-aarch64', 'proved-free-x86_64'}
    summaries, files = {}, {}
    with zipfile.ZipFile(output / 'reports.zip', 'x', zipfile.ZIP_DEFLATED) as retained:
        for artifact in artifacts:
            assert artifact['workflow_run']['head_sha'] == args.source and artifact['workflow_run']['id'] == int(args.run)
            assert not artifact['expired'] and artifact['size_in_bytes'] < 256 * 1024 * 1024
            native_zip = output / 'native.zip'
            with native_zip.open('wb') as stream:
                subprocess.run(['gh', 'api', repository + f"/actions/artifacts/{artifact['id']}/zip"], stdout=stream, check=True)
            assert native_zip.stat().st_size == artifact['size_in_bytes']
            assert 'sha256:' + digest(native_zip) == artifact['digest']
            folder = output / 'native'
            with zipfile.ZipFile(native_zip) as archive:
                assert sum(row.file_size for row in archive.infolist()) < 1024 * 1024 * 1024
                assert len(archive.namelist()) == len(set(archive.namelist()))
                assert all((folder / name).resolve().is_relative_to(folder) for name in archive.namelist())
                assert archive.testzip() is None
                archive.extractall(folder)
            root = folder / 'proved-free-evidence'
            arch = artifact['name'].removeprefix('proved-free-')
            result = audit(root, args.source, arch)
            summaries[arch] = result
            (output / 'partial-audits.json').write_text(json.dumps(summaries, indent=2) + '\n')
            report = json.loads((root / 'report.json').read_text())
            manifest = json.loads((root / 'manifest.json').read_text())
            omitted = {row['path'] for row in report['compilers'].values()}
            for row in report['builds']:
                omitted.add(row['path'])
                if not row['observed']:
                    omitted.add(row['path'] + '-copy')
            omitted.update(path for path in manifest if path.endswith('.o'))
            receipt = dict(source=args.source, arch=arch, originalArtifactDigest=artifact['digest'],
                           manifestSha256=digest(root / 'manifest.json'),
                           omittedNative={path: manifest[path] for path in sorted(omitted)}, result=result)
            (root / 'native-audit.json').write_text(json.dumps(receipt, indent=2) + '\n')
            for path in omitted:
                (root / path).unlink()
            pack_responses(root, manifest)
            pack_sources(root, manifest)
            assert audit(root, args.source, arch, native=False) == result
            paths = [path for path in sorted(root.rglob('*')) if path.is_file()]
            total = sum(path.stat().st_size for path in paths)
            assert total < TEXT_LIMIT, (arch, total, TEXT_LIMIT)
            for path in paths:
                name = artifact['name'] + '/' + str(path.relative_to(root))
                files[name] = dict(bytes=path.stat().st_size, sha256=digest(path))
                retained.write(path, name)
            summaries[arch] = result
            shutil.rmtree(folder)
            native_zip.unlink()
    assert (output / 'reports.zip').stat().st_size < ZIP_LIMIT
    (output / 'files.json').write_text(json.dumps(files, indent=2) + '\n')
    (output / 'summary.json').write_text(json.dumps(summaries, indent=2) + '\n')
    print('Native identities, raw outputs and both filtered views reconstruct; qualified failures remain recorded.')


if __name__ == '__main__':
    main()
