#!/usr/bin/env python3
"""Reconstruct complete dispatch observations without executing saved images."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'scripts'))
from dispatch_archive import join_archive, materialize, verify_members
from service_dispatch_review import review


def main():
    assert os.environ.get('GITHUB_ACTIONS') == 'true', 'reconstruct on a GitHub runner'
    here = Path(__file__).resolve().parent
    plan = json.loads((here / 'runs.json').read_text())
    index = json.loads(gzip.decompress((here / 'index.json.gz').read_bytes()))
    assert set(index['runs']) == {str(item['run']) for item in plan}
    expected_artifacts = set()
    for item in plan:
        run = str(item['run'])
        saved = index['runs'][run]
        state, jobs, listing = (saved[key] for key in ('state', 'jobs', 'listing'))
        assert saved['plan'] == item
        assert state['id'] == item['run'] and state['head_sha'] == item['source']
        assert state['status'] == 'completed'
        assert len(jobs['jobs']) == jobs['total_count']
        assert len({job['id'] for job in jobs['jobs']}) == jobs['total_count']
        active = [job for job in jobs['jobs'] if job['conclusion'] != 'skipped']
        assert len(active) == 2
        assert set(saved['logs']) == {f"job-{job['id']}.log.gz" for job in active}
        for name, metadata in saved['logs'].items():
            data = gzip.decompress((here / name).read_bytes())
            assert len(data) == metadata['bytes']
            assert hashlib.sha256(data).hexdigest() == metadata['sha256']
        assert listing['total_count'] == len(listing['artifacts']) == 2
        for artifact in listing['artifacts']:
            key = run + '/' + artifact['name']
            expected_artifacts.add(key)
            saved_artifact = index['artifacts'][key]
            assert artifact == saved_artifact['metadata']
            assert artifact['workflow_run']['head_sha'] == item['source']
            assert artifact['workflow_run']['id'] == item['run']
            assert saved_artifact['source'] == item['source']
            assert saved_artifact['kind'] == item['kind']
            assert saved_artifact['files']
    assert set(index['artifacts']) == expected_artifacts
    with tempfile.TemporaryDirectory() as temporary:
        scratch = Path(temporary)
        join_archive(here, index['archive'], scratch / 'reports.zip')
        with zipfile.ZipFile(scratch / 'reports.zip') as archive:
            reconstruct(archive, index, scratch)
    print('All selected original bytes and saved decisions reconstruct; failures remain failures')


def reconstruct(archive, index, scratch):
    verify_members(archive, index)
    for key, artifact in index['artifacts'].items():
        root = scratch / 'artifact'
        materialize(archive, artifact['files'], root, scratch / 'blobs')
        actual = review(root, artifact['source'], artifact['kind'], artifact['arch'])
        assert actual == artifact['review'], key
        shutil.rmtree(root)
        print('Reconstructed:', key, flush=True)


if __name__ == '__main__':
    main()
