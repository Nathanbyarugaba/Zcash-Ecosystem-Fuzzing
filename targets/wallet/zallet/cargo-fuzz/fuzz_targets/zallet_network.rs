#![no_main]

//! Zallet regtest network-parameter boundary harness.
//!
//! Regtest upgrade schedules are represented as public text in configuration
//! files. This target checks malformed parameter handling, canonical text
//! round trips, and construction of the wallet's local consensus network.

use libfuzzer_sys::fuzz_target;
use zallet_core::{config::ConsensusSection, network::RegTestNuParam};

const MAX_INPUT_BYTES: usize = 16 * 1024;
const REGTEST_BRANCH_IDS: [&str; 5] = [
    "5ba81b19", // NU5
    "76b809bb", // NU6
    "2bb40e60", // NU6.3
    "f5b9230b", // NU7
    "e9ff75a6", // NU8
];

fn word(data: &[u8], offset: usize) -> u32 {
    let mut bytes = [0u8; 4];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = data.get(offset + index).copied().unwrap_or(0);
    }
    u32::from_le_bytes(bytes)
}

fn regtest_config(data: &[u8]) -> String {
    let mut output = String::from("network = \"regtest\"\nregtest_nuparams = [\n");
    for (index, branch_id) in REGTEST_BRANCH_IDS.iter().enumerate() {
        let height = word(data, index * 4) % 10_000_000;
        output.push_str(&format!("    \"{branch_id}:{height}\",\n"));
    }
    output.push_str("]\n");
    output
}

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }

    if let Ok(text) = std::str::from_utf8(data) {
        let _ = toml::from_str::<ConsensusSection>(text);
    }

    for index in 0..8 {
        let candidate = format!(
            "{:08x}:{}",
            word(data, index * 8),
            word(data, index * 8 + 4)
        );
        if let Ok(parameter) = RegTestNuParam::try_from(candidate) {
            let canonical: String = parameter.into();
            assert!(RegTestNuParam::try_from(canonical).is_ok());
        }
    }

    let text = regtest_config(data);
    let schedule: ConsensusSection =
        toml::from_str(&text).expect("fixed regtest branch IDs must parse");
    let _network = schedule.network();
});
