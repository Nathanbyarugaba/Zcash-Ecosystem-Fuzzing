# Ironwood Lean proof-byte scenario runner

Ironwood exposes a useful formal decoder boundary as
`readProof? : ProofReader ...`, where `ProofReader` is
`StateT (List UInt8) Option`. There is no ready-made Lean/libFuzzer ABI in the
checkout, so this adapter launches Lean for each bounded input and classifies
the exact state/consumption result. It is a process-based scenario runner, not
in-process fuzzing.

## Run

```sh
lake build FixtureCheck  # first run only; fetch/build pinned Lake dependencies
python3 targets/ironwood/scenario-runner/fuzz_proof_bytes.py \
  --ironwood-root /path/to/ironwood \
  --input /path/to/input.bin
```

Alternatively pass `--prepare` to perform that build from the adapter. Keep
the preparation step outside the per-input timeout: the generated formal
fixture modules are large, and a cold Lake checkout can take minutes before
the warm decoder process becomes usable.

Use `--fixture multi-action` for the second committed public fixture family.
Inputs are capped at 32 KiB by default. `lake env lean` uses the selected
Ironwood checkout's `lean-toolchain` and Lake environment; capture those
revisions in a scenario artifact.

This lane checks decoder behavior and consumption only. A Lean acceptance is
evidence about this named formal boundary, not a claim that the entire Rust
node, circuit, or consensus implementation is proven correct.
