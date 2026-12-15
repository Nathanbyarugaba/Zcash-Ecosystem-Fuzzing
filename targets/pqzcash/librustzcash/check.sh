#!/usr/bin/env bash
set -euo pipefail

LIBRUSTZCASH_ROOT=${LIBRUSTZCASH_ROOT:-/Users/nathanbyarugaba/librustzcash}
if [[ ! -d "${LIBRUSTZCASH_ROOT}" ]]; then
    echo "LIBRUSTZCASH_ROOT does not exist: ${LIBRUSTZCASH_ROOT}" >&2
    exit 1
fi

adapter_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/zfuzz-librustzcash-check.XXXXXX")
trap 'rm -rf "${work_dir}"' EXIT

{
    printf '%s\n' '[workspace]' 'members = ["fuzz"]' 'resolver = "2"'
    if rg -q '^\[patch\.crates-io\]' "${LIBRUSTZCASH_ROOT}/Cargo.toml"; then
        sed -n '/^\[patch\.crates-io\]/,$p' "${LIBRUSTZCASH_ROOT}/Cargo.toml"
    fi
} > "${work_dir}/Cargo.toml"
cp "${LIBRUSTZCASH_ROOT}/Cargo.lock" "${work_dir}/Cargo.lock"
mkdir -p "${work_dir}/fuzz/fuzz_targets"
sed "s|__LIBRUSTZCASH_ROOT__|${LIBRUSTZCASH_ROOT}|g" \
    "${adapter_root}/Cargo.toml.in" > "${work_dir}/fuzz/Cargo.toml"
cp "${adapter_root}/fuzz_targets/"*.rs "${work_dir}/fuzz/fuzz_targets/"

cd "${work_dir}"
cargo +nightly check --all-targets
