# Tools

The repository is Rust-first. The tools directory starts with a
standard-library registry validator so a fresh clone has a useful check before
installing compilers or fuzzing engines.

## Bootstrap

```sh
python3 tools/validate_registry.py --explain
```

The validator checks target IDs, domains, engines, sanitizer combinations,
corpus provenance, and campaign target references. A future `zfuzz` CLI should
reuse these files and add adapter resolution, offline replay, minimization,
artifact redaction, and checksum verification; it should not create a second
registry format.

## Canonical Rust tools

| Tool | Use in this project |
| --- | --- |
| [`cargo-fuzz`](https://rust-fuzz.github.io/book/cargo-fuzz/guide.html) + libFuzzer | Default coverage-guided fuzzer for Rust targets |
| [`arbitrary`](https://docs.rs/arbitrary/) | Structured, bounded fuzz inputs shared by harnesses |
| [`proptest`](https://github.com/proptest-rs/proptest) | Explicit properties and shrinking in normal tests |
| [`cargo-nextest`](https://nexte.st/) | Fast unit, property, regression, and replay execution |
| [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) | Coverage measurement and target prioritization |
| [Go native fuzzing](https://go.dev/doc/security/fuzz/) | In-process protobuf and parser fuzzing for lightwalletd |
| [ClusterFuzzLite](https://google.github.io/clusterfuzzlite/build-integration/rust-lang/) | Bounded pull-request and scheduled CI fuzzing |
| [OSS-Fuzz](https://google.github.io/oss-fuzz/) | Long-running hosted campaigns for eligible public targets |
| [Miri](https://github.com/rust-lang/miri) | Focused checks for unsafe Rust and suspected UB |
| [Loom](https://github.com/tokio-rs/loom) | Small concurrent state machines, especially FROST persistence |
| [Kani](https://github.com/model-checking/kani) | Bounded verification of selected critical functions |
| [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) / [`cargo-audit`](https://github.com/RustSec/rustsec) / [`cargo-vet`](https://github.com/mozilla/cargo-vet) | Dependency and supply-chain controls |

## Campaign mapping

```text
Tier 0  registry validation, formatting, compilation
Tier 1  short cargo-fuzz smoke runs and parser targets
Tier 2  structured semantic fuzzing and sanitizer builds
Tier 3  FROST state machines and cross-implementation scenarios
Tier 4  OSS-Fuzz or dedicated long-running workers
```

Use `cargo-fuzz` as the default engine. Add AFL++ or Honggfuzz only for a
target-specific reason, such as a native instrumentation or execution-mode
advantage; do not multiply engines and corpora without a measurable benefit.

## Post-quantum Rust profile

PQ inputs are large and often hash-intensive, so the adapter should keep the
fast parser/codec loop separate from expensive verification and wallet-state
scenarios:

- use `arbitrary` to generate bounded valid and near-valid v7/PQ records rather
  than asking raw mutation to discover all typed length and scheme boundaries;
- use `proptest` for derivation, canonical encoding, PCZT role transitions,
  value conservation, and crash-safe migration properties;
- use `cargo-fuzz`/libFuzzer for Bonsai key/signature, ZIP 248/273 framing, and
  malformed PCZT inputs, with explicit maximum input and work budgets;
- use `cargo-nextest` to replay minimized findings and deterministic recovery or
  signer schedules;
- use `cargo-llvm-cov` to measure coverage of format/scheme dispatch, profile
  branches, activation boundaries, and rejection paths—not just line coverage;
- use `Loom` only for modeled wallet/FROST concurrency and `Kani` only for
  small, bounded invariants. Neither replaces cryptographic review or a proof
  of post-quantum security;
- run large-signature/proof targets in their own campaign budget so a slow
  verification path cannot starve lightweight parser targets.

The current librustzcash tree already exposes reusable proptest strategies and
test-only feature gates in the PQ transparent, PCZT, wallet, and migration
areas. Adapters should pin those features and revisions, not fork the crypto
implementation into this repository.

## Target-specific guidance

- **Zebra:** use `targets/zebra/cargo-fuzz` to run the upstream `zebra-fuzz`
  crate directly, including its root lockfile, dictionaries, external seed
  corpora, and `generate_v6_seeds` helper. Do not create duplicate parser or
  semantic targets here.
- **Zebra ecosystem lane:** reserve `targets/zebra/ecosystem` for
  Zebra↔librustzcash and Zebra↔zcashd differential scenarios, NU8/V7/PQ spend
  boundaries, shielded-pool freeze epochs, and scoped formal comparisons.
- **librustzcash:** use
  `targets/pqzcash/librustzcash` for the Bonsai, ZIP 248 envelope, transparent
  authorization, ZIP 333/ZIP 48 derivation, PCZT key-request, and wallet
  migration targets. Run `check.sh` to compile every lane; keep high-volume
  key generation and crash-injected file restart campaigns separate from the
  fast in-memory lanes.
- **Ironwood:** use `targets/ironwood/scenario-runner` for the Lean
  `StateT (List UInt8) Option` proof-byte boundary. This is explicitly a
  process-based scenario runner, not an in-process libFuzzer target; native
  Lean fuzz-engine integration is a later design task.
- **librustzcash/wallets:** combine `arbitrary` generators with `proptest`
  properties for address, transaction, PCZT, and scanning boundaries.
- **lightwalletd:** use `targets/wallet/lightwalletd` with Go-native fuzzing for
  the exported bounded protobuf codec and raw block parser. Keep gRPC servers,
  zcashd RPC, wallet databases, and network calls out of the fuzz process.
- **Zallet:** use `targets/wallet/zallet/cargo-fuzz` for public configuration
  and regtest network-schedule APIs. Keep wallet databases, key material,
  JSON-RPC servers, and chain backends in separate process-level campaigns.
- **FROST:** use `targets/frost/cargo-fuzz` for the public codec, Ed25519
  signing-state, and RFC 9591 transcript targets. Keep protocol randomness
  deterministic, keep shares and nonces in memory only, assert nonce single-use
  and replay rejection, and reserve Loom for a separately modeled
  persistence/concurrency lane.
- **FFI/native code:** run ASan and UBSan in separate Linux builds and keep
  native sanitizer artifacts distinct from Rust-only campaigns.

Long-running fuzzing is not a normal unit-test gate. Keep PR runs bounded and
replay every minimized crash through `cargo-nextest` or an equivalent
deterministic regression suite.
