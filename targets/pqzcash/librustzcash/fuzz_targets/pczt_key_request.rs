#![no_main]

use libfuzzer_sys::fuzz_target;
use pczt::{
    parse, pq_key_request,
    roles::{creator::Creator, updater::Updater},
};
use zcash_keys::keys::transparent::pq::PqKeyTree;
use zcash_protocol::consensus::{BranchId, NetworkType};
use zcash_transparent::bundle::pq::{bonsai::KeyMode, PqKeyIndex};
use zip32::{fingerprint::SeedFingerprint, AccountId};

const MAX_INPUT_BYTES: usize = 1024;

fn run(data: &[u8]) {
    // Always exercise a valid request generated through the public Creator/Updater roles.
    let pczt = Creator::new(
        u32::from(BranchId::Nu6),
        100,
        133,
        Some([0; 32]),
        Some([0; 32]),
    )
    .expect("Nu6 is a supported PCZT branch")
    .build()
    .expect("an empty PCZT builds");
    let tree = if data.first().copied().unwrap_or_default() & 1 == 0 {
        PqKeyTree::Zip333
    } else {
        PqKeyTree::Zip48Threshold
    };
    let index = PqKeyIndex::from_u32(u32::from(data.get(1).copied().unwrap_or_default()))
        .expect("fuzzed index is below the key-index boundary");
    let requested = pq_key_request::RequestedPqKey::external_key(
        tree,
        NetworkType::Main,
        SeedFingerprint::from_bytes([data.get(2).copied().unwrap_or_default(); 32]),
        AccountId::ZERO,
        index,
        KeyMode::Regular,
    );
    let updated = Updater::new(pczt)
        .expect("the generated PCZT validates")
        .request_pq_keys([requested.clone()])
        .expect("the generated origin is supported")
        .finish();
    let encoded = updated.serialize().expect("the requested PCZT serializes");
    let decoded = parse(&encoded).expect("the requested PCZT re-parses");
    assert_eq!(
        pq_key_request::requested_keys(&decoded).expect("request is valid"),
        vec![requested.clone()]
    );
    assert!(pq_key_request::answered_keys(&decoded)
        .expect("an unanswered request has no malformed answers")
        .is_empty());
    assert!(pq_key_request::answered_keys_for(&decoded, &[requested])
        .expect("the unanswered request has no answers")
        .is_empty());

    // Also treat arbitrary bytes as an untrusted PCZT boundary. Parse failures are expected;
    // successful parses must still survive a serialize/parse cycle.
    if data.len() > 3 {
        if let Ok(arbitrary) = parse(&data[3..]) {
            let roundtrip = arbitrary.serialize().expect("parsed PCZT re-serializes");
            let _ = parse(&roundtrip).expect("serialized PCZT re-parses");
        }
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() <= MAX_INPUT_BYTES {
        run(data);
    }
});
