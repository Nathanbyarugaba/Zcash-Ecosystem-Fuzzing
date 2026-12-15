#!/usr/bin/env python3
"""Validate the target registry with only the Python standard library.

This intentionally performs the small, stable subset of JSON Schema needed by
the repository bootstrap. A future service can validate the same document with
a full JSON Schema implementation without changing the registry format.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
REGISTRY = ROOT / "manifests" / "targets.json"
CAMPAIGNS = ROOT / "campaigns"

REQUIRED = {
    "id", "title", "domain", "status", "tier", "language", "upstream",
    "adapter", "input", "engine", "sanitizers", "oracle", "corpus",
    "privacy", "owner",
}
DOMAINS = {"zebra", "zcashd", "ironwood", "wallet", "frost", "pqzcash"}
STATUSES = {"upstream", "adapter", "planned", "blocked"}
MATURITIES = {"implemented", "prototype", "model", "specification", "planned"}
INPUTS = {"bytes", "structured", "scenario", "differential"}
ENGINES = {"libfuzzer", "afl++", "go-fuzz", "go-native", "multi-engine", "scenario-runner"}
SANITIZERS = {"asan", "ubsan", "msan", "tsan", "rust-sanitizer", "none"}
PRIVACY = {"public-synthetic", "public-protocol", "restricted"}


def fail(message: str) -> None:
    raise ValueError(message)


def validate_target(index: int, target: object) -> None:
    if not isinstance(target, dict):
        fail(f"targets[{index}] must be an object")
    missing = REQUIRED - target.keys()
    if missing:
        fail(f"targets[{index}] missing: {', '.join(sorted(missing))}")
    if not isinstance(target["id"], str) or not target["id"]:
        fail(f"targets[{index}].id must be a non-empty string")
    if target["domain"] not in DOMAINS:
        fail(f"{target['id']}: unsupported domain {target['domain']!r}")
    if target["status"] not in STATUSES:
        fail(f"{target['id']}: unsupported status {target['status']!r}")
    if "maturity" in target and target["maturity"] not in MATURITIES:
        fail(f"{target['id']}: unsupported maturity {target['maturity']!r}")
    if target["tier"] not in range(5):
        fail(f"{target['id']}: tier must be between 0 and 4")
    if target["language"] not in {"rust", "cpp", "go", "multi"}:
        fail(f"{target['id']}: unsupported language")
    if target["input"] not in INPUTS:
        fail(f"{target['id']}: unsupported input kind")
    if target["engine"] not in ENGINES:
        fail(f"{target['id']}: unsupported engine")
    if not isinstance(target["sanitizers"], list) or not target["sanitizers"]:
        fail(f"{target['id']}: sanitizers must be a non-empty list")
    if not set(target["sanitizers"]).issubset(SANITIZERS):
        fail(f"{target['id']}: unsupported sanitizer")
    if "none" in target["sanitizers"] and len(target["sanitizers"]) > 1:
        fail(f"{target['id']}: 'none' cannot be combined with sanitizers")
    if not isinstance(target["oracle"], list) or not target["oracle"]:
        fail(f"{target['id']}: oracle must be a non-empty list")
    upstream = target["upstream"]
    if not isinstance(upstream, dict) or not upstream.get("repository") or not upstream.get("revision_policy"):
        fail(f"{target['id']}: upstream needs repository and revision_policy")
    corpus = target["corpus"]
    if not isinstance(corpus, dict) or not corpus.get("seed_source"):
        fail(f"{target['id']}: corpus needs seed_source")
    if corpus.get("provenance_required") is not True:
        fail(f"{target['id']}: corpus provenance must be required")
    if target["privacy"] not in PRIVACY:
        fail(f"{target['id']}: unsupported privacy class")
    if not isinstance(target["owner"], str) or not target["owner"]:
        fail(f"{target['id']}: owner must be non-empty")


def validate_campaign(path: Path, target_ids: set[str]) -> None:
    campaign = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(campaign, dict):
        fail(f"{path.name}: campaign must be an object")
    required = {"name", "description", "tier", "targets", "limits", "artifacts"}
    missing = required - campaign.keys()
    if missing:
        fail(f"{path.name} missing: {', '.join(sorted(missing))}")
    if not isinstance(campaign["targets"], list) or not campaign["targets"]:
        fail(f"{path.name}: targets must be a non-empty list")
    unknown = set(campaign["targets"]) - target_ids
    if unknown:
        fail(f"{path.name}: unknown target IDs: {', '.join(sorted(unknown))}")
    limits = campaign["limits"]
    if not isinstance(limits, dict) or limits.get("network") != "disabled":
        fail(f"{path.name}: campaigns must disable network access")
    if campaign["artifacts"].get("format") != "scenario-v1":
        fail(f"{path.name}: artifacts must use scenario-v1")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--explain", action="store_true", help="print a compact registry summary")
    args = parser.parse_args()

    try:
        registry = json.loads(REGISTRY.read_text(encoding="utf-8"))
        if registry.get("schema_version") != 1:
            fail("schema_version must be 1")
        targets = registry.get("targets")
        if not isinstance(targets, list) or not targets:
            fail("targets must be a non-empty list")
        seen: set[str] = set()
        for index, target in enumerate(targets):
            validate_target(index, target)
            target_id = target["id"]
            if target_id in seen:
                fail(f"duplicate target id: {target_id}")
            seen.add(target_id)
        for campaign_path in sorted(CAMPAIGNS.glob("*.json")):
            validate_campaign(campaign_path, seen)
        if args.explain:
            by_status: dict[str, int] = {}
            by_maturity: dict[str, int] = {}
            for target in targets:
                by_status[target["status"]] = by_status.get(target["status"], 0) + 1
                maturity = target.get("maturity")
                if maturity:
                    by_maturity[maturity] = by_maturity.get(maturity, 0) + 1
            print(f"validated {len(targets)} targets")
            print(f"validated {len(list(CAMPAIGNS.glob('*.json')))} campaigns")
            print("status: " + ", ".join(f"{key}={value}" for key, value in sorted(by_status.items())))
            if by_maturity:
                print("maturity: " + ", ".join(f"{key}={value}" for key, value in sorted(by_maturity.items())))
    except (OSError, json.JSONDecodeError, ValueError) as error:
        print(f"registry validation failed: {error}", file=sys.stderr)
        return 1
    print("target registry: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
