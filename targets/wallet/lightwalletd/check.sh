#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${LIGHTWALLETD_ROOT:-}" || ! -d "${LIGHTWALLETD_ROOT}" ]]; then
    echo "set LIGHTWALLETD_ROOT to a lightwalletd checkout" >&2
    exit 2
fi

adapter_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/zfuzz-lightwalletd-check.XXXXXX")
trap 'rm -rf "${work_dir}"' EXIT

sed "s|__LIGHTWALLETD_ROOT__|${LIGHTWALLETD_ROOT}|g" \
    "${adapter_root}/go.mod.in" > "${work_dir}/go.mod"
cp "${LIGHTWALLETD_ROOT}/go.sum" "${work_dir}/go.sum"
cp "${adapter_root}/lightwalletd_fuzz_test.go" "${work_dir}/"

cd "${work_dir}"
go mod tidy
go test -run '^$' .
