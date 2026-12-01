"""Preserve every selected artifact byte once, including native images.

Identical files share a SHA256-addressed ZIP entry. Readers materialize ordinary
files for the existing auditors; they never execute saved programs.
"""
import hashlib
import os
from pathlib import PurePosixPath
import shutil


def safe_name(name):
    path = PurePosixPath(name)
    assert name and not path.is_absolute() and '..' not in path.parts and '\\' not in name
    return path


def pack_artifact(source, destination, blobs, select=lambda name: True):
    entries = source.infolist()
    assert len(entries) == len({row.filename for row in entries})
    assert sum(row.file_size for row in entries) <= 2 * 1024**3
    assert source.testzip() is None
    files = {}
    for row in entries:
        safe_name(row.filename)
        if row.is_dir() or not select(row.filename):
            continue
        assert row.file_size <= 128 * 1024**2
        data = source.read(row)
        digest = hashlib.sha256(data).hexdigest()
        if digest not in blobs:
            destination.writestr('blobs/' + digest, data)
            blobs[digest] = len(data)
        assert blobs[digest] == len(data)
        files[row.filename] = dict(sha256=digest, bytes=len(data))
    return files


def materialize(archive, files, root, cache):
    root.mkdir(parents=True, exist_ok=False)
    cache.mkdir(parents=True, exist_ok=True)
    for relative, row in files.items():
        safe_name(relative)
        digest = row['sha256']
        assert len(digest) == 64 and all(char in '0123456789abcdef' for char in digest)
        cached = cache / digest
        if not cached.exists():
            with archive.open('blobs/' + digest) as source, cached.open('xb') as destination:
                shutil.copyfileobj(source, destination)
            with cached.open('rb') as stream:
                assert hashlib.file_digest(stream, 'sha256').hexdigest() == digest
        assert cached.stat().st_size == row['bytes']
        path = root / relative
        assert path.resolve().is_relative_to(root.resolve())
        path.parent.mkdir(parents=True, exist_ok=True)
        os.link(cached, path)


def verify_members(archive, index):
    assert len(archive.namelist()) == len(set(archive.namelist()))
    used = {row['sha256'] for artifact in index['artifacts'].values() for row in artifact['files'].values()}
    assert set(archive.namelist()) == {'blobs/' + digest for digest in used}
    assert index['blobs'].keys() == used
    for digest, size in index['blobs'].items():
        assert archive.getinfo('blobs/' + digest).file_size == size
