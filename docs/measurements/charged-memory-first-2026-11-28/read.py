"""Reconstruct the first calibration and preserve its unsettled-counter failures."""
import gzip
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parents[2] / 'scripts'))

from resource_value_review import charged_preparation


def metadata(name):
    return json.loads(gzip.decompress((ROOT / (name + '.json.gz')).read_bytes()))


state = metadata('run')
assert state['id'] == 46188672686 and state['status'] == 'completed' and state['conclusion'] == 'failure'
assert state['head_sha'] == '75dd4688c6cb7c79f85d9013fc472e7d701c1bff'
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
        result = charged_preparation(folder, state['head_sha'])
        assert result == json.loads((folder / 'reconstructed.json').read_text())
        failure = result['incompleteService']
        print(folder.name, '80 original calibration executions and the partial service reconstruct')
        print('Unsettled observation:', failure['folder'], 'anonymous bytes:', failure['result']['finalStat']['anon'])
        print('Original fine calibration:', result['fineResolution'], 'coarse:', result['coarseResolution'])
jobs = [job for job in metadata('jobs')['jobs'] if job['conclusion'] != 'skipped']
assert len(jobs) == 2 and all(job['conclusion'] == 'failure' for job in jobs)
for job in jobs:
    assert gzip.decompress((ROOT / f'job-{job["id"]}.log.gz').read_bytes())
print('Both original release-counter failures remain failures; no service batch completed')
