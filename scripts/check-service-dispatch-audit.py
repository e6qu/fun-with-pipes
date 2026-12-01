#!/usr/bin/env python3
"""Make the dispatch reader reject damaged raw observations and claimed results."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path

SPEC = importlib.util.spec_from_file_location('dispatch_audit', Path(__file__).with_name('audit-service-dispatch.py'))
AUDIT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AUDIT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--arch', choices=('aarch64', 'x86_64'), required=True)
    args = parser.parse_args()
    folder = args.input
    original = {name: (folder / name).read_bytes() for name in ('manifest.json', 'report.json', 'commands.jsonl')}
    expected = AUDIT.audit(folder, args.source, args.arch)
    checks = []
    for control in ('missing-case', 'claimed-gain', 'copy-order', 'wrong-result', 'unhashed-change'):
        try:
            report = json.loads(original['report.json'])
            commands = [json.loads(line) for line in original['commands.jsonl'].splitlines()]
            first = report['timings']['service/session-1/64-0']
            if control == 'missing-case':
                del report['cases']['service/candidate/O2/4096-3']
            elif control == 'claimed-gain':
                first['summary']['accepted'] = not first['summary']['accepted']
            elif control == 'copy-order':
                first['samples'][0]['label'] = 'candidate-copy'
            else:
                row = commands[first['samples'][0]['command']]
                output = json.loads(row['stdout'])
                output['received_sum'] += 1
                row['stdout'] = json.dumps(output) + '\n'
            (folder / 'report.json').write_text(json.dumps(report) + '\n')
            (folder / 'commands.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in commands))
            if control != 'unhashed-change':
                manifest = json.loads(original['manifest.json'])
                for name in ('report.json', 'commands.jsonl'):
                    manifest[name] = hashlib.sha256((folder / name).read_bytes()).hexdigest()
                (folder / 'manifest.json').write_text(json.dumps(manifest) + '\n')
            try:
                AUDIT.audit(folder, args.source, args.arch)
            except (AssertionError, KeyError, ValueError) as error:
                checks.append(dict(control=control, rejected=True, error=type(error).__name__))
            else:
                raise AssertionError(f'accepted damaged evidence: {control}')
        finally:
            for name, contents in original.items():
                (folder / name).write_bytes(contents)
    assert AUDIT.audit(folder, args.source, args.arch) == expected
    (folder / 'audit-controls.json').write_text(json.dumps(checks, indent=2) + '\n')
    print('Five damaged-evidence controls rejected; original observations restored exactly')


if __name__ == '__main__':
    main()
