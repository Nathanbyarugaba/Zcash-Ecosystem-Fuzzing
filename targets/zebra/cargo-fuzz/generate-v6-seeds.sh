#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${ZEBRA_ROOT:-}" || ! -d "${ZEBRA_ROOT}" ]]; then
    echo "set ZEBRA_ROOT to a Zebra checkout" >&2
    exit 2
fi

output_dir="${1:-}"
if [[ -z "${output_dir}" || $# -ne 1 ]]; then
    echo "usage: $0 /path/to/fresh-output-directory" >&2
    exit 2
fi
if [[ -e "${output_dir}" ]]; then
    echo "refusing to reuse an existing seed output directory: ${output_dir}" >&2
    exit 2
fi

cd "${ZEBRA_ROOT}"
cargo run --locked --manifest-path zebra-fuzz/fuzz/Cargo.toml \
    --bin generate_v6_seeds -- "${output_dir}"
