#![no_main]

//! Zallet public configuration boundary harness.
//!
//! This uses only synthetic configuration values. It never opens a wallet
//! database, creates key material, starts JSON-RPC, or contacts a chain.

use std::num::{NonZeroU32, NonZeroUsize};

use libfuzzer_sys::fuzz_target;
use zallet_core::config::ZalletConfig;

const MAX_INPUT_BYTES: usize = 64 * 1024;

fn word(data: &[u8], offset: usize) -> u32 {
    let mut bytes = [0u8; 4];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = data.get(offset + index).copied().unwrap_or(0);
    }
    u32::from_le_bytes(bytes)
}

fn synthetic_config(data: &[u8]) -> ZalletConfig {
    let mut config = ZalletConfig::default();
    config.backend = Some("zebra".parse().expect("zebra is a valid backend name"));

    let trusted = word(data, 0);
    let untrusted = word(data, 4);
    config.builder.trusted_confirmations = Some(trusted);
    config.builder.untrusted_confirmations = Some(untrusted);
    config.builder.tx_expiry_delta = Some((word(data, 8) as u16).max(1));
    config.builder.limits.orchard_actions = Some(word(data, 12) as u16);

    config.external.broadcast = Some(data.first().is_none_or(|byte| byte & 1 == 0));
    config.external.notify = Some(format!("synthetic-notify-{:08x}", word(data, 16)));
    config.indexer.validator_address = Some("127.0.0.1:8232".into());
    config.rpc.async_operation_limit = Some(word(data, 20) as usize);
    config.rpc.timeout = Some(u64::from(word(data, 24)));
    config.sync.lock_threshold = Some(word(data, 28));
    config.sync.recover_batch_size = NonZeroU32::new(word(data, 32));
    config.database.max_connections = NonZeroUsize::new(
        usize::try_from(word(data, 36)).expect("u32 fits usize on supported targets"),
    );
    config
}

fn assert_canonical_config(config: &ZalletConfig) {
    let encoded = toml::to_string(config).expect("synthetic Zallet config must serialize");
    let reparsed: ZalletConfig =
        toml::from_str(&encoded).expect("serialized Zallet config must parse");
    let reencoded = toml::to_string(&reparsed).expect("reparsed Zallet config must serialize");
    assert_eq!(encoded, reencoded);
    let _ = reparsed.builder.confirmations_policy();
    let _ = reparsed.consensus.network();
    let _ = reparsed.external.broadcast();
    let _ = reparsed.rpc.timeout();
    let _ = reparsed.sync.recover_batch_size();
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    if let Ok(text) = std::str::from_utf8(data) {
        if let Ok(config) = toml::from_str::<ZalletConfig>(text) {
            assert_canonical_config(&config);
        }
    }

    let config = synthetic_config(data);
    assert_canonical_config(&config);
});
