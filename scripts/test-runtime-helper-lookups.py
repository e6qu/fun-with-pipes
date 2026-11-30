#!/usr/bin/env python3
"""Reject false helper counts and changed boundaries before native collection."""
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from nested_resource_counts import instrument as ownership
from reference_count_audit import check_generated_source
from reference_count_lookups import instrument as lookups
import runtime_helper_lookups as helpers
from weak_callback_source import boundary

ROOT = Path(__file__).resolve().parent.parent


class Helpers(unittest.TestCase):
    def test_ordinary_assembly_selection_keeps_inline_scopes_and_reports_absence(self):
        source = 'static void fwp_drop7(V v) { fwp_weak_channel_drop(v); }\n'
        assembly = ('0001 <unrelated>:\n nop\n'
                    '0002 <fwp_drop7>:\n ret\n'
                    '0003 <inlined>:\nfwp_weak_channel_drop():\n test\n'
                    '0004 <fwp_weak_channel_drop.part.0>:\n ret\n')
        excerpt = helpers.assembly_excerpt(source, assembly)
        self.assertNotIn('<unrelated>', excerpt)
        for name in ('fwp_drop7', 'inlined', 'fwp_weak_channel_drop.part.0'):
            self.assertIn('<' + name + '>', excerpt)
        self.assertIn('No standalone helper', helpers.assembly_excerpt(source, ''))

    @classmethod
    def setUpClass(cls):
        with zipfile.ZipFile(ROOT / 'docs/measurements/service-cpu-current-2026-11-29/reports.zip') as archive:
            cls.original = archive.read('service-cpu-aarch64/service-cpu-evidence/original.c').decode()
        cls.lookup, _ = lookups(ownership(boundary(cls.original)), 'service', 'observed')

    def test_exact_boundaries_and_no_second_instrumentation(self):
        source = helpers.instrument(self.lookup, 'service', 'observed')
        self.assertIn('uint64_t guard = lookup_slots - before;', source)
        self.assertIn('freed != 1 || fwp_heap.live >= live', source)
        with self.assertRaises(AssertionError):
            helpers.instrument(source, 'service', 'observed')
        for marker in (helpers.ORIGINAL, '    lookup_report();',
                       '    memset(lookup_typed, 0, sizeof lookup_typed);\n'):
            with self.subTest(marker=marker), self.assertRaises(AssertionError):
                helpers.instrument(self.lookup.replace(marker, ''), 'service', 'observed')

    def test_controls_precede_all_application_resets(self):
        for variant in helpers.VARIANTS:
            source = helpers.instrument(self.lookup, 'service', variant)
            start = source.index('size_t helper_initial_live')
            reset = source.index('size_t baseline = fwp_heap.live;', start)
            self.assertLess(start, reset)
            self.assertIn('helper_calls =', source[reset:])
            self.assertIn('observed_pushes =', source[reset:])
            self.assertIn('fwp_heap.peak = baseline;', source[reset:])
        self.assertIn('deliberately omitted event', helpers.instrument(self.lookup, 'service', 'helper-missing-event'))
        self.assertIn('deliberately omitted release', helpers.instrument(self.lookup, 'service', 'helper-missing-release'))

    def test_reconstruction_rejects_matching_count_but_changed_source(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            (folder / 'service-original.c').write_text(self.original)
            (folder / 'observed').mkdir()
            path = folder / 'observed/factory.c'
            row = dict(application='service', variant='observed', path='observed/program')
            expected = helpers.instrument(self.lookup, 'service', 'observed')
            path.write_text(expected)
            check_generated_source(folder, row, True)
            for marker in ('helper_calls++;', 'helper_physicalFrees++;', 'fwp_rc_free_arr(value);'):
                path.write_text(expected.replace(marker, '', 1))
                with self.subTest(marker=marker), self.assertRaises(AssertionError):
                    check_generated_source(folder, row, True)

    def test_zero_counts_are_explicit_and_inconsistent_totals_fail(self):
        lookups = dict(slots=100, confirmed=20, lastTrue=30)
        good = dict(calls=12, finals=8, liveTargets=0, expiredTargets=8,
                    guardSlots=12, freeSlots=8, physicalFrees=8)
        def decode(row):
            return helpers.decode(helpers.PREFIX + json.dumps(row), lookups)
        self.assertEqual(decode(good), good)
        zero = dict.fromkeys(helpers.FIELDS, 0)
        self.assertEqual(helpers.summarize(decode(zero), lookups)['finalRecheckFraction'], 0)
        for changed in ({'calls': 11}, {'calls': True}, {'finals': 7}, {'physicalFrees': 7},
                        {'liveTargets': 1}, {'expiredTargets': -1}, {'unexpected': 0},
                        {'calls': 100, 'guardSlots': 100},
                        {'finals': 11, 'freeSlots': 11, 'physicalFrees': 11, 'expiredTargets': 11}):
            with self.subTest(changed=changed), self.assertRaises(AssertionError):
                decode(good | changed)
        text = helpers.PREFIX + json.dumps(good)
        with self.assertRaises(ValueError):
            helpers.decode(text + '\n' + text, lookups)


if __name__ == '__main__':
    unittest.main()
