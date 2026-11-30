"""Independent emitted-call-graph expectation for the frozen child-cleanup proof."""
from reference_count_lookups import (CHILD_CLEANUP_BASELINE, DROP, FREE,
                                     child_cleanup_candidates, select)
from weak_callback_service import replace_once

REFERENCE = CHILD_CLEANUP_BASELINE
EXTENSION = 'structural-children'
COUNTS = {'64-0': 321, '64-1': 305, '64-2': 256, '64-3': 228,
          '4096-0': 20481, '4096-1': 19457, '4096-2': 16384, '4096-3': 14340}


def transform(source):
    rows = select(source)
    diagnosis = child_cleanup_candidates(source, rows,
        dict(slots=len(rows), typed=[1] * len(rows)), weak_metadata=True)
    eligible = {row['function'] for row in diagnosis['byFunction'] if row['closed']}
    rows = [dict(function=row['function'], type=row['type'], sites=row['sites'])
            for row in rows if row['function'] in eligible]
    assert rows, 'no proved child-cleanup sites'
    expected = DROP.sub(lambda match: FREE.sub('fwp_rc_free_last(v);', match[0])
                        if int(match[2]) in eligible else match[0], source)
    expected = replace_once(expected,
        '/* Generated no-child-call destruction has already proved last ownership.',
        '/* Generated guards stay valid through proved structural child cleanup.')
    expected = replace_once(expected,
        "/* The generated caller's last-owner guard remains valid: no child destruction,\n"
        ' * allocation, callback or suspension intervenes before this physical release. */',
        "/* The generated caller's last-owner guard remains valid through proved child\n"
        ' * cleanup: no parent alias, allocation, callback or suspension intervenes. */')
    return expected, rows
