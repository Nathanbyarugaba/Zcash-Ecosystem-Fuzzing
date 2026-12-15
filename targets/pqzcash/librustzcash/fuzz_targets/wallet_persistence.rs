#![no_main]

use std::time::{Duration, SystemTime};

use libfuzzer_sys::fuzz_target;
use rand_chacha::{rand_core::SeedableRng, ChaCha20Rng};
use rusqlite::Connection;
use zcash_client_backend::data_api::wallet::ConfirmationsPolicy;
use zcash_client_sqlite::{util::testing::FixedClock, wallet::init::init_wallet_db, WalletDb};
use zcash_protocol::consensus::TEST_NETWORK;

const MAX_INPUT_BYTES: usize = 512;

fn run(data: &[u8]) {
    let connection = Connection::open_in_memory().expect("in-memory SQLite opens");
    rusqlite::vtab::array::load_module(&connection).expect("SQLite array module loads");

    let mut rng_seed = [0u8; 32];
    for (index, byte) in rng_seed.iter_mut().enumerate() {
        *byte = data.get(index).copied().unwrap_or_default();
    }
    let clock = FixedClock::new(
        SystemTime::UNIX_EPOCH
            + Duration::from_secs(u64::from(data.first().copied().unwrap_or_default())),
    );
    let mut wallet = WalletDb::from_connection(
        connection,
        TEST_NETWORK,
        clock.clone(),
        ChaCha20Rng::from_seed(rng_seed),
    );

    // The public migration contract is idempotence: an interrupted/opened wallet may safely
    // invoke initialization again. No seed is supplied, so this fixture never handles secret
    // wallet material or emits a private artifact.
    init_wallet_db(&mut wallet, None).expect("an empty wallet database initializes");
    init_wallet_db(&mut wallet, None).expect("wallet initialization is idempotent");

    // A freshly initialized wallet has no chain tip or account state. This query crosses the
    // read API after the write/migration path and is repeated after a deterministic clock tick.
    let policy = ConfirmationsPolicy::default();
    assert!(wallet
        .get_wallet_snapshot(policy)
        .expect("empty wallet snapshot is queryable")
        .is_none());
    clock.tick(Duration::from_secs(1));
    assert!(wallet
        .get_wallet_snapshot(policy)
        .expect("snapshot remains queryable after a clock transition")
        .is_none());
}

fuzz_target!(|data: &[u8]| {
    if data.len() <= MAX_INPUT_BYTES {
        run(data);
    }
});
