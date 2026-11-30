"""Attribute every direct native slot lookup without changing ordinary C."""
from bisect import bisect_right
import importlib.util
import json
from pathlib import Path
import re

from weak_callback_service import replace_once, unique_fields

SPEC = importlib.util.spec_from_file_location(
    'arc_summary', Path(__file__).with_name('summarize-arc-costs.py'))
SUMMARY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SUMMARY)
OWNERSHIP = SUMMARY.ARC.OWNERSHIP

BASELINE = '061a61ef93b0d29368f0c86b8c97711d8f98d780'
PREFIX = 'FWP_LOOKUP_CALLERS '
OUTCOMES = ('noSlot', 'zero', 'unique', 'inlineShared', 'wide')
VARIANTS = ('caller-known', 'caller-extra-lookup', 'caller-missing-event',
            'caller-misclassified', 'caller-missing-release')
ERROR = 'lookup caller control failed\n'
COMMON = {*(f'fwp_rc_{name}' for name in ('fresh', 'dup', 'drop', 'release_last',
          'share', 'unique', 'unique_mut', 'last')), 'fwp_apply_owned',
          'fwp_apply_borrowed_span', 'fwp_p_channel_send_owned', 'fwp_chan_recv_owned'}
HTTP = {'g_stream_reader_release', *(f'fwp_own_tree{i}' for i in range(6))}
NATIVE = 'static inline uint8_t *fwp_rc_slot(V v) {'


def calls(source):
    """Reject references that are neither one of two definitions nor direct calls."""
    masked = OWNERSHIP.mask_c(source)
    definitions = list(re.finditer(r'static inline uint8_t \*fwp_rc_slot\(V (v|value)\) \{', masked))
    assert len(definitions) == 2 and {m[1] for m in definitions} == {'v', 'value'}
    excluded = {masked.index('fwp_rc_slot', m.start(), m.end()) for m in definitions}
    functions = SUMMARY.caller_lines(source)
    line_starts = [0] + [m.end() for m in re.finditer('\n', source)]
    rows = []
    for match in re.finditer(r'\bfwp_rc_slot\b', masked):
        if match.start() in excluded:
            continue
        opening = match.end()
        assert masked[opening] == '(', 'indirect or changed slot reference'
        depth, end = 1, opening + 1
        while depth and end < len(masked):
            depth += (masked[end] == '(') - (masked[end] == ')')
            end += 1
        assert depth == 0
        line = bisect_right(line_starts, match.start())
        owner, = [name for first, last, name in functions if first <= line <= last]
        rows.append(dict(caller=owner, line=line, expression=source[match.start():end],
                         start=match.start(), end=end, argument=source[opening + 1:end - 1]))
    assert len({row['caller'] for row in rows}) == len(rows), 'multiple sites need an explicit protocol update'
    return rows


def inventory(source, application):
    assert application in ('service', 'http')
    rows = calls(source)
    expected = COMMON | (HTTP if application == 'http' else set())
    assert {row['caller'] for row in rows} == expected, 'direct caller inventory changed'
    return [{key: row[key] for key in ('caller', 'line', 'expression')} for row in rows]


CONTROL = '''
    size_t caller_initial_live = fwp_heap.live;
    caller_probe(0, 0);
    caller_probe((V)(uintptr_t)&caller_initial_live, 0);
    for (int round = 0; round < 4; round++) {
        for (int big = 0; big < 2; big++) {
            V value = (V)(uintptr_t)fwp_alloc_leaf(big ? 2 * HEAP_CHUNK : 24);
            caller_probe(value, 1);
            if (fwp_rc_fresh(value) != value) caller_fail();
            caller_probe(value, 2);
            fwp_rc_dup(value);
            caller_probe(value, 3);
            for (int i = 0; i < 299; i++) fwp_rc_dup(value);
            caller_probe(value, 4);
            if (fwp_rc_unique(value) || fwp_rc_unique_mut(value)) caller_fail();
            for (int i = 0; i < 300; i++) fwp_rc_drop(value);
            caller_probe(value, 2);
            if (!fwp_rc_unique(value) || !fwp_rc_unique_mut(value)) caller_fail();
            /* A uniquely owned allocation is reused in place. */
            volatile V *reused = (volatile V *)(uintptr_t)value;
            reused[0] = 123;
            if (reused[0] != 123) caller_fail();
            if (!fwp_rc_release_last(value)) caller_fail();
            fwp_rc_free_obj(value);
            if (fwp_heap.live != caller_initial_live) caller_fail();
        }
    }
    fputs("lookup caller exact-state control passed\\n", stderr);
'''


