#![no_main]

//! Deterministic public-API FROST signing state machine.
//!
//! Every invocation creates fresh synthetic shares and nonces in memory. The
//! fuzzer input controls the deterministic RNG seed, message, and a bounded
//! malformed-package branch, but no secret material is logged or persisted.

use std::collections::{BTreeMap, BTreeSet};

use frost_ed25519::{
    Identifier, SigningPackage,
    keys::{self, KeyPackage, PublicKeyPackage},
    round1::{self, SigningCommitments, SigningNonces},
    round2::SignatureShare,
};
use libfuzzer_sys::fuzz_target;
use rand_chacha::ChaCha20Rng;
use rand_core::SeedableRng;

const MAX_INPUT_BYTES: usize = 8 * 1024;
const MAX_SIGNERS: u16 = 3;
const MIN_SIGNERS: u16 = 2;

struct NonceLedger {
    reserved: BTreeSet<Identifier>,
    consumed: BTreeSet<Identifier>,
}

impl NonceLedger {
    fn reserve(&mut self, identifier: Identifier) -> bool {
        self.reserved.insert(identifier)
    }

    fn consume(&mut self, identifier: Identifier) -> bool {
        self.reserved.remove(&identifier) && self.consumed.insert(identifier)
    }
}

fn seed_from_input(data: &[u8]) -> [u8; 32] {
    let mut seed = [0u8; 32];
    for (index, byte) in data.iter().copied().enumerate() {
        let slot = index % seed.len();
        let rotation = (index % 8) as u32;
        seed[slot] = seed[slot].wrapping_add(byte).rotate_left(rotation);
    }
    seed
}

fn roundtrip_commitments(commitments: SigningCommitments) -> SigningCommitments {
    let encoded = commitments
        .serialize()
        .expect("generated signing commitments must serialize");
    SigningCommitments::deserialize(&encoded)
        .expect("serialized generated signing commitments must parse")
}

fn roundtrip_share(share: SignatureShare) -> SignatureShare {
    let encoded = share.serialize();
    SignatureShare::deserialize(&encoded).expect("serialized generated signature share must parse")
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    let mut rng = ChaCha20Rng::from_seed(seed_from_input(data));
    let (secret_shares, public_key_package) = keys::generate_with_dealer(
        MAX_SIGNERS,
        MIN_SIGNERS,
        keys::IdentifierList::Default,
        &mut rng,
    )
    .expect("fixed threshold parameters must generate a key package");
    let public_key_package_bytes = public_key_package
        .serialize()
        .expect("generated public key package must serialize");
    let public_key_package = PublicKeyPackage::deserialize(&public_key_package_bytes)
        .expect("serialized generated public key package must parse");

    let key_packages: BTreeMap<Identifier, KeyPackage> = secret_shares
        .into_iter()
        .map(|(identifier, share)| {
            let key_package: KeyPackage = share
                .try_into()
                .expect("dealer-generated share must verify");
            (identifier, key_package)
        })
        .collect();

    let selected_ids: Vec<Identifier> = key_packages
        .keys()
        .copied()
        .take(MIN_SIGNERS as usize)
        .collect();
    let mut nonce_ledger = NonceLedger {
        reserved: BTreeSet::new(),
        consumed: BTreeSet::new(),
    };
    let mut nonces: BTreeMap<Identifier, SigningNonces> = BTreeMap::new();
    let mut commitments: BTreeMap<Identifier, SigningCommitments> = BTreeMap::new();

    for identifier in selected_ids.iter().copied() {
        let key_package = key_packages
            .get(&identifier)
            .expect("selected identifier must have a key package");
        let (signing_nonces, signing_commitments) =
            round1::commit(key_package.signing_share(), &mut rng);

        assert!(
            nonce_ledger.reserve(identifier),
            "a nonce slot must be fresh"
        );
        nonces.insert(identifier, signing_nonces);
        commitments.insert(identifier, roundtrip_commitments(signing_commitments));
    }

    let message = if data.is_empty() {
        b"zfuzz-frost-empty-message".as_slice()
    } else {
        data
    };
    let signing_package = SigningPackage::new(commitments, message);
    let package_bytes = signing_package
        .serialize()
        .expect("generated signing package must serialize");
    let signing_package = SigningPackage::deserialize(&package_bytes)
        .expect("serialized generated signing package must parse");

    // A coordinator-facing package may be malformed at the transport
    // boundary. Never continue to signing with a package that fails decoding.
    if data.first().is_some_and(|byte| byte & 0x80 != 0) {
        let mut malformed = package_bytes.clone();
        if let Some(last) = malformed.last_mut() {
            *last ^= 1;
        }
        let _ = SigningPackage::deserialize(&malformed);
    }

    let mut signature_shares: BTreeMap<Identifier, SignatureShare> = BTreeMap::new();
    for identifier in selected_ids {
        let signing_nonces = nonces
            .get(&identifier)
            .expect("every selected signer must have private nonces");
        let key_package = key_packages
            .get(&identifier)
            .expect("every selected signer must have a key package");
        let signature_share =
            frost_ed25519::round2::sign(&signing_package, signing_nonces, key_package)
                .expect("a generated signing schedule must produce a share");
        assert!(
            nonce_ledger.consume(identifier),
            "a nonce must be consumed once"
        );
        signature_shares.insert(identifier, roundtrip_share(signature_share));
    }

    assert!(nonce_ledger.reserved.is_empty());
    assert_eq!(nonce_ledger.consumed.len(), MIN_SIGNERS as usize);
    let consumed_identifiers: Vec<Identifier> = nonce_ledger.consumed.iter().copied().collect();
    for identifier in consumed_identifiers {
        assert!(
            !nonce_ledger.consume(identifier),
            "a consumed nonce cannot be replayed"
        );
    }

    if data.first().is_some_and(|byte| byte & 0x40 != 0) {
        let mut incomplete_shares = signature_shares.clone();
        let dropped_identifier = incomplete_shares
            .keys()
            .next()
            .copied()
            .expect("a threshold signing run must produce a share");
        incomplete_shares.remove(&dropped_identifier);
        assert!(
            frost_ed25519::aggregate(&signing_package, &incomplete_shares, &public_key_package)
                .is_err(),
            "a dropped signer must fail closed"
        );
    }

    let signature =
        frost_ed25519::aggregate(&signing_package, &signature_shares, &public_key_package)
            .expect("valid signature shares must aggregate");
    let signature_bytes = signature
        .serialize()
        .expect("generated signature must serialize");
    let signature = frost_ed25519::Signature::deserialize(&signature_bytes)
        .expect("serialized generated signature must parse");
    public_key_package
        .verifying_key()
        .verify(message, &signature)
        .expect("aggregated signature must verify");
});
