"""Count native metadata lookup and repeated typed-destructor checks, without timing claims."""
import json
import re

from weak_callback_service import replace_once, unique_fields

PREFIX = 'FWP_COUNT_LOOKUPS '
SCALARS = ('slots', 'last', 'lastTrue', 'confirmed')
DROP = re.compile(r'^/\* ([^\n]*) \*/\nstatic void fwp_drop(\d+)\(V v\) \{\n(.*?)^\}\n', re.M | re.S)
FREE = re.compile(r'\bfwp_rc_free_(?:obj|arr)\(v\);')
GUARD = '    for (;;) {\n        if (!fwp_rc_release_last(v)) return;\n'
PROFILE_SOURCE = 'ee34aa55306e6a095538375a5c70ca1842223e9d'
CHILD_CLEANUP_BASELINE = '5d29fd7b78df4dbe4d3783a823ea5d17f555968a'


def child_cleanup_candidates(source, selected, counts, *, weak_metadata=False):
    """Attribute current rechecks; a closed emitted graph is only a proof lead.

    Calls outside ordinary generated bodies (including closure/resource wrappers)
    prevent selection. Recursive ordinary edges are allowed. This does not modify
    the generated code or turn a logical count into an elapsed-time prediction.
    """
    bodies = {int(match[2]): match[3] for match in DROP.finditer(source)}
    leaves = set()
    if weak_metadata:
        leaves = set(map(int, re.findall(
            r'^static void fwp_drop(\d+)\(V v\) \{ fwp_weak_channel_drop\(v\); \}\n', source, re.M)))
        if leaves:
            # This handle owns only metadata; it never destroys or upgrades its target.
            marker = ('static void fwp_weak_channel_drop(V value) {\n'
                      '    if (fwp_rc_release_last(value)) fwp_rc_free_arr(value);\n}\n')
            assert source.count(marker) == 1, 'weak metadata cleanup changed'
    assert len(selected) == len(counts['typed'])
    rows = []
    for row, executions in zip(selected, counts['typed']):
        pending, seen, opaque = [row['function']], set(), set()
        while pending:
            function = pending.pop()
            if function in seen:
                continue
            seen.add(function)
            if function in leaves:
                continue
            if function not in bodies:
                opaque.add(function)
                continue
            pending.extend(map(int, re.findall(r'\bfwp_drop(\d+)\(', bodies[function])))
        rows.append(dict(function=row['function'], type=row['type'], executions=executions,
                         closed=not opaque, opaqueChildren=sorted(opaque)))
    eligible = sum(row['executions'] for row in rows if row['closed'])
    return dict(closedRechecks=eligible, allLookups=counts['slots'],
                fraction=eligible / counts['slots'], byFunction=rows)


CONTROL = '''
    size_t lookup_live = fwp_heap.live;
    if (fwp_rc_slot(0)) abort();
    V lookup_value = fwp_rc_fresh(fwp_tuple2(1, 2));
    fwp_rc_dup(lookup_value);
    if (fwp_rc_release_last(lookup_value)) abort();
    if (!fwp_rc_release_last(lookup_value)) abort();
    fwp_rc_free_obj(lookup_value);
    if (lookup_slots != 6 || lookup_last != 1 || lookup_lastTrue != 1 ||
        lookup_confirmed || fwp_heap.live != lookup_live) {
        fputs("lookup exact-count control failed\\n", stderr); exit(81);
    }
    fputs("lookup exact-count control: six lookups, one last-owner check, storage released\\n", stderr);
    lookup_slots = lookup_last = lookup_lastTrue = lookup_confirmed = 0;
'''


def select(source):
    """Select only generated typed destructors with the explicit entry guard."""
    rows = []
    for match in DROP.finditer(source):
        body = match[3]
        assert body.startswith(GUARD), 'typed destructor guard changed'
        sites = len(FREE.findall(body))
        if not sites:
            continue
        rows.append(dict(function=int(match[2]), type=match[1], sites=sites,
                         childCalls=bool(re.search(r'\bfwp_drop\d+\(', body)),
                         recursive='V next' in body, view='fwp_array_is_view(v)' in body))
    assert rows and len({row['function'] for row in rows}) == len(rows)
    return rows


