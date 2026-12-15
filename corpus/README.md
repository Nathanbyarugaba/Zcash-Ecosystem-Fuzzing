# Corpus governance

Corpora are executable security evidence. Treat them as inputs, not as trusted
fixtures.

## Layout

```text
corpus/
├── README.md
├── seeds/<target-id>/       # reviewed, redistributable starting inputs
├── vectors/<protocol>/      # public protocol/RFC vectors with licenses
└── fixtures/<target-id>/    # small regression inputs and replay metadata
```

Large evolving corpora belong in an external content-addressed store or a
dedicated corpus repository. Do not add generated corpus output to the main
source history.

## Zebra corpus source

Zebra's fixed seed archives are maintained in
[`ZcashFoundation/zebra-fuzz-corpora`](https://github.com/ZcashFoundation/zebra-fuzz-corpora),
not copied into this repository. They are checked by the upstream `verify.sh`
for SHA-256 integrity, zip-bomb limits, executable content, secrets/local paths,
and public-chain provenance. Import them through
[`targets/zebra/cargo-fuzz/sync-seed-corpus.sh`](../targets/zebra/cargo-fuzz/sync-seed-corpus.sh)
after pinning the matching Zebra revision.

The evolving corpus remains in Zebra's git-ignored
`zebra-fuzz/fuzz/corpus/<target>/` directory. This repository records the
source URL, target name, revision, checksum manifest, and import command in
scenario artifacts rather than vendoring binary archives.

## Promotion checklist

- source and license recorded;
- SHA-256 recorded in the artifact or corpus manifest;
- no wallet seeds, private keys, FROST shares, nonces, or real user data;
- input size and execution cost bounded;
- target and protocol version identified;
- replay command documented;
- minimized input does not remove the semantic property being tested.

For differential corpora, store the expected normalized observations and the
implementation revisions used to derive them. A future implementation change
must reclassify stale expectations rather than silently accepting them.
