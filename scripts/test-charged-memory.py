#!/usr/bin/env python3
"""Native cgroup lifecycle tests; run only on explicitly selected GitHub hosts."""
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from charged_memory import observe, snapshot
from charged_memory_records import pairs, require_touched, review

ROOT = Path(__file__).resolve().parent.parent


class ChargedMemory(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        assert os.environ.get('GITHUB_ACTIONS') == 'true' and os.geteuid() == 0
        cls.temporary = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.temporary.cleanup)
        cls.root = Path(cls.temporary.name)
        cls.parent = Path('/sys/fs/cgroup')
        for name in ('launch', 'control'):
            subprocess.run(['gcc', '-std=gnu11', '-O2', '-Wall', '-Wextra', '-Werror', '-fno-lto',
                            '-march=' + {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[platform.machine()],
                            '-pthread', str(ROOT / 'tests/fixtures' / f'charged_memory_{name}.c'),
                            '-o', str(cls.root / name)], check=True)

    def run_case(self, mode='touch', size=32 * 1024 * 1024, precharge=0, timeout=5):
        folder = self.root / self.id().split('.')[-1]
        self.folder = folder
        command = ['/usr/bin/time', '-f', '%M', '-o', folder / 'rss.txt', self.root / 'control', mode, str(size)]
        observe(self.root / 'launch', command, dict(os.environ, LC_ALL='C'), folder,
                self.parent, timeout=timeout, precharge=precharge)
        return review(folder)

    def assert_cleaned(self):
        record = json.loads((self.folder / 'observation.json').read_text())
        self.assertTrue(record['emptyAfterCleanup'])
        self.assertFalse(Path(record['group']).exists())

    def test_transient(self):
        require_touched(self.run_case(), 32 * 1024 * 1024)
        self.assert_cleaned()

    def test_settled_read_preserves_immediate_counters_and_peak(self):
        self.run_case(size=256 * 1024)
        record = json.loads((self.folder / 'observation.json').read_text())
        self.assertEqual(set(record['snapshots']), {'empty', 'entry', 'final', 'settled'})
        self.assertGreaterEqual(record['settledAtNs'] - record['finalAtNs'], 3_000_000_000)
        self.assertEqual((self.folder / 'final-memory.peak.txt').read_text(),
                         (self.folder / 'settled-memory.peak.txt').read_text())
        del record['snapshots']['settled']
        (self.folder / 'observation.json').write_text(json.dumps(record))
        with self.assertRaisesRegex(AssertionError, 'missing settled observation'):
            review(self.folder)

    def test_thread(self):
        require_touched(self.run_case('thread'), 32 * 1024 * 1024)

    def test_simultaneous_processes(self):
        require_touched(self.run_case('fork'), 64 * 1024 * 1024)

    def test_exec_preserves_peak(self):
        require_touched(self.run_case('exec'), 32 * 1024 * 1024)

    def test_untouched_rejected(self):
        result = self.run_case('reserve')
        with self.assertRaisesRegex(AssertionError, 'touched charge missing'):
            require_touched(result, 32 * 1024 * 1024)

    def test_preentry_charge_excluded(self):
        result = self.run_case('reserve', precharge=32 * 1024 * 1024)
        with self.assertRaisesRegex(AssertionError, 'touched charge missing'):
            require_touched(result, 32 * 1024 * 1024)

    def test_deadline_reaps_descendants(self):
        with self.assertRaises(subprocess.TimeoutExpired):
            self.run_case('fork-sleep', timeout=.5)
        self.assert_cleaned()
        record = json.loads((self.folder / 'observation.json').read_text())
        self.assertTrue(record['cleanup'])

    def test_deadline_before_entry_reaps_launcher(self):
        with self.assertRaisesRegex(AssertionError, 'charged memory deadline before entry'):
            self.run_case(timeout=.000001)
        self.assert_cleaned()

    def test_memory_limit_kills_and_reaps_group(self):
        with self.assertRaisesRegex(AssertionError, 'charged command failed'):
            self.run_case('oom')
        self.assert_cleaned()
        events = pairs((self.folder / 'cleanup-memory.events.txt').read_text())
        self.assertGreater(events['oom_kill'], 0)

    def test_handled_task_limit_is_not_a_valid_measurement(self):
        with self.assertRaisesRegex(AssertionError, 'task limit event'):
            self.run_case('tasklimit')
        self.assert_cleaned()

    def test_failed_command(self):
        with self.assertRaisesRegex(AssertionError, 'charged command failed'):
            self.run_case('fail')
        self.assert_cleaned()

    def test_signal(self):
        with self.assertRaisesRegex(AssertionError, 'charged command failed'):
            self.run_case('signal')
        self.assert_cleaned()

    def test_snapshot_failure_cleanup(self):
        def fail_at_entry(group, folder, label):
            if label == 'entry':
                raise OSError('injected read failure')
            return snapshot(group, folder, label)
        with patch('charged_memory.snapshot', side_effect=fail_at_entry):
            with self.assertRaisesRegex(OSError, 'injected read failure'):
                self.run_case()
        self.assert_cleaned()

    def test_altered_peak(self):
        self.run_case()
        path = self.folder / 'observation.json'
        record = json.loads(path.read_text())
        meta = record['snapshots']['final']['memory.peak']
        data = b'0\n'
        (self.folder / meta['file']).write_bytes(data)
        meta.update(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
        path.write_text(json.dumps(record))
        with self.assertRaisesRegex(AssertionError, 'charged peak inconsistent|peak went backwards'):
            review(self.folder)


if __name__ == '__main__':
    unittest.main()
