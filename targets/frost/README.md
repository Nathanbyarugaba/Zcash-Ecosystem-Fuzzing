# FROST adapters

The implementation is in [`cargo-fuzz`](cargo-fuzz/). It contains public-object
codec, RFC 9591 transcript, and complete deterministic Ed25519 signing-state
targets. Raw signature-byte mutation remains useful for encoding boundaries,
but it cannot explore round ordering, signer dropout, coordinator
equivocation, retries, persistence, or nonce reuse by itself.

Primary references:

- [Zcash Foundation FROST](https://github.com/ZcashFoundation/frost)
- [RFC 9591](https://www.rfc-editor.org/rfc/rfc9591.html)
- [FROST implementation guide](https://frost.zfnd.org/)

## Required invariants

- valid signing shares verify and aggregate to a valid final signature;
- changing the message or relevant commitment invalidates the result;
- malformed points, scalars, signer IDs, and packages fail closed;
- retries, persistence, process restart, and concurrency cannot reuse a nonce;
- secret shares, nonces, and derived secret values never enter logs,
  observations, or public artifacts;
- invalid schedules terminate safely within bounded resources.

## Security boundary

The adapter generates shares and signing nonces only in memory. It never emits
secret shares, signing nonces, or RNG state into logs, corpora, crash metadata,
or observations. Public commitments, packages, signature shares, and final
signatures may be round-tripped because they are protocol messages rather than
long-lived signing secrets.

The initial state machine uses the public FROST Ed25519 API with a deterministic
ChaCha20 RNG seed derived from the fuzz input. It checks that every generated
nonce slot is reserved once, consumed once, and rejected on replay. The next
expansion should add the same adapter matrix for Ed448, P-256, Ristretto255,
secp256k1, and secp256k1-tr, then layer reviewed restart/persistence models on
top of the in-memory lifecycle ledger.

Constant-time behavior and zeroization need dedicated analysis; ordinary
coverage-guided fuzzing cannot prove either property.
