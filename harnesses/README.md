# Harness contract

An adapter is the smallest project-specific piece of code that turns an
upstream API into a target described by the registry. It must expose the same
behavior whether it runs under a local engine, ClusterFuzzLite, OSS-Fuzz, or a
future worker.

## Required properties

- deterministic for a fixed input, seed, upstream revision, and toolchain;
- no network, wall-clock, host filesystem, or ambient secret dependencies;
- explicit input and resource bounds;
- no logging of secret scalars, wallet seeds, or signing nonces;
- a stable target ID matching `manifests/targets.json`;
- a replay command that accepts the artifact envelope;
- a semantic oracle whenever a crash-only oracle would miss the bug class.

## Input conventions

### Byte target

Use for parsers and codecs. The fuzzer owns the byte slice; the target must not
retain it after the call. Reject or bound oversized data before expensive work.

### Structured target

Use a deterministic decoder or `Arbitrary` implementation to produce bounded
typed values. Keep a raw-byte fallback so malformed encodings still reach the
parser boundary.

### Scenario target

Use a versioned state-machine input. Each action must have a bounded cost and a
defined valid/invalid transition. A scenario failure must identify the first
unexpected observation, not only the final process exit.

### Differential target

Run independent implementations or code paths with the same normalized input.
The comparison key must include network, protocol version, activation height,
and normalization version. Human-readable errors are diagnostic fields, not
the primary equality relation.

## Replay command

Adapters should document a command in this shape:

```sh
zfuzz replay --artifact artifacts/<digest> --target <target-id> --offline
```

The initial CLI is intentionally not implemented yet; the contract is defined
so adapters can be added without inventing incompatible commands.

## Expected result classes

```text
Accepted
Rejected(<stable class>)
Panicked
SanitizerFailure(<kind>)
TimedOut
ResourceExceeded
DifferentialMismatch(<class>)
InvariantViolation(<name>)
HarnessError(<class>)
```

Do not convert a harness error into a valid rejection. That hides broken
coverage and creates false confidence.
