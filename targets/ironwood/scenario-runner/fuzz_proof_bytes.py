#!/usr/bin/env python3
"""Run bounded bytes through Ironwood's Lean proof-byte decoder.

This is intentionally a process-based scenario runner, not an in-process
libFuzzer target. It preserves the decoder's `StateT (List UInt8) Option`
result and reports whether the input was consumed exactly, consumed partially,
or rejected.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import tempfile
from pathlib import Path


FIXTURES = {
    "single-action": (
        "Zcash.Snark.Fixtures.SingleAction.Random.Fixture",
        "Zcash.Snark.FixtureRandom",
    ),
    "multi-action": (
        "Zcash.Snark.Fixtures.MultiAction.Random.Fixture",
        "Zcash.Snark.FixtureRandom2",
    ),
}


def lean_source(fixture: str, values: bytes) -> str:
    module, namespace = FIXTURES[fixture]
    literal = ", ".join(f"0x{byte:02x}" for byte in values)
    return f'''import {module}
import Zcash.Snark.Verifier.ProofBytes

namespace {namespace}

open Zcash.Snark

def fuzzInput : List UInt8 := [{literal}]

def fuzzResult : String :=
  match (readProof? shape).run fuzzInput with
  | some (_, []) => "accepted-exact"
  | some (_, rest) => s!"accepted-with-rest:{{rest.length}}"
  | none => "rejected"

#eval fuzzResult

end {namespace}
'''


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ironwood-root", type=Path, required=True)
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--fixture", choices=sorted(FIXTURES), default="single-action")
    parser.add_argument("--max-bytes", type=int, default=32 * 1024)
    parser.add_argument("--timeout-seconds", type=float, default=45.0)
    parser.add_argument(
        "--prepare",
        action="store_true",
        help="build the pinned FixtureCheck Lake target before running the input",
    )
    parser.add_argument("--prepare-timeout-seconds", type=float, default=900.0)
    args = parser.parse_args()

    ironwood_root = args.ironwood_root.resolve()
    if not (ironwood_root / "lakefile.toml").is_file():
        print("ironwood root does not contain lakefile.toml", file=sys.stderr)
        return 2

    if args.prepare:
        try:
            preparation = subprocess.run(
                ["lake", "build", "FixtureCheck"],
                cwd=ironwood_root,
                timeout=args.prepare_timeout_seconds,
                check=False,
            )
        except subprocess.TimeoutExpired:
            print("preparation timed out", file=sys.stderr)
            return 124
        if preparation.returncode != 0:
            return preparation.returncode

    values = args.input.read_bytes()
    if len(values) > args.max_bytes:
        print(
            f"input too large: {len(values)} > configured limit {args.max_bytes}",
            file=sys.stderr,
        )
        return 2

    with tempfile.TemporaryDirectory(prefix="zfuzz-ironwood-") as temp_dir:
        module_path = Path(temp_dir) / "FuzzInput.lean"
        module_path.write_text(
            lean_source(args.fixture, values), encoding="utf-8"
        )
        try:
            result = subprocess.run(
                ["lake", "env", "lean", str(module_path)],
                cwd=ironwood_root,
                capture_output=True,
                text=True,
                timeout=args.timeout_seconds,
                check=False,
            )
        except subprocess.TimeoutExpired:
            print("TimedOut", file=sys.stderr)
            return 124

    output = f"{result.stdout}\n{result.stderr}"
    if "accepted-exact" in output:
        print("Accepted(consumed-exact)")
    elif "accepted-with-rest:" in output:
        print("Accepted(consumed-partially)")
    elif "rejected" in output:
        print("Rejected(decoder)")
    else:
        print(output, file=sys.stderr)
        return result.returncode or 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
