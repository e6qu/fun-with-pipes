"""Frozen source selection, event accounting and four-way acceptance for final frees."""
import json
import re
import statistics

from nested_resource_timing import LABELS, order
from reference_count_lookups import DROP, FREE, GUARD
from weak_callback_service import replace_once, unique_fields
from weak_callback_timing import MINIMUM_NS, ROUNDS

REFERENCE = 'b564657c2e1491dc7816099fd8b4e3f2203f09b8'
FREE_DIVISION = '        size_t i = (size_t)((uintptr_t)p & (HEAP_CHUNK - 1)) / m->slot;'
FREE_RECIPROCAL = '''        /* Within a 64 KiB chunk the stored reciprocal gives the exact quotient,
         * as in fwp_rc_slot; avoid a hardware division on every small free. */
        size_t i = (size_t)(((uint64_t)((uintptr_t)p & (HEAP_CHUNK - 1)) * m->recip) >> 32);'''
PREFIX = 'FWP_PROVED_FREE '
NATIVE_HELPER = '''/* The generated caller's last-owner guard remains valid: no child destruction,
 * allocation, callback or suspension intervenes before this physical release. */
static void fwp_rc_free_last(V v) {
    fwp_mem_free((void *)(uintptr_t)v);
}

'''
WASM_OLD = '''/* Only typed last-owner destruction reaches this path. Stack objects and
 * shared runtime graphs have no count entry and cannot be freed here. Remove
 * metadata before storage reuse so a recycled address never inherits owners. */
static inline void fwp_rc_free_obj(V value) {
    if (!fwp_rc_last(value)) return;
    fwp_wasm_forget_count(value);
#ifndef FWP_RESOURCE_NO_FREE
    free((void *)(uintptr_t)value);
#endif
}
'''
WASM_NEW = '''/* Generated no-child-call destruction has already proved last ownership.
 * Remove metadata before storage reuse, including the disabled-free control. */
static inline void fwp_rc_free_last(V value) {
    fwp_wasm_forget_count(value);
#ifndef FWP_RESOURCE_NO_FREE
    free((void *)(uintptr_t)value);
#endif
}
/* Generic callers still require their own last-owner check. */
static inline void fwp_rc_free_obj(V value) {
    if (!fwp_rc_last(value)) return;
    fwp_rc_free_last(value);
}
'''


def selected(source):
    rows = []
    for match in DROP.finditer(source):
        body = match[3]
        assert body.startswith(GUARD)
        if FREE.search(body) and not re.search(r'\bfwp_drop\d+\(', body) and body.count('fwp_rc_release_last(v)') == 1:
            rows.append(dict(function=int(match[2]), type=match[1], sites=len(FREE.findall(body))))
    assert rows
    return rows


def transform(reference, *, reciprocal_free=False):
    """Independent text expectation; do not infer eligibility from candidate calls."""
    rows = selected(reference)
    ids = {row['function'] for row in rows}
    expected = DROP.sub(lambda match: FREE.sub('fwp_rc_free_last(v);', match[0])
                        if int(match[2]) in ids else match[0], reference)
    expected = replace_once(expected, WASM_OLD, WASM_NEW)
    marker = '/* the bytes usable from `v`, the start of a small object of kind 2 or of'
    expected = replace_once(expected, marker, NATIVE_HELPER + marker)
    if reciprocal_free:
        expected = replace_once(expected, FREE_DIVISION, FREE_RECIPROCAL)
    return expected, rows


