"""Verify native CPU artifacts as streams; materialize only bounded text."""
import hashlib
import json
from pathlib import Path
import struct

from service_cpu_audit import TEXT_SUFFIXES, audit_records, text_names
from weak_callback_timing import PEERS

TEXT_LIMIT = 256 * 1024 * 1024
MEMBER_LIMIT = 1024 * 1024 * 1024
PREFIXES = {'service-cpu-evidence', 'service-cpu-probe', 'service-cpu-setup', 'service-perf-build'}


def extract_text(archive, root, source, arch):
    """Hash every original byte, including perf.data and ELF images, without saving them."""
    entries = archive.infolist()
    names = [row.filename for row in entries]
    assert len(names) == len(set(names)) and len(names) < 4096, 'duplicate or excessive archive members'
    for row in entries:
        path = root / row.filename
        assert not row.is_dir() and path.resolve().is_relative_to(root.resolve()), 'unsafe archive member'
        assert Path(row.filename).parts[0] in PREFIXES, 'unexpected artifact directory'
        assert row.file_size < MEMBER_LIMIT, 'archive member exceeds streaming bound'
    manifest_name = 'service-cpu-evidence/sha256.json'
    assert archive.getinfo(manifest_name).file_size < 1024 * 1024
    manifest = json.loads(archive.read(manifest_name))
    members = {name.removeprefix('service-cpu-evidence/') for name in names
               if name.startswith('service-cpu-evidence/') and name != manifest_name}
    assert members == set(manifest), 'missing or extra original evidence files'
    suffixes = TEXT_SUFFIXES | {'.jsonl', '.log', '.patch', '.sha256'}
    selected = {name for name in names if Path(name).suffix in suffixes}
    assert sum(row.file_size for row in entries if row.filename in selected) < TEXT_LIMIT, 'text storage budget exceeded'
    assert {name.removeprefix('service-cpu-evidence/') for name in selected
            if name.startswith('service-cpu-evidence/')} == text_names(manifest) | {'sha256.json'}
    digests, headers = {}, {}
    for row in entries:
        destination = None
        if row.filename in selected:
            path = root / row.filename
            path.parent.mkdir(parents=True, exist_ok=True)
            destination = path.open('xb')
        digest, count, header = hashlib.sha256(), 0, b''
        try:
            with archive.open(row) as stream:
                while block := stream.read(1024 * 1024):
                    digest.update(block)
                    count += len(block)
                    header += block[:max(0, 20 - len(header))]
                    if destination is not None:
                        destination.write(block)
            assert count == row.file_size, 'archive member length changed'
        finally:
            if destination is not None:
                destination.close()
        digests[row.filename], headers[row.filename] = digest.hexdigest(), header
    # Reading each ZIP member to EOF also verifies its CRC. Keep the original
    # collection manifest, including hashes of bytes that were never extracted.
    for name, digest in manifest.items():
        assert digests['service-cpu-evidence/' + name] == digest, 'original member hash mismatch: ' + name
    folder = root / 'service-cpu-evidence'
    report = json.loads((folder / 'summary.json').read_text())
    assert set(report['binaries']) == set(PEERS)
    for metadata in report['binaries'].values():
        assert manifest[metadata['path']] == metadata['sha256'], 'binary identity changed'
        header = headers['service-cpu-evidence/' + metadata['path']]
        assert header[:6] == b'\x7fELF\x02\x01'
        assert struct.unpack_from('<H', header, 18)[0] == metadata['elfMachine'] == {'aarch64': 183, 'x86_64': 62}[arch], 'native machine mismatch'
    return audit_records(folder, source, arch, len(manifest))
