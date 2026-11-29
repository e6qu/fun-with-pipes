#!/usr/bin/env python3
"""Summarize verified service CPU samples; percentages are not peer time ratios."""
import argparse
import json
from pathlib import Path

from cpu_samples import stacks
from service_cpu_audit import audit_replay
from service_cpu_samples import summarize


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--functions', type=Path, required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--decoder', required=True)
    parser.add_argument('--arch', choices=('aarch64', 'x86_64'), required=True)
    args = parser.parse_args()
    names = json.loads(args.functions.read_text())
    verification = audit_replay(args.input, args.source, args.decoder, args.arch, names)
    replay = json.loads((args.input/'summary.json').read_text())
    profiles = {}
    for key, profile in replay['profiles'].items():
        attribution = profile['attribution']
        samples = stacks((args.input/key/'user-stacks.demangled.txt').read_text())
        profiles[key] = summarize(attribution, samples)
    result = dict(recordingSource=args.source, decoderSource=args.decoder,
                  arch=args.arch, verification=verification, profiles=profiles)
    args.output.write_text(json.dumps(result, indent=2)+'\n')
    print(f'{args.arch}: {len(profiles)} profiles reconstructed; all periods accounted for')


if __name__ == '__main__':
    main()
