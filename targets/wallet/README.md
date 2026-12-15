# Wallet and light-client adapters

Wallet-adjacent fuzzing must stay synthetic and offline. The first surfaces are
address parsing, transaction construction inputs, scanning/filtering messages,
and the protobuf/gRPC boundary used by light clients.

Primary references:

- [librustzcash](https://github.com/zcash/librustzcash)
- [`zcash_address`](https://github.com/zcash/librustzcash/tree/main/components/zcash_address)
- [`zcash_client_backend`](https://github.com/zcash/librustzcash/tree/main/zcash_client_backend)
- [lightwalletd](https://github.com/zcash/lightwalletd)

The initial lightwalletd adapter is [`lightwalletd/`](lightwalletd/). It uses
Go-native fuzzing against the exported bounded protobuf codec and raw Zcash
block parser, with synthetic offline inputs only. Server integration,
zcashd-RPC behavior, and wallet persistence belong in separate process-based
scenario lanes.

The initial Zallet adapter is [`zallet/`](zallet/). It fuzzes public
`zallet-core` configuration and regtest network-schedule APIs in-process. It
does not open wallet databases, create keys, start RPC, or contact a chain.

Never use a user wallet, mainnet seed, imported backup, or real personal data
as a corpus source. Use deterministic synthetic keys and publish only fixtures
whose license and provenance are clear.
