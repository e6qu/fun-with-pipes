"""Reconstruct saved dispatch decisions without executing measured programs."""
import importlib.util
import json
from pathlib import Path
from types import SimpleNamespace

from resource_value_review import compiler
from service_dispatch import REFERENCE


def script(name):
    spec = importlib.util.spec_from_file_location(name.replace('-', '_'), Path(__file__).with_name(name + '.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


DISPATCH = script('audit-service-dispatch')
PEERS = script('measure-weak-callback-service')


def review(root, source, kind, arch):
    result = dict(source=source, kind=kind, arch=arch)
    if kind == 'measurement':
        comparison = root / 'dispatch-comparison'
        if comparison.exists():
            observed = json.loads((comparison / 'report.json').read_text())
            assert observed['source'] == source
            if observed['failures']:
                result['incompleteCollection'] = observed['failures']
            else:
                result['dispatch'] = DISPATCH.audit(comparison, source, arch)
        peers = root / 'dispatch-peers'
        if peers.exists():
            PEERS.audit(SimpleNamespace(input=peers, source=source, arch=arch))
            observed = json.loads((peers / 'report.json').read_text())
            result['peers'] = {session: {case: value['summary'] for case, value in cases.items()}
                               for session, cases in observed['sessions'].items()}
        if (root / 'dispatch-compiler-session-2/summary.json').exists():
            result['compiler'] = compiler(root, source, prefix='dispatch-compiler',
                                          reference=REFERENCE, contract='service-dispatch')
    elif kind == 'correctness':
        statuses = {}
        for path in root.rglob('stopping-*.status'):
            expected = 205 if path.name.startswith('stopping-missing-release') else (
                2 if 'unprotected-captures' in path.name else (
                    101 if path.name.startswith(('stopping-eager-', 'stopping-overflow-')) else 0))
            assert path.read_text() == f'Some({expected})\n', str(path)
            statuses[str(path.relative_to(root))] = expected
        result['nativeStatuses'] = statuses
    else:
        assert kind == 'wasm'
        result['selectedFiles'] = len([path for path in root.rglob('*') if path.is_file()])
    return result
