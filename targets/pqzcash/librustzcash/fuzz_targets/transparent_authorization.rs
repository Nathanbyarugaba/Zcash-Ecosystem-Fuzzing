#![no_main]

use libfuzzer_sys::fuzz_target;
use zcash_script::script::Code;
use zcash_transparent::{
    address::Script,
    bundle::pq::{self, bonsai, Commitment, SpendBody},
};

const MAX_INPUT_BYTES: usize = 128 * 1024;

fn run(data: &[u8]) {
    let mut public_key = [0u8; bonsai::PUBLIC_KEY_BYTES];
    for (index, byte) in public_key.iter_mut().enumerate() {
        *byte = data.get(index).copied().unwrap_or_default();
    }
    let key = bonsai::PublicKey::from_array(public_key);
    let body = SpendBody::SingleKey(key);
    let encoded_body = body.to_body();
    let parsed = SpendBody::parse(&encoded_body).expect("a generated single-key body parses");
    assert_eq!(parsed, body);
    assert_eq!(parsed.commitment(), Commitment::from_body(&encoded_body.0));
    assert_eq!(parsed.keys(), &[key]);

    let signature_len = data
        .get(bonsai::PUBLIC_KEY_BYTES)
        .copied()
        .map(usize::from)
        .unwrap_or_default()
        .min(bonsai::SIGNATURE_BYTES);
    let signature = data
        .get(bonsai::PUBLIC_KEY_BYTES + 1..)
        .unwrap_or_default()
        .iter()
        .copied()
        .take(signature_len)
        .collect::<Vec<_>>();
    let input = pq::input_script(&[&signature], &encoded_body)
        .expect("bounded arguments and a generated body encode");
    let Script(script_bytes) = input;
    assert!(!script_bytes.0.is_empty());

    // A changed body has a changed commitment. The mutation is intentionally restricted to the
    // key bytes, so this remains a valid single-key template.
    let mut mutated = encoded_body.0.clone();
    if let Some(byte) = mutated.get_mut(1) {
        *byte ^= data.first().copied().unwrap_or(1).max(1);
    }
    let other = SpendBody::parse(&Code(mutated)).expect("the mutated key body still parses");
    assert_ne!(other.commitment(), body.commitment());
}

fuzz_target!(|data: &[u8]| {
    if data.len() <= MAX_INPUT_BYTES {
        run(data);
    }
});
