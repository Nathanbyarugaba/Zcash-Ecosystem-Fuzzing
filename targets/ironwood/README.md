# Ironwood and consensus transitions

Ironwood is a protocol-era and formal-verification concern, not only a single
codec target. The important state space includes versioned transactions,
separate Orchard/Ironwood pool state, value-pool deltas, activation heights,
cross-implementation behavior, and a scoped Rust↔Lean correspondence boundary.

Primary references:

- [Zcash ZIP repository](https://github.com/zcash/zips)
- [ZIP 229: Version 6 Transaction Format](https://github.com/zcash/zips/blob/main/zips/zip-0229.md)
- [ZIP 259: NU7](https://github.com/zcash/zips/blob/main/zips/zip-0259.md)
- [Zcash protocol specification](https://zips.z.cash/protocol/protocol.pdf)
- [Ironwood formal-verification overview](https://zcash.github.io/ironwood/formal-verification.html)
- [Ironwood source map](https://zcash.github.io/ironwood/formal-verification/source-map.html)
- [Ironwood build and CI checks](https://zcash.github.io/ironwood/formal-verification/ci-checks.html)

## What Ironwood contributes

The [Ironwood repository](https://github.com/zcash/ironwood) is a Lean 4
formalization over Mathlib. It includes:

- a Halo 2 verifier model and reduction-style soundness arguments;
- a Lean port of the Orchard Action circuit, including the post-NU6.3
  cross-address constraint;
- modeled ledger security properties such as binding-signature balance,
  key-binding, nullifier, value, and integrity properties;
- an explicit trust/axiom census and endpoint coverage checks;
- Rust↔Lean proof-byte, transcript, verifier-fingerprint, and fixture
  provenance checks.

It is not a complete executable node, a full transaction validator, or a proof
that all Rust code refines the model. Use it as a scoped formal oracle and
provenance source. Keep the Rust implementation under test and report the
compared layer explicitly.

## Protocol facts that become fuzz invariants

ZIP 229 defines v6 as v5-compatible transaction structure plus a separate
Ironwood component. Orchard and Ironwood reuse the Orchard Action shape but have
separate pools, anchors, trees, nullifiers, balances, proof bundles, and
signatures. The harness must therefore test both shared encoding and separate
state domains.

High-value properties include:

- action-count, conditional-field, proof-length, truncation, and reserved-bit
  boundaries for empty, one-action, and multi-action Orchard/Ironwood bundles;
- distinct empty-component and nonempty-component hash personalizations;
- changing an anchor without changing other fields must exercise the v6 txid
  versus authorization-digest distinction;
- the bundle-level `enableCrossAddress` flag must map correctly to the
  circuit-level `disableCrossAddress` public input;
- same expanded receiver (`gd`, `pkd`) behavior must be tested separately from
  transaction-level Orchard value-balance rules;
- Ironwood note plaintexts use the ZIP 2005 `0x03` format and must remain
  distinct from Orchard-pool output encoding;
- cumulative pool balances, total supply, coinbase, and overflow behavior need
  short synthetic chain scenarios, not only isolated transaction fuzzing.

## Formal-oracle target shape

The Rust implementation is the system under test. A formal-oracle adapter may:

1. generate or mutate public proof bytes, transcripts, public inputs, flags,
   anchors, or pool components;
2. run the Rust parser/verifier/circuit-facing API;
3. run the matching Lean target or compare against a pinned public fixture;
4. normalize the result by layer: encoding, transcript, verifier, circuit,
   ledger, or deployment/refinement;
5. emit the Lean commit, Lean toolchain, Lake manifest digest, fixture digest,
   protocol context, and compared public data in the artifact envelope.

Do not place secret witnesses, wallet seeds, proving keys, or signing material
in a corpus. A Lean success is evidence about the named formal boundary, not a
claim that the entire node is correct.

## Planned scenario shape

Generate a short synthetic chain around an activation boundary, then vary one
typed field or transition action at a time. Run the same serialized block or
transaction through supported implementations and compare normalized
acceptance, identity, and state-transition digests.

The harness must model expected version differences explicitly. A mismatch is
interesting only after the scenario records the network, activation height,
protocol revision, and implementation revisions.
