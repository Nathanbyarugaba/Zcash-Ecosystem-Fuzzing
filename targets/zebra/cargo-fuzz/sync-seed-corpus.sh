#!/usr/bin/env bash
set -euo pipefail

replace=0
if [[ "${1:-}" == "--replace" ]]; then
    replace=1
    shift
fi

if [[ -z "${ZEBRA_ROOT:-}" || ! -d "${ZEBRA_ROOT}" ]]; then
    echo "set ZEBRA_ROOT to a Zebra checkout" >&2
    exit 2
fi
if [[ -z "${ZEBRA_FUZZ_CORPORA_ROOT:-}" || ! -d "${ZEBRA_FUZZ_CORPORA_ROOT}" ]]; then
    echo "set ZEBRA_FUZZ_CORPORA_ROOT to a zebra-fuzz-corpora checkout" >&2
    exit 2
fi

target="${1:-}"
if [[ -z "${target}" || $# -gt 1 ]]; then
    echo "usage: $0 [--replace] <upstream-target>" >&2
    exit 2
fi

archive="${ZEBRA_FUZZ_CORPORA_ROOT}/seeds/${target}_seed_corpus.zip"
if [[ ! -f "${archive}" ]]; then
    echo "missing corpus archive: ${archive}" >&2
    exit 2
fi

# Verify all archives before importing any one of them. The upstream audit
# checks checksums, zip-bomb ratios, executable content, secrets, local paths,
# and public-chain provenance.
bash "${ZEBRA_FUZZ_CORPORA_ROOT}/verify.sh"

cd "${ZEBRA_ROOT}"
available_targets="$(cargo +nightly fuzz list --fuzz-dir zebra-fuzz/fuzz)"
if ! printf '%s\n' "${available_targets}" | grep -Fxq "${target}"; then
    echo "corpus/upstream drift: ${target} is not in this Zebra checkout" >&2
    echo "the corpus repository and Zebra revision must be pinned together" >&2
    exit 1
fi

corpus_dir="${ZEBRA_ROOT}/zebra-fuzz/fuzz/corpus/${target}"
if [[ -d "${corpus_dir}" && -n "$(find "${corpus_dir}" -type f -print -quit)" && "${replace}" -ne 1 ]]; then
    echo "refusing to overwrite an existing evolving corpus: ${corpus_dir}" >&2
    echo "pass --replace only when intentionally refreshing it" >&2
    exit 2
fi

mkdir -p "${corpus_dir}"
unzip -o "${archive}" -d "${corpus_dir}"
echo "imported ${target} seed corpus into ${corpus_dir}"
