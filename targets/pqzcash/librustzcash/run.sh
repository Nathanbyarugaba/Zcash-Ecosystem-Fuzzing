#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${LIBRUSTZCASH_ROOT:-}" || ! -d "${LIBRUSTZCASH_ROOT}" ]]; then
    echo "set LIBRUSTZCASH_ROOT to a librustzcash checkout" >&2
    exit 2
fi

target=bonsai_codecs
if [[ "${1:-}" != "" && "${1:-}" != -* ]]; then
    target=$1
    shift
fi
case "${target}" in
    bonsai_codecs|zip248_v7_envelope|transparent_authorization|zip333_key_derivation|pczt_key_request|wallet_persistence) ;;
    *)
        echo "unknown librustzcash fuzz target: ${target}" >&2
        exit 2
        ;;
esac

adapter_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/zfuzz-librustzcash.XXXXXX")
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
cargo +nightly fuzz run "${target}" -- "$@"
