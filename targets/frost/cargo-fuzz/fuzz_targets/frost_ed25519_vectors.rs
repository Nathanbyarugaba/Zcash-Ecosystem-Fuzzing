#![no_main]

use std::collections::BTreeMap;

use frost_ed25519::{
    aggregate,
    keys::{PublicKeyPackage, SigningShare, VerifyingShare},
    round1::{NonceCommitment, SigningCommitments},
    round2::SignatureShare,
    Identifier, SigningPackage, VerifyingKey,
};
use libfuzzer_sys::fuzz_target;
use serde_json::Value;

const MAX_INPUT_BYTES: usize = 1024;
const VECTORS: &str = include_str!("../fuzz_data/vectors.json");

fn bytes(value: &Value, key: &str) -> Vec<u8> {
    hex::decode(
        value
            .get(key)
            .and_then(Value::as_str)
            .expect("FROST vector field is a string"),
    )
    .expect("FROST vector field is valid hex")
}

fn identifier(value: &Value) -> Identifier {
    let raw = value
        .get("identifier")
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .expect("FROST vector identifier fits in u16");
    Identifier::try_from(raw).expect("FROST vector identifier is valid")
}

fn official_vector() -> (
    SigningPackage,
    PublicKeyPackage,
    BTreeMap<Identifier, SignatureShare>,
    Vec<u8>,
) {
    let vectors: Value =
        serde_json::from_str(VECTORS).expect("upstream FROST vector is valid JSON");
    let inputs = &vectors["inputs"];
    let verifying_key = VerifyingKey::deserialize(&bytes(inputs, "verifying_key_key"))
        .expect("upstream verifying key is valid");

    let mut verifying_shares = BTreeMap::new();
    for share in inputs["participant_shares"]
        .as_array()
        .expect("participant shares are an array")
    {
        let signing_share = SigningShare::deserialize(&bytes(share, "participant_share"))
            .expect("upstream signing share is valid");
        verifying_shares.insert(identifier(share), VerifyingShare::from(signing_share));
    }

    let mut commitments = BTreeMap::new();
    for output in vectors["round_one_outputs"]["outputs"]
        .as_array()
        .expect("round one outputs are an array")
    {
        let hiding = NonceCommitment::deserialize(&bytes(output, "hiding_nonce_commitment"))
            .expect("upstream hiding commitment is valid");
        let binding = NonceCommitment::deserialize(&bytes(output, "binding_nonce_commitment"))
            .expect("upstream binding commitment is valid");
        commitments.insert(identifier(output), SigningCommitments::new(hiding, binding));
    }

    let message = bytes(inputs, "message");
    let signing_package = SigningPackage::new(commitments, &message);

    // These are deliberately checked before aggregation: a future implementation that
    // produces the right final signature through a different transcript is not equivalent.
    let expected_preimages: BTreeMap<_, _> = vectors["round_one_outputs"]["outputs"]
        .as_array()
        .expect("round one outputs are an array")
        .iter()
        .map(|output| (identifier(output), bytes(output, "binding_factor_input")))
        .collect();
    let actual_preimages = signing_package
        .binding_factor_preimages(&verifying_key, &[])
        .expect("upstream vector transcript is valid")
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    assert_eq!(actual_preimages, expected_preimages);

    let mut signature_shares = BTreeMap::new();
    for output in vectors["round_two_outputs"]["outputs"]
        .as_array()
        .expect("round two outputs are an array")
    {
        let share = SignatureShare::deserialize(&bytes(output, "sig_share"))
            .expect("upstream signature share is valid");
        signature_shares.insert(identifier(output), share);
    }

    let final_signature = bytes(&vectors["final_output"], "sig");
    (
        signing_package,
        PublicKeyPackage::new(verifying_shares, verifying_key, Some(2)),
        signature_shares,
        final_signature,
    )
}

fn run(data: &[u8]) {
    let (signing_package, public_keys, signature_shares, expected_signature) = official_vector();
    let signature = aggregate(&signing_package, &signature_shares, &public_keys)
        .expect("official FROST vector aggregates");
    assert_eq!(
        signature.serialize().expect("signature serializes"),
        expected_signature
    );
    public_keys
        .verifying_key()
        .verify(signing_package.message(), &signature)
        .expect("official FROST vector verifies");

    // Exercise the rejection path with fuzz-controlled corruption. The mutated share is only
    // accepted if it remains a canonical scalar; otherwise deserialization is the oracle.
    if let Some(first) = data.first() {
        let mut encoded = signature_shares
            .values()
            .next()
            .expect("official vector has a signature share")
            .serialize();
        encoded[0] ^= (*first).max(1);
        if let Ok(bad_share) = SignatureShare::deserialize(&encoded) {
            let id = *signature_shares
                .keys()
                .next()
                .expect("official vector has an identifier");
            let mut malformed = signature_shares.clone();
            malformed.insert(id, bad_share);
            assert!(aggregate(&signing_package, &malformed, &public_keys).is_err());
        }
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() <= MAX_INPUT_BYTES {
        run(data);
    }
});
