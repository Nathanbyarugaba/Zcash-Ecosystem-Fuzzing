# Architecture

## The problem this repository solves

Zcash has several implementations, languages, protocol eras, and trust
boundaries. A raw-byte fuzzer can find parser crashes, but it will spend most
of its budget failing before it reaches consensus rules, shielded circuits,
wallet state machines, or threshold-signing transitions.

This repository therefore separates five concerns:

1. **Target identity** — what code is exercised, from which upstream revision,
   with which build and sanitizer configuration.
2. **Input production** — raw mutation, structured generation, corpus seeding,
   protocol-state schedules, and valid-state mutation.
3. **Oracles** — crash/sanitizer detection plus semantic, differential,
   metamorphic, and state-transition assertions.
4. **Campaign execution** — local bounded runs, PR smoke tests, scheduled
   campaigns, and long-lived hosted workers.
5. **Evidence and replay** — a portable artifact envelope that another person
   can execute without guessing the original environment.

The execution model is Rust-first: `cargo-fuzz`/libFuzzer runs the majority of
targets, `arbitrary` and `proptest` provide structured inputs and properties,
and `cargo-nextest` replays deterministic regressions. C++, Go, and other
languages enter through narrow adapters for zcashd, lightwalletd, and FFI
boundaries; they do not define a second platform architecture.

Ironwood adds a **formal-oracle lane**. The Rust implementation remains the
system under test; the Lean project supplies scoped comparisons for the Action
circuit, Halo 2 verifier boundary, selected ledger properties, and committed
Rust↔Lean fixtures. Lean is not treated as a complete consensus node.

```text
protocol + ZIP metadata
        |
target registry + schemas
        |
Rust harnesses ---- shared generators/scenarios ---- boundary harnesses
        |                         |                         |
        +------ semantic / differential / formal oracles --+
                                  |
                   replayable, redacted artifacts
```

## Components

### 1. Target registry

`manifests/targets.json` is the source of truth for the target portfolio. Each
entry has:

- a stable ID and domain (`zebra`, `zcashd`, `ironwood`, `wallet`, `frost`, or
  `pqzcash`);
- upstream repository, revision policy, and adapter path;
- language, build system, engine, sanitizer, and campaign tier;
- input kind (`bytes`, `structured`, `scenario`, or `differential`);
- oracle class and expected failure semantics;
- corpus provenance and privacy classification;
- status (`upstream`, `adapter`, `planned`, or `blocked`). An optional
  `maturity` field records whether the evidence is implemented upstream, a
  prototype, a model, a specification, or only a planned design. Status
  answers “can this repository run it now?”; maturity answers “what exists in
  the source world?”

Backends consume this registry rather than maintaining incompatible target lists.
The registry is intentionally declarative: it describes a target but does not
grant a fuzzer permission to access a network, a wallet, or a secret.

Protocol-aware entries can also pin `specifications` and a `formal_model`.
These fields bind a result to the ZIP revision, model revision, toolchain,
fixture policy, and scope of the oracle rather than leaving those assumptions
in prose.

### 2. Rust execution plane

Rust targets should follow one consistent shape:

- `cargo-fuzz`/libFuzzer is the default coverage-guided engine;
- `arbitrary` creates bounded valid and near-valid inputs;
- `proptest` expresses explicit invariants and shrinking in ordinary tests;
- `cargo-nextest` runs regression inputs and deterministic scenarios;
- `cargo-llvm-cov` measures whether important protocol branches are reached.

The same generators and minimized inputs should be reusable between property
tests, fuzz targets, and replay tests. Long-running fuzzing stays outside the
normal unit-test gate.

### 3. Adapter boundary

An adapter is kept close to the upstream implementation. It may be:

- a `cargo-fuzz` target in a Rust workspace (the default);
- an LLVM/libFuzzer harness for C/C++ and, only when justified, AFL++ or
  Honggfuzz;
- a Go fuzz test or a small native bridge;
- a scenario runner that drives several processes and collects normalized
  observations.

