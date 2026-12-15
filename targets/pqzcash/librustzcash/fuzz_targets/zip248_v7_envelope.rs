#![no_main]

use libfuzzer_sys::fuzz_target;
use zcash_primitives::transaction::{bytes::TransactionBytes, TxVersion};

const MAX_INPUT_BYTES: usize = 8 * 1024 * 1024;

fn run(data: &[u8]) {
    let Ok(transaction) = TransactionBytes::read(data) else {
        return;
    };

    // The byte layer is intentionally lossless, including for unknown V7 bundle types.
    let mut encoded = Vec::new();
    transaction
        .write(&mut encoded)
        .expect("a parsed transaction re-serializes");
    let reparsed =
        TransactionBytes::read(&encoded[..]).expect("the canonical byte encoding re-parses");
    assert_eq!(transaction, reparsed);
    assert_eq!(encoded, data);

    // Exercise the typed consensus boundary only for the V7 envelope. Invalid or incomplete
    // cryptographic payloads are expected to be rejected; the oracle is that validation never
    // panics and never changes the successful byte-layer result.
    if transaction.version() == TxVersion::V7 {
        let _ = transaction.try_consensus_branch_id();
        let _ = transaction.validate_v7();
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() <= MAX_INPUT_BYTES {
        run(data);
    }
});
