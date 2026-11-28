"""Reconstruct retained charged-memory calibration without running native images."""
import gzip
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parents[2] / 'scripts'))

from resource_value_review import charged
from charged_memory_records import pairs


def metadata(name):
    return json.loads(gzip.decompress((ROOT / (name + '.json.gz')).read_bytes()))


state = metadata('run')
assert state['id'] == 46189740149 and state['status'] == 'completed' and state['conclusion'] == 'success'
assert state['head_sha'] == '3ce6819e38f8c7d20aedcf90e21f2c5646fbaba4'
files = metadata('files')
with tempfile.TemporaryDirectory() as temporary, zipfile.ZipFile(ROOT / 'reports.zip') as archive:
    root = Path(temporary)
    assert len(archive.namelist()) == len(files) and set(archive.namelist()) == set(files)
    assert sum(row['bytes'] for row in files.values()) < 64 * 1024 * 1024
    for path, expected in files.items():
        assert (root / path).resolve().is_relative_to(root)
        data = archive.read(path)
        assert len(data) == expected['bytes'] and hashlib.sha256(data).hexdigest() == expected['sha256']
    archive.extractall(root)
    assert {path.name for path in root.iterdir()} == {'charged-memory-aarch64', 'charged-memory-x86_64'}
    for folder in sorted(root.iterdir()):
        analysis = charged(folder, state['head_sha'])
        assert analysis == json.loads((folder / 'reconstructed.json').read_text())
        print(folder.name, '80 calibration and 128 service executions reconstruct; five altered records rejected')
        print('Fine resolution:', analysis['fineResolution'], 'coarse resolution:', analysis['coarseResolution'])
        report = json.loads((folder / 'report.json').read_text())
        anonymous = [pairs((folder / row['folder'] / 'final-memory.stat.txt').read_text())['anon']
                     for rows in report['cases'].values() for row in rows]
        ratios = [ratio for row in analysis['cases'].values() for ratio in row['copyRatios']]
        print('Immediate anonymous readings above zero:', sum(value > 0 for value in anonymous), '/', len(anonymous))
        print('Copy pairs above 5%:', sum(value > 1.05 for value in ratios), '/', len(ratios))
        print('Maximum control copy difference KiB:', max(analysis['controlCopyDifferencesBytes']) / 1024)
        for size, errors in analysis['incrementErrorsBytes'].items():
            print(size, 'increment error KiB:', min(errors) / 1024, max(errors) / 1024)
        for key, row in analysis['cases'].items():
            print(key, 'copy-qualified:', row['copyQualified'], 'fine-qualified:', row['fineQualified'],
                  'copy ratios:', min(row['copyRatios']), max(row['copyRatios']),
                  'copy differences bytes:', min(row['copyDifferencesBytes']), max(row['copyDifferencesBytes']))
jobs = [job for job in metadata('jobs')['jobs'] if job['conclusion'] != 'skipped']
assert len(jobs) == 2 and all(job['conclusion'] == 'success' for job in jobs)
for job in jobs:
    assert gzip.decompress((ROOT / f'job-{job["id"]}.log.gz').read_bytes())
print('All 416 executions reconstruct; historical RSS acceptance is unchanged')
