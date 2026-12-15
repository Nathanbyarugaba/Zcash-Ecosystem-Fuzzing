#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${ZEBRA_ROOT:-}" || ! -d "${ZEBRA_ROOT}" ]]; then
    echo "set ZEBRA_ROOT to a Zebra checkout" >&2
    exit 2
fi

cd "${ZEBRA_ROOT}"
if [[ $# -gt 0 ]]; then
    exec cargo +nightly fuzz build --fuzz-dir zebra-fuzz/fuzz "$1"
fi
exec cargo +nightly fuzz build --fuzz-dir zebra-fuzz/fuzz
