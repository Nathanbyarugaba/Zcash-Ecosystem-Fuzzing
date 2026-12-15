# Zcash Ecosystem Fuzzing

Continuous, reproducible, privacy-aware fuzzing for the Zcash ecosystem.

Zcash spans multiple implementations, languages, protocol eras, wallets, and
cryptographic boundaries. This repository is the integration layer that makes
those surfaces fuzzable under one operational model:

- upstream-native fuzz targets where a project already owns the harness;
- thin Rust-first adapters for ecosystem and cross-component behavior;
- structured, stateful, differential, and formal-oracle testing;
- bounded campaigns with deterministic replay and redacted artifacts.

The goal is not to duplicate every upstream fuzzer. The goal is to reach the
semantic boundaries that a single implementation cannot test alone and make
the resulting evidence reproducible by anyone who clones this repository.

## Project status

The repository is an active foundation for local and CI fuzzing. The registry
currently contains 44 targets across upstream, adapter, planned, and blocked
research lanes:

| Area | Current coverage |
| --- | --- |
| Zebra | 15 upstream `zebra-fuzz` targets invoked with Zebra's own workspace and lockfile |
| FROST | Ed25519 codecs, deterministic signing state machine, RFC 9591 transcript checks, and nonce-lifecycle prototype |
| librustzcash PQ | Bonsai, ZIP 248, transparent authorization, ZIP 333/ZIP 48 derivation, PCZT, and SQLite migration lanes |
| Wallets and light clients | Zallet configuration/network and lightwalletd protobuf/raw-block adapters |
| Ironwood | Bounded Rust↔Lean process-level proof-byte scenarios |
| Research | ZIP 2005 recovery and candidate proof-system lanes remain explicitly blocked or model-only |

“Implemented” means the adapter is executable and has a bounded oracle. It does
not mean that fuzzing proves cryptographic security, consensus correctness, or
production deployment of a draft ZIP.

## Quick start

The metadata layer needs only Python 3.11+ and `make`:

```sh
make validate
make format
```

