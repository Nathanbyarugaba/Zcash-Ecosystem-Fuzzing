#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${LIGHTWALLETD_ROOT:-}" || ! -d "${LIGHTWALLETD_ROOT}" ]]; then
    echo "set LIGHTWALLETD_ROOT to a lightwalletd checkout" >&2
    exit 2
fi

if [[ $# -lt 1 ]]; then
    echo "usage: LIGHTWALLETD_ROOT=/path/to/lightwalletd $0 <fuzz-target> [go test flags]" >&2
    echo "targets: FuzzLightwalletdProtobuf FuzzLightwalletdBlockParser" >&2
    exit 2
fi

target=$1
shift
case "${target}" in
    FuzzLightwalletdProtobuf|FuzzLightwalletdBlockParser) ;;
    *)
        echo "unknown lightwalletd fuzz target: ${target}" >&2
        exit 2
        ;;
esac

adapter_root=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/zfuzz-lightwalletd.XXXXXX")
trap 'rm -rf "${work_dir}"' EXIT

sed "s|__LIGHTWALLETD_ROOT__|${LIGHTWALLETD_ROOT}|g" \
    "${adapter_root}/go.mod.in" > "${work_dir}/go.mod"
cp "${LIGHTWALLETD_ROOT}/go.sum" "${work_dir}/go.sum"
cp "${adapter_root}/lightwalletd_fuzz_test.go" "${work_dir}/"

cd "${work_dir}"
go mod tidy
if [[ $# -eq 0 ]]; then
    set -- -fuzztime=10s
fi
go test -fuzz="${target}" "$@" .
