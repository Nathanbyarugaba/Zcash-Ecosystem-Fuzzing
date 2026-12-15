# Zebra adapter

Zebra already maintains a substantial Rust fuzz crate. The initial integration
should reference that crate, its upstream seed-corpus repository, and its own
toolchain rather than duplicating source here.

Authoritative references:

- [Zebra repository](https://github.com/ZcashFoundation/zebra)
- [upstream `zebra-fuzz` README](https://github.com/ZcashFoundation/zebra/tree/main/zebra-fuzz)
- [Zebra fuzz corpora](https://github.com/ZcashFoundation/zebra-fuzz-corpora)

The local checkout inspected for this scaffold documents targets for P2P
framing, blocks, serial/parallel decode, scripts, addresses, note-commitment
trees, RPC envelopes, Equihash, v6 transactions, and Ironwood value-balance
codecs. The registry preserves those names as stable ecosystem IDs.

## Adapter rules

- pin a Zebra commit and root lockfile for each campaign;
- use public APIs whenever possible;
- keep the `fuzzing` feature test-only and upstream-owned;
- import only public, checksummed seed archives;
- record the network and upgrade height for consensus observations;
- preserve Zebra’s distinction between expected parser errors and bugs.

## First runnable adapter

`cargo-fuzz/` runs Zebra's upstream fuzz crate directly. It does not copy the
harnesses or create a second Cargo workspace:

```sh
ZEBRA_ROOT=/path/to/zebra \
  targets/zebra/cargo-fuzz/run.sh v6_transaction_semantic_fuzz -runs=1000
```

The adapter uses Zebra's root lockfile, workspace profiles, target-specific
dictionaries, external seed corpora, and `generate_v6_seeds`. See
[`targets/zebra/cargo-fuzz`](cargo-fuzz/README.md) for corpus import and locked
workspace checks.

Custom code belongs in [`ecosystem/`](ecosystem/README.md) only when it adds a
cross-implementation or ecosystem-level oracle. The old duplicate Ironwood
transaction wrapper was removed from the primary target set.