Adapters should be thin. Protocol knowledge belongs in generators and oracles
that can be reused across engines. If a private upstream module must be
exposed, prefer an upstream test-only feature or a small upstream change over
copying implementation code into this repository.

#### Upstream-native versus ecosystem-owned lanes

For Zebra, the upstream `zebra-fuzz/fuzz` crate is the primary in-process
execution plane. The ecosystem adapter invokes it with the upstream workspace,
root lockfile, profiles, dictionaries, seed generator, and external seed-corpus
repository. It must not create a forked fuzz crate that duplicates a Zebra
parser or semantic target.

The ecosystem-owned Zebra lane is reserved for work that upstream cannot own as
a single-project target:

- Zebra ↔ librustzcash or Zebra ↔ zcashd differential observations;
- multi-process/state-transition scenarios around NU8, V7, PQ spends, and
  shielded-pool freeze epochs;
- Rust ↔ Lean formal-boundary comparisons and normalized artifact production.

This separation prevents duplicate coverage metrics and makes maintenance
ownership explicit. Once an ecosystem target is accepted upstream, the
ecosystem registry should point to the upstream target and retire its duplicate.

For FROST, the initial adapter follows the same boundary but uses two distinct
in-process lanes: public protocol-object codecs and a deterministic Ed25519
signing state machine. The state machine generates synthetic shares and signing
nonces inside one invocation, round-trips only public commitments/packages and
signature material, and records nonce reservation/consumption as a private
in-memory ledger. Exact RFC 9591 vector checks, ciphersuite expansion, and
crash-safe persistence/concurrency models remain separate lanes so a passing
codec or signing smoke test is not overstated as evidence for restart safety or
constant-time behavior.

### 4. Input layers

Use the cheapest layer that reaches the intended code:

| Layer | Purpose | Examples |
| --- | --- | --- |
| Raw bytes | Framing, length, canonical encoding, parser hardening | P2P frames, JSON-RPC, protobuf |
| Structured bytes | Preserve field boundaries while mutating | v5/v6 transactions, addresses |
| Valid-state mutation | Reach semantic verification | blocks, shielded bundles, script programs |
| Scenario/state machine | Exercise temporal invariants | FROST rounds, wallet scanning, reorgs |
| Differential replay | Find disagreement, not just crashes | Zebra vs zcashd, versioned nodes |

Every generator must bound input size, work, recursion, and state growth. A
valid generator must use synthetic keys and deterministic randomness.

For Ironwood, generators should produce paired Orchard/Ironwood components and
short chains around activation boundaries. They should vary one semantic
dimension at a time: action count, conditional field presence, reserved flag
bits, anchors, pool personalizations, note format, cross-address relation, or
cumulative value balance.

For post-quantum work, the generator plane is deliberately split into two
tracks:

- **Transparent PQ track:** ZIP 248 v7 framing, ZIP 273 PQ transparent
  outputs/inputs, ZIP 274 Bonsai keys/signatures, ZIP 333 derivation, and ZIP
  374 PCZT v3. These have concrete Rust surfaces in the current librustzcash
  tree and should become ordinary bounded fuzz adapters.
- **Shielded recovery track:** ZIP 2005 Ironwood note preparation and the
  pqzcash recovery/proof designs. These are protocol/model targets until a
  recovery protocol and implementation are adopted. They may use a scoped
  formal oracle, but must never be presented as deployed consensus code.

The two tracks share artifact, corpus, and protocol-context contracts but not
assumptions. A Bonsai verification failure is an executable transparent-PQ
finding; a Kishu/Hinoki/Tanuki result is model/prototype evidence until the
corresponding implementation and specification are pinned.

### 5. Oracle model

An oracle returns a normalized observation, not an opaque process exit code.
The initial result vocabulary is:

```text
Accepted | Rejected(class) | Panicked | SanitizerFailure(kind)
TimedOut | ResourceExceeded | DifferentialMismatch(class)
InvariantViolation(name) | HarnessError(class)
```

For consensus targets, compare the complete normalized result: acceptance,
error class where stable, transaction/block identity, and state transition
digest. Do not treat different human-readable error strings as a consensus
divergence. Activation height, network, and protocol version are part of the
comparison key.

