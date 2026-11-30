#!/usr/bin/env python3
"""Check complete caller coverage, fault detection and exact reconstruction."""
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from http_ownership_observer import http_observer
import lookup_callers as callers
from nested_resource_counts import instrument as ownership
from reference_count_audit import check_generated_source
from reference_count_lookups import instrument as lookups
from weak_callback_source import boundary

ROOT = Path(__file__).resolve().parent.parent


class Callers(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with zipfile.ZipFile(ROOT / 'docs/measurements/runtime-helper-census-2026-11-30/reports.zip') as archive:
            prefix = 'reference-count-lookups-aarch64/reference-count-lookups/'
            cls.original = archive.read(prefix + 'service-original.c').decode()
            cls.http = archive.read(prefix + 'http-original.c').decode()
        cls.base, _ = lookups(ownership(boundary(cls.original)), 'service', 'observed')
        cls.observed = callers.instrument(cls.base, 'service', 'observed')

    def test_inventory_includes_generated_frames_and_channels(self):
        self.assertEqual(len(callers.inventory(self.original, 'service')), 12)
        rows = callers.inventory(self.http, 'http')
        self.assertEqual(len(rows), 19)
        self.assertEqual({row['caller'] for row in rows}, callers.COMMON | callers.HTTP)
        base, _ = lookups(http_observer(self.http), 'http', 'observed')
        result = callers.instrument(base, 'http', 'observed')
        self.assertTrue('caller_lookup(PTR(s),' in result)
        self.assertTrue('caller_counts[19 + 1][5]' in result)
        for row in rows:
            self.assertIn(row['expression'], self.http.splitlines()[row['line'] - 1])

    def test_unassigned_indirect_missing_or_duplicate_calls_fail(self):
        for changed in (
            self.original + '\nstatic void unknown(void) { fwp_rc_slot(0); }\n',
            self.original + '\nstatic void unknown(void) { void *p = fwp_rc_slot; }\n',
            self.original.replace('fwp_rc_slot(v);', 'NULL;', 1),
            self.original.replace('fwp_rc_slot(v);', 'fwp_rc_slot(v); fwp_rc_slot(v);', 1),
        ):
            with self.subTest(length=len(changed)), self.assertRaises((AssertionError, ValueError)):
                callers.inventory(changed, 'service')
        self.assertEqual(callers.inventory(self.original, 'service'), callers.inventory(
            self.original + '\n/* fwp_rc_slot(0) */\nstatic const char *noise = "fwp_rc_slot";\n', 'service'))

    def test_wrapper_is_native_and_returns_original_slot(self):
        self.assertLess(self.observed.index(callers.NATIVE), self.observed.index('static uint8_t *caller_lookup'))
        self.assertIn('lookup_slots != before + 1', self.observed)
        self.assertIn('return slot;', self.observed)
        self.assertIn('total != lookup_slots', self.observed)
        self.assertIn('caller_counts[12][j]) caller_fail()', self.observed)
        with self.assertRaises(AssertionError):
            callers.instrument(self.observed, 'service', 'observed')

    def test_controls_reset_before_application_and_faults_are_distinct(self):
        needles = ('caller_probe(0, 0);', 'if (fwp_rc_slot(0)) caller_fail();',
                   'deliberately omitted caller event', 'outcome == 2 ? 3 : outcome',
                   'deliberately omitted physical release')
        for variant, needle in zip(callers.VARIANTS, needles):
            source = callers.instrument(self.base, 'service', variant)
            self.assertIn(needle, source)
            control = source.index('size_t caller_initial_live')
            reset = source.index('size_t baseline = fwp_heap.live;', control)
            self.assertLess(control, reset)
            self.assertIn('memset(caller_counts, 0,', source[reset:])
            self.assertIn('observed_pushes =', source[reset:])
            self.assertIn('fwp_heap.peak = baseline;', source[reset:])

    def test_reconstruction_rejects_source_changes_with_matching_counts(self):
        with tempfile.TemporaryDirectory() as temporary:
            folder = Path(temporary)
            (folder / 'service-original.c').write_text(self.original)
            (folder / 'observed').mkdir()
            path = folder / 'observed/factory.c'
            row = dict(application='service', variant='observed', path='observed/program')
            path.write_text(self.observed)
            check_generated_source(folder, row, caller_census=True)
            path.write_text(self.observed.replace('return slot;', 'return NULL;', 1))
            with self.assertRaises(AssertionError):
                check_generated_source(folder, row, caller_census=True)

    def test_outcome_shape_types_totals_and_explicit_zeros(self):
        selected = [{'caller': 'first'}, {'caller': 'second'}]
        good = [[1, 2, 3, 4, 5], [0, 0, 0, 0, 0]]
        def decode(rows):
            return callers.decode(callers.PREFIX + json.dumps(rows), selected, {'slots': 15})
        self.assertEqual(decode(good), good)
        self.assertEqual(callers.summarize(good, selected, {'slots': 15})[1]['total'], 0)
        for bad in (good[:1], good + [good[0]], [[True, 2, 3, 4, 5], good[1]],
                    [[0, 2, 3, 4, 5], good[1]], [[2, 2, 3, 4, 5], good[1]],
                    [[-1, 4, 3, 4, 5], good[1]], [[1, 2, 3, 9], good[1]], {}):
            with self.subTest(bad=bad), self.assertRaises(AssertionError):
                decode(bad)
        line = callers.PREFIX + json.dumps(good)
        with self.assertRaises(ValueError):
            callers.decode(line + '\n' + line, selected, {'slots': 15})

    def test_assembly_includes_inline_scopes_and_explicit_absence(self):
        assembly = '0001 <other>:\n ret\n0002 <fwp_rc_dup.part.0>:\n ret\n0003 <app>:\nfwp_rc_dup():\n test\n'
        result = callers.assembly_excerpt(assembly, {'fwp_rc_dup'})
        self.assertNotIn('<other>', result)
        self.assertIn('<fwp_rc_dup.part.0>', result)
        self.assertIn('<app>', result)
        self.assertIn('No standalone', callers.assembly_excerpt('', {'fwp_rc_dup'}))

    def test_assembly_windows_do_not_copy_large_unrelated_function_bodies(self):
        body = '0001 <app>:\n' + ' nop\n' * 1000
        body += ('fwp_rc_dup():\n update\n' + ' nop\n' * 1000) * 3
        result = callers.assembly_excerpt(body, {'fwp_rc_dup'})
        self.assertIn('3 matching debug scopes', result)
        self.assertIn('1 further matching scopes remain', result)
        self.assertLess(len(result.splitlines()), 180)
        self.assertEqual(result.count(' update\n'), 2)

    def test_leading_callers_aggregate_only_the_selected_application_at_o2(self):
        cases = {
            'service/observed/O1/64-0': [dict(caller='excluded', total=999)],
            'http/observed/O2/64-0': [dict(caller='excluded', total=999)],
            'service/observed/O2/64-0': [dict(caller=name, total=value)
                                      for name, value in (('a', 2), ('b', 2), ('c', 1), ('d', 0))],
            'service/observed/O2/4096-0': [dict(caller='b', total=1), dict(caller='d', total=3)],
        }
        self.assertEqual(callers.leading_callers(cases, 'service'), ['b', 'd', 'a'])


if __name__ == '__main__':
    unittest.main()
