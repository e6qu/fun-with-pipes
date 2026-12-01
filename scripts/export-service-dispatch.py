#!/usr/bin/env python3
"""Verify native artifacts and retain their files with exact-byte deduplication."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile

from dispatch_archive import materialize, pack_artifact, split_archive, verify_members
from service_dispatch_review import review


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--plan', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    assert os.environ.get('GITHUB_ACTIONS') == 'true'
    repository = 'repos/' + os.environ['GITHUB_REPOSITORY']
    assert repository == 'repos/e6qu/fun-with-pipes'
    plan = json.loads(args.plan.read_text())
    output = args.output.resolve()
    output.mkdir(exist_ok=False)
    index = dict(runs={}, artifacts={}, blobs={})

    def api(endpoint):
        return json.loads(subprocess.check_output(['gh', 'api', repository + endpoint]))

    def save():
        (output / 'index.json.gz').write_bytes(gzip.compress(json.dumps(index, sort_keys=True).encode(), mtime=0))

    with tempfile.TemporaryDirectory() as temporary, zipfile.ZipFile(
            output / 'reports.zip', 'x', zipfile.ZIP_DEFLATED, compresslevel=9) as retained:
        scratch = Path(temporary)
        for item in plan:
            run = str(item['run'])
            state = api('/actions/runs/' + run)
            assert state['head_sha'] == item['source']
            if state['status'] != 'completed':
                print('Waiting for original run to finish:', run, flush=True)
                subprocess.run(['gh', 'run', 'watch', run, '--interval', '30'],
                               check=True, stdout=subprocess.DEVNULL)
                state = api('/actions/runs/' + run)
            assert state['head_sha'] == item['source'] and state['status'] == 'completed'
            jobs = api(f'/actions/runs/{run}/jobs?per_page=100&page=1')
            page = 2
            while len(jobs['jobs']) < jobs['total_count']:
                more = api(f'/actions/runs/{run}/jobs?per_page=100&page={page}')
                assert more['total_count'] == jobs['total_count'] and more['jobs']
                jobs['jobs'].extend(more['jobs'])
                page += 1
            listing = api(f'/actions/runs/{run}/artifacts?per_page=100')
            assert listing['total_count'] == len(listing['artifacts'])
            index['runs'][run] = dict(plan=item, state=state, jobs=jobs, listing=listing, logs={})
            for job in jobs['jobs']:
                if job['conclusion'] == 'skipped':
                    continue
                data = subprocess.check_output(['gh', 'api', '--allow-escape-sequences',
                                                repository + f"/actions/jobs/{job['id']}/logs"])
                filename = f"job-{job['id']}.log.gz"
                (output / filename).write_bytes(gzip.compress(data, mtime=0))
                index['runs'][run]['logs'][filename] = dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
            for artifact in listing['artifacts']:
                assert not artifact['expired'] and artifact['workflow_run']['head_sha'] == item['source']
                assert artifact['size_in_bytes'] < 512 * 1024**2
                native = scratch / 'native.zip'
                with native.open('wb') as stream:
                    subprocess.run(['gh', 'api', repository + f"/actions/artifacts/{artifact['id']}/zip"], stdout=stream, check=True)
                with native.open('rb') as stream:
                    assert 'sha256:' + hashlib.file_digest(stream, 'sha256').hexdigest() == artifact['digest']
                assert native.stat().st_size == artifact['size_in_bytes']
                key = run + '/' + artifact['name']
                with zipfile.ZipFile(native) as archive:
                    files = pack_artifact(archive, retained, index['blobs'],
                                          lambda name: item['kind'] != 'wasm' or 'stopping-fold' in name)
                arch = 'aarch64' if 'arm' in artifact['name'].lower() or 'aarch64' in artifact['name'] else 'x86_64'
                index['artifacts'][key] = dict(metadata=artifact, kind=item['kind'], arch=arch,
                                               source=item['source'], files=files)
                native.unlink()
                save()
                print('Retained exact files:', key, len(files), flush=True)
    with tempfile.TemporaryDirectory() as temporary, zipfile.ZipFile(output / 'reports.zip') as archive:
        scratch = Path(temporary)
        verify_members(archive, index)
        for key, artifact in index['artifacts'].items():
            root = scratch / 'artifact'
            materialize(archive, artifact['files'], root, scratch / 'blobs')
            artifact['review'] = review(root, artifact['source'], artifact['kind'], artifact['arch'])
            shutil.rmtree(root)
            save()
            print('Reconstructed:', key, flush=True)
    index['archive'] = split_archive(output / 'reports.zip')
    save()


if __name__ == '__main__':
    main()
