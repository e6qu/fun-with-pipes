#!/usr/bin/env python3
"""Focused controls for last-owner selection and measurement acceptance."""
from pathlib import Path
import json
import hashlib
import os
import tempfile
import unittest
import zipfile

from nested_resource_timing import order
from child_cleanup_free import transform as child_transform
from proved_last_owner_free import FREE_DIVISION, FREE_RECIPROCAL, GUARD, compare_counts, instrument, selected, summarize, transform
from weak_callback_source import boundary
from nested_resource_counts import instrument as ownership
from http_ownership_observer import http_run
from proved_free_audit import assembly_functions, free_without_division, pack_responses, pack_sources, response_bodies, source_bodies

ROOT = Path(__file__).resolve().parent.parent


class FinalFreeControls(unittest.TestCase):
    def test_child_cleanup_keeps_existing_proved_events_separate(self):
        with zipfile.ZipFile(ROOT / 'docs/measurements/child-cleanup-census-2026-11-30/reports.zip') as archive:
            source = archive.read('reference-count-lookups-aarch64/reference-count-lookups/service-original.c').decode()
        candidate, rows = child_transform(source)
        self.assertTrue(any('WeakChannel' in row['type'] for row in rows))
        self.assertFalse(any(' -> ' in row['type'] or 'Option[Channel[' in row['type'] for row in rows))
        self.assertEqual(source.count('fwp_rc_release_last(v)'), candidate.count('fwp_rc_release_last(v)'))
        for original, enabled in ((source, False), (candidate, True)):
            code = instrument(ownership(boundary(original)), 'service', rows, enabled, existing_last=True)
            self.assertEqual(code.count('proved_fast++;'), 1)
            self.assertEqual(code.count('proved_slots++;'), 1)
        before = dict(ownership={'requests': 4}, counts=dict(slots=100, last=20, fast=8, typed=[3]))
        after = dict(ownership={'requests': 4}, counts=dict(slots=97, last=17, fast=11, typed=[3]))
        self.assertEqual(compare_counts(before, after, existing_last=True)['savedLookups'], 3)
        with self.assertRaises(AssertionError):
            compare_counts(before, after)
        for fast in (3, 10, 12):
            with self.assertRaises(AssertionError):
                compare_counts(before, after | {'counts': after['counts'] | {'fast': fast}}, existing_last=True)

    def test_source_prefix_packing_preserves_hashes_and_detects_changed_middle(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            common = b'/* shared runtime declarations */\n' * 100
            original = common + b'void release(void) { checked_free(); }\n' + common
            changed = common + b'void release(void) { proved_free(); }\n' + common
            manifest = {}
            for name, body in (('reference.c', original), ('candidate.c', changed)):
                (root / name).write_bytes(body)
                manifest[name] = hashlib.sha256(body).hexdigest()
            pack_sources(root, manifest)
            bodies = source_bodies(root, manifest)
            self.assertEqual(bodies[manifest['reference.c']], original)
            self.assertEqual(bodies[manifest['candidate.c']], changed)
            self.assertLess(sum(path.stat().st_size for path in root.rglob('*') if path.is_file()),
                            len(original) + len(changed))
            index = root / 'packed-c.json'
            packed = json.loads(index.read_text())
            self.assertEqual(len(packed['deltas']), 1)
            next(iter(packed['deltas'].values()))['middle'] = 'Y2hhbmdlZA=='
            index.write_text(json.dumps(packed))
            with self.assertRaises(AssertionError):
                source_bodies(root, manifest)

    def test_repaired_free_disassembly_rejects_retained_division(self):
        for arch, target, instruction, division in (
            ('x86_64', 'elf64-x86-64', '48 0f af c1\timul %rcx,%rax', '48 f7 f1\tdiv %rcx'),
            ('aarch64', 'elf64-littleaarch64', '9b017c00\tmul x0, x0, x1', '9ac10800\tudiv x0, x0, x1'),
        ):
            text = f'program: file format {target}\nDisassembly of section .text:\n0000000000001000 <fwp_mem_free>:\n    1000:\t{instruction}\n0000000000001100 <fwp_drop1>:\n'
            free_without_division(text, arch)
            with self.assertRaises(AssertionError):
                free_without_division(text.replace(instruction, division), arch)
            with self.assertRaises(AssertionError):
                free_without_division(text.replace('<fwp_mem_free>', '<unrelated>'), arch)

    def test_source_pack_preserves_duplicates_and_rejects_modified_bodies(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            originals = {'reference.c': b'int main(void) {return 0;}\n',
                         'copy.c': b'int main(void) {return 0;}\n',
                         'observed.c': b'int counter;\n'}
            manifest = {}
            for path, body in originals.items():
                (root / path).write_bytes(body)
                manifest[path] = hashlib.sha256(body).hexdigest()
            pack_sources(root, manifest)
            bodies = source_bodies(root, manifest)
            self.assertEqual(len(bodies), 2)
            self.assertEqual({path: bodies[checksum] for path, checksum in manifest.items()}, originals)
            next((root / 'packed-c').iterdir()).write_bytes(b'changed source')
            with self.assertRaises(AssertionError):
                source_bodies(root, manifest)

    def test_disassembly_accepts_inlined_helper_but_requires_native_functions(self):
        for arch, target, instruction in (
            ('x86_64', 'elf64-x86-64', 'c3\tret'),
            ('aarch64', 'elf64-littleaarch64', 'd65f03c0\tret'),
        ):
            text = f'program: file format {target}\n\nDisassembly of section .text:\n\n0000000000001000 <fwp_drop1>:\n    1000:\t{instruction}\n'
            self.assertEqual(assembly_functions(text, arch), ['fwp_drop1'])
            for broken in (text.replace(target, 'unknown'), text.replace('<fwp_drop1>', '<unrelated>'), ''):
                with self.assertRaises(AssertionError):
                    assembly_functions(broken, arch)

    def test_selection_excludes_children_and_wrapped_paths(self):
        def body(identifier, text):
            return f'/* T{identifier} */\nstatic void fwp_drop{identifier}(V v) {{\n{GUARD}{text}\n    }}\n}}\n'
        source = body(1, 'fwp_rc_free_obj(v); return;')
        source += body(2, 'V next = OBJ(v)->f[1]; fwp_rc_free_obj(v); v = next; continue;')
        source += body(3, 'fwp_drop1(OBJ(v)->f[0]); fwp_rc_free_obj(v);')
        source += body(4, 'fwp_rc_free_obj(v); v = OBJ(v)->f[0]; if (!fwp_rc_release_last(v)) return; fwp_rc_free_obj(v);')
        self.assertEqual([row['function'] for row in selected(source)], [1, 2])
        with self.assertRaises(AssertionError):
            selected(source.replace('if (!fwp_rc_release_last(v)) return;', '', 1))

    def test_frozen_native_sources_accept_only_expected_changes(self):
        # One retained source is enough to exercise the actual runtime spellings.
        with zipfile.ZipFile(ROOT / 'docs/measurements/reference-count-lookups-2026-11-29/reports.zip') as archive:
            source = archive.read('reference-count-lookups-x86_64/reference-count-lookups/service-original.c').decode()
        candidate, rows = transform(source)
        repaired, repaired_rows = transform(source, reciprocal_free=True)
        self.assertEqual(repaired_rows, rows)
        self.assertEqual(repaired, candidate.replace(FREE_DIVISION, FREE_RECIPROCAL))
        self.assertNotEqual(repaired, candidate)
        self.assertGreater(len(rows), 1)
        self.assertNotEqual(source, candidate)
        self.assertEqual(candidate.count('static void fwp_rc_free_last(V v) {'), 1)
        for code, enabled in ((source, False), (candidate, True)):
            observed = instrument(ownership(boundary(code)), 'service', rows, enabled)
            self.assertEqual(observed.count('proved_slots++;'), 1)
            self.assertEqual(observed.count('proved_fast++;'), int(enabled))
        with self.assertRaises((AssertionError, ValueError)):
            transform(candidate)

    def test_actual_recheck_delta_and_other_ownership_must_match(self):
        before = dict(ownership={'requests': 3}, counts=dict(slots=20, last=6, fast=0, typed=[2, 1]))
        after = dict(ownership={'requests': 3}, counts=dict(slots=17, last=3, fast=3, typed=[2, 1]))
        self.assertEqual(compare_counts(before, after)['savedLookups'], 3)
        for key in ('slots', 'last', 'fast'):
            changed = after | {'counts': after['counts'] | {key: after['counts'][key] + 1}}
            with self.assertRaises(AssertionError):
                compare_counts(before, changed)
        with self.assertRaises(AssertionError):
            compare_counts(before, after | {'ownership': {'requests': 4}})

    def samples(self, ratio=1, copy=1, duration=10_000_000):
        return [dict(round=round_number, position=position, label=label,
                     durationNs=int(duration * (ratio if label.startswith('candidate') else 1) * (copy if label.endswith('-copy') else 1)))
                for round_number in range(16) for position, label in enumerate(order(round_number))]

    def test_qualified_regression_blocks(self):
        result = summarize(self.samples(ratio=1.021), 'durationNs')
        self.assertTrue(result['qualified'])
        self.assertTrue(result['regression'])
        self.assertFalse(result['accepted'])

    def test_noisy_or_short_is_unresolved(self):
        for samples in (self.samples(copy=1.03), self.samples(duration=4_999_999)):
            result = summarize(samples, 'durationNs')
            self.assertFalse(result['qualified'])
            self.assertFalse(result['accepted'])
        with self.assertRaises(AssertionError):
            summarize(list(reversed(self.samples())), 'durationNs')

    def test_compiler_limit_is_separate(self):
        self.assertTrue(summarize(self.samples(ratio=1.04), 'durationNs', compiler=True)['accepted'])
        self.assertTrue(summarize(self.samples(ratio=1.051), 'durationNs', compiler=True)['regression'])

    def test_response_pack_preserves_every_byte_and_rejects_mutation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'http-control').mkdir()
            wires = [b'header\r\n\r\nbody', b'header\r\n\r\nbody', b'other\x00bytes']
            manifest = {}
            for index, wire in enumerate(wires):
                path = f'http-control/response-{index}.bin'
                (root / path).write_bytes(wire)
                manifest[path] = hashlib.sha256(wire).hexdigest()
            pack_responses(root, manifest)
            bodies = response_bodies(root, manifest)
            self.assertEqual(len(bodies), 2)
            self.assertEqual([bodies[checksum] for checksum in manifest.values()], wires)
            path = root / 'packed-responses.json'
            packed = json.loads(path.read_text())
            packed[next(iter(packed))] = 'bXV0YXRlZA=='
            path.write_text(json.dumps(packed))
            with self.assertRaises(AssertionError):
                response_bodies(root, manifest)

    def test_http_timing_reaps_real_child_and_validates_responses(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            server = root / 'server'
            server.write_text('''#!/usr/bin/env python3
import signal
import socket
import sys

def stop(*args):
    print('stopped', file=sys.stderr, flush=True)
    sys.exit(0)

signal.signal(signal.SIGTERM, stop)
body = b'{"id":42,"name":"item 42"}'
wire = b'HTTP/1.1 200 OK\\r\\ncontent-length: ' + str(len(body)).encode() + b'\\r\\n\\r\\n' + body
with socket.socket() as listener:
    listener.bind(('127.0.0.1', 0))
    listener.listen()
    print('listening on http://127.0.0.1:' + str(listener.getsockname()[1]), file=sys.stderr, flush=True)
    while True:
        connection, _ = listener.accept()
        with connection:
            pending = b''
            while True:
                data = connection.recv(8192)
                if not data:
                    break
                pending += data
                while b'\\r\\n\\r\\n' in pending:
                    _, pending = pending.split(b'\\r\\n\\r\\n', 1)
                    connection.sendall(wire)
''')
            server.chmod(0o700)
            http_run(server, root / 'run', 4, dict(os.environ), timing=True)
            result = json.loads((root / 'run/command.json').read_text())
            self.assertEqual((result['status'], result['responses']), (0, 4))
            for key in ('startupNs', 'loopNs', 'shutdownNs', 'maxRssKiB'):
                self.assertGreater(result[key], 0)


if __name__ == '__main__':
    unittest.main()
