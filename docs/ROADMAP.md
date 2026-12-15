# Roadmap

The roadmap favors evidence and replayability before adding distributed
complexity.

## Phase 0 — scaffold and contracts (now)

- Validate a machine-readable target registry in every change.
- Define target IDs, campaign tiers, corpus provenance, privacy classes, and
  the artifact envelope.
- Document threat model, toolchain policy, and maintainer responsibilities.
- Start with upstream Zebra targets without copying Zebra source.

Exit evidence: `make validate` passes and a contributor can understand how to
run one bounded upstream target and preserve its revision metadata.

## Phase 1 — reproducible local adapters

- Add an adapter runner that resolves a registry entry to a checked-out upstream
  revision and executes a bounded smoke campaign.
- Run Zebra's upstream `zebra-fuzz/fuzz` crate directly with its root lockfile,
  dictionaries, `generate_v6_seeds`, and verified external seed archives; do
  not fork those harnesses into this repository.
- Add replay and minimization commands for the artifact envelope.
- Add ecosystem-only differential adapters for Zebra, librustzcash, and zcashd,
  plus the first `zcash_address` and FROST ciphersuite targets. The initial
  FROST Ed25519 codec and signing-state adapters are now implemented.
- Add the initial lightwalletd Go-native protobuf and raw-block parser adapter;
  keep server, zcashd-RPC, and wallet-persistence scenarios separate.
- Add the initial Zallet public configuration and regtest network-schedule
  adapter; keep wallet database, key, RPC, and chain scenarios separate.
- Add the first executable PQ adapters for `zcash_transparent` Bonsai,
  `zcash_keys` ZIP 333 derivation, and PCZT PQ-key exchange. Keep ZIP 2005
  recovery and pqzcash proof candidates in a blocked research lane until their
  implementations and specifications are pinned.

Exit evidence: clean-machine replay of a minimized artifact with no network and
no secret material.

## Phase 2 — CI feedback

- Run metadata/build checks on every pull request.
- Run 1–5 minute ClusterFuzzLite or equivalent smoke campaigns on changed
  adapters.
- Upload only redacted, content-addressed artifacts and retain crash inputs as
  regression fixtures.
- Add ASan/UBSan builds for C/C++ adapters and a separate TSan schedule where
  the full dependency graph supports it.

Exit evidence: pull requests receive bounded fuzz feedback without making CI
non-deterministic or network-dependent.

## Phase 3 — semantic and differential campaigns

- Add versioned consensus scenarios around every network upgrade boundary.
- Execute the same serialized input against Zebra and zcashd where both expose
  a comparable API; normalize expected version differences.
- Expand lightwalletd protobuf coverage into scanning, streaming, and
  process-based scenarios; the offline protobuf and raw-block adapter is
  already implemented.
- Expand Zallet coverage into public address/transaction policy boundaries and
  database migration replay without placing wallet secrets or chain services
  in the in-process fuzz harness.
- Expand the FROST state-machine schedules to cover dropout/equivocation,
  ciphersuite matrices, deterministic test RNGs, and reviewed persistence
  fault injection. The initial Ed25519 signing-state and nonce replay model
  already runs through the public API.
- Add v7/PQ transparent cross-crate scenarios spanning transaction framing,
  Bonsai authorization, unified addresses, PCZT, and wallet persistence. Add a
  separate ZIP 2005 note-plaintext corpus lane with no claim of full recovery
  protocol support.

Exit evidence: a documented differential mismatch can be reduced, classified,
and replayed by a maintainer.

## Phase 4 — hosted continuous operations

- Submit eligible narrow targets to OSS-Fuzz.
- Run long-lived workers for structured and stateful targets that do not fit a
  normal in-process service model.
- Export corpus improvements and minimized findings through reviewed changes.
- Add dashboards for semantic coverage, differential mismatches, flaky targets,
  and time-to-reproduce.

Exit evidence: campaigns have owners, SLOs, on-call procedures, corpus review,
and a documented quarantine path.

## Initial priority targets

1. Zebra upstream P2P, block, transaction, script, address, tree, RPC, Equihash,
   and Ironwood targets
2. NU8/V7 framing and PQ-spend boundaries
3. Shielded-pool freeze-epoch state transitions
4. Zebra↔librustzcash normalized transaction differential
5. Zebra↔zcashd consensus differential
6. zcashd native transaction and serialization parsing
7. Wallet address codec (`zcash_address`)
8. Wallet/lightwalletd protobuf boundary (initial adapter implemented)
9. Zallet configuration and regtest network-schedule boundaries (initial adapters implemented)
10. FROST encoding and canonical scalar/element parsing
11. FROST RFC 9591 vector and intermediate-value checks
12. FROST multi-party state machine with nonce lifecycle faults
13. FROST nonce lifecycle across retries and restart
14. ZIP 248 v7 transaction envelope and ZIP 374 PCZT v3
15. ZIP 274 Bonsai codec and verification limits
16. ZIP 333 PQ transparent key/address derivation
17. PCZT PQ-key request/response structural validation
18. ZIP 2005 Ironwood note plaintext boundary

The first upstream group is already implemented in Zebra’s fuzz crate, and the
initial FROST Ed25519 adapter has compile and one-shot replay evidence. Other
targets remain ecosystem expansion and should not be marked implemented until
an adapter and replay test exist.
