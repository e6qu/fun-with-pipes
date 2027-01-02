#!/usr/bin/env python3
"""Check current ownership contracts against the frozen declaration baseline."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--baseline', type=Path, required=True)
args = parser.parse_args()
baseline_bytes = args.baseline.read_bytes()
baseline_hash = hashlib.sha256(baseline_bytes).hexdigest()
assert baseline_hash == 'fa71949b3e93e8696b7c8bc7c35b729641c3ef156896803b679b05ccb4b62e0e'
baseline = json.loads(baseline_bytes)
assert baseline['head'] == '669c19e7cb6779536377af7f78651f97dc1e51d9'
mono = (root / 'src/mono.rs').read_text()
start = mono.index('fn combinator(symbol:')
end = mono.index('\nfn local_name(', start)
lowered = re.findall(r'^\s*"([^"\n]+)"\s*=>', mono[start:end], re.M)
assert len(lowered) == len(set(lowered)) == 19
assert 'Some((a, e)) => (a, Body::Expr(e))' in mono
assert 'None => (arity, Body::Prim(symbol.to_string()))' in mono
args.output.parent.mkdir(parents=True, exist_ok=True)

def recorded_command(label, command, environment=None):
    result = subprocess.run(command, cwd=root, env=environment, capture_output=True)
    prefix = args.output.parent / (args.output.stem + '.' + label)
    prefix.with_suffix(prefix.suffix + '.stdout').write_bytes(result.stdout)
    prefix.with_suffix(prefix.suffix + '.stderr').write_bytes(result.stderr)
    prefix.with_suffix(prefix.suffix + '.status').write_text(str(result.returncode) + '\n')
    if result.returncode:
        raise RuntimeError(f'{command}: exit {result.returncode}: '
                           + result.stderr.decode(errors='replace'))
    return result.stdout.decode()

with tempfile.TemporaryDirectory(prefix='fwp-primitive-inventory-') as temporary:
    executable = Path(temporary) / 'audit'
    recorded_command('compile', ['rustc', '--edition=2021', '-Awarnings',
                     str(root / 'scripts/primitive-inventory.rs'), '-o', str(executable)])
    output = recorded_command('declarations', [str(executable)],
                              dict(os.environ, FWP_AUDIT_LOWERED=','.join(lowered)))
fields = ['file', 'declared', 'symbol', 'aliased', 'bucket', 'contract', 'signature']
rows = [dict(zip(fields, line.split('\t', 6), strict=True)) for line in output.splitlines()]
for row in rows:
    assert row['aliased'] in {'true', 'false'}
    row['aliased'] = row['aliased'] == 'true'
counts = dict(Counter(row['bucket'] for row in rows))
head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
expected_head = os.environ.get('FWP_INVENTORY_EXPECTED_HEAD')
if expected_head:
    assert head == expected_head, ('Audit must inspect the declared candidate head', head, expected_head)
files = sorted((root / 'src').rglob('*.rs'))
files.extend(path for path in sorted((root / 'runtime').rglob('*'))
             if path.is_file() and path.suffix in {'.c', '.h', '.S'})
files.extend(sorted((root / 'lib').rglob('*.fwp')))
files.extend([Path(__file__).resolve(), root / 'scripts/primitive-inventory.rs'])
source_hashes = {path.relative_to(root).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest()
                 for path in files}
observed = dict(head=head, baselineHead=baseline['head'], baselineSha256=baseline_hash,
                declarations=len(rows), distinctSymbols=len({row['symbol'] for row in rows}),
                explicitAliases=sum(row['aliased'] for row in rows), counts=counts,
                lowered=lowered, rows=rows, sourceHashes=source_hashes,
                status='Observed candidate; contract assertions have not passed')
args.output.with_suffix('.observed.json').write_text(json.dumps(observed, indent=2) + '\n')
scalar_math = {'asin': 1, 'acos': 1, 'atan': 1, 'sinh': 1, 'cosh': 1, 'tanh': 1, 'asinh': 1, 'acosh': 1, 'atanh': 1, 'log2': 1, 'log10': 1, 'log1p': 1, 'exp2': 1, 'expm1': 1, 'atan2': 2, 'hypot': 2}
float_bits = {
    'f64.to-bits': 'F64 -> U64', 'f64.from-bits': 'U64 -> F64',
    'f32.to-bits': 'F32 -> U32', 'f32.from-bits': 'U32 -> F32',
}
removed_devices = {'device.gpu-available', 'device.gpu-run'}
# lib/linear.fwp and lib/sparse.fwp calculate these.
removed_solvers = {'linalg.lu-solve', 'linalg.det', 'linalg.inverse', 'linalg.cholesky', 'linalg.qr', 'linalg.cg'}
removed_symbols = removed_devices | removed_solvers
weak_channels = {
    'channel.downgrade': 'Channel[a] -> WeakChannel[a] ! {Async}',
    'channel.upgrade': 'WeakChannel[a] -> Option[Channel[a]] ! {Async}',
}
assert len(rows) == len(baseline['rows']) + 8 + len(scalar_math) + len(float_bits) + len(weak_channels) + 9 - len(removed_symbols)
assert len({(row['file'], row['declared']) for row in rows}) == len(rows)
assert len({row['symbol'] for row in rows}) == baseline['distinctSymbols'] + 8 + len(scalar_math) + len(float_bits) + len(weak_channels) + 9 - len(removed_symbols)
assert sum(row['aliased'] for row in rows) == 40
raw_symbols = {'mem.alloc', 'mem.free', 'mem.string', 'ptr.cast', 'ptr.at',
               'ptr.read', 'ptr.write', 'ptr.read-string', 'ptr.address'}
baseline_rows = {(row['file'], row['declared']): row for row in baseline['rows']}
scope_keys = {('lib/autodiff.fwp', 'ad.scope'), ('lib/autodiff.fwp', 'ad.scope2')}
owned_tapes = {
    'ad.tape-owned': (2, 'Shared', '(t, t -> t -> t, t -> t -> t, t -> Bool) -> List[t] -> I64 where Dup[t]'),
    'ad.push-owned': (4, 'Shared', 'I64 -> t -> I64 -> t -> I64 where Dup[t]'),
    'ad.backward-owned': (3, 'OwnedTree', 'I64 -> List[I64] -> List[t] -> Array[t] where Dup[t]'),
    'ad._backward-owned-one': (3, 'OwnedTree', 'I64 -> I64 -> t -> Array[t] where Dup[t]'),
    'ad._backward-one': (3, 'FreshLeaf', 'I64 -> I64 -> F64 -> Array[F64]'),
}
service_scopes = {
    'grpc.with-gzip': (1, 'OwnedCallback', 0),
    'grpc.with-deadline': (2, 'OwnedCallback', 1),
    'grpc.with-metadata': (2, 'OwnedCallback', 1),
    'grpc.with-tls': (2, 'OwnedCallback', 1),
    'grpc.with-response-metadata': (1, 'OwnedTree', 0),
}
new_keys = {('lib/prelude.fwp', name) for name in scalar_math} | scope_keys | {('lib/autodiff.fwp', name) for name in owned_tapes}
new_keys |= {('lib/task.fwp', name) for name in weak_channels}
new_keys |= {('lib/prelude.fwp', name) for name in float_bits}
new_keys.add(('lib/list.fwp', 'last'))
new_keys.add(('lib/list.fwp', 'list._fold-until'))
new_keys.add(('lib/collections.fwp', 'array.zip-with'))
new_keys.add(('lib/collections.fwp', 'array.update-from'))
new_keys.add(('lib/collections.fwp', 'array.exchange'))
new_keys.add(('lib/collections.fwp', 'array.truncate'))
new_keys.add(('lib/collections.fwp', 'array.fold-pairs'))
new_keys.add(('lib/collections.fwp', 'map.filter'))
new_keys.add(('lib/collections.fwp', 'map.merge-with'))
new_keys.add(('lib/tensor.fwp', 'device.sparse'))
leaf_symbols = {'json.encode', 'json.write', 'url.encode', 'int.to-hex', 'cli.help', 'zlib.gzip', 'zlib.gzip-chunk', 'zlib.deflate', 'ws.accept', 'ws.deflate', 'ws.key', 'zlib.gzip-end', 'ws.close-payload', 'ws.frame'}
removed_keys = ({('lib/tensor.fwp', symbol) for symbol in removed_devices}
                | {('lib/numeric.fwp', symbol) for symbol in removed_solvers})
assert removed_keys <= set(baseline_rows)
assert not removed_symbols & {row['symbol'] for row in rows}
assert (set(baseline_rows) | new_keys) - removed_keys == {(row['file'], row['declared']) for row in rows}
# These reviewed contract changes are checked against the frozen baseline.
bundle_contracts = {}
for symbol in ['tcp.listen', 'tcp.connect', 'tcp.accept']:
    bundle_contracts[symbol] = (1, 'OwnedResource', [])
bundle_contracts['tcp.accept-for'] = (2, 'OwnedTree', [])
for symbol in ['tcp.local-addr', 'tcp.peer-addr', 'tls.alpn']:
    bundle_contracts[symbol] = (1, 'FreshLeaf', [])
bundle_contracts['tcp.read'] = (2, 'FreshLeaf', [])
bundle_contracts['tcp.read-for'] = (3, 'OwnedTree', [])
bundle_contracts['tcp.write'] = (2, 'Shared', [])
bundle_contracts['tcp.write-for'] = (3, 'Shared', [])
for symbol in ['tcp.stop', 'tcp.close', 'tls.handshake', 'tls.secure', 'tls.available']:
    bundle_contracts[symbol] = (1, 'Shared', [])
bundle_contracts['tls._connect'] = (7, 'OwnedResource', [])
bundle_contracts['tls._listen'] = (5, 'OwnedResource', [])
bundle_contracts['tls.peer-subject'] = (1, 'OwnedTree', [])
for symbol in ['grpc.set-header', 'grpc.set-trailer']:
    bundle_contracts[symbol] = (2, 'Shared', [])
bundle_contracts['http2.body'] = (3, 'OwnedTree', [])
bundle_contracts['http2.send'] = (3, 'OwnedTree', [])
bundle_contracts['http2.pooled'] = (1, 'Shared', [])
bundle_contracts['http2.respond'] = (5, 'Shared', [])
bundle_contracts['http2.data'] = (3, 'Shared', [])
for symbol in ['signal.shutdown-requested', 'signal.request-shutdown']:
    bundle_contracts[symbol] = (1, 'Shared', [])
for symbol in ['http2.request', 'grpc.metadata', 'grpc.peer-subject']:
    bundle_contracts[symbol] = (1, 'OwnedTree', [])
bundle_contracts['exit'] = (1, 'Never', [])
bundle_contracts['udp.bind'] = (1, 'OwnedResource', [])
bundle_contracts['udp.local-addr'] = (1, 'FreshLeaf', [])
bundle_contracts['udp.send-to'] = (3, 'Shared', [])
bundle_contracts['udp.recv-from'] = (2, 'OwnedTree', [])
bundle_contracts['udp.close'] = (1, 'Shared', [])
bundle_contracts['dns.resolve'] = (1, 'OwnedTree', [])
bundle_contracts['device.run'] = (5, 'FreshLeaf', [])
bundle_contracts['device.sum'] = (5, 'Shared', [])
for symbol in ['metrics.add', 'metrics.set', 'metrics.observe']:
    bundle_contracts[symbol] = (2, 'Shared', [])
bundle_contracts['metrics.snapshot'] = (1, 'OwnedTree', [])
bundle_contracts['syntax.show'] = (1, 'FreshLeaf', [])
bundle_contracts['not'] = (1, 'Shared', [])
bundle_contracts['hash'] = (1, 'Shared', [])
for symbol in ['and', 'or']:
    bundle_contracts[symbol] = (2, 'Shared', [])
bundle_contracts['prim.trap'] = (1, 'Never', [])
for symbol in ['prim.zero', 'prim.one']:
    bundle_contracts[symbol] = (0, 'Numeric', [])
for symbol in ['prim.neg', 'prim.from-int', 'prim.from-float', 'bit.not', 'int.convert', 'float.to-int',
               'float.convert', 'int.to-float', 'sqrt', 'exp', 'ln', 'sin', 'cos', 'tan', 'floor', 'ceil', 'round']:
    bundle_contracts[symbol] = (1, 'Numeric', [])
for symbol in ['trit.from-sign', 'trit.to-int', 'tint.to-int']:
    bundle_contracts[symbol] = (1, 'Shared', [])
for symbol in ['tint.of-int', 'tint.from-trits']:
    bundle_contracts[symbol] = (1, 'FreshOuter', [])
bundle_contracts['tint.trits'] = (1, 'OwnedTree', [])
bundle_contracts['trits.pack'] = (1, 'FreshLeaf', [])
bundle_contracts['trits.unpack'] = (2, 'OwnedTree', [])
for symbol in ['url.decode', 'form.decode', 'url.split', 'http.parse-request-head', 'http.parse-response-head']:
    bundle_contracts[symbol] = (1, 'OwnedTree', [])
for symbol in ['zlib.gunzip', 'zlib.inflate', 'ws.inflate']:
    bundle_contracts[symbol] = (2, 'OwnedTree', [])
bundle_contracts['ws.parse'] = (3, 'OwnedTree', [])
bundle_contracts['ws.close-parse'] = (1, 'OwnedTree', [])
bundle_contracts['zlib.crc32'] = (2, 'Shared', [])
bundle_contracts['http.field-ok'] = (2, 'Shared', [])
bundle_contracts['http.content-length'] = (1, 'Shared', [])
bundle_contracts['int.parse-hex'] = (1, 'FreshOuter', [])
bundle_contracts['abs'] = (1, 'Numeric', [0])
for symbol in ['prim.add', 'prim.sub', 'prim.mul', 'prim.div', 'prim.rem',
               'wrapping.add', 'wrapping.sub', 'wrapping.mul',
               'saturating.add', 'saturating.sub', 'saturating.mul',
               'overflowing.add', 'overflowing.sub', 'overflowing.mul',
               'checked.add', 'checked.sub', 'checked.mul', 'checked.div',
               'bit.and', 'bit.or', 'bit.xor', 'bit.shl', 'bit.shr', 'pow']:
    bundle_contracts[symbol] = (2, 'Numeric', [])
bundle_contracts['min'] = bundle_contracts['max'] = (2, 'SelectedArgument', [0, 1])
bundle_contracts['csv.parse-with'] = (2, 'OwnedTree', [])
bundle_contracts['cli.parse'] = (2, 'OwnedTree', [])
for symbol in ['lines', 'read-line', 'read-lines', 'read-all', 'args', 'env.get', 'env.vars', 'dir.list']:
    bundle_contracts[symbol] = (1, 'OwnedTree', [])
for symbol in ['dir.create-all', 'dir.create', 'dir.remove', 'file.remove', 'file.exists', 'file.is-dir']:
    bundle_contracts[symbol] = (1, 'Shared', [])
for symbol in ['file.rename', 'file.append', 'file.write-bytes', 'file.write-new']:
    bundle_contracts[symbol] = (2, 'Shared', [])
bundle_contracts['file.read-bytes'] = (1, 'FreshLeaf', [])
bundle_contracts['file.read'] = (1, 'FreshLeaf', [])
bundle_contracts['env.cwd'] = (1, 'FreshLeaf', [])
for symbol in ['time.monotonic', 'time.unix']:
    bundle_contracts[symbol] = (1, 'FreshLeaf', [])
bundle_contracts['file.info'] = (1, 'OwnedTree', [])
bundle_contracts['process.run-input'] = (2, 'OwnedTree', [])
bundle_contracts['process.call'] = (1, 'Shared', [])
for symbol in ['term.is-tty', 'term.width', 'random.u64', 'random.f64']:
    bundle_contracts[symbol] = (1, 'Shared', [])
bundle_contracts['term.read-secret'] = (1, 'OwnedTree', [])
bundle_contracts['list.transpose'] = (1, 'CopiedStructure', [0])
for symbol in ['simd.splat', 'simd.from-array', 'simd.sum']:
    bundle_contracts[symbol] = (1, 'OwnedTree', [])
for symbol in ['simd.add', 'simd.sub', 'simd.mul', 'simd.div', 'simd.min', 'simd.max']:
    bundle_contracts[symbol] = (2, 'OwnedTree', [])
for symbol in ['csv.decode', 'json.parse', 'json.read']:
    bundle_contracts[symbol] = (1, 'OwnedTree', [])
promoted = []
changed_symbols = set()
for row in rows:
    key = (row['file'], row['declared'])
    if row['symbol'] == 'list._fold-until':
        assert row == dict(file='lib/list.fwp', declared='list._fold-until', symbol='list._fold-until',
            aliased=False, bucket='contract',
            signature='(s -> a -> Step[s, s] ! e) -> s -> List[a] -> s ! e where Dup[s], Dup[a]',
            contract='Some(Contract { arguments: [Borrow, Borrow, Borrow], result: OwnedTree, callback: Some(Borrowed(0)), aliases: [0, 1, 2] })')
        continue
    if row['symbol'] == 'array.update-from':
        assert row == dict(file='lib/collections.fwp', declared='array.update-from', symbol='array.update-from',
            aliased=False, bucket='contract',
            signature='(a -> a -> a ! e) -> I64 -> I64 -> I64 -> Array[a] -> Array[a] ! e',
            contract='Some(Contract { arguments: [Borrow, Borrow, Borrow, Borrow, Consume], result: ArrayOperation { consumed: Some(4) }, callback: Some(Borrowed(0)), aliases: [0, 4] })')
        continue
    if row['symbol'] == 'array.exchange':
        assert row == dict(file='lib/collections.fwp', declared='array.exchange', symbol='array.exchange',
            aliased=False, bucket='contract',
            signature='I64 -> I64 -> I64 -> Array[a] -> Array[a]',
            contract='Some(Contract { arguments: [Borrow, Borrow, Borrow, Consume], result: ArrayOperation { consumed: Some(3) }, callback: None, aliases: [3] })')
        continue
    if row['symbol'] == 'array.truncate':
        assert row == dict(file='lib/collections.fwp', declared='array.truncate', symbol='array.truncate',
            aliased=False, bucket='contract',
            signature='I64 -> Array[a] -> Array[a]',
            contract='Some(Contract { arguments: [Borrow, Consume], result: ArrayOperation { consumed: Some(1) }, callback: None, aliases: [1] })')
        continue
    if row['symbol'] == 'array.fold-pairs':
        assert row == dict(file='lib/collections.fwp', declared='array.fold-pairs', symbol='array.fold-pairs',
            aliased=False, bucket='contract',
            signature='(b -> a -> a -> b ! e) -> b -> I64 -> Array[a] -> I64 -> I64 -> Array[a] -> b ! e',
            contract='Some(Contract { arguments: [Borrow, Consume, Borrow, Borrow, Borrow, Borrow, Borrow], result: ArrayOperation { consumed: Some(1) }, callback: Some(Borrowed(0)), aliases: [0, 1, 3, 6] })')
        continue
    if row['symbol'] == 'map.filter':
        assert row == dict(file='lib/collections.fwp', declared='map.filter', symbol='map.filter',
            aliased=False, bucket='contract',
            signature='(k -> v -> Bool ! e) -> Map[k, v] -> Map[k, v] ! e',
            contract='Some(Contract { arguments: [Borrow, Borrow], result: MapOperation { consumed: None }, callback: Some(Borrowed(0)), aliases: [0, 1] })')
        continue
    if row['symbol'] == 'map.merge-with':
        assert row == dict(file='lib/collections.fwp', declared='map.merge-with', symbol='map.merge-with',
            aliased=False, bucket='contract',
            signature='(v -> v -> v ! e) -> Map[k, v] -> Map[k, v] -> Map[k, v] ! e where Ord[k]',
            contract='Some(Contract { arguments: [Borrow, Borrow, Borrow], result: MapOperation { consumed: None }, callback: Some(Borrowed(0)), aliases: [0, 1, 2] })')
        continue
    if row['symbol'] == 'device.sparse':
        assert row == dict(file='lib/tensor.fwp', declared='device.sparse', symbol='device.sparse',
            aliased=False, bucket='contract',
            signature='I64 -> Array[I64] -> Array[I64] -> Array[F64] -> Array[F64] -> Array[F64]',
            contract='Some(Contract { arguments: [Borrow, Borrow, Borrow, Borrow, Borrow], result: FreshLeaf, callback: None, aliases: [] })')
        continue
    if row['symbol'] == 'array.zip-with':
        assert row == dict(file='lib/collections.fwp', declared='array.zip-with', symbol='array.zip-with',
            aliased=False, bucket='contract',
            signature='(b -> a -> c ! e) -> Array[b] -> Array[a] -> Array[c] ! e',
            contract='Some(Contract { arguments: [Borrow, Borrow, Borrow], result: ArrayOperation { consumed: None }, callback: Some(Borrowed(0)), aliases: [0, 1, 2] })')
        continue
    if row['symbol'] in float_bits:
        assert row == dict(file='lib/prelude.fwp', declared=row['symbol'], symbol=row['symbol'],
            aliased=False, bucket='contract', signature=float_bits[row['symbol']],
            contract='Some(Contract { arguments: [Borrow], result: Numeric, callback: None, aliases: [] })')
        continue
    if row['symbol'] == 'last':
        assert row == dict(file='lib/list.fwp', declared='last', symbol='last',
            aliased=False, bucket='contract', signature='List[a] -> Option[a]',
            contract='Some(Contract { arguments: [Borrow], result: FreshOuter, callback: None, aliases: [0] })')
        continue
    if row['symbol'] in weak_channels:
        assert row == dict(file='lib/task.fwp', declared=row['symbol'], symbol=row['symbol'],
            aliased=False, bucket='contract', signature=weak_channels[row['symbol']],
            contract='Some(Contract { arguments: [Borrow], result: OwnedResource, callback: None, aliases: [] })')
        continue
    if row['symbol'] in owned_tapes:
        arity, result, signature = owned_tapes[row['symbol']]
        arguments = ('[Borrow, Consume, Borrow, Consume]' if row['symbol'] == 'ad.push-owned'
                     else '[' + ', '.join(['Borrow'] * arity) + ']')
        assert row == dict(file='lib/autodiff.fwp', declared=row['symbol'], symbol=row['symbol'],
            aliased=False, bucket='contract', signature=signature,
            contract='Some(Contract { arguments: ' + arguments + ', result: ' + result + ', callback: None, aliases: [] })')
        continue
    if key in scope_keys:
        name = key[1]
        arity = 2 if name == 'ad.scope' else 3
        signature = '(a -> b) -> a -> b where Dup[a]' if arity == 2 else '(a -> b -> c) -> a -> b -> c where Dup[a], Dup[b]'
        arguments = '[Borrow, Borrow]' if arity == 2 else '[Borrow, Borrow, Borrow]'
        aliases = '[0, 1]' if arity == 2 else '[0, 1, 2]'
        assert row == dict(file='lib/autodiff.fwp', declared=name, symbol=name,
            aliased=False, bucket='contract', signature=signature,
            contract='Some(Contract { arguments: ' + arguments + ', result: OwnedCallback, callback: Some(Borrowed(0)), aliases: ' + aliases + ' })')
        continue
    if row['symbol'] in scalar_math:
        arity = scalar_math[row['symbol']]
        arguments = '[' + ', '.join(['Borrow'] * arity) + ']'
        assert row == dict(file='lib/prelude.fwp', declared=row['symbol'], symbol=row['symbol'],
            aliased=False, bucket='contract', signature=' -> '.join(['a'] * (arity + 1)) + ' where Float[a]',
            contract='Some(Contract { arguments: ' + arguments + ', result: Numeric, callback: None, aliases: [] })')
        continue
    before = baseline_rows[key]
    if row['symbol'] in {'task.spawn', 'task.within'}:
        assert all(row[name] == before[name] for name in fields if name != 'contract')
        callback = 0 if row['symbol'] == 'task.spawn' else 1
        result = 'OwnedTask' if callback == 0 else 'OwnedTaskOption'
        arguments = '[Borrow]' if callback == 0 else '[Borrow, Borrow]'
        expected_before = f'Some(Contract {{ arguments: {arguments}, result: {result}, callback: Some(Retained({callback})), aliases: [{callback}] }})'
        assert before['contract'] == expected_before
        arguments = '[Consume]' if callback == 0 else '[Borrow, Consume]'
        expected = f'Some(Contract {{ arguments: {arguments}, result: {result}, callback: Some(Retained({callback})), aliases: [{callback}] }})'
        assert row['contract'] == expected, (row, expected)
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in service_scopes:
        assert before['contract'] == 'None' and before['bucket'] == 'runtime_or_specialization_review'
        assert row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract'})
        arity, result, callback = service_scopes[row['symbol']]
        arguments = '[' + ', '.join(['Borrow'] * arity) + ']'
        expected = f'Some(Contract {{ arguments: {arguments}, result: {result}, callback: Some(Borrowed({callback})), aliases: [{callback}] }})'
        assert row['contract'] == expected, (row, expected)
        promoted.append(before)
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'map.empty', 'set.empty'}:
        assert before['contract'] == 'Some(Contract { arguments: [], result: Shared, callback: None, aliases: [] })'
        assert all(row[name] == before[name] for name in fields if name != 'contract')
        assert row['contract'] == 'Some(Contract { arguments: [], result: Static, callback: None, aliases: [] })'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'fail', 'parse-int', 'parse-float'}:
        assert before['contract'] == 'Some(Contract { arguments: [Borrow], result: Shared, callback: None, aliases: [] })'
        assert all(row[name] == before[name] for name in fields if name != 'contract')
        result = 'Never' if row['symbol'] == 'fail' else 'FreshTree'
        assert row['contract'] == 'Some(Contract { arguments: [Borrow], result: ' + result + ', callback: None, aliases: [] })'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'trim', 'trim-start', 'trim-end', 'lower', 'upper', 'replace'}:
        assert all(row[name] == before[name] for name in fields if name != 'contract')
        argument = 2 if row['symbol'] == 'replace' else 0
        prior_arguments = '[Borrow, Borrow, Borrow]' if argument == 2 else '[Borrow]'
        prior_result = 'FreshOrAliasLeaf { argument: 2 }' if argument == 2 else 'FreshLeaf'
        prior_aliases = '[2]' if argument == 2 else '[]'
        assert before['contract'] == f'Some(Contract {{ arguments: {prior_arguments}, result: {prior_result}, callback: None, aliases: {prior_aliases} }})'
        arguments = '[Borrow, Borrow, Consume]' if argument == 2 else '[Consume]'
        assert row['contract'] == f'Some(Contract {{ arguments: {arguments}, result: OwnedLeaf {{ argument: {argument} }}, callback: None, aliases: [{argument}] }})'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] == 'channel.send':
        assert before['contract'] == 'Some(Contract { arguments: [Borrow, Borrow], result: ChannelOperation, callback: None, aliases: [] })'
        assert all(row[name] == before[name] for name in fields if name != 'contract')
        assert row['contract'] == 'Some(Contract { arguments: [Borrow, Consume], result: ChannelOperation, callback: None, aliases: [] })'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] == 'grpc._force':
        assert before['contract'] == 'None' and row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract'})
        assert row['contract'] == 'Some(Contract { arguments: [Consume], result: OwnedTree, callback: None, aliases: [] })'
        promoted.append(before)
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] == 'http2.serve':
        assert before['contract'] == 'None' and row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract'})
        assert row['contract'] == 'Some(Contract { arguments: [Borrow, Borrow, Borrow, Borrow, Borrow], result: Shared, callback: Some(Retained(3)), aliases: [] })'
        promoted.append(before)
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in bundle_contracts:
        expected_before = ('Some(Contract { arguments: [Borrow], result: FreshTree, callback: None, aliases: [] })'
                           if row['symbol'] == 'lines' else 'None')
        assert before['contract'] == expected_before and row['bucket'] == 'contract', (before, row)
        changed_fields = {'bucket', 'contract'}
        if row['symbol'] == 'env.cwd':
            # An unavailable directory is an explicit error, not a substitute path.
            assert before['signature'] == '() -> String ! {IO}'
            assert row['signature'] == '() -> String ! {IO, Error[IoError]}'
            changed_fields.add('signature')
        assert all(row[name] == before[name] for name in fields if name not in changed_fields)
        arity, result, aliases = bundle_contracts[row['symbol']]
        arguments = '[' + ', '.join(['Borrow'] * arity) + ']'
        expected = f'Some(Contract {{ arguments: {arguments}, result: {result}, callback: None, aliases: {aliases} }})'
        assert row['contract'] == expected, (row, expected)
        promoted.append(before)
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in leaf_symbols:
        assert before['contract'] == 'None' and before['bucket'] == 'runtime_or_specialization_review'
        assert row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract'})
        arity = 3 if row['symbol'] == 'ws.frame' else 2 if row['symbol'] in {'zlib.gzip-end', 'ws.close-payload'} else 1
        arguments = '[' + ', '.join(['Borrow'] * arity) + ']'
        assert row['contract'] == 'Some(Contract { arguments: ' + arguments + ', result: FreshLeaf, callback: None, aliases: [] })'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'get', 'put', 'modify', 'run-state'}:
        assert before['contract'] == 'None' and before['bucket'] == 'runtime_or_specialization_review'
        assert row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract'})
        arguments = '[Borrow, Borrow, Borrow]' if row['symbol'] == 'run-state' else '[Borrow]'
        callback = 'Some(Borrowed(1))' if row['symbol'] == 'run-state' else 'Some(Borrowed(0))' if row['symbol'] == 'modify' else 'None'
        aliases = '[0, 1, 2]' if row['symbol'] == 'run-state' else '[]'
        assert row['contract'] == 'Some(Contract { arguments: ' + arguments + ', result: OwnedState, callback: ' + callback + ', aliases: ' + aliases + ' })'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'list.ap', 'list.flat-map'}:
        assert before['contract'] == 'None' and before['bucket'] == 'runtime_or_specialization_review'
        assert row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract'})
        callback = 'Some(Borrowed(0))' if row['symbol'] == 'list.flat-map' else 'None'
        assert row['contract'] == 'Some(Contract { arguments: [Borrow, Borrow], result: FreshSpine, callback: ' + callback + ', aliases: [0, 1] })'
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'ad.tape', 'ad.push', 'ad.backward'}:
        assert before['contract'] == 'None' and row['bucket'] == 'contract'
        assert all(row[name] == before[name] for name in fields if name not in {'bucket', 'contract', 'signature'})
        if row['symbol'] == 'ad.push':
            assert row['signature'] == 'I64 -> F64 -> I64 -> F64 -> I64'
            arguments = '[Borrow, Borrow, Borrow, Borrow]'
        else:
            assert row['signature'] == before['signature']
            arguments = '[Borrow, Borrow, Borrow]' if row['symbol'] == 'ad.backward' else '[Borrow]'
        result = 'FreshLeaf' if row['symbol'] == 'ad.backward' else 'Shared'
        expected = 'Some(Contract { arguments: ' + arguments + ', result: ' + result + ', callback: None, aliases: [] })'
        assert row['contract'] == expected
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] in {'array.from-list', 'array.sort'}:
        assert before['contract'] == 'Some(Contract { arguments: [Borrow], result: ArrayOperation { consumed: None }, callback: None, aliases: [0] })'
        assert row['contract'] == 'Some(Contract { arguments: [Consume], result: ArrayOperation { consumed: Some(0) }, callback: None, aliases: [0] })'
        assert all(row[name] == before[name] for name in fields if name != 'contract')
        changed_symbols.add(row['symbol'])
        continue
    if row['symbol'] not in raw_symbols:
        assert row == before, (before, row)
        continue
    assert row['file'] == 'lib/ffi.fwp' and not row['aliased']
    assert before['bucket'] == 'runtime_or_specialization_review'
    assert before['contract'] == 'None' and row['bucket'] == 'contract'
    assert all(row[key] == before[key] for key in fields
               if key not in {'bucket', 'contract'})
    arguments = '[Borrow, Borrow]' if row['symbol'] in {'ptr.at', 'ptr.write'} else '[Borrow]'
    result = ('FreshLeaf' if row['symbol'] == 'ptr.read-string' else
              'Numeric' if row['symbol'] == 'ptr.read' else 'Shared')
    expected = ('Contract { arguments: ' + arguments + ', result: ' + result +
                ', callback: None, aliases: [] }')
    assert row['contract'] == 'Some(' + expected + ')', row
    changed_symbols.add(row['symbol'])
assert changed_symbols == raw_symbols | leaf_symbols | set(bundle_contracts) | set(service_scopes) | {'trim', 'trim-start', 'trim-end', 'lower', 'upper', 'replace', 'task.spawn', 'task.within', 'channel.send', 'http2.serve', 'grpc._force', 'map.empty', 'set.empty', 'ad.tape', 'ad.push', 'ad.backward', 'list.ap', 'list.flat-map', 'get', 'put', 'modify', 'run-state', 'fail', 'parse-int', 'parse-float', 'array.sort', 'array.from-list'}
expected_counts = dict(baseline['counts'])
expected_counts['contract'] += len(raw_symbols) + 35 + len(owned_tapes) + len(scalar_math) + len(float_bits) + len(weak_channels)
expected_counts['runtime_or_specialization_review'] -= len(raw_symbols) + 22
for key in removed_keys:
    expected_counts[baseline_rows[key]['bucket']] -= 1
expected_counts['flat_scalar_signature'] -= 1
for before in promoted:
    expected_counts[before['bucket']] -= 1
    expected_counts['contract'] += 1
assert all(count >= 0 for count in expected_counts.values()), expected_counts
expected_counts = {bucket: count for bucket, count in expected_counts.items() if count}
assert counts == expected_counts, (counts, expected_counts)
# Native builds refuse a primitive without a contract, so none may be missing.
assert set(counts) == {'contract', 'ir_template'}, counts
review = [row for row in rows if row['bucket'] == 'runtime_or_specialization_review']
review_symbols = len({row['symbol'] for row in review})
assert review_symbols == baseline['reviewSymbols'] - len(raw_symbols) - 22 - sum(baseline_rows[key]['bucket'] == 'runtime_or_specialization_review' for key in removed_keys) - len({x['symbol'] for x in promoted if x['bucket'] == 'runtime_or_specialization_review'})
report = {
    'head': head,
    'declarations': len(rows), 'distinctSymbols': len({row['symbol'] for row in rows}), 'explicitAliases': 40,
    'counts': counts, 'reviewSymbols': review_symbols, 'lowered': lowered,
    'baselineHead': baseline['head'],
    'baselineSha256': baseline_hash,
    'changedContractSymbols': sorted(changed_symbols),
    'addedContractSymbols': sorted(name for _, name in new_keys),
    'removedSymbols': sorted(removed_symbols),
    'sourceHashes': source_hashes,
    'rows': rows,
    'status': 'Expected contract changes verified',
    'limits': 'Source declaration review using actual runtime contracts. Flat scalar signatures do not prove absence of external allocation/state. Remaining declarations require monomorphic wrapper, retention and teardown review, not an assumed number of sharing bugs. Single-line declarations and literal unescaped aliases are asserted for this source snapshot.',
}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps({key: report[key] for key in ['head', 'declarations', 'distinctSymbols',
                                            'explicitAliases', 'counts', 'reviewSymbols']}, indent=2))
