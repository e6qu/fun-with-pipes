#!/usr/bin/env python3
"""Exercise collection and independent reconstruction without native workloads."""
from contextlib import ExitStack, redirect_stdout
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import cpu_samples
import service_cpu_collect
import service_cpu_archive
from service_cpu_audit import audit, audit_replay, audit_text, text_names
from service_cpu_replay import verify_recordings
from service_cpu_text import review as review_text
from weak_callback_service import expected

TABLE = 'static const fwp_fninfo fwp_fn_table[] = {\n    {1, e0, "service", &fwp_owned_info0},\n};\n'
FLAT = '# Total Lost Samples: 0\n# Event count (approx.): 1000\n# Overhead\tSamples\tPeriod\tShared Object\tSymbol\n100.00%\t1\t1000\tprogram\t[.] service_run\n'
ENTRIES = {'c': 'service_run', 'fwp': 'service_run', 'rs': 'weak_callback_service::service_run',
           'swift': 'WeakCallbackService.serviceRun(Swift.Int, Swift.Int) -> WeakCallbackService.Stats'}


class CollectionTests(unittest.TestCase):
    def exercise(self, folder, fault):
        output = folder/'evidence'
        compiler = folder/'fwp'
        compiler.write_bytes(b'compiler identity')
        addr2line = folder/'addr2line'
        addr2line.write_bytes(b'addr2line identity')
        calls = []

        def child(command, **settings):
            command = list(map(str, command))
            calls.append(command)
            stdout, stderr = '', ''
            if command[0] == '/perf' and '--version' not in command:
                if command[1] == 'record':
                    Path(command[command.index('--output')+1]).write_bytes(b'recording')
                    command = command[command.index('--')+1:]
                    if fault == 'lost':
                        stderr = '[ perf record: lost samples ]\n'
                elif command[1] == 'report':
                    return subprocess.CompletedProcess(command, 0, FLAT, '')
                elif command[1] == 'script':
                    key = Path(command[command.index('--input')+1]).parent.name
                    peer = key.split('-')[0]
                    return subprocess.CompletedProcess(command, 0,
                        f'1000 cpu-clock:u:\n 123 {ENTRIES[peer]} (program)\n', '')
                else:
                    self.fail(command)
            if command[0] in ('/c++filt', '/swift-demangle') and '--version' not in command:
                stdout = settings['input_data']
            elif command[0] == str(compiler.resolve()):
                Path(command[command.index('-o')+1]).write_text(TABLE)
            elif Path(command[0]).name == 'program':
                population, mode, batches = map(int, command[-3:])
                values = {k: v if k in ('population', 'mode') else v*batches
                          for k, v in expected(population, mode).items()}
                values.update(batches=batches, serviceNs=500_000_000 if batches < 64 else 1_000_000_000)
                if fault == 'wrong result' and population == 4096 and mode == 0:
                    values['received'] = 0
                stdout = json.dumps(values)+'\n'
            elif command[:2] == ['ar', 'crs']:
                Path(command[2]).write_bytes(b'archive')
            elif '-o' in command:
                artifact = Path(command[command.index('-o')+1])
                header = bytearray(20)
                header[:6] = b'\x7fELF\x02\x01'
                struct.pack_into('<H', header, 18, 183)
                artifact.write_bytes(header)
            elif '--version' in command or command == ['lscpu']:
                stdout = 'test identity\n'
            else:
                self.fail(command)
            return subprocess.CompletedProcess(command, 0, stdout, stderr)

        arguments = ['service_cpu_collect.py', 'collect', '--compiler', str(compiler), '--perf', '/perf',
            '--addr2line', str(addr2line), '--demangler', '/c++filt', '--swift-demangler', '/swift-demangle', '--output', str(output),
            '--source', 'source', '--tag', 'roadmap/service-cpu-control', '--arch', 'aarch64', '--cc', 'gcc',
            '--ar', 'ar', '--rustc', 'rustc', '--swiftc', 'swiftc', '--target', 'aarch64-unknown-linux-gnu',
            '--c-arch', 'armv8-a', '--rust-cpu', 'generic', '--user-registers', ','.join(cpu_samples.CORE_REGISTERS['aarch64']),
            '--cpu', '0', '--frequency', '997', '--stack-bytes', '32768', '--ring-bytes', '262144',
            '--addr2line-timeout-ms', '10000', '--deadline', '120']
        with ExitStack() as stack:
            stack.enter_context(patch.dict(os.environ, GITHUB_ACTIONS='true', GITHUB_SHA='source'))
            stack.enter_context(patch.object(sys, 'argv', arguments))
            stack.enter_context(patch.object(service_cpu_collect.platform, 'platform', return_value='test kernel'))
            stack.enter_context(patch.object(service_cpu_collect.platform, 'system', return_value='Linux'))
            stack.enter_context(patch.object(service_cpu_collect.platform, 'machine', return_value='aarch64'))
            stack.enter_context(patch.object(os, 'sched_getaffinity', return_value={0}, create=True))
            stack.enter_context(patch.object(os, 'sched_setaffinity', create=True))
            stack.enter_context(patch.object(subprocess, 'check_output', return_value='source\n'))
            stack.enter_context(patch.object(service_cpu_collect, 'run_capture', side_effect=child))
            stack.enter_context(patch.object(cpu_samples, 'run_capture', side_effect=child))
            stack.enter_context(patch.object(service_cpu_collect.shutil, 'which', return_value=str(addr2line)))
            stack.enter_context(patch.object(service_cpu_collect, 'boundary', side_effect=lambda s: s))
            stack.enter_context(redirect_stdout(io.StringIO()))
            if fault:
                with self.assertRaises(AssertionError):
                    service_cpu_collect.main()
            else:
                service_cpu_collect.main()
        return output, json.loads((output/'summary.json').read_text())

    def test_all_peers_cases_pilots_and_raw_reconstruction(self):
        with tempfile.TemporaryDirectory() as name:
            folder, report = self.exercise(Path(name), None)
            result = audit(folder, 'source', 'aarch64')
            retained, counts = verify_recordings(folder, 'source', 'aarch64')
            self.assertEqual(retained, report)
            self.assertEqual(len(counts), 32)
            with self.assertRaises(AssertionError):
                verify_recordings(folder, 'wrong source', 'aarch64')
            self.assertEqual((result['cases'], result['profiles']), (32, 16))
            for row in report['cases'].values():
                if row['pilots']:
                    self.assertEqual([p['batches'] for p in row['pilots']], [16, 64])
            # Updating a hash cannot conceal a changed sample period from reconstruction.
            path = folder/'c-4096-0/user-stacks.demangled.txt'
            path.write_text(path.read_text().replace('1000 cpu-clock', '999 cpu-clock'))
            manifest = json.loads((folder/'sha256.json').read_text())
            manifest[str(path.relative_to(folder))] = hashlib.sha256(path.read_bytes()).hexdigest()
            (folder/'sha256.json').write_text(json.dumps(manifest))
            with self.assertRaises(AssertionError):
                audit(folder, 'source', 'aarch64')

    def test_replay_audit_reconstructs_outputs_pilots_and_each_attribution(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            folder, original = self.exercise(root, None)
            _, counts = verify_recordings(folder, 'source', 'aarch64')
            replay = root/'replay'
            replay.mkdir()
            report = dict(recordingSource='source', decoderSource='decoder',
                originalFailures=original['failures'], failures=[],
                verifiedOutputCounts=counts, profiles={})
            for key, row in original['cases'].items():
                if '-64-' in key:
                    continue
                shutil.copytree(folder/key, replay/key)
                report['profiles'][key] = dict(correct=True,
                    commands=[dict(role=role, status=0) for role in ('user-stacks', 'user-stacks.demangled')],
                    attribution=row['profile']['attribution'])

            def save():
                (replay/'summary.json').write_text(json.dumps(report))
                (replay/'original-summary.json.gz').write_bytes(gzip.compress(json.dumps(original).encode()))
                manifest = {str(p.relative_to(replay)): hashlib.sha256(p.read_bytes()).hexdigest()
                    for p in replay.rglob('*') if p.is_file() and p.name != 'sha256.json'}
                (replay/'sha256.json').write_text(json.dumps(manifest))

            save()
            result = audit_replay(replay, 'source', 'decoder', 'aarch64', ['service'])
            self.assertEqual((result['cases'], result['profiles']), (32, 16))
            with self.assertRaises(AssertionError):
                audit_replay(replay, 'source', 'wrong decoder', 'aarch64', ['service'])
            original['settings']['frequency'] = '1000'
            save()
            with self.assertRaisesRegex(AssertionError, 'sampling settings changed'):
                audit_replay(replay, 'source', 'decoder', 'aarch64', ['service'])
            original['settings']['frequency'] = '997'
            original['cases']['fwp-4096-0']['pilots'].pop(0)
            save()
            with self.assertRaises(AssertionError):
                audit_replay(replay, 'source', 'decoder', 'aarch64', ['service'])
            original = json.loads((folder/'summary.json').read_text())
            report['profiles']['fwp-4096-0']['attribution']['rows'][0]['phase'] = 'dispatch'
            save()
            with self.assertRaises(AssertionError):
                audit_replay(replay, 'source', 'decoder', 'aarch64', ['service'])
            report['profiles']['fwp-4096-0']['attribution'] = original['cases']['fwp-4096-0']['profile']['attribution']
            path = replay/'c-4096-0/user-stacks.demangled.txt'
            path.write_text(path.read_text().replace('1000 cpu-clock', '999 cpu-clock'))
            save()
            with self.assertRaises(AssertionError):
                audit_replay(replay, 'source', 'decoder', 'aarch64', ['service'])

    def text_export(self, root):
        folder, report = self.exercise(root, None)
        native = audit(folder, 'source', 'aarch64')
        manifest = json.loads((folder/'sha256.json').read_text())
        export = root/'text'
        target = export/'service-cpu-evidence'
        for name in text_names(manifest) | {'sha256.json'}:
            destination = target/name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(folder/name, destination)
        (export/'native-audit.json').write_text(json.dumps(dict(source='source',
            architecture='aarch64', result=native, originalArtifactDigest='sha256:control')))
        return export, target, report

    def test_text_export_reconstructs_every_case_without_claiming_native_verification(self):
        with tempfile.TemporaryDirectory() as name:
            root, folder, _ = self.text_export(Path(name))
            result = review_text(root, 'source')
            self.assertEqual((result['verification']['cases'], len(result['profiles'])), (32, 16))
            self.assertGreater(result['nativeAuditReceipt']['result']['files'], result['verification']['files'])
            self.assertTrue(all(p['period'] == 1000 for p in result['profiles'].values()))
            with self.assertRaisesRegex(AssertionError, 'missing or extra evidence files'):
                audit(folder, 'source', 'aarch64')
            (folder/'c-4096-0/user-stacks.txt').unlink()
            with self.assertRaisesRegex(AssertionError, 'missing or extra text evidence files'):
                review_text(root, 'source')

    def test_rehashed_text_mutations_cannot_change_periods_phases_pilots_or_settings(self):
        with tempfile.TemporaryDirectory() as name:
            _, folder, original = self.text_export(Path(name))
            manifest_path = folder/'sha256.json'
            original_manifest = manifest_path.read_bytes()
            for fault in ('period', 'phase', 'pilot', 'frequency', 'event', 'binary'):
                with self.subTest(fault=fault):
                    report = json.loads(json.dumps(original))
                    path = folder/'summary.json'
                    saved = path.read_bytes()
                    if fault == 'period':
                        path = folder/'c-4096-0/user-stacks.demangled.txt'
                        saved = path.read_bytes()
                        data = saved.replace(b'1000 cpu-clock', b'999 cpu-clock')
                    else:
                        row = report['cases']['fwp-4096-0']
                        if fault == 'phase':
                            row['profile']['attribution']['rows'][0]['phase'] = 'dispatch'
                        elif fault == 'pilot':
                            row['pilots'].pop(0)
                        elif fault == 'frequency':
                            report['settings']['frequency'] = '1000'
                        elif fault == 'event':
                            command = report['commands'][row['profile']['command']]['command']
                            command[command.index('--event')+1] = 'cycles:u'
                        else:
                            report['binaries']['fwp']['sha256'] = '0'*64
                        data = json.dumps(report).encode()
                    path.write_bytes(data)
                    manifest = json.loads(original_manifest)
                    manifest[str(path.relative_to(folder))] = hashlib.sha256(data).hexdigest()
                    manifest_path.write_text(json.dumps(manifest))
                    with self.assertRaises(AssertionError):
                        audit_text(folder, 'source', 'aarch64')
                    path.write_bytes(saved)
                    manifest_path.write_bytes(original_manifest)

    def recording_archive(self, root, fault=None):
        folder, report = self.exercise(root, None)
        for path in folder.glob('*/perf.data'):
            path.write_bytes(b'recorded bytes' * 8192)
        if fault == 'machine':
            binary = folder/report['binaries']['fwp']['path']
            header = bytearray(binary.read_bytes())
            struct.pack_into('<H', header, 18, 62)
            binary.write_bytes(header)
            report['binaries']['fwp']['sha256'] = hashlib.sha256(header).hexdigest()
            (folder/'summary.json').write_text(json.dumps(report))
        manifest = {str(p.relative_to(folder)): hashlib.sha256(p.read_bytes()).hexdigest()
                    for p in folder.rglob('*') if p.is_file() and p.name != 'sha256.json'}
        (folder/'sha256.json').write_text(json.dumps(manifest))
        if fault == 'hash':
            (folder/'fwp-4096-0/perf.data').write_bytes(b'altered recording')
        archive_path = root/'original.zip'
        with zipfile.ZipFile(archive_path, 'w', zipfile.ZIP_DEFLATED) as archive:
            for path in folder.rglob('*'):
                if path.is_file():
                    archive.write(path, 'service-cpu-evidence/' + str(path.relative_to(folder)))
            if fault == 'path':
                archive.writestr('../outside.txt', 'escape')
        return archive_path

    def test_streamed_recordings_exceed_text_storage_without_being_materialized(self):
        with tempfile.TemporaryDirectory() as name:
            root = Path(name)
            archive_path = self.recording_archive(root)
            destination = root/'retained'
            with zipfile.ZipFile(archive_path) as archive:
                text_bytes = sum(row.file_size for row in archive.infolist()
                    if Path(row.filename).suffix in service_cpu_archive.TEXT_SUFFIXES)
                budget = text_bytes + 1024
                self.assertGreater(sum(row.file_size for row in archive.infolist()), budget)
                with patch.object(service_cpu_archive, 'TEXT_LIMIT', budget):
                    verified = service_cpu_archive.extract_text(archive, destination, 'source', 'aarch64')
            folder = destination/'service-cpu-evidence'
            self.assertFalse(list(folder.rglob('perf.data')))
            self.assertFalse(list(folder.rglob('program')))
            self.assertEqual((verified['cases'], verified['profiles']), (32, 16))
            self.assertEqual(audit_text(folder, 'source', 'aarch64')['profiles'], 16)

    def test_streamed_export_rejects_native_corruption_paths_and_text_over_budget(self):
        for fault, expected in (('hash', 'original member hash mismatch'),
                                ('machine', 'native machine mismatch'), ('path', 'unsafe archive member'),
                                ('budget', 'text storage budget exceeded')):
            with self.subTest(fault=fault), tempfile.TemporaryDirectory() as name:
                root = Path(name)
                archive_path = self.recording_archive(root, fault)
                with zipfile.ZipFile(archive_path) as archive, patch.object(service_cpu_archive,
                        'TEXT_LIMIT', 1 if fault == 'budget' else service_cpu_archive.TEXT_LIMIT):
                    with self.assertRaisesRegex(AssertionError, expected):
                        service_cpu_archive.extract_text(archive, root/'retained', 'source', 'aarch64')

    def test_wrong_results_fail_and_other_cases_continue(self):
        with tempfile.TemporaryDirectory() as name:
            folder, report = self.exercise(Path(name), 'wrong result')
            self.assertEqual(len(report['cases']), 32)
            self.assertEqual(len(report['failures']), 4)
            self.assertTrue(report['cases']['fwp-4096-3']['correct'])
            with self.assertRaises(AssertionError):
                verify_recordings(folder, 'source', 'aarch64')
            with self.assertRaises(AssertionError):
                audit(folder, 'source', 'aarch64')

    def test_lost_samples_fail_every_profile_without_skipping_small_controls(self):
        with tempfile.TemporaryDirectory() as name:
            folder, report = self.exercise(Path(name), 'lost')
            self.assertEqual(len(report['cases']), 32)
            self.assertEqual(len(report['failures']), 16)
            self.assertTrue(all(row['correct'] for key, row in report['cases'].items() if '-64-' in key))
            with self.assertRaises(AssertionError):
                audit(folder, 'source', 'aarch64')


if __name__ == '__main__':
    unittest.main()
