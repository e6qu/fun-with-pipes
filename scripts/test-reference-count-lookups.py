#!/usr/bin/env python3
"""Reject changed destructor boundaries and false lookup census records."""
import hashlib
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import zipfile

from nested_resource_counts import instrument as ownership
from reference_count_lookups import (GUARD, PREFIX, child_cleanup_candidates, decode,
                                     instrument, select, verify_control)
from reference_count_audit import audit_text, check_build_commands, check_generated_source, export_text
from weak_callback_service_build import build_native
from weak_callback_source import boundary

ROOT = Path(__file__).resolve().parent.parent


class Lookups(unittest.TestCase):
    def test_closed_children_exclude_transitive_opaque_cleanup_and_keep_cycles(self):
        def body(identifier, children, free='obj'):
            calls = ''.join(f'        fwp_drop{child}(OBJ(v)->f[0]);\n' for child in children)
            return (f'/* T{identifier} */\nstatic void fwp_drop{identifier}(V v) {{\n'
                    f'{GUARD}{calls}        fwp_rc_free_{free}(v);\n        return;\n    }}\n}}\n')
        source = body(1, [], 'last') + body(2, [1]) + body(3, [4]) + body(4, [3, 2])
        source += body(5, [6]) + body(6, [7]) + 'static void fwp_drop7(V v) { fwp_closure_drop(v); }\n'
        selected = select(source)
        counts = dict(slots=100, typed=[2, 3, 4, 5, 6])
        result = child_cleanup_candidates(source, selected, counts)
        self.assertEqual(result['closedRechecks'], 9)
        self.assertEqual([row['opaqueChildren'] for row in result['byFunction']], [[], [], [], [7], [7]])
        # A new opaque edge anywhere in the recursive component rejects both members.
        changed = source.replace('fwp_drop3(OBJ(v)->f[0]);', 'fwp_drop7(OBJ(v)->f[0]);')
        self.assertEqual(child_cleanup_candidates(changed, selected, counts)['closedRechecks'], 2)
        with self.assertRaises(AssertionError):
            child_cleanup_candidates(source, selected, counts | {'typed': [2]})

    def test_weak_metadata_leaf_requires_exact_cleanup_and_excludes_closures(self):
        source = ('/* Parent */\nstatic void fwp_drop1(V v) {\n' + GUARD
                  + '        fwp_drop2(OBJ(v)->f[0]);\n        fwp_rc_free_obj(v);\n    }\n}\n'
                  + 'static void fwp_drop2(V v) { fwp_weak_channel_drop(v); }\n'
                  + 'static void fwp_weak_channel_drop(V value) {\n'
                  + '    if (fwp_rc_release_last(value)) fwp_rc_free_arr(value);\n}\n')
        selected, counts = select(source), dict(slots=10, typed=[3])
        self.assertEqual(child_cleanup_candidates(source, selected, counts)['closedRechecks'], 0)
        self.assertEqual(child_cleanup_candidates(source, selected, counts, weak_metadata=True)['closedRechecks'], 3)
        with self.assertRaisesRegex(AssertionError, 'weak metadata cleanup changed'):
            child_cleanup_candidates(source.replace('fwp_rc_free_arr(value);', 'user_callback(value);'),
                                     selected, counts, weak_metadata=True)
        self.assertEqual(child_cleanup_candidates(source.replace('fwp_weak_channel_drop(v);',
            'fwp_closure_drop(v);'), selected, counts, weak_metadata=True)['closedRechecks'], 0)

    @classmethod
    def setUpClass(cls):
        with zipfile.ZipFile(ROOT / 'docs/measurements/service-cpu-current-2026-11-29/reports.zip') as archive:
            cls.source = archive.read('service-cpu-aarch64/service-cpu-evidence/original.c').decode()

    def test_scope_is_generated_guarded_destruction(self):
        source = ownership(boundary(self.source))
        rows = select(source)
        self.assertTrue(any(row['childCalls'] for row in rows))
        self.assertTrue(any(row['view'] for row in rows))
        self.assertTrue(any(row['recursive'] for row in rows))
        for variant in ('observed', 'extra-lookup', 'missing-event'):
            code, actual = instrument(source, 'service', variant)
            self.assertEqual(actual, rows)
            self.assertEqual(code.count('lookup_confirmed++;'), sum(row['sites'] for row in rows))
            self.assertIn('    fwp_rc_free_obj(output);', code)
            self.assertEqual('one actual extra lookup' in code, variant == 'extra-lookup')
            self.assertEqual('omit one observer event' in code, variant == 'missing-event')
            with self.assertRaises(AssertionError):
                instrument(code, 'service', variant)

    def test_changed_guard_or_runtime_boundary_fails(self):
        source = ownership(boundary(self.source))
        for marker in ('if (!fwp_rc_release_last(v)) return;',
                       'static inline uint8_t *fwp_rc_slot(V v) {',
                       '    return c && *c == 1;'):
            with self.subTest(marker=marker), self.assertRaises(AssertionError):
                instrument(source.replace(marker, '/* removed boundary */'), 'service', 'observed')

    def test_counts_and_real_control_deltas(self):
        selected = [{'function': 1}, {'function': 2}]
        good = dict(slots=100, last=40, lastTrue=35, confirmed=30, typed=[10, 20])
        self.assertEqual(decode(PREFIX + json.dumps(good), selected), good)
        for change in ({'confirmed': 29}, {'typed': [30]}, {'lastTrue': 29},
                       {'slots': 39}, {'last': True}, {'typed': [10, -20]}):
            with self.subTest(change=change), self.assertRaises(AssertionError):
                decode(PREFIX + json.dumps(good | change), selected)
        for variant, delta in (('extra-lookup', 1), ('missing-event', -1)):
            verify_control(good, good | {'slots': 100 + delta}, variant)
            with self.assertRaises(AssertionError):
                verify_control(good, good, variant)

    def test_declared_optimization_must_match_actual_builder_commands(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            commands = []

            def record(command, expected, environment):
                row = dict(command=list(map(str, command)), index=len(commands))
                commands.append(row)
                return row

            _, linked = build_native(SimpleNamespace(cc='gcc', c_arch='armv8-a'), folder,
                'fwp', 'source', 'observed', 2, 'diagnostic', True, folder / 'clock.o',
                'caller', record, {})
            row = dict(application='service', variant='observed', level=2, command=linked['index'])
            check_build_commands(commands, row, 'aarch64')
            for flag, replacement in (('-O2', '-O1'), ('-fno-lto', '-flto'), ('-march=armv8-a', '-march=native')):
                original = list(commands[0]['command'])
                commands[0]['command'][original.index(flag)] = replacement
                with self.subTest(flag=flag), self.assertRaises(AssertionError):
                    check_build_commands(commands, row, 'aarch64')
                commands[0]['command'] = original
            with self.assertRaises(AssertionError):
                check_build_commands(commands, row | {'variant': 'ordinary'}, 'aarch64')
            _, linked = build_native(SimpleNamespace(cc='gcc', c_arch='armv8-a'), folder,
                'fwp', 'source', 'ordinary', 2, 'plain', True, folder / 'clock.o',
                'caller', record, {})
            check_build_commands(commands, row | {'variant': 'ordinary', 'command': linked['index']}, 'aarch64')

    def test_audit_rejects_changed_observer_even_with_matching_counts(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            (folder / 'service-original.c').write_text(self.source)
            part = folder / 'observed'
            part.mkdir()
            observed, _ = instrument(ownership(boundary(self.source)), 'service', 'observed')
            path = part / 'factory.c'
            row = dict(application='service', variant='observed', path='observed/program')
            path.write_text(observed)
            check_generated_source(folder, row)
            for marker, changed in (('lookup_slots++;', 'lookup_slots += 2;'),
                                    ('    fwp_rc_free_obj(output);', ''),
                                    ('lookup_report();', '/* omitted report */')):
                path.write_text(observed.replace(marker, changed, 1))
                with self.subTest(marker=marker), self.assertRaises(AssertionError):
                    check_generated_source(folder, row)

    def test_export_checks_native_before_retaining_only_text(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            files = {'program': b'native bytes', 'factory.o': b'object bytes',
                     'factory.c': b'code', 'response-0.bin': b'HTTP reply',
                     'stderr': b'observations', 'service-ordinary.asm.txt': b'service assembly\n',
                     'http-ordinary.asm.txt': b'HTTP assembly\n'}
            commands = [dict(command=['objdump', '-d', '-l', app],
                             stdout=files[app + '-ordinary.asm.txt'].decode(), stderr='', status=0)
                        for app in ('service', 'http')]
            files['commands.jsonl'] = ''.join(json.dumps(row) + '\n' for row in commands).encode()
            for name, data in files.items():
                (folder / name).write_bytes(data)
            (folder / 'manifest.json').write_text(json.dumps(
                {name: hashlib.sha256(data).hexdigest() for name, data in files.items()}))
            with patch('reference_count_audit.audit', side_effect=AssertionError('native audit failed')):
                with self.assertRaises(AssertionError):
                    export_text(folder, 'source', 'aarch64')
            self.assertEqual({path.name for path in folder.iterdir()}, set(files) | {'manifest.json'})
            with patch('reference_count_audit.audit', return_value={'checked': True}), \
                 patch('reference_count_audit.audit_records', return_value={'checked': True}):
                self.assertEqual(export_text(folder, 'source', 'aarch64'), {'checked': True})
            self.assertEqual({path.name for path in folder.iterdir()},
                             {'factory.c', 'response-0.bin', 'stderr', 'manifest.json',
                              'service-ordinary.asm.txt', 'http-ordinary.asm.txt', 'commands-compact.jsonl'})
            # Rehashing an altered assembly file cannot change the original command receipt.
            (folder / 'http-ordinary.asm.txt').write_bytes(b'altered assembly\n')
            manifest = json.loads((folder / 'manifest.json').read_text())
            manifest['http-ordinary.asm.txt'] = hashlib.sha256(b'altered assembly\n').hexdigest()
            (folder / 'manifest.json').write_text(json.dumps(manifest))
            with patch('reference_count_audit.audit_records', return_value={'checked': True}), \
                 self.assertRaisesRegex(AssertionError, 'command log does not reconstruct'):
                audit_text(folder, 'source', 'aarch64')


if __name__ == '__main__':
    unittest.main()