For Rust adapters, install the pinned upstream toolchain and
[the cargo-fuzz guide](https://rust-fuzz.github.io/book/cargo-fuzz/guide.html), then
run a bounded target. Paths below are examples; point them at your local
checkouts.

### Zebra upstream targets

Zebra's upstream fuzz crate is the primary target set. The adapter runs it
directly and reuses its lockfile, dictionaries, corpora, seed generator, and
exact fuzz workflow.

```sh
ZEBRA_ROOT=/path/to/zebra targets/zebra/cargo-fuzz/run.sh v6_transaction_semantic_fuzz -runs=1000
```

See [the Zebra adapter](targets/zebra/cargo-fuzz/README.md) for corpus sync and
the `generate_v6_seeds` workflow.

### FROST

```sh
FROST_ROOT=/path/to/frost targets/frost/cargo-fuzz/check.sh
FROST_ROOT=/path/to/frost targets/frost/cargo-fuzz/run.sh frost_ed25519_state -runs=1000
FROST_ROOT=/path/to/frost targets/frost/cargo-fuzz/run.sh frost_ed25519_vectors -runs=1000
```

The adapter keeps shares, nonces, and RNG state in memory. The vector lane
copies the public fixture from the supplied upstream checkout at run time; it
does not modify or vendor the FROST repository.

### librustzcash and post-quantum lanes

```sh
LIBRUSTZCASH_ROOT=/path/to/librustzcash targets/pqzcash/librustzcash/check.sh
LIBRUSTZCASH_ROOT=/path/to/librustzcash targets/pqzcash/librustzcash/run.sh zip248_v7_envelope -runs=1000
LIBRUSTZCASH_ROOT=/path/to/librustzcash targets/pqzcash/librustzcash/run.sh pczt_key_request -runs=1000
LIBRUSTZCASH_ROOT=/path/to/librustzcash targets/pqzcash/librustzcash/run.sh wallet_persistence -runs=1000
```

Available target names and their scope are documented in the
[librustzcash adapter](targets/pqzcash/librustzcash/README.md). The runner uses
path dependencies for the selected checkout and never edits it.

### Other adapters

```sh
python3 targets/ironwood/scenario-runner/fuzz_proof_bytes.py --ironwood-root /path/to/ironwood --input /path/to/input.bin
LIGHTWALLETD_ROOT=/path/to/lightwalletd targets/wallet/lightwalletd/run.sh FuzzLightwalletdProtobuf -fuzztime=10s
ZALLET_ROOT=/path/to/zallet targets/wallet/zallet/cargo-fuzz/run.sh zallet_config -runs=1000
```

Ironwood is intentionally a bounded process runner, not in-process libFuzzer.
lightwalletd uses Go-native fuzzing without starting a server or using a
network. Zallet stays at public configuration and network-schedule APIs.

## What this project tests

The target model uses the narrowest input layer that can reach the intended
behavior:

| Layer | Primary question | Typical surfaces |
| --- | --- | --- |
| Raw bytes | Does untrusted framing or encoding fail safely? | P2P, protobuf, transaction envelopes |
| Structured inputs | Do field boundaries and canonical encodings remain consistent? | Transactions, addresses, PCZT, PQ scripts |
| Stateful scenarios | Are temporal invariants preserved across rounds, retries, and migrations? | FROST, wallet initialization, scanning workflows |
| Differential oracles | Do independent implementations or representations agree? | RFC vectors, encode/decode pairs, future Zebra↔zcashd lanes |
| Formal boundaries | Does an implementation agree with a scoped reference model? | Rust↔Lean Ironwood checks |

Every target is expected to define bounds, an oracle, provenance, privacy rules,
and a replay path in the registry. A process exit code alone is not a semantic
oracle.

## Architecture

```text
                 ZIPs, RFCs, protocol specifications
                                  |
                       target registry + schemas
                                  |
       +--------------------------+--------------------------+
       |                          |                          |
 upstream-native targets   ecosystem adapters       formal/process lanes
   Zebra's zebra-fuzz       Rust-first libFuzzer       Ironwood Rust↔Lean
                             FROST / PQ / wallets       Go / C++ / FFI
       +--------------------------+--------------------------+
                                  |
                 generators + corpora + semantic oracles
                                  |
              bounded campaigns + replayable artifacts
                                  |
             local replay · PR smoke · scheduled workers
```

The registry is declarative. It describes what a target is, which upstream
revision it uses, what it consumes, and how a finding is classified. It does
not grant a harness network access or permission to handle secrets.

The execution model is Rust-first:

- `cargo-fuzz` and libFuzzer for coverage-guided execution;
- `arbitrary` for bounded valid and near-valid input generation;
- `proptest` for explicit properties and shrinking;
- `cargo-nextest` for deterministic regression replay;
- `cargo-llvm-cov` for coverage and neglected-branch analysis;
- Miri, Loom, Kani, and sanitizers for targeted specialist checks.

Read the [full architecture](docs/ARCHITECTURE.md) for ownership boundaries,
artifact design, campaign tiers, and differential normalization.

## Safety and privacy

This repository handles security-sensitive code. The default posture is:

- network access disabled in fuzz processes;
- synthetic keys, seeds, shares, nonces, and deterministic randomness only;
- explicit input, allocation, recursion, and work limits;
- no wallet seeds, private keys, FROST shares, or real user data in public corpora;
- redacted, checksum-covered artifacts for findings;
- exact upstream revision, toolchain, flags, and oracle recorded for replay.

Fuzzing can reveal implementation bugs, crashes, resource failures, and
cross-implementation mismatches. It cannot establish post-quantum security,
constant-time behavior, or the absence of all consensus defects.

For suspected vulnerabilities, follow the [security policy](SECURITY.md) and
the affected upstream project's private disclosure process. Do not publish a
new consensus, cryptographic, wallet, or privacy finding in a public issue.

## Repository map

| Path | Purpose |
| --- | --- |
| [manifests/targets.json](manifests/targets.json) | Source-of-truth target registry |
| [campaigns/](campaigns/) | Bounded quickstart and nightly campaign declarations |
| [targets/](targets/) | Domain notes and upstream adapters |
| [harnesses/README.md](harnesses/README.md) | Harness contract and artifact rules |
| [corpus/README.md](corpus/README.md) | Corpus provenance and privacy rules |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Detailed architecture and execution model |
| [docs/RESEARCH.md](docs/RESEARCH.md) | Research, decisions, and upstream landscape |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Delivery plan from local replay to hosted workers |
| [tools/README.md](tools/README.md) | Tool roles and campaign guidance |
| [SECURITY.md](SECURITY.md) | Vulnerability and artifact handling policy |

## Contributing a target

Start with the [contributor contract](docs/CONTRIBUTING.md). In short:

1. Add the target to the registry before adding CI or campaign wiring.
2. Use the narrowest input layer that reaches meaningful code.
3. Define an explicit oracle and expected malformed-input behavior.
4. Pin upstream revisions, toolchains, corpus provenance, and licenses.
5. Keep secrets and real user data out of inputs, logs, and artifacts.
6. Add a bounded smoke command and replay guidance.
7. Run `make validate` and `make format` before sharing the change.

Adapters should remain thin and use public upstream APIs whenever possible.
Upstream contribution policies apply to changes proposed in upstream
repositories; this repository does not silently turn an adapter change into an
upstream PR.

## License

MIT. Individual upstream projects and corpora retain their own licenses. Check
each adapter and corpus manifest before redistribution.

