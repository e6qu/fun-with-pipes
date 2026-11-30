"""Observe weak-metadata helper checks without changing production ownership."""
import json
import re

from weak_callback_service import replace_once, unique_fields

BASELINE = 'cf9863c4710057011672f448417a7406c5112614'
PREFIX = 'FWP_RUNTIME_HELPERS '
FIELDS = ('calls', 'finals', 'liveTargets', 'expiredTargets', 'guardSlots',
          'freeSlots', 'physicalFrees')
VARIANTS = ('helper-known', 'helper-extra-lookup', 'helper-missing-event',
            'helper-missing-release')
ERROR = 'runtime helper control failed\n'
ORIGINAL = '''static void fwp_weak_channel_drop(V value) {
    if (fwp_rc_release_last(value)) fwp_rc_free_arr(value);
}'''
RESET = '    ' + ' = '.join('helper_' + key for key in FIELDS) + ' = 0;\n'
CONTROL = '''
    size_t helper_initial_live = fwp_heap.live;
    fwp_weak_channel_drop(0);
    for (int round = 0; round < 4; round++) {
        for (int expired_first = 0; expired_first < 2; expired_first++) {
            V channel = fwp_p_channel_make_owned(1, NULL);
            V weak = fwp_p_channel_downgrade(channel);
            for (int i = 0; i < 300; i++) fwp_rc_dup(weak);
            for (int i = 0; i < 300; i++) fwp_weak_channel_drop(weak);
            if (((fwp_weak_channel *)(uintptr_t)weak)->target != channel)
                helper_fail();
            if (expired_first) {
                fwp_channel_drop(channel);
                if (((fwp_weak_channel *)(uintptr_t)weak)->target) helper_fail();
                fwp_weak_channel_drop(weak);
            } else {
                fwp_weak_channel_drop(weak);
                fwp_channel_drop(channel);
            }
        }
    }
    if (helper_calls != 2417 || helper_finals != 8 || helper_liveTargets ||
        helper_expiredTargets != 8 || helper_guardSlots != 2417 ||
        helper_freeSlots != 8 || helper_physicalFrees != 8 ||
        fwp_heap.live != helper_initial_live) helper_fail();
    fputs("runtime helper exact-count control passed\\n", stderr);
'''


def instrument(source, application, variant):
    """Layer on the independently counted slot observer, preserving old reports."""
    assert application in ('service', 'http')
    assert 'lookup_slots' in source and 'helper_calls' not in source
    assert variant in ('observed', 'extra-lookup', 'missing-event', 'known-count',
                       'missing-release', *VARIANTS)
    assert application == 'service' or variant == 'observed'
    declarations = ('\nstatic uint64_t ' + ', '.join('helper_' + key for key in FIELDS)
                    + ';\nstatic void helper_fail(void) {\n'
                    '    fputs("runtime helper control failed\\n", stderr); exit(82);\n}\n')
    # Standard headers precede the value typedef in generated C.
    source = replace_once(source, 'typedef uint64_t V;', 'typedef uint64_t V;' + declarations)
    body = '''static void fwp_weak_channel_drop(V value) {
    helper_calls++;
    uint64_t before = lookup_slots;
    int last = fwp_rc_release_last(value);
    uint64_t guard = lookup_slots - before;
    helper_guardSlots += guard;
    if (guard != 1) helper_fail();
    if (!last) return;
    helper_finals++;
    if (((fwp_weak_channel *)(uintptr_t)value)->target) helper_liveTargets++;
    else helper_expiredTargets++;
    size_t live = fwp_heap.live;
    before = lookup_slots;
    fwp_rc_free_arr(value);
    uint64_t freed = lookup_slots - before;
    helper_freeSlots += freed;
    if (freed != 1 || fwp_heap.live >= live) helper_fail();
    helper_physicalFrees++;
}'''
    if variant == 'helper-extra-lookup':
        body = body.replace('int last =', 'if (fwp_rc_slot(0)) helper_fail();\n    int last =', 1)
    elif variant == 'helper-missing-event':
        body = body.replace('helper_calls++;', '/* deliberately omitted event */', 1)
    elif variant == 'helper-missing-release':
        body = body.replace('    fwp_rc_free_arr(value);', '    /* deliberately omitted release */', 1)
    source = replace_once(source, ORIGINAL, body)
    source = replace_once(source, '    memset(lookup_typed, 0, sizeof lookup_typed);\n',
                          '    memset(lookup_typed, 0, sizeof lookup_typed);\n' + RESET)
    fields = ','.join(f'\\"{key}\\":%llu' for key in FIELDS)
    values = ', '.join('(unsigned long long)helper_' + key for key in FIELDS)
    source = replace_once(source, '    lookup_report();',
        f'    fprintf(stderr, "{PREFIX}{{{fields}}}\\n", {values});\n    lookup_report();')
    if variant in VARIANTS:
        # Before the existing measurement reset: controls must not contaminate
        # application lookup/ownership counters or its managed peak.
        marker = '    size_t baseline = fwp_heap.live;'
        source = replace_once(source, marker, RESET + CONTROL + marker)
    return source


def decode(text, lookups):
    line, = [line[len(PREFIX):] for line in text.splitlines() if line.startswith(PREFIX)]
    row = json.loads(line, object_pairs_hook=unique_fields)
    assert set(row) == set(FIELDS)
    assert all(type(value) is int and value >= 0 for value in row.values())
    assert row['calls'] == row['guardSlots'] >= row['finals']
    assert row['finals'] == row['freeSlots'] == row['physicalFrees']
    assert row['finals'] == row['liveTargets'] + row['expiredTargets']
    assert row['guardSlots'] + row['freeSlots'] <= lookups['slots']
    assert row['freeSlots'] + lookups['confirmed'] <= lookups['lastTrue']
    return row


def summarize(row, lookups):
    return dict(weakMetadata=row, allLookups=lookups['slots'],
                finalRecheckFraction=row['freeSlots'] / lookups['slots'])


def assembly_excerpt(source, assembly):
    """Select ordinary helper symbols and inline debug scopes, not counters.

    These are inspection excerpts, not a machine-instruction count. A missing
    symbol is reported explicitly; inlining or identical-function folding can
    remove a standalone wrapper. The complete ordinary assembly stays retained.
    """
    wrappers = set(re.findall(
        r'^static void (fwp_drop\d+)\(V v\) \{ fwp_weak_channel_drop\(v\); \}', source, re.M))
    names = wrappers | {'fwp_weak_channel_drop'}
    blocks = re.findall(r'^([0-9a-f]+ <([^>]+)>:\n.*?)(?=^[0-9a-f]+ <|\Z)', assembly, re.M | re.S)
    selected = [block for block, name in blocks
                if name.split('.')[0] in names or '\nfwp_weak_channel_drop():\n' in block]
    header = 'Weak wrappers in generated C: ' + ', '.join(sorted(wrappers)) + '\n'
    if not selected:
        return header + 'No standalone helper/wrapper or inline helper debug scope found.\n'
    return header + ''.join(selected)