For FROST, the oracle must include protocol state: signer set, round, package
identity, nonce lifecycle event, and whether a final signature verifies. Secret
scalars and shares must never enter the observation or artifact.

For a formal oracle, the observation additionally includes the formal-model
revision, protocol context, compared layer, fixture-manifest digest, and whether
the result came from a regenerated check, a theorem-backed computation, or a
hash-pinned fixture.

PQ-specific observations should also include the ZIP family, scheme/format
identifier, profile or signing-budget mode, and whether the result is about
transparent authorization, note recoverability, or a candidate proof system.
This prevents a transparent Bonsai signature artifact from being confused with
the still-open shielded recovery protocol described by ZIP 2005.

Zebra differential observations additionally record both implementation
revisions, network, activation height, transaction/block identity algorithm,
and normalization version. A mismatch is actionable only after expected
version differences and human-readable error wording have been removed from
the comparison key.

### 6. Campaign tiers

```text
Tier 0  metadata + build check       every change, seconds
Tier 1  deterministic smoke fuzz     every change, 1–5 minutes
Tier 2  scheduled semantic fuzz       daily, parallel workers
Tier 3  differential/stateful         nightly or release gates
Tier 4  long-lived hosted fuzzing     OSS-Fuzz and dedicated workers
```

Tier 1 should be reproducible and inexpensive enough for contributors. Tier 4
may be highly parallel and non-deterministic, but it must periodically export
minimized, replayable artifacts back into the common format.

## Artifact envelope

Every crash, mismatch, or invariant violation should be stored as a directory
or archive whose `scenario.json` validates against
[`schemas/scenario.schema.json`](../schemas/scenario.schema.json):

```text
artifact/
├── scenario.json       # target, revisions, toolchain, oracle, seed
├── input.bin           # or scenario.json + referenced bounded inputs
├── stdout.txt
├── stderr.txt
├── stacktrace.txt      # if available
├── checksums.txt       # SHA-256 for every payload
└── README.md           # redaction and replay notes
```

The envelope is content-addressed by payload digest. A minimized artifact is a
new artifact with a `derived_from` digest; never overwrite the original finding.
For Rust↔Lean findings, `scenario.json` should also populate the optional
`protocol` and `formal_model` objects in the scenario schema. PQ findings should
populate `protocol.post_quantum` with the format, scheme, profile/signing
budget, and lane (`transparent`, `shielded-recovery`, or `proof-research`).

## Backends and why they coexist

- `cargo-fuzz`/libFuzzer is the natural Rust baseline and is already used by
  Zebra.
- ClusterFuzzLite provides bounded pull-request and scheduled CI feedback for
  Rust fuzz targets.
- OSS-Fuzz provides sustained hosted campaigns for eligible public targets.
- LLVM libFuzzer is the native baseline; AFL++ or Honggfuzz are optional
  complements when a native target has a measurable benefit from them.
- Miri, Loom, and Kani are specialist analysis tools, not replacements for the
  main fuzzing loop: Miri focuses on supported unsafe-code executions, Loom on
  modeled concurrency, and Kani on bounded proofs.
- A future worker API can run the same manifest and artifact contract on a
  private cluster without coupling the repository to one vendor.

Lean formal checks and fixture regeneration are scheduled/release-gated by
default. A small, isolated formal oracle may run in CI, but the full
`lake build --wfail` and fixture/census suite should not make every byte-level
fuzz iteration depend on the Lean toolchain.

The platform owns the interoperability, semantics, corpora, and replay UX; it
does not need to reimplement a distributed fuzzer to be valuable.

## Data-flow safety rules

- Network access is disabled by default for all harnesses.
- Wallet and FROST targets run in isolated processes with synthetic secrets.
- Resource limits are applied outside the target as well as inside it.
- Generated artifacts are redacted before upload; raw inputs are not assumed
  safe merely because they came from a fuzzer.
- Toolchains and containers are pinned by digest in hosted execution.
- A failing target is quarantined rather than silently removed from the
  campaign.
