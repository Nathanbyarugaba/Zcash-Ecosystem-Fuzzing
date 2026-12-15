# Post-quantum Zcash targets

This lane separates two different engineering problems that are easy to
confuse:

1. **Transparent PQ spending**, where the current Rust ecosystem already has
   concrete experimental surfaces for ZIP 248/273/274/333/374 and Bonsai.
2. **Shielded quantum recoverability**, where ZIP 2005 prepares Ironwood notes
   for a future recovery protocol, but the recovery protocol and its proof
   system are not yet an adopted, production implementation.

The registry uses `status` for this repository's adapter state and `maturity`
for the evidence state upstream. A target marked `blocked` or `planned` must
not be described as deployed Zcash functionality.

## Current evidence

| Surface | Evidence status | Fuzzing implication |
| --- | --- | --- |
| [ZIP 248](https://zips.z.cash/zip-0248) v7 transaction envelope | Draft specification | Fuzz typed bundles, lengths, counts, unknown variants, value-pool deltas, and effecting/authorizing separation. |
| [ZIP 273](https://zips.z.cash/zip-0273) PQ transparent protocol | Draft specification | Fuzz PQ output/input separation, format/scheme dispatch, body commitments, script limits, and digest binding. |
| [ZIP 274](https://zips.z.cash/zip-0274) Bonsai | Draft specification | Fuzz key/signature codecs, verification rejection, profiles, signing-budget metadata, and resource bounds. |
| [ZIP 333](https://zips.z.cash/zip-0333) PQ key/address derivation | Draft specification | Fuzz path registration, network/scope separation, receiver encoding, and restoration scanning. |
| [ZIP 374](https://zips.z.cash/zip-0374) PCZT | Revision 0 Draft | Fuzz PCZT v3 round trips, role transitions, PQ input/output fields, and proprietary key exchange. |
| [ZIP 2005](https://zips.z.cash/zip-2005) Ironwood quantum recoverability | Final note-preparation change | Fuzz Ironwood note plaintext and binding boundaries; do not claim that a full recovery protocol exists. |
| [pqzcash](https://github.com/zcash/pqzcash) candidates | Research | Hinoki has a prototype; Kishu/Tanuki are models or experiments; no adoption decision has been made. |

The [pqzcash book](https://zcash.github.io/pqzcash/) explicitly says that its
formal-verification section is a plan and that no proof has been written yet.
Ragu/PCS is a comparison framework with a pre-quantum commitment baseline;
Zoodles is a proposed shielded protocol design. Neither is a consensus
implementation.

## What is already visible in the Rust stack

The current `librustzcash` tree supplied for adapter development contains
concrete transparent-PQ seams, including:

- `zcash_transparent/src/bundle/pq.rs`, `pq/bonsai.rs`, and `pq/verification.rs`;
- `zcash_keys/src/keys/transparent/pq/`, including ZIP 333 and ZIP 48 paths;
- `components/zcash_address/src/kind/unified/pq.rs`;
- `pczt/src/pq_key_request.rs` and PQ signature-status handling;
- v7 / ZIP 248 transaction and PCZT tests and public vectors in
  `zcash_primitives`;
- PQ transparent wallet persistence and schema migrations in
  `zcash_client_sqlite`.

These are implementation surfaces, not proof that the corresponding draft ZIPs
are deployed consensus. The workspace also has substantial proptest coverage;
the continuous-fuzzing adapter should reuse those generators and test-only
features instead of copying protocol code.

`zcash_pool_migration` is an especially useful workflow precedent: its current
Orchard-to-Ironwood engine separates planning, PCZT construction, signing, and
durable state. It is not a post-quantum shielded recovery implementation.

## Target families

| Target | Upstream seam | High-value oracle |
| --- | --- | --- |
| `pqzcash.zip248-v7-envelope` | `zcash_primitives` / `zcash_transparent` | no panic, bounded TLV decode, canonical round trip, bundle/value-delta consistency |
| `pqzcash.bonsai-codec` | `zcash_transparent/src/bundle/pq/bonsai.rs` | fixed key/signature bounds, safe invalid-signature rejection, profile and budget invariants |
| `pqzcash.transparent-authorization` | ZIP 273/274 transaction and script paths | PQ/legacy separation, body-commitment binding, digest and input-order invariants |
| `pqzcash.zip333-key-derivation` | `zcash_keys` and unified PQ address paths | network/scope/key-index separation, parse/encode stability, restore determinism |
| `pqzcash.pczt-key-request` | `pczt/src/pq_key_request.rs` | canonical origin order, path validation, request/response cardinality, bounded proprietary fields |
| `pqzcash.wallet-persistence` | `zcash_client_backend` / `zcash_client_sqlite` | schema round trip, crash-safe resume, no duplicate migration, value conservation |
| `pqzcash.ironwood-recovery-statement` | ZIP 2005 and pqzcash recovery models | key-derivation binding, note-field sensitivity, Merkle/path relation, pool-specific dispatch |
| `pqzcash.hinoki-verifier` | pqzcash plan and future Halo 2 backend | transcript, challenge, proof decoding, constraint and safe-rejection correspondence |

The last two are `blocked` until an executable implementation and pinned
specification exist. A future Kishu/Tanuki target should validate model-to-code
consistency; it must not pretend that a performance spreadsheet is a prover.

## librustzcash integration map

## Runnable librustzcash adapter

`librustzcash/` contains an independent `cargo-fuzz` package for the public
Bonsai, ZIP 248, transparent authorization, ZIP 333/ZIP 48, PCZT, and wallet
SQLite migration APIs. It exercises strict key/signature lengths, lossless V7
envelopes, PQ body commitments and scripts, registered derivation paths,
Creator/Updater key requests, and idempotent wallet initialization:

```sh
LIBRUSTZCASH_ROOT=/path/to/librustzcash \
  targets/pqzcash/librustzcash/run.sh zip248_v7_envelope -runs=1000
```

Use any target name shown in the adapter README, or run `check.sh` to compile
all of them. The adapter starts from the supplied librustzcash root lockfile,
adds only adapter dependencies, and never modifies the upstream checkout.

Use the actual checkout path in your environment. The adapter is intentionally
external to the librustzcash workspace and does not copy protocol code.

Future shielded PQ recovery would cross crate boundaries rather than live in a
single wallet crate:

- `zcash_protocol`: activation parameters, pool/format identifiers, bounded
  values, and consensus-context types;
- `zcash_primitives`: transaction versions, bundles, serialization, txids,
  signature digests, and proof/signature fields;
- `zcash_keys`: PQ recovery/spending/viewing keys, derivation, unified-address
  exposure, and key lifecycle rules;
- `pczt`: portable recovery/migration components, role separation, canonical
  combine/finalize behavior, and signer handoff;
- `zcash_client_backend` and `zcash_client_sqlite`: scanning, recovery
  planning, resumable state, key metadata, and migration persistence;
- `zcash_pool_migration`: policy/planning/state-machine patterns, with new
  protocol-specific logic only after the recovery ZIPs settle;
- Orchard, Sapling, and `zcash_note_encryption`: protocol-specific note and
  ciphertext boundaries. A future PQ shielded note format cannot be treated as
  a wallet-only extension.

Cross-crate invariants should include value conservation, transaction identity
across PCZT and final serialization, key/address consistency, activation-height
gating, durable resume without double consumption, and distinct Orchard/Sapling/
Ironwood note rules.

## Safety and corpus rules

- Use synthetic seeds, keys, notes, and deterministic test randomness only.
- Keep large PQ signatures and proofs behind explicit byte and work budgets.
- Exercise just-below, exact, and just-above limits; PQ objects are attractive
  denial-of-service inputs because they are large and hash-intensive.
- Never put wallet seeds, FROST shares, signing nonces, or private recovery
  witnesses in a public corpus or artifact.
- Record ZIP revision, scheme/format, profile, network, activation context, and
  source commits in every scenario.
- Separate parser/verifier findings from cryptographic-assumption claims:
  fuzzing can find implementation bugs and mismatches, but cannot prove lattice,
  hash, random-oracle, or quantum security.

## Primary references

- [ZIP 248](https://github.com/zcash/zips/blob/main/zips/zip-0248.rst)
- [ZIP 273](https://github.com/zcash/zips/blob/main/zips/zip-0273.md)
- [ZIP 274](https://github.com/zcash/zips/blob/main/zips/zip-0274.md)
- [ZIP 333](https://github.com/zcash/zips/blob/main/zips/zip-0333.md)
- [ZIP 374](https://github.com/zcash/zips/blob/main/zips/zip-0374.md)
- [ZIP 2005](https://github.com/zcash/zips/blob/main/zips/zip-2005.md)
- [ZIP 229 / Ironwood](https://github.com/zcash/zips/blob/main/zips/zip-0229.md)
- [pqzcash repository](https://github.com/zcash/pqzcash)
- [librustzcash](https://github.com/zcash/librustzcash)
