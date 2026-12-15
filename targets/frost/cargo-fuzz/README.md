# FROST cargo-fuzz adapter

This adapter builds an independent fuzz package against a caller-supplied
checkout of the [Zcash Foundation FROST implementation](https://github.com/ZcashFoundation/frost).
It does not copy protocol code into this repository and does not edit the
upstream checkout.

The initial lane targets the public Ed25519 ciphersuite API:

- `frost_ed25519_codecs` probes canonical encodings for identifiers, public
  commitments, signing packages, signature shares, signatures, and public key
  packages;
- `frost_ed25519_state` generates synthetic 2-of-3 keys, executes the complete
  two-round signing flow, round-trips public protocol objects, verifies the
  aggregate signature, and models nonce reservation/consumption/replay.
- `frost_ed25519_vectors` imports the upstream RFC 9591 Ed25519/SHA-512 vector,
  checks the binding-factor transcript and final signature, and exercises
  fail-closed aggregation under fuzz-controlled signature-share corruption.

Signing shares, signing nonces, and RNG state stay in memory. The harnesses do
not log them, serialize them into artifacts, or accept them as a public corpus
format. The malformed-package branch also fails closed before signing.

## Run

```sh
cd /Users/nathanbyarugaba/Zcash-Ecosystem-Fuzzing
FROST_ROOT=/Users/nathanbyarugaba/frost \
  targets/frost/cargo-fuzz/run.sh frost_ed25519_codecs -runs=1000

FROST_ROOT=/Users/nathanbyarugaba/frost \
  targets/frost/cargo-fuzz/run.sh frost_ed25519_state -runs=1000

FROST_ROOT=/Users/nathanbyarugaba/frost \
  targets/frost/cargo-fuzz/run.sh frost_ed25519_vectors -runs=1000
```

Use `check.sh` for a compile-only check. The adapter deliberately starts with
the RFC 9591 reference ciphersuite and should be expanded to the other FROST
ciphersuites with the same state-machine and privacy rules. The vector lane
copies the fixture from the supplied upstream checkout at run time, so the
adapter remains independent and never edits upstream files.
