#![no_main]

use libfuzzer_sys::fuzz_target;
use secrecy::SecretVec;
use zcash_keys::keys::transparent::pq::{PqKeyIndex, PqKeyOrigin, PqKeyTree, SeedPqSigner};
use zcash_protocol::consensus::NetworkType;
use zcash_transparent::bundle::pq::{bonsai::KeyMode, Scheme};
use zip32::{AccountId, Scope};

const MAX_INPUT_BYTES: usize = 512;
const MIN_SEED_BYTES: usize = 32;
const MAX_SEED_BYTES: usize = 252;

fn run(data: &[u8]) {
    let seed_len = MIN_SEED_BYTES
        + usize::from(data.first().copied().unwrap_or_default())
            % (MAX_SEED_BYTES - MIN_SEED_BYTES + 1);
    let mut seed = vec![0u8; seed_len];
    for (index, byte) in seed.iter_mut().enumerate() {
        *byte = data.get(index + 1).copied().unwrap_or_default();
    }

    let network = if data.get(1).copied().unwrap_or_default() & 1 == 0 {
        NetworkType::Main
    } else {
        NetworkType::Test
    };
    let account = AccountId::try_from(u32::from(data.get(2).copied().unwrap_or_default()))
        .expect("account is below the ZIP 32 hardened boundary");
    let index = PqKeyIndex::from_u32(u32::from(data.get(3).copied().unwrap_or_default()))
        .expect("key index is below the ZIP 333 boundary");
    // High-volume key generation is intentionally excluded from the per-input lane: it is a
    // separate long-running campaign because its key tree is much larger by design.
    let mode = KeyMode::Regular;
    let tree = if data.get(5).copied().unwrap_or_default() & 1 == 0 {
        PqKeyTree::Zip333
    } else {
        PqKeyTree::Zip48Threshold
    };

    let origin = match tree {
        PqKeyTree::Zip333 => PqKeyOrigin::zip333(
            network,
            account,
            if data.get(6).copied().unwrap_or_default() & 1 == 0 {
                Scope::External
            } else {
                Scope::Internal
            },
            index,
            Scheme::BONSAI,
            mode,
        ),
        PqKeyTree::Zip48Threshold => {
            PqKeyOrigin::zip48_threshold(network, account, index, Scheme::BONSAI, mode)
        }
    };
    let registered_path = origin.registered_path();
    let parsed = PqKeyOrigin::from_registered_path(
        network,
        u32::from(origin.tree().zip_number()),
        &registered_path,
        origin.scheme(),
        origin.mode(),
    )
    .expect("a generated registered path parses");
    assert_eq!(parsed, origin);

    let signer = SeedPqSigner::new(SecretVec::new(seed)).expect("seed length is in ZIP 32 bounds");
    let key = signer
        .public_key(&origin)
        .expect("a generated origin is derivable");
    assert_eq!(key.as_bytes().len(), 40);
}

fuzz_target!(|data: &[u8]| {
    if data.len() <= MAX_INPUT_BYTES {
        run(data);
    }
});
