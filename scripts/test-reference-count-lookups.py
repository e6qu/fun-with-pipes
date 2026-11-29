#!/usr/bin/env python3
"""Reject changed destructor boundaries and false lookup census records."""
import json
from pathlib import Path
import unittest
import zipfile

from nested_resource_counts import instrument as ownership
from reference_count_lookups import PREFIX, decode, instrument, select, verify_control
from weak_callback_source import boundary

ROOT = Path(__file__).resolve().parent.parent


class Lookups(unittest.TestCase):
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


if __name__ == '__main__':
    unittest.main()