def instrument(source, application, variant):
    assert variant in ('observed', *VARIANTS)
    assert application == 'service' or variant == 'observed'
    assert 'lookup_slots' in source and 'caller_counts' not in source
    inventory(source, application)
    sites = calls(source)
    size = len(sites)
    for index, row in reversed(list(enumerate(sites))):
        source = source[:row['start']] + f'caller_lookup({row["argument"]}, {index})' + source[row['end']:]
    wrapper = '''
static uint64_t caller_counts[CALLER_SIZE + 1][5];
static void caller_fail(void) {
    fputs("lookup caller control failed\\n", stderr); exit(83);
}
static uint8_t *caller_lookup(V value, size_t site) {
    uint64_t before = lookup_slots;
    uint8_t *slot = fwp_rc_slot(value);
    if (lookup_slots != before + 1) caller_fail();
    size_t outcome = !slot ? 0 : !*slot ? 1 : *slot == 1 ? 2 : *slot == 255 ? 4 : 3;
    caller_counts[site][outcome]++;
    return slot;
}
static void caller_probe(V value, size_t expected) {
    uint64_t before[5];
    memcpy(before, caller_counts[CALLER_SIZE], sizeof before);
    caller_lookup(value, CALLER_SIZE);
    for (size_t i = 0; i < 5; i++)
        if (caller_counts[CALLER_SIZE][i] != before[i] + (i == expected)) caller_fail();
}
static void caller_report(void) {
    uint64_t total = 0;
    for (size_t i = 0; i < CALLER_SIZE; i++)
        for (size_t j = 0; j < 5; j++) total += caller_counts[i][j];
    if (total != lookup_slots) caller_fail();
    for (size_t j = 0; j < 5; j++) if (caller_counts[CALLER_SIZE][j]) caller_fail();
    fputs("FWP_LOOKUP_CALLERS [", stderr);
    for (size_t i = 0; i < CALLER_SIZE; i++) {
        fputs(i ? ",[" : "[", stderr);
        for (size_t j = 0; j < 5; j++)
            fprintf(stderr, "%s%llu", j ? "," : "", (unsigned long long)caller_counts[i][j]);
        fputs("]", stderr);
    }
    fputs("]\\n", stderr);
}
'''.replace('CALLER_SIZE', str(size))
    if variant == 'caller-extra-lookup':
        wrapper = replace_once(wrapper, '    if (lookup_slots != before + 1)',
                               '    if (fwp_rc_slot(0)) caller_fail();\n    if (lookup_slots != before + 1)')
    elif variant == 'caller-missing-event':
        wrapper = replace_once(wrapper, '    caller_counts[site][outcome]++;',
                               '    /* deliberately omitted caller event */')
    elif variant == 'caller-misclassified':
        wrapper = replace_once(wrapper, '    caller_counts[site][outcome]++;',
                               '    caller_counts[site][outcome == 2 ? 3 : outcome]++;')
    opening = source.index(NATIVE) + len(NATIVE) - 1
    end = OWNERSHIP.function_end(source, opening)
    source = source[:end] + '\n' + wrapper + source[end:]
    source = replace_once(source, '    memset(lookup_typed, 0, sizeof lookup_typed);\n',
        '    memset(lookup_typed, 0, sizeof lookup_typed);\n    memset(caller_counts, 0, sizeof caller_counts);\n')
    source = replace_once(source, '    lookup_report();', '    caller_report();\n    lookup_report();')
    if variant in VARIANTS:
        control = CONTROL
        if variant == 'caller-missing-release':
            control = replace_once(control, '            fwp_rc_free_obj(value);',
                                   '            /* deliberately omitted physical release */')
        marker = '    size_t baseline = fwp_heap.live;'
        source = replace_once(source, marker, control + marker)
    return source


def decode(text, selected, lookups):
    line, = [line[len(PREFIX):] for line in text.splitlines() if line.startswith(PREFIX)]
    rows = json.loads(line, object_pairs_hook=unique_fields)
    assert isinstance(rows, list) and len(rows) == len(selected)
    assert all(isinstance(row, list) and len(row) == len(OUTCOMES) for row in rows)
    assert all(type(count) is int and count >= 0 for row in rows for count in row)
    assert sum(map(sum, rows)) == lookups['slots'], 'caller events do not reconcile'
    return rows


def summarize(rows, selected, lookups):
    return sorted([dict(caller=site['caller'], outcomes=dict(zip(OUTCOMES, row)),
                        total=sum(row), fraction=sum(row) / lookups['slots'])
                   for site, row in zip(selected, rows)], key=lambda row: (-row['total'], row['caller']))


def leading_callers(cases, application):
    totals = {}
    for key, rows in cases.items():
        if key.startswith(application + '/observed/O2/'):
            for row in rows:
                totals[row['caller']] = totals.get(row['caller'], 0) + row['total']
    return sorted(totals, key=lambda name: (-totals[name], name))[:3]


def assembly_report(arch, cases, assemblies):
    result = []
    for app in ('service', 'http'):
        names = leading_callers(cases, app)
        result.append(f'\n=== {arch} {app}: ordinary O2; {", ".join(names)} ===\n'
                      + assembly_excerpt(assemblies[app], names))
    return ''.join(result)


def assembly_excerpt(assembly, names):
    """Keep bounded ordinary symbols/scopes; the archive retains complete code."""
    blocks = re.findall(r'^([0-9a-f]+ <([^>]+)>:\n.*?)(?=^[0-9a-f]+ <|\Z)', assembly, re.M | re.S)
    output = []
    for caller in sorted(names):
        standalone, scopes = [], []
        for block, symbol in blocks:
            if symbol.split('.')[0] == caller:
                standalone.append(block.splitlines())
            elif '\n' + caller + '():\n' in block:
                lines = block.splitlines()
                scopes.extend((lines, index) for index, line in enumerate(lines)
                              if line == caller + '():')
        output.append(f'\n{caller}: {len(standalone)} standalone variants; '
                      f'{len(scopes)} matching debug scopes in other symbols.\n')
        if not standalone and not scopes:
            output.append('No standalone caller symbol or inline debug scope found.\n')
        for lines in standalone[:2]:
            output.append('\n'.join(lines[:180]) + '\n')
            if len(lines) > 180:
                output.append(f'[{len(lines) - 180} further symbol lines remain in full assembly]\n')
        if len(standalone) > 2:
            output.append(f'[{len(standalone) - 2} further variants remain in full assembly]\n')
        for lines, index in scopes[:2]:
            output.append(lines[0] + f' [scope excerpt at symbol line {index + 1}]\n')
            output.append('\n'.join(lines[max(1, index - 2):index + 81]) + '\n')
        if len(scopes) > 2:
            output.append(f'[{len(scopes) - 2} further matching scopes remain in full assembly]\n')
    return ''.join(output)
