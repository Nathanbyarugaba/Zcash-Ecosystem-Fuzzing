# Upstream Zebra fuzz adapter

This directory is an execution adapter, not a second Zebra fuzz crate. The
source of truth remains `ZcashFoundation/zebra/zebra-fuzz/fuzz`: its harnesses,
dictionaries, root workspace, root `Cargo.lock`, profiles, and `generate_v6_seeds`
helper are used directly.

## Run an upstream target

```sh
ZEBRA_ROOT=/path/to/zebra \
  targets/zebra/cargo-fuzz/run.sh v6_transaction_semantic_fuzz -runs=1000
```

The wrapper executes the upstream-recommended workflow:

```sh
cd /path/to/zebra
cargo +nightly fuzz run --fuzz-dir zebra-fuzz/fuzz <target> -- -runs=1000
```

Use `build.sh` for an instrumented build, `check.sh` for the locked stable
workspace check, and `generate-v6-seeds.sh` for the upstream structural v6 seed
generator. `ZEBRA_ROOT` must be pinned to the revision recorded in the scenario
artifact.

## Import the official seed corpora

The binary corpora are intentionally not copied into this repository. Clone
the external corpus repository, verify it, and import one target at a time:

```sh
ZEBRA_ROOT=/path/to/zebra \
ZEBRA_FUZZ_CORPORA_ROOT=/path/to/zebra-fuzz-corpora \
  targets/zebra/cargo-fuzz/sync-seed-corpus.sh v6_transaction_fuzz
```

The import refuses to overwrite an evolving local corpus unless `--replace` is
explicit. It also fails if the selected corpus archive and Zebra revision do
not contain the same target. The upstream corpus audit remains authoritative
for checksum, public-provenance, secret-scanning, and zip-bomb checks.

At the current public revisions, the corpus repository's audit manifest and the
Zebra main fuzz manifest should be checked together: the corpus audit lists
`script_flag_matrix_fuzz`, while the current Zebra manifest may not yet expose
that binary. This is an intentional drift signal, not a reason to silently
skip a seed archive.
