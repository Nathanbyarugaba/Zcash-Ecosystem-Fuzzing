#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${ZEBRA_ROOT:-}" || ! -d "${ZEBRA_ROOT}" ]]; then
    echo "set ZEBRA_ROOT to a Zebra checkout" >&2
    exit 2
fi

cd "${ZEBRA_ROOT}"
cargo check --locked -p zebra-fuzz-targets --all-targets
