# Research and design decisions

Research was performed against the official documentation and upstream trees
available on 2026-12-15. The long-form research provider request timed out;
the recommendations below use the completed targeted research pass, local
inspection of Zebra and the Zcash ZIP repository, and primary upstream links.
Claims about exact target availability are marked as observations and should be
rechecked by adapters at build time.

## Verified landscape

### Fuzzing infrastructure

- [OSS-Fuzz](https://google.github.io/oss-fuzz/) provides hosted, distributed
  continuous fuzzing for eligible open-source projects. Its [new project
  guide](https://google.github.io/oss-fuzz/getting-started/new-project-guide/)
  expects maintainable targets and a project-specific build integration.
- [ClusterFuzzLite](https://google.github.io/clusterfuzzlite/) is designed for
  fuzzing in a project’s own CI, including pull-request and commit workflows.
  It complements rather than replaces long-lived hosted fuzzing.
- The [Rust Fuzz Book](https://rust-fuzz.github.io/book/) documents
  `cargo-fuzz`, structured `Arbitrary` inputs, and libFuzzer workflows.
- [LLVM libFuzzer](https://llvm.org/docs/LibFuzzer.html) is an in-process,
  coverage-guided engine. Sanitizers remain necessary because coverage alone
  is not a memory-safety or semantic oracle.
- [AFL++ features](https://aflplus.plus/docs/features/) include comparison
  tracing, persistent mode, custom mutators, and multiple instrumentation
  modes. Its [fuzzing guide](https://aflplus.plus/docs/fuzzing_in_depth/)
  explains where mutation struggles, including checksums and cryptographic
  barriers.
- [AddressSanitizer](https://clang.llvm.org/docs/AddressSanitizer.html),
  [UndefinedBehaviorSanitizer](https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html),
  [MemorySanitizer](https://clang.llvm.org/docs/MemorySanitizer.html), and
  [ThreadSanitizer](https://clang.llvm.org/docs/ThreadSanitizer.html) detect
  different classes of failures and should be treated as separate campaign
  configurations.

### Zcash components and protocol authority

- [Zebra](https://github.com/ZcashFoundation/zebra) is a Rust full-node
  implementation. Its upstream `zebra-fuzz` crate is the primary in-process
  target set for this project, covering P2P codecs, block and transaction
  decoding, scripts, addresses, note-commitment trees, RPC envelopes,
  Equihash, and Ironwood value-balance codecs. The upstream README describes
  16 target files, while the current Cargo manifest exposes 15 libFuzzer
  binaries plus the `generate_v6_seeds` helper; this count must be reconciled
  against the external corpus manifest before a campaign is launched. The
  [upstream fuzz README](https://github.com/ZcashFoundation/zebra/tree/main/zebra-fuzz)
  and root lockfile are the source of truth for target names and commands.
- [Zebra fuzz corpora](https://github.com/ZcashFoundation/zebra-fuzz-corpora)
  are maintained separately from the node repository. Import only after its
  `verify.sh` passes, and fail closed if a corpus archive names a target absent
  from the pinned Zebra checkout.
- [zcashd](https://github.com/zcash/zcash) is the C++ node and uses an
  Autotools/Make-oriented build. Its `configure.ac` exposes a fuzzing build
  path and the repository has a `src/fuzzing` area. The current repository page
  reports an archived status, so the adapter must pin a known revision and
  explicitly record whether it is still supported before continuous operation.
- [librustzcash](https://github.com/zcash/librustzcash) is the primary Rust
  library workspace for address, wallet, and client-backend components. Its
  [workspace README](https://github.com/zcash/librustzcash/blob/main/README.md)
  distinguishes client-library behavior from node consensus validity.
- Relevant library entry points include
  [`zcash_address`](https://github.com/zcash/librustzcash/tree/main/components/zcash_address)
  and
  [`zcash_client_backend`](https://github.com/zcash/librustzcash/tree/main/zcash_client_backend).
- [lightwalletd](https://github.com/zcash/lightwalletd) is a Go service whose
  protobuf and gRPC definitions are a natural serialization and request-state
  fuzzing boundary. The separate
  [lightwallet-protocol](https://github.com/zcash/lightwallet-protocol)
  repository is the canonical source for those definitions, and [Go’s native
  fuzzing](https://go.dev/doc/security/fuzz/) is a useful language-native
  runner.
- [Zcash Foundation FROST](https://github.com/ZcashFoundation/frost) and
  [RFC 9591](https://www.rfc-editor.org/rfc/rfc9591.html) are the starting
  points for FROST ciphersuites, vectors, and protocol semantics. RFC 9591’s
  nonce-reuse guidance makes nonce lifecycle and crash/restart testing a
  first-class security property.
- The [Zcash ZIP repository](https://github.com/zcash/zips) and its
  [published index](https://zips.z.cash/) define protocol encodings and
  consensus requirements. The local checkout’s current protocol references
  include NU6.3/Ironwood material, including [ZIP 229](https://github.com/zcash/zips/blob/main/zips/zip-0229.md)
  and [ZIP 259](https://github.com/zcash/zips/blob/main/zips/zip-0259.md).

## Deep dive: ZIPs, Ironwood, and the formal-oracle lane

### What the supplied repositories establish

The supplied `zips-main` checkout is the protocol authority. Its local
`AGENTS.md` is contribution guidance for editing ZIPs; it is not a requirement
to change the ZIP repository for this fuzzing project. The relevant public
sources are [ZIP 229](https://zips.z.cash/zip-0229), [ZIP
2006](https://zips.z.cash/zip-2006), [ZIP
2005](https://zips.z.cash/zip-2005), [ZIP
209](https://zips.z.cash/zip-0209), and [ZIP
258](https://zips.z.cash/zip-0258).

The supplied `ironwood` checkout is a Lean 4/Mathlib formalization, not a
second node implementation. Its local README says that a successful
`lake build --wfail` re-elaborates the proofs. The project contains four
important layers:

- `Zcash/Snark/`: a model of the deployed Halo 2 verifier boundary, including
  proof bytes, transcript/challenge derivation, verifier arithmetic, and
  reduction-style soundness claims.
- `Zcash/Circuits/`: a Lean port of the Orchard Action circuit and its
  post-NU6.3 cross-address constraint, with integration and verifying-key/layout
  checks.
- `Zcash/Security/`: binding-signature, key-binding, ledger, nullifier, value,
  and related security games over a modeled ledger.
- `Zcash/TrustBoundary.lean`, fixture trust boundaries, and CI scripts: explicit
  axiom/endpoint census, fixture manifests, regeneration checks, and coverage
  checks for what the formal build actually reaches.

The formalization is valuable to this project precisely because it is scoped.
It can provide a proof-backed oracle for selected Rust boundaries, but it is
not an executable full-node consensus oracle and does not prove that every
Rust implementation, parser, state transition, or network behavior is correct.
The project documents explicit assumptions around deployed-code refinement,
captured fixtures, random-oracle models, compiler/native execution, and
one-off layout provenance. A successful Lean build must therefore be recorded
as evidence for a named boundary, not summarized as “Lean verified Zcash.”

### Protocol invariants that change the fuzzing design

ZIP 229 makes v6 structurally more than “v5 plus one field”:

- Orchard and Ironwood are separate pools with separate action bundles,
  anchors, note-commitment trees, nullifier sets, value balances, proof bundles,
  authorizing signatures, and binding signatures.
- Ironwood Actions reuse the Orchard Action encoding, but Ironwood hash nodes
  use distinct personalizations. Empty Ironwood component digests must remain
  domain-separated from empty Orchard digests.
- Bundle fields are conditional on action counts. Proof lengths are derived
  from the action count, so fuzzers need count/length/truncation matrices rather
  than only random byte mutation.
- Version 6 changes anchor treatment: anchors are authorizing data, so txid
  behavior and authorization-digest behavior must be tested as different
  metamorphic properties.
- Flags have enabled bits and reserved bits. The bundle-level
  `enableCrossAddress` flag and the circuit-level `disableCrossAddress` public
  input are related by negation; the harness must test the mapping explicitly.
- ZIP 2006’s restriction is circuit-level for the expanded receiver relation,
  while the Orchard value-balance restriction is transaction-level. They must
  not be collapsed into one oracle.
- ZIP 209 makes pool balances and total supply cumulative chain properties.
  A single transaction parser target cannot prove them; use short synthetic
  chain scenarios with overflow-safe cumulative accounting.
- ZIP 2005 gives Ironwood note plaintexts the quantum-recoverable format with
  lead byte `0x03`; Orchard-pool output notes must not be silently treated as
  Ironwood notes.
- Network, activation height, transaction version, consensus branch, circuit
  version, and pool are part of the test identity. The same bytes can have
  different validity at different protocol contexts.

### New target families for this project

The registry now includes these planned Ironwood-specific families:

| Target | What it exercises | Oracle |
| --- | --- | --- |
| `ironwood.v6-boundaries` | Conditional fields, proof lengths, reserved bits, empty/nonempty pools | Structural and activation-context invariants |
| `ironwood.digest-separation` | txid/auth digest behavior, pool personalizations, anchor mutation | Anchor independence/dependence and domain separation |
| `ironwood.cross-address` | Bundle flag, circuit public input, expanded receiver equality, key version | Rust/circuit acceptance and safe rejection |
| `ironwood.note-plaintext` | `0x03` note format, field-sensitive `pre_rcm`, canonical decoding | Pool-specific encoding and round-trip properties |
| `ironwood.lean-fixture-boundary` | Rust verifier, Lean model, transcript, proof bytes, and fixture captures | Layered Rust↔Lean differential evidence |

### How Ironwood influences the platform architecture

1. **The registry needs protocol and model pins.** A result records ZIP
   revisions, network/activation context, Rust commits, the Ironwood commit,
   `lean-toolchain`, `lake-manifest.json`, and fixture-manifest digests.
2. **Oracles become layered.** Classify mismatches as encoding, transcript,
   verifier, circuit, ledger, or deployment/refinement failures instead of
   reporting every disagreement as consensus divergence.
3. **Fixtures are first-class corpus inputs.** Public Ironwood captures are
   seed material and regression evidence with provenance, not arbitrary corpus
   bytes. Regeneratable captures and hash-pinned one-off layout dumps must have
   different provenance classes.
4. **Formal checks run on a slower lane.** Rust parser and semantic fuzzing can
   run in PR CI; Lean `lake build --wfail` plus fixture/census checks belong in
   scheduled or release-gated jobs unless a small oracle is isolated.
5. **Fuzzing targets the correspondence boundary.** The highest-value tests
   mutate public proof bytes, transcripts, public inputs, flags, anchors, and
   pool components, then compare the Rust observation to the scoped Lean model
   or committed fixture—not secret witness values.

### Formal-oracle contract

For every Rust↔Lean comparison, the artifact must state:

- the exact Lean and Rust revisions and build commands;
- protocol/network/activation and circuit/key identity;
- whether the oracle is regenerated, fixture-backed, or theorem-backed;
- the trust-boundary and fixture-manifest digests;
- the compared layer and normalization version;
- public input, proof bytes, transcript bytes/challenges where available;
- why the observation is in scope for the formal model.

This prevents a common failure mode: treating a proof of a mathematical model
as if it were a complete executable implementation oracle.

## Deep dive: post-quantum Zcash and librustzcash

The supplied `pqzcash` checkout and the current ZIP sources establish two
separate PQ workstreams. They should share the fuzzing platform, but they must
not share an evidence label.

### 1. Protocol and research status

The relevant ZIPs are currently drafts except where noted:

| Source | What it does | Evidence status |
| --- | --- | --- |
| [ZIP 248](https://zips.z.cash/zip-0248) | Extensible v7 transaction envelope with typed, length-delimited bundles and value-pool deltas | Draft |
| [ZIP 273](https://zips.z.cash/zip-0273) | PQ transparent outputs, inputs, body commitments, scripts, and Bonsai integration | Draft |
| [ZIP 274](https://zips.z.cash/zip-0274) | Bonsai stateless hash-based signature design, profiles, sizes, and signing budgets | Draft |
| [ZIP 333](https://zips.z.cash/zip-0333) | PQ transparent key/address derivation, receiver scanning, and wallet restoration | Draft |
| [ZIP 374](https://zips.z.cash/zip-0374) | PCZT v3 support for v7 and PQ transparent inputs/outputs | Revision 0 Draft |
| [ZIP 2005](https://zips.z.cash/zip-2005) | Ironwood note construction for future quantum recovery | Final, but recovery protocol left open |

ZIP 2005 is the most important status distinction. It changes Ironwood note
construction so a future Recovery Protocol can establish ownership without
depending on discrete-log security. It does not itself define that protocol in
full, does not make Zcash quantum-secure, and does not make Sprout, Sapling, or
Orchard funds recoverable after those protocols are disabled. ZIP 229's
Ironwood pool uses the ZIP 2005 note-plaintext change, but reuses the Orchard
Action encoding and Halo 2 proof system; that is quantum recoverability
preparation, not a post-quantum shielded proof system.

The supplied [pqzcash repository](https://github.com/zcash/pqzcash) is a
research clearinghouse and explicitly says that community consensus has not
selected any described design. Its evidence is heterogeneous:

- **Hinoki** has a measured experimental prototype for Halo 2 circuits and
  still needs soundness analysis.
- **Kishu** is a lattice-based design with modeled arithmetization and
  performance; the repository does not present a production prover.
- **Tanuki** is primarily a model/estimate combining design components, with
  an experimental implementation discussed separately; it is not a selected
  consensus system.
- **Ragu/PCS** is a proof-carrying-data framework and comparison baseline; the
  documented Pedersen/IPA commitment is pre-quantum and its hiding argument is
  called out for further analysis.
- **Zoodles** is a proposed future shielded protocol design, not deployed
  consensus code.
- The Lean formal-verification chapter says no proof has been written yet and
  presents a plan for the Hinoki verifier, recovery circuits, and ledger
  security. The plan is useful for a future formal-oracle adapter, not an
  executable oracle today.

### 2. What the supplied librustzcash tree changes

The local `librustzcash-main` tree is more PQ-aware than a generic crate map.
It already exposes transparent-PQ implementation seams, including:

- `zcash_transparent` PQ bundles, Bonsai codecs, and verification;
- `zcash_keys` transparent PQ derivation, ZIP 333 paths, and ZIP 48 threshold
  key paths;
- unified-address PQ receiver support in `zcash_address`;
- PCZT PQ key request/response handling, with a documented authenticated
  signer-channel requirement;
- v7/ZIP 248 transaction and PCZT tests/vectors;
- PQ transparent wallet tables and migrations in `zcash_client_sqlite`.

This is a concrete adapter opportunity, but the local tree should be pinned by
commit and build features before any target is marked `adapter`. Its existing
proptest strategies and test-only feature gates are valuable generator assets.
The continuous-fuzzing repository should wrap those APIs rather than fork
cryptography or maintain a parallel transaction implementation.

The current crate responsibilities imply this integration order for future
shielded PQ recovery:

| Layer | Likely responsibility | Fuzz boundary |
| --- | --- | --- |
| `zcash_protocol` | activation, pool/format identifiers, bounded values, consensus context | type bounds, branch/height gating, unsupported identifiers |
| `zcash_primitives` | transaction versions, bundles, txids, digests, proof/signature fields | serialization, canonicality, digest binding, value accounting |
| `zcash_keys` | PQ spending/viewing/recovery keys, derivation, unified address exposure | path registration, domain separation, key/address consistency |
| `pczt` | portable role-separated construction and signer handoff | round trips, combine/finalize, unknown fields, authorization preservation |
| `zcash_client_backend` | scan, plan, construct, schedule, and resume recovery/migration | state-machine safety and failed-operation rollback |
| `zcash_client_sqlite` | durable wallet and migration state | schema migration, restart, corruption, idempotence |
| `zcash_pool_migration` | policy/planning/state-machine precedent | value conservation and no duplicate consumption |
| Orchard/Sapling/`zcash_note_encryption` | protocol-specific note and ciphertext rules | malformed note/ciphertext handling and pool separation |

The existing Orchard-to-Ironwood migration is a useful architectural
precedent, not evidence of post-quantum shielded recovery. A future recovery
protocol would cross all of these layers.

### 3. Fuzzing consequences

The PQ lane should be split into executable, model, and specification targets:

1. **Executable transparent-PQ adapters.** Start with ZIP 248 envelope parsing,
   Bonsai key/signature codecs, ZIP 273 authorization and commitment binding,
   ZIP 333 derivation, PCZT PQ-key exchange, and wallet persistence. Use
   `cargo-fuzz`/libFuzzer plus `arbitrary`; reuse `proptest` for algebraic and
   round-trip properties.
2. **Cross-crate v7 scenarios.** Generate a v7 transaction, derive a PQ
   receiver, create a PQ output, build a PCZT, obtain a signer response, and
   serialize/finalize it. Compare identity and authorization-relevant fields at
   every boundary. Include legacy/PQ mixing and activation-height matrices.
3. **Shielded note-preparation adapters.** Add ZIP 2005 Ironwood plaintext and
   field-binding checks separately from the future recovery statement. Test
   lead-byte dispatch, length bounds, `pre_rcm` sensitivity, key derivation,
   note commitment, and pool-specific encoding. Do not hard-code an unstated
   future recovery-tree hash or proof system.
4. **Research/formal adapters.** Keep Hinoki, Kishu, Tanuki, Ragu, and Zoodles
   behind `blocked` or `planned` entries until executable revisions exist.
   When they do, fuzz public proof bytes, transcripts, challenges, compiled
   constraints, and model-to-Rust fixtures. Treat model outputs as evidence
   about the named model, not as consensus validation.

The highest-value metamorphic and cross-crate invariants are:

- accepted encodings re-encode canonically and rejected encodings do not panic;
- ZIP 248 length/count declarations cannot cause parser desynchronization,
  integer overflow, or unbounded allocation;
- PQ and legacy transparent coins cannot cross-spend or be silently decoded as
  the other kind;
- the PQ output's format, scheme, body commitment, and transaction digest bind
  the same public data at every layer;
- ZIP 333 derivation is deterministic and network/scope/account/index isolated;
- PCZT combination and signer roles cannot silently change shared transaction
  fields or erase required authorization data;
- wallet persistence resumes idempotently after interruption and never marks a
  migration complete before the corresponding transaction state is observed;
- value pools, fees, migration inputs, outputs, and change conserve value;
- Ironwood note parsing never treats Orchard note plaintext as ZIP 2005
  recoverable data, and vice versa;
- large Bonsai signatures and future proof objects are bounded by both input
  size and measured work budgets.

Fuzzing can expose implementation bugs, resource exhaustion, and cross-layer
mismatches. It cannot establish lattice hardness, hash security, QROM/ROM
soundness, constant-time behavior, or a future recovery protocol's security
argument.

### 4. Decision for this project

The registry now has a `pqzcash` domain and an optional `maturity` field so
these claims remain machine-readable. The initial portfolio includes six
executable librustzcash-facing target families and three explicitly blocked
research targets. The next implementation milestone is the transparent-PQ
lane; the ZIP 2005 and pqzcash model lanes should remain corpus/specification
work until maintainers pin an implementation and a settled protocol revision.

## What should be better than a basic OSS-Fuzz integration

These are design recommendations, not claims that an existing service already
provides them:

1. **Consensus-aware generation.** Generate valid blocks and transactions,
   then mutate one typed field or rule boundary so deep verification executes.
2. **Version-aware differential execution.** Compare acceptance and state
   digests across Zebra, zcashd, and explicitly supported historical releases,
   keyed by network upgrade and activation height.
3. **Protocol-state fuzzing.** Model FROST participants, coordinator, retries,
   dropout, equivocation, persistence, and restart as a state machine.
4. **Metamorphic properties.** Encode only specification-backed properties:
   parse/serialize identity, deterministic validation, rejected-block state
   immutability, and valid-share/final-signature relationships.
5. **Intermediate cryptographic oracles.** Use RFC vectors and intermediate
   values to localize mismatches before comparing only final signatures.
6. **Semantic coverage.** Track protocol rule and state-machine coverage in
   addition to line/edge coverage.
7. **Reproducible evidence.** Make minimized findings portable across local,
   CI, and hosted backends with source revisions, toolchains, flags, seed, and
   oracle identity included.
8. **Privacy-safe corpus governance.** Treat corpus provenance and redaction as
   security controls, not a documentation afterthought.

## Important limitations

Fuzzing does not prove consensus correctness, constant-time behavior, circuit
soundness, or absence of vulnerabilities. Differential mismatches require
protocol-version analysis; error strings are not stable consensus semantics.
Side-channel and formal methods need separate test programs and review.
