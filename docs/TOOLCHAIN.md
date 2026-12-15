# Toolchain and dependency policy

The initial repository intentionally has a small metadata-only bootstrap. A
multi-language fuzzing platform should not force every contributor to install
every compiler before the first registry check passes.

## Canonical Rust-first stack

Rust is the primary implementation language for the initial target portfolio.
These tools are the default unless a target’s boundary requires something
else:

| Layer | Tool | Role |
| --- | --- | --- |
| Fuzz engine | [`cargo-fuzz` + libFuzzer](https://rust-fuzz.github.io/book/cargo-fuzz/guide.html) | Coverage-guided in-process fuzzing |
| Structured generation | [`arbitrary`](https://docs.rs/arbitrary/) | Bounded valid and near-valid inputs |
| Properties | [`proptest`](https://github.com/proptest-rs/proptest) | Explicit invariants and shrinking |
| Replay tests | [`cargo-nextest`](https://nexte.st/) | Fast regression and scenario execution |
| Coverage | [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) | Coverage measurement |
| PR campaigns | [ClusterFuzzLite](https://google.github.io/clusterfuzzlite/build-integration/rust-lang/) | Bounded change feedback |
| Hosted campaigns | [OSS-Fuzz](https://google.github.io/oss-fuzz/) | Sustained public fuzzing |
| Unsafe/concurrency | [Miri](https://github.com/rust-lang/miri), [Loom](https://github.com/tokio-rs/loom) | Focused specialist analysis |
| Verification | [Kani](https://github.com/model-checking/kani) | Bounded proofs for selected code |
| Supply chain | [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny), [`cargo-audit`](https://github.com/RustSec/rustsec), [`cargo-vet`](https://github.com/mozilla/cargo-vet) | Dependency policy and trust |

## Ironwood formal-oracle lane

The [Ironwood](https://github.com/zcash/ironwood) repository is a Lean 4
formalization, not a Rust fuzz target and not a complete consensus node. Keep it
in a separate, pinned verification lane:

| Component | Policy |
| --- | --- |
| Lean | Pin the repository’s `lean-toolchain` (currently recorded by the upstream checkout) |
| Lake | Pin `lake-manifest.json` and all dependency revisions |
| Verification | Run `lake build --wfail` with the upstream default targets used by CI |
| Fixtures | Record `MANIFEST.tsv`, SHA-256 digests, generator revisions, and whether each fixture is regeneratable or hash-pinned |
| Oracle scope | Compare only the named verifier, transcript, circuit, ledger, or fixture boundary |
| Artifact metadata | Store Rust commit, Lean commit, toolchain, Lake manifest digest, protocol context, and formal target |

The formal lane should be scheduled or release-gated by default. It can provide
high-value Rust↔Lean differential checks for public proof bytes, transcripts,
public inputs, flags, anchors, and fixture captures, but it must not be used to
claim that the complete Rust node has been formally verified.

## Boundary tools

| Area | Recommended tool | Role |
| --- | --- | --- |
| Registry and glue | Python 3.11+ | stdlib validation and future orchestration |
| Rust | stable toolchain + pinned nightly per adapter | build checks and `cargo-fuzz`/libFuzzer |
| Rust quality | `cargo fmt`, Clippy, `cargo-nextest`, `cargo-llvm-cov` | checks, tests, replay, coverage |
| Native | LLVM/Clang, ASan, UBSan, MSan, TSan | instrumented C/C++ campaigns |
| Native engines | LLVM libFuzzer; AFL++ or Honggfuzz where justified | complementary native campaigns |
| Go | pinned Go toolchain, `go test -fuzz`, and module checksums | Native fuzz tests and lightwalletd adapters |
| Protocol | `protoc` and pinned gRPC/protobuf plugins | wire-compatible fixtures |
| Supply chain | `cargo-deny`, `cargo-audit`, `cargo-vet`, SBOM generator, image scanner, signature verifier | dependency and runner integrity |
| CI | GitHub Actions + ClusterFuzzLite integration | bounded change feedback |
| Hosted | OSS-Fuzz integration plus dedicated workers | long-lived eligible campaigns |

Do not make AFL++, Honggfuzz, Bolero, or every sanitizer mandatory for every
Rust target. Add them when a target benefits from their specific execution or
instrumentation behavior; otherwise they multiply build, corpus, and triage
cost without improving the signal.

## Pinning rules

1. Each adapter owns its upstream lockfiles and compiler requirements.
2. Hosted builds pin container images by digest, not only a floating tag.
3. Record compiler, linker, sanitizer, engine, and flags in every artifact.
4. Update one toolchain family at a time and run replay fixtures before
   promoting it.
5. Do not vendor large upstream repositories or binaries into this repository.
6. Prefer reproducible containers or Nix environments for release and hosted
   builds; local installation remains an ergonomic option.

## Sanitizer matrix

Do not combine every sanitizer by default. Use separate jobs with compatible
instrumentation and enough resources:

```text
fast PR:       ASan + UBSan (native), standard Rust checks
scheduled:     MSan where all dependencies support it
race schedule: TSan with a dedicated, lower-throughput campaign
release:       hardened optimized build + replay regression suite
```

Fuzzing with secrets or real user data is prohibited regardless of sanitizer
configuration. Timing and side-channel experiments require a separate design
and review.