def instrument(source, application, rows, candidate, *, existing_last=False):
    indexes = {row['function']: index for index, row in enumerate(rows)}
    free = re.compile(r'\bfwp_rc_free_last\(v\);') if candidate else FREE

    def destructor(match):
        index = indexes.get(int(match[2]))
        if index is None:
            return match[0]
        assert len(free.findall(match[3])) == rows[index]['sites']
        return match[0].replace(match[3], free.sub(
            lambda event: f'{{ proved_typed[{index}]++; {event[0]} }}', match[3]), 1)

    source = DROP.sub(destructor, source)
    declarations = f'\nstatic uint64_t proved_slots, proved_last, proved_fast, proved_typed[{len(rows)}];\n'
    source = replace_once(source, 'typedef uint64_t V;', 'typedef uint64_t V;' + declarations)
    for marker, counter in (
        ('static inline uint8_t *fwp_rc_slot(V v) {', 'slots'),
        ('static inline int fwp_rc_last(V v) {', 'last'),
        *((('static void fwp_rc_free_last(V v) {', 'fast'),) if candidate or existing_last else ()),
    ):
        source = replace_once(source, marker, marker + '\n    proved_' + counter + '++;')
    report = '''static void proved_report(void) {
    fprintf(stderr, "FWP_PROVED_FREE {\\"slots\\":%llu,\\"last\\":%llu,\\"fast\\":%llu,\\"typed\\":[",
            (unsigned long long)proved_slots, (unsigned long long)proved_last, (unsigned long long)proved_fast);
    for (size_t i=0; i<PROVED_LENGTH; i++) fprintf(stderr, "%s%llu", i ? "," : "", (unsigned long long)proved_typed[i]);
    fputs("]}\\n", stderr);
}
'''.replace('PROVED_LENGTH', str(len(rows)))
    source = replace_once(source, 'static void *fwp_main_thread(void *arg) {', report + '\nstatic void *fwp_main_thread(void *arg) {')
    reset = '\n    proved_slots = proved_last = proved_fast = 0;\n    memset(proved_typed, 0, sizeof proved_typed);\n'
    if application == 'service':
        source = replace_once(source, '    size_t baseline = fwp_heap.live;', '    size_t baseline = fwp_heap.live;' + reset)
        marker = '    return result;\n}\n'
        assert source.endswith(marker)
        source = source[:-len(marker)] + '    proved_report();\n' + marker
    else:
        source = replace_once(source, '    resource_initial_live = fwp_heap.live;', '    resource_initial_live = fwp_heap.live;' + reset)
        marker = '    /* Ownership observation point: before runtime teardown. */'
        source = replace_once(source, marker, '    proved_report();\n' + marker)
    return source


def decode(text, rows, candidate, *, existing_last=False):
    line, = [line[len(PREFIX):] for line in text.splitlines() if line.startswith(PREFIX)]
    result = json.loads(line, object_pairs_hook=unique_fields)
    assert set(result) == {'slots', 'last', 'fast', 'typed'}
    assert all(type(result[key]) is int and result[key] >= 0 for key in ('slots', 'last', 'fast'))
    assert len(result['typed']) == len(rows) and all(type(value) is int and value >= 0 for value in result['typed'])
    assert result['slots'] >= result['last']
    if existing_last:
        assert result['fast'] >= (sum(result['typed']) if candidate else 0)
    else:
        assert result['fast'] == (sum(result['typed']) if candidate else 0)
    return result


def compare_counts(reference, candidate, *, existing_last=False):
    assert reference['ownership'] == candidate['ownership'], (reference, candidate)
    before, after = reference['counts'], candidate['counts']
    assert before['typed'] == after['typed']
    saved = sum(before['typed'])
    assert saved > 0 and after['fast'] - before['fast'] == saved
    if not existing_last:
        assert before['fast'] == 0
    assert before['slots'] - after['slots'] == before['last'] - after['last'] == saved
    return dict(savedLookups=saved, originalLookups=before['slots'], fraction=saved / before['slots'])


def summarize(samples, metric, compiler=False):
    assert len(samples) == ROUNDS * len(LABELS)
    values = {label: [] for label in LABELS}
    for index, sample in enumerate(samples):
        round_number, position = divmod(index, 4)
        assert (sample['round'], sample['position'], sample['label']) == (round_number, position, order(round_number)[position])
        value = sample[metric]
        assert type(value) is int and value > 0
        values[sample['label']].append(value)
    medians = {key: statistics.median(rows) for key, rows in values.items()}
    copies = {role: max(medians[role], medians[role + '-copy']) / min(medians[role], medians[role + '-copy'])
              for role in ('reference', 'candidate')}
    limit = 1.05 if compiler else 1.02
    qualified = all(value <= limit for value in copies.values()) and (metric == 'maxRssKiB' or min(medians.values()) >= MINIMUM_NS)
    ratio = medians['candidate'] / medians['reference']
    return dict(medians=medians, copyRatios=copies, qualified=qualified,
                candidateOverReference=ratio, limit=limit,
                accepted=qualified and ratio <= limit, regression=qualified and ratio > limit)
