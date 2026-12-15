#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${FROST_ROOT:-}" || ! -d "${FROST_ROOT}" ]]; then
    echo "set FROST_ROOT to a FROST checkout" >&2
    exit 2
fi

adapter_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/zfuzz-frost-check.XXXXXX")
trap 'rm -rf "${work_dir}"' EXIT

cat > "${work_dir}/Cargo.toml" <<'EOF'
[workspace]
members = ["fuzz"]
resolver = "3"
EOF

mkdir -p "${work_dir}/fuzz/fuzz_targets"
mkdir -p "${work_dir}/fuzz/fuzz_data"
sed "s|__FROST_ROOT__|${FROST_ROOT}|g" \
    "${adapter_root}/Cargo.toml.in" > "${work_dir}/fuzz/Cargo.toml"
cp "${adapter_root}/fuzz_targets/"*.rs "${work_dir}/fuzz/fuzz_targets/"
cp "${FROST_ROOT}/frost-ed25519/tests/helpers/vectors.json" \
  "${work_dir}/fuzz/fuzz_data/vectors.json"

cd "${work_dir}"
cargo +nightly check --all-targets
