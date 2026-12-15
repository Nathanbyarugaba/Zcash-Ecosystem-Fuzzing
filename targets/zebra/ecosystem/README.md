# Ecosystem-level Zebra oracles

The upstream Zebra fuzz crate is the primary in-process target set. This lane
must not duplicate upstream parser or semantic targets.

Future ecosystem targets belong here when they compare or compose independent
implementations:

- Zebra ↔ librustzcash normalized v7/PQ transaction observations;
- Zebra ↔ zcashd acceptance, identity, and state-transition comparisons;
- NU8/V7 framing, PQ lookup strings/spends, and shielded-pool freeze-epoch
  scenarios that cross crate or implementation boundaries;
- formal-oracle comparisons where a Rust result is checked against a pinned
  Ironwood fixture or Lean boundary.

Every scenario must record implementation revisions, network, activation height,
normalization version, and the first divergent observation. A crash-only
wrapper around an upstream Zebra API does not belong in this directory.
