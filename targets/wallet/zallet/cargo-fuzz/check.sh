#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${ZALLET_ROOT:-}" || ! -d "${ZALLET_ROOT}" ]]; then
    echo "set ZALLET_ROOT to a Zallet checkout" >&2
    exit 2
fi

adapter_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/zfuzz-zallet-check.XXXXXX")
trap 'rm -rf "${work_dir}"' EXIT

{
    printf '%s\n' '[workspace]' 'members = ["fuzz"]' 'resolver = "2"'
    sed -n '/^\[patch\.crates-io\]/,$p' "${ZALLET_ROOT}/Cargo.toml"
} > "${work_dir}/Cargo.toml"
cp "${ZALLET_ROOT}/Cargo.lock" "${work_dir}/Cargo.lock"

mkdir -p "${work_dir}/fuzz/fuzz_targets"
sed "s|__ZALLET_ROOT__|${ZALLET_ROOT}|g" \
    "${adapter_root}/Cargo.toml.in" > "${work_dir}/fuzz/Cargo.toml"
cp "${adapter_root}/fuzz_targets/"*.rs "${work_dir}/fuzz/fuzz_targets/"

cd "${work_dir}"
cargo +nightly check --all-targets
