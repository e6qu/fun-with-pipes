"""Reject damaged or unsafe evidence while preserving shared binary bytes."""
import io
import tempfile
import unittest
import zipfile
from pathlib import Path

from dispatch_archive import join_archive, materialize, pack_artifact, safe_name, split_archive, verify_members


class Archive(unittest.TestCase):
    def test_native_bytes_and_empty_logs_survive_deduplication(self):
        original = io.BytesIO()
        with zipfile.ZipFile(original, 'w') as archive:
            archive.writestr('program', b'\x7fELF\x00\xff\x80')
            archive.writestr('copy/program', b'\x7fELF\x00\xff\x80')
            archive.writestr('stderr', b'')
        packed = io.BytesIO()
        blobs = {}
        with zipfile.ZipFile(original) as source, zipfile.ZipFile(packed, 'w') as destination:
            files = pack_artifact(source, destination, blobs)
        index = dict(artifacts={'one': dict(files=files)}, blobs=blobs)
        self.assertEqual(len(blobs), 2)
        with zipfile.ZipFile(packed) as archive, tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            verify_members(archive, index)
            materialize(archive, files, root / 'artifact', root / 'blobs')
            self.assertEqual((root / 'artifact/program').read_bytes(), b'\x7fELF\x00\xff\x80')
            self.assertEqual((root / 'artifact/copy/program').read_bytes(), b'\x7fELF\x00\xff\x80')
            self.assertEqual((root / 'artifact/stderr').read_bytes(), b'')

    def test_parts_reconstruct_exact_zip_and_reject_corruption(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            data = bytes(range(256)) * 3
            (root / 'reports.zip').write_bytes(data)
            metadata = split_archive(root / 'reports.zip', 100)
            self.assertFalse((root / 'reports.zip').exists())
            self.assertEqual(len(metadata['parts']), 8)
            join_archive(root, metadata, root / 'restored.zip')
            self.assertEqual((root / 'restored.zip').read_bytes(), data)
            (root / metadata['parts'][2]['name']).write_bytes(b'x' * 100)
            with self.assertRaises(AssertionError):
                join_archive(root, metadata, root / 'corrupted.zip')

    def test_changed_binary_is_rejected(self):
        packed = io.BytesIO()
        with zipfile.ZipFile(packed, 'w') as archive:
            archive.writestr('blobs/' + '0' * 64, b'changed')
        files = {'program': dict(sha256='0' * 64, bytes=7)}
        with zipfile.ZipFile(packed) as archive, tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with self.assertRaises(AssertionError):
                materialize(archive, files, root / 'artifact', root / 'blobs')

    def test_path_escape_is_rejected(self):
        for name in ('', '/absolute', '../outside', 'a/../../outside', 'a\\outside'):
            with self.subTest(name=name), self.assertRaises(AssertionError):
                safe_name(name)

    def test_extra_or_missing_blob_is_rejected(self):
        packed = io.BytesIO()
        with zipfile.ZipFile(packed, 'w') as archive:
            archive.writestr('blobs/' + '0' * 64, b'')
        with zipfile.ZipFile(packed) as archive:
            with self.assertRaises(AssertionError):
                verify_members(archive, dict(artifacts={}, blobs={}))


if __name__ == '__main__':
    unittest.main()
