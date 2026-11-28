"""Verified original service images for subsequent memory diagnostics."""
import hashlib
import json
import os
import subprocess
import zipfile

SOURCE = '33149ad2fd888a66ff36b8eb7f2c5b61faccfccb'
RUN = 46067853489


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def original(folder, arch):
    repository = 'repos/' + os.environ['GITHUB_REPOSITORY']
    listing = json.loads(subprocess.check_output(['gh', 'api', f'{repository}/actions/runs/{RUN}/artifacts?per_page=100']))
    assert listing['total_count'] == len(listing['artifacts'])
    artifact, = [row for row in listing['artifacts'] if row['name'] == 'nested-resource-time-' + arch]
    assert not artifact['expired'] and artifact['workflow_run']['head_sha'] == SOURCE
    assert artifact['workflow_run']['id'] == RUN and artifact['size_in_bytes'] < 256 * 1024 * 1024
    archive = folder / 'native.zip'
    with archive.open('wb') as stream:
        subprocess.run(['gh', 'api', f"{repository}/actions/artifacts/{artifact['id']}/zip"], stdout=stream, check=True)
    assert archive.stat().st_size == artifact['size_in_bytes']
    assert 'sha256:' + digest(archive) == artifact['digest']
    destination = (folder / 'original-native').resolve()
    with zipfile.ZipFile(archive) as contents:
        assert sum(row.file_size for row in contents.infolist()) < 1024 * 1024 * 1024
        assert len(contents.namelist()) == len(set(contents.namelist()))
        assert all((destination / name).resolve().is_relative_to(destination) for name in contents.namelist())
        assert contents.testzip() is None
        contents.extractall(destination)
    archive.unlink()
    for directory in ('nested-time-comparison', 'nested-time-peers'):
        part = destination / directory
        for name, expected in json.loads((part / 'manifest.json').read_text()).items():
            path = part / name
            assert path.resolve().is_relative_to(part) and digest(path) == expected
    return destination, artifact

