"""Review a text-only service collection after native artifacts were audited."""
import json

from cpu_samples import stacks
from service_cpu_audit import audit_text
from service_cpu_samples import summarize


def review(root, source):
    folder = root / 'service-cpu-evidence'
    report = json.loads((folder / 'summary.json').read_text())
    arch = report['settings']['arch']
    verification = audit_text(folder, source, arch)
    receipt = json.loads((root / 'native-audit.json').read_text())
    manifest = json.loads((folder / 'sha256.json').read_text())
    assert receipt['source'] == source and receipt['architecture'] == arch
    assert receipt['result'] == dict(cases=verification['cases'], profiles=verification['profiles'], files=len(manifest))
    profiles = {}
    for key, row in report['cases'].items():
        if 'profile' in row:
            samples = stacks((folder / key / 'user-stacks.demangled.txt').read_text())
            profiles[key] = summarize(row['profile']['attribution'], samples)
    return dict(recordingSource=source, decoderSource=source, arch=arch,
                verification=verification, nativeAuditReceipt=receipt, profiles=profiles)
