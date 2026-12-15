#![no_main]

//! Bonsai codec and verification adapter for the public librustzcash API.
//!
//! The input is intentionally treated as a structured byte stream: prefixes
//! feed the fixed-size key/signature codecs, while the whole input also probes
//! strict length rejection. Only deterministic synthetic values are used.

use libfuzzer_sys::fuzz_target;
use zcash_transparent::bundle::pq::{
    bonsai::{KeyMode, PublicKey, Signature, PUBLIC_KEY_BYTES, SIGNATURE_BYTES},
    Commitment,
};

const MAX_INPUT_BYTES: usize = 256 * 1024;
const SIGNATURE_DIGEST_BYTES: usize = 32;

fn expand<const N: usize>(data: &[u8], domain: u8) -> [u8; N] {
    let mut output = [domain; N];
    for (index, byte) in output.iter_mut().enumerate() {
        if let Some(input) = data.get(index % data.len().max(1)) {
            *byte = input.wrapping_add(domain);
        }
    }
    output
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    // Strict-length parsing is the primary codec boundary. Prefixes make valid
    // objects reachable without requiring the fuzzer to guess two large sizes.
    let key_bytes = data.get(..PUBLIC_KEY_BYTES).unwrap_or(data);
    let signature_bytes = data
        .get(PUBLIC_KEY_BYTES..PUBLIC_KEY_BYTES + SIGNATURE_BYTES)
        .unwrap_or(&[]);
    let _ = PublicKey::from_bytes(data);
    let _ = PublicKey::from_bytes(key_bytes);
    let _ = Signature::from_bytes(data);
    let _ = Signature::from_bytes(signature_bytes);

    for mode_byte in data.iter().copied().take(8) {
        let _ = KeyMode::from_byte(mode_byte);
    }

    let key = PublicKey::from_array(expand::<PUBLIC_KEY_BYTES>(data, 0x4b));
    let body = key.single_key_body();
    assert_eq!(body.len(), 1 + PUBLIC_KEY_BYTES + 1);
    assert_eq!(body[0], PUBLIC_KEY_BYTES as u8);
    assert_eq!(body[1 + PUBLIC_KEY_BYTES], 0xba); // OP_CHECKPQSIG
    let commitment = Commitment::from_body(&body);
    assert_eq!(commitment.as_bytes().len(), 32);

    // Verification is deliberately gated by a structured length. This keeps
    // random mutation cheap while still giving a corpus entry a deterministic
    // path to the expensive Bonsai verifier.
    if data.len() == PUBLIC_KEY_BYTES + SIGNATURE_DIGEST_BYTES + SIGNATURE_BYTES {
        let digest = data[PUBLIC_KEY_BYTES..PUBLIC_KEY_BYTES + SIGNATURE_DIGEST_BYTES]
            .try_into()
            .expect("the structured length fixes the digest size");
        let signature = Signature::from_bytes(&data[PUBLIC_KEY_BYTES + SIGNATURE_DIGEST_BYTES..])
            .expect("the structured length fixes the signature size");
        let _ = key.verify(&digest, &signature);
    }
});
