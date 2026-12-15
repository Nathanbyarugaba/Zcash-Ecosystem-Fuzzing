# Harness templates

These templates are intentionally small and dependency-light. Copy one into an
upstream adapter, then add the target to the registry and provide a replay
fixture. They are examples, not production crypto harnesses.

- [`rust-libfuzzer`](rust-libfuzzer) — Rust `cargo-fuzz` target shape.
- [`cpp-libfuzzer`](cpp-libfuzzer) — LLVM/libFuzzer C++ entry point.
- [`go-fuzz`](go-fuzz) — Go fuzz test shape for protocol boundaries.

Templates must never include real keys, network calls, or an assertion that
turns an expected malformed-input rejection into a failure.
