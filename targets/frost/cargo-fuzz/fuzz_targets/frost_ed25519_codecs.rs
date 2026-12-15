#![no_main]

//! Public FROST encoding boundary harness.
//!
//! This target intentionally excludes secret shares and signing nonces from
//! the public codec corpus. The state target creates those values in memory
//! and never serializes or emits them.

use frost_ed25519::{
    Identifier, Signature, SigningPackage, keys::PublicKeyPackage, round1::SigningCommitments,
    round2::SignatureShare,
};
use libfuzzer_sys::fuzz_target;

const MAX_INPUT_BYTES: usize = 64 * 1024;

fn check_identifier(bytes: &[u8]) {
    if let Ok(value) = Identifier::deserialize(bytes) {
        let encoded = value.serialize();
        let reparsed = Identifier::deserialize(&encoded).expect("serialized identifier must parse");
        assert_eq!(encoded, reparsed.serialize());
    }
}

fn check_commitments(bytes: &[u8]) {
    if let Ok(value) = SigningCommitments::deserialize(bytes) {
        let encoded = value
            .serialize()
            .expect("valid signing commitments must serialize");
        let reparsed = SigningCommitments::deserialize(&encoded)
            .expect("serialized signing commitments must parse");
        assert_eq!(
            encoded,
            reparsed.serialize().expect("re-serialization must succeed")
        );
    }
}

fn check_signing_package(bytes: &[u8]) {
    if let Ok(value) = SigningPackage::deserialize(bytes) {
        let encoded = value
            .serialize()
            .expect("valid signing package must serialize");
        let reparsed =
            SigningPackage::deserialize(&encoded).expect("serialized signing package must parse");
        assert_eq!(
            encoded,
            reparsed.serialize().expect("re-serialization must succeed")
        );
    }
}

fn check_signature_share(bytes: &[u8]) {
    if let Ok(value) = SignatureShare::deserialize(bytes) {
        let encoded = value.serialize();
        let reparsed =
            SignatureShare::deserialize(&encoded).expect("serialized signature share must parse");
        assert_eq!(encoded, reparsed.serialize());
    }
}

fn check_signature(bytes: &[u8]) {
    if let Ok(value) = Signature::deserialize(bytes) {
        let encoded = value.serialize().expect("valid signature must serialize");
        let reparsed = Signature::deserialize(&encoded).expect("serialized signature must parse");
        assert_eq!(
            encoded,
            reparsed.serialize().expect("re-serialization must succeed")
        );
    }
}

fn check_public_key_package(bytes: &[u8]) {
    if let Ok(value) = PublicKeyPackage::deserialize(bytes) {
        let encoded = value
            .serialize()
            .expect("valid public key package must serialize");
        let reparsed = PublicKeyPackage::deserialize(&encoded)
            .expect("serialized public key package must parse");
        assert_eq!(
            encoded,
            reparsed.serialize().expect("re-serialization must succeed")
        );
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    // Prefixes make fixed-size encodings reachable while the complete input
    // still exercises strict length and trailing-data rejection.
    check_identifier(data);
    check_identifier(data.get(..32).unwrap_or(data));
    check_commitments(data);
    check_signing_package(data);
    check_signature_share(data);
    check_signature(data);
    check_signature(data.get(..64).unwrap_or(data));
    check_public_key_package(data);
});
