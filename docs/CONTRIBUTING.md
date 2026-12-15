# Contributing

## Add a target

1. Read the domain note in `targets/` and confirm the target is in scope for a
   validator, protocol, wallet, light-client, or FROST implementation.
2. Add a registry entry before adding backend-specific CI.
3. Choose the narrowest input layer that reaches the intended code.
4. Define a semantic oracle and expected malformed-input behavior.
5. Set `status` from this repository's adapter state and, when useful, set
   `maturity` separately (`implemented`, `prototype`, `model`,
   `specification`, or `planned`). Never label a model or draft protocol as
   deployed code.
6. Add synthetic seeds and record provenance, license, and checksums. Never add
   real wallet data or private signing material.
7. Add a replay fixture and a bounded smoke command.
8. Run `make validate` and document the upstream revision and toolchain.

## Target quality bar

A target is ready for continuous campaigns only when it is deterministic under
the documented environment, has explicit resource limits, produces useful
coverage or semantic reach, and has a maintainer who owns triage.

## Findings

Keep minimized artifacts private until the affected upstream maintainers have
been contacted through their security process. Public regression fixtures must
be redacted, synthetic where possible, and accompanied by the exact revision
that reproduces them.

## Pull requests

Keep changes focused. Do not silently change corpus semantics, downgrade
sanitizers, or make network access a default. Explain whether a change affects
only metadata, local adapters, CI, or hosted operations.
