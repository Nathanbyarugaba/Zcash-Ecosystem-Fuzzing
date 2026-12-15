# librustzcash PQ adapter

This independent `cargo-fuzz` package targets public Bonsai, transaction, PCZT,
key-derivation, and wallet SQLite APIs in librustzcash. It is deliberately kept
outside the upstream workspace so the fuzzing repository can pin and compare
checkouts without changing upstream code.

The adapter currently contains six lanes:

- `bonsai_codecs`: strict Bonsai sizes, body construction, commitments, and
  bounded verification inputs;
- `zip248_v7_envelope`: lossless ZIP 248/V7 byte-layer parsing and the typed
  validation boundary;
- `transparent_authorization`: generated single-key body, commitment, and
  input-script invariants;
- `zip333_key_derivation`: ZIP 333 and ZIP 48 registered-path round trips plus
  deterministic seed-to-public-key derivation in regular mode;
- `pczt_key_request`: Creator/Updater request construction, serialization,
  parsing, unanswered-request semantics, and arbitrary-PCZT rejection.
- `wallet_persistence`: deterministic in-memory SQLite initialization,
  idempotent migration, and empty-wallet snapshot invariants.

Every lane uses synthetic deterministic inputs, explicit bounds, and public
APIs only. Secret seeds are held in memory and are never printed or placed in
corpora. The wallet lane deliberately does not claim crash-injected file restart
or PQ recovery coverage yet. High-volume Bonsai key generation is reserved for a separate long
campaign because its larger tree is intentionally not a per-input operation.

## Run

```sh
cd /Users/nathanbyarugaba/Zcash-Ecosystem-Fuzzing
LIBRUSTZCASH_ROOT=/Users/nathanbyarugaba/Documents/librustzcash-main \
  targets/pqzcash/librustzcash/run.sh bonsai_codecs -runs=1000
```

Run `check.sh` for a compile-only check of every target. The runner starts from
the supplied librustzcash root lockfile and allows Cargo to add the adapter-only
fuzz dependencies, while all protocol crates remain path dependencies to the
same checkout. The upstream librustzcash contribution instructions govern
changes proposed to that project; this adapter does not edit its checkout or
prepare a PR.
