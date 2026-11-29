#!/usr/bin/env python3
"""Verify native identities and reconstruct the frozen count-lookup census."""
import argparse
import json
from pathlib import Path

from reference_count_audit import audit

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--input', type=Path, required=True)
parser.add_argument('--source', required=True)
parser.add_argument('--arch', choices=('aarch64', 'x86_64'), required=True)
args = parser.parse_args()
print(json.dumps(audit(args.input, args.source, args.arch), indent=2))
