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


def split_archive(path, chunk_bytes=64 * 1024**2):
    """Keep a complete ZIP in bounded repository files without dropping bytes."""
    assert 0 < chunk_bytes <= 64 * 1024**2
    parts = []
    digest = hashlib.sha256()
    total = 0
    with path.open('rb') as stream:
        while data := stream.read(chunk_bytes):
            part = path.with_name(f'{path.name}.part-{len(parts):03d}')
            with part.open('xb') as destination:
                destination.write(data)
            digest.update(data)
            total += len(data)
            parts.append(dict(name=part.name, bytes=len(data), sha256=hashlib.sha256(data).hexdigest()))
    assert parts
    path.unlink()
    return dict(bytes=total, sha256=digest.hexdigest(), parts=parts)


def join_archive(folder, metadata, destination):
    digest = hashlib.sha256()
    total = 0
    with destination.open('xb') as output:
        for number, row in enumerate(metadata['parts']):
            assert row['name'] == f'reports.zip.part-{number:03d}'
            part_digest = hashlib.sha256()
            size = 0
            with (folder / row['name']).open('rb') as source:
                while data := source.read(1024 * 1024):
                    size += len(data)
                    digest.update(data)
                    part_digest.update(data)
                    output.write(data)
            assert 0 < size == row['bytes'] <= 64 * 1024**2
            assert part_digest.hexdigest() == row['sha256']
            total += size
    assert total == metadata['bytes'] and digest.hexdigest() == metadata['sha256']
