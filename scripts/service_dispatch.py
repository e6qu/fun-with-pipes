"""Frozen whole-service comparison; timing noise never becomes a passing gain."""
import statistics

from nested_resource_timing import LABELS, order
from weak_callback_timing import MINIMUM_NS, ROUNDS

REFERENCE = 'f1e050e84844c8ae344c039a977178ad06e7cce1'
PROTOCOL = '0e836a25e70b9c2c6a1ee361bd64016408f3dd77'


def grouped(samples, metric):
    assert len(samples) == ROUNDS * len(LABELS)
    values = {label: [] for label in LABELS}
    for index, row in enumerate(samples):
        round_number, position = divmod(index, len(LABELS))
        assert (row['round'], row['position'], row['label']) == (round_number, position, order(round_number)[position])
        value = row[metric]
        assert type(value) is int and value > 0
        values[row['label']].append(value)
    return values


def summarize(samples, limit):
    assert limit in (.75, 1.02)
    values = grouped(samples, 'durationNs')
    medians = {label: statistics.median(rows) for label, rows in values.items()}
    copies = {role: max(medians[role], medians[role + '-copy']) / min(medians[role], medians[role + '-copy'])
              for role in ('reference', 'candidate')}
    qualified = all(value <= 1.02 for value in copies.values()) and all(min(rows) >= MINIMUM_NS for rows in values.values())
    ratio = medians['candidate'] / medians['reference']
    return dict(medians=medians, copyRatios=copies, qualified=qualified,
                candidateOverReference=ratio, limit=limit, accepted=qualified and ratio <= limit)


def memory_summary(samples):
    values = grouped(samples, 'maxRssKiB')
    peaks = {role: max(values[role] + values[role + '-copy']) for role in ('reference', 'candidate')}
    ratio = peaks['candidate'] / peaks['reference']
    return dict(peakRssKiB=peaks, candidateOverReference=ratio, limit=1.05, accepted=ratio <= 1.05)
