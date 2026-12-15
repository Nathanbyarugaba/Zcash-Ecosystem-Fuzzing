#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${ZEBRA_ROOT:-}" || ! -d "${ZEBRA_ROOT}" ]]; then
    echo "set ZEBRA_ROOT to a Zebra checkout" >&2
    exit 2
fi

target="${1:-}"
if [[ -z "${target}" ]]; then
    echo "usage: ZEBRA_ROOT=/path/to/zebra $0 <target> [libFuzzer options]" >&2
    echo "available upstream targets:" >&2
    (cd "${ZEBRA_ROOT}" && cargo +nightly fuzz list --fuzz-dir zebra-fuzz/fuzz)
    exit 2
fi
shift

if [[ "${target}" == "generate_v6_seeds" ]]; then
    echo "generate_v6_seeds is a helper binary, not a libFuzzer target" >&2
    echo "use targets/zebra/cargo-fuzz/generate-v6-seeds.sh instead" >&2
    exit 2
fi

cd "${ZEBRA_ROOT}"
available_targets="$(cargo +nightly fuzz list --fuzz-dir zebra-fuzz/fuzz)"
if ! printf '%s\n' "${available_targets}" | grep -Fxq "${target}"; then
    echo "unknown Zebra fuzz target: ${target}" >&2
    printf '%s\n' "${available_targets}" >&2
    exit 2
fi

# This is the upstream-recommended invocation. It keeps zebra-fuzz/fuzz as a
# workspace member and therefore uses Zebra's root Cargo.lock and profiles.
exec cargo +nightly fuzz run --fuzz-dir zebra-fuzz/fuzz "${target}" -- "$@"
