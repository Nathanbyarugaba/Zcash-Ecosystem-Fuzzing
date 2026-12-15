# lightwalletd Go fuzz adapter

This independent Go-native fuzz package targets the public lightwalletd
protobuf/gRPC and raw-block parsing boundaries. It uses a local checkout via a
Go module `replace` directive, so it does not edit the upstream repository or
start a network service.

Targets:

- `FuzzLightwalletdProtobuf` exercises `frontend.BoundedCodec` over bounded
  request types plus ordinary light-client messages. Successful decodes are
  checked against canonical protobuf round trips; excessive repeated fields
  must fail before unbounded allocation.
- `FuzzLightwalletdBlockParser` exercises `parser.Block.ParseFromSlice`, checks
  deterministic consumption and projection, and marshals successful compact
  block projections.

All inputs and seeds are synthetic. The harness does not connect to zcashd,
lightwalletd, a gRPC endpoint, or a wallet database.

## Run

```sh
cd /Users/nathanbyarugaba/Zcash-Ecosystem-Fuzzing
LIGHTWALLETD_ROOT=/Users/nathanbyarugaba/lightwalletd \
  targets/wallet/lightwalletd/run.sh FuzzLightwalletdProtobuf -fuzztime=30s

LIGHTWALLETD_ROOT=/Users/nathanbyarugaba/lightwalletd \
  targets/wallet/lightwalletd/run.sh FuzzLightwalletdBlockParser -fuzztime=30s
```

Use `check.sh` for a compile-only check. The attached upstream
`CONTRIBUTING.md` governs changes proposed to lightwalletd; this adapter is an
external integration and does not prepare an upstream PR.
