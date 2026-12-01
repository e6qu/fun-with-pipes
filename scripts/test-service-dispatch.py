"""Controls for the immutable service gain and noise decisions."""
import copy
import unittest

from nested_resource_timing import LABELS, order
from service_dispatch import memory_summary, summarize
from weak_callback_timing import ROUNDS


def samples():
    return [dict(round=round_number, position=position, label=label,
                 durationNs=10000000 if label.startswith('reference') else 7500000,
                 maxRssKiB=10000)
            for round_number in range(ROUNDS) for position, label in enumerate(order(round_number))]


class Decisions(unittest.TestCase):
    def test_complete_gain_and_memory(self):
        rows = samples()
        self.assertTrue(summarize(rows, .75)['accepted'])
        self.assertTrue(memory_summary(rows)['accepted'])

    def test_smaller_gain_does_not_meet_large_service_target(self):
        rows = samples()
        for row in rows:
            if row['label'].startswith('candidate'):
                row['durationNs'] = 8000000
        self.assertFalse(summarize(rows, .75)['accepted'])
        self.assertTrue(summarize(rows, 1.02)['accepted'])

    def test_identical_copy_disagreement_never_qualifies(self):
        rows = samples()
        for row in rows:
            if row['label'] == 'candidate-copy':
                row['durationNs'] = 8000000
        self.assertFalse(summarize(rows, .75)['qualified'])

    def test_single_short_observation_does_not_qualify(self):
        rows = samples()
        rows[0]['durationNs'] = 4999999
        self.assertFalse(summarize(rows, .75)['qualified'])

    def test_memory_peak_includes_copies(self):
        rows = samples()
        next(row for row in rows if row['label'] == 'candidate-copy')['maxRssKiB'] = 10501
        self.assertFalse(memory_summary(rows)['accepted'])

    def test_incomplete_or_reordered_sample_is_rejected(self):
        rows = samples()
        for changed in [rows[:-1], list(reversed(rows))]:
            with self.assertRaises(AssertionError):
                summarize(changed, .75)
        for label in LABELS:
            changed = copy.deepcopy(rows)
            next(row for row in changed if row['label'] == label)['durationNs'] = 0
            with self.assertRaises(AssertionError):
                summarize(changed, .75)


if __name__ == '__main__':
    unittest.main()