def instrument(source, application, variant):
    """Source must already have the established service/HTTP ownership observer."""
    assert application in ('service', 'http')
    assert variant in ('observed', 'extra-lookup', 'missing-event')
    assert application == 'service' or variant == 'observed'
    assert 'lookup_slots' not in source
    selected = select(source)
    indexes = {row['function']: index for index, row in enumerate(selected)}

    def destructor(match):
        identifier = int(match[2])
        if identifier not in indexes:
            return match[0]
        index = indexes[identifier]

        def counted_free(free):
            return ('{ uint64_t lookup_before = lookup_lastTrue; '
                    f'lookup_typed[{index}]++; ' + free[0] +
                    ' if (lookup_lastTrue != lookup_before + 1) abort(); lookup_confirmed++; }')

        return match[0].replace(match[3], FREE.sub(counted_free, match[3]), 1)

    source = DROP.sub(destructor, source)
    declarations = ('\nstatic uint64_t ' + ', '.join('lookup_' + key for key in SCALARS) + ';\n'
                    f'static uint64_t lookup_typed[{len(selected)}];\n'
                    + ('static int lookup_omit;\n' if variant == 'missing-event' else ''))
    source = replace_once(source, 'typedef uint64_t V;', 'typedef uint64_t V;' + declarations)
    count = ('if (lookup_omit) lookup_omit = 0; else lookup_slots++;'
             if variant == 'missing-event' else 'lookup_slots++;')
    marker = 'static inline uint8_t *fwp_rc_slot(V v) {'
    source = replace_once(source, marker, marker + '\n    ' + count)
    source = replace_once(source,
        'static inline int fwp_rc_last(V v) {\n    uint8_t *c = fwp_rc_slot(v);\n    return c && *c == 1;\n}',
        'static inline int fwp_rc_last(V v) {\n    lookup_last++;\n'
        '    uint8_t *c = fwp_rc_slot(v);\n'
        '    if (c && *c == 1) { lookup_lastTrue++; return 1; }\n    return 0;\n}')
    fields = ','.join(f'\\"{key}\\":%llu' for key in SCALARS)
    values = ', '.join('(unsigned long long)lookup_' + key for key in SCALARS)
    helper = ('static void lookup_report(void) {\n'
              f'    fprintf(stderr, "{PREFIX}{{{fields},\\"typed\\":[", {values});\n'
              f'    for (size_t i = 0; i < {len(selected)}; i++)\n'
              '        fprintf(stderr, "%s%llu", i ? "," : "", (unsigned long long)lookup_typed[i]);\n'
              '    fputs("]}\\n", stderr);\n}\n')
    source = replace_once(source, 'static void *fwp_main_thread(void *arg) {',
                          helper + '\nstatic void *fwp_main_thread(void *arg) {')
    reset = ('\n    ' + ' = '.join('lookup_' + key for key in SCALARS) + ' = 0;\n'
             '    memset(lookup_typed, 0, sizeof lookup_typed);\n')
    if variant == 'extra-lookup':
        reset += '    if (fwp_rc_slot(0)) abort(); /* one actual extra lookup */\n'
    elif variant == 'missing-event':
        reset += '    lookup_omit = 1; /* omit one observer event, not an operation */\n'
    if application == 'service':
        source = replace_once(source, '    size_t baseline = fwp_heap.live;',
                              '    size_t baseline = fwp_heap.live;' + reset)
        marker = '    return result;\n}\n'
        # The separate service bridge is the final definition, not another helper.
        assert source.endswith(marker)
        source = source[:-len(marker)] + '    lookup_report();\n' + marker
    else:
        source = replace_once(source, '    resource_initial_live = fwp_heap.live;',
                              '    resource_initial_live = fwp_heap.live;' + reset)
        marker = '    /* Ownership observation point: before runtime teardown. */'
        source = replace_once(source, marker, '    lookup_report();\n' + marker)
    return source, selected


def decode(text, selected):
    line, = [line[len(PREFIX):] for line in text.splitlines() if line.startswith(PREFIX)]
    row = json.loads(line, object_pairs_hook=unique_fields)
    assert set(row) == {*SCALARS, 'typed'}
    assert all(type(row[key]) is int and row[key] >= 0 for key in SCALARS)
    assert type(row['typed']) is list and len(row['typed']) == len(selected)
    assert all(type(value) is int and value >= 0 for value in row['typed'])
    assert 0 < row['confirmed'] == sum(row['typed']) <= row['lastTrue'] <= row['last'] <= row['slots']
    return row


def verify_control(baseline, actual, variant):
    assert variant in ('extra-lookup', 'missing-event')
    expected = baseline | {'slots': baseline['slots'] + (1 if variant == 'extra-lookup' else -1)}
    assert actual == expected, (variant, baseline, actual)


def summarize(row, selected):
    return dict(typedRechecks=row['confirmed'], allLookups=row['slots'],
                typedRecheckFraction=row['confirmed'] / row['slots'],
                byFunction=[selection | {'executions': count}
                            for selection, count in zip(selected, row['typed'])])
