# Zallet cargo-fuzz adapter

This adapter builds an independent `cargo-fuzz` package against a supplied
[Zallet checkout](https://github.com/zcash/zallet). It uses public
`zallet-core` APIs and never edits the upstream checkout.

Targets:

- `zallet_config` fuzzes TOML configuration acceptance, unknown/malformed
  fields, canonical serialization, builder confirmation policy, and default
  accessor behavior. It generates only synthetic local-node settings.
- `zallet_network` fuzzes `regtest_nuparams` text parsing, canonical parameter
  conversion, malformed branch IDs/heights, and construction of Zallet's local
  consensus network schedule through `ConsensusSection::network`.

The adapter does not open a wallet database, generate or persist keys, start a
JSON-RPC server, contact Zebra/zcashd, or run a chain integration test. Those
boundaries require separate process-level scenarios and are intentionally not
hidden inside this in-process harness.

The runner creates a temporary workspace, then copies Zallet's root
`Cargo.lock` and `[patch.crates-io]` declarations into it. This keeps the
adapter on the same pinned librustzcash revisions as the checkout and avoids
duplicate Zcash types during compilation.

## Run

```sh
cd /Users/nathanbyarugaba/Zcash-Ecosystem-Fuzzing
ZALLET_ROOT=/Users/nathanbyarugaba/zallet \
  targets/wallet/zallet/cargo-fuzz/run.sh zallet_config -runs=1000

ZALLET_ROOT=/Users/nathanbyarugaba/zallet \
  targets/wallet/zallet/cargo-fuzz/run.sh zallet_network -runs=1000
```

Use `check.sh` for a compile-only check. The attached upstream `AGENTS.md` and
`CONTRIBUTING.md` govern contributions to Zallet; this external adapter does
not prepare an upstream PR or bypass its contribution gate.
