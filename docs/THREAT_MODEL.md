# Threat model

## Assets

- consensus agreement and state-transition correctness;
- private keys, wallet seeds, FROST shares, and signing nonces;
- reproducibility and integrity of crash artifacts;
- contributor workstations and CI runners;
- corpus provenance, licenses, and privacy metadata;
- availability of the fuzzing service itself.

## Threats in scope

- malformed or adversarial protocol inputs causing crashes, hangs, excessive
  allocation, or unsafe behavior;
- consensus or parsing disagreement between supported implementations or
  versions;
- FROST state-machine misuse, nonce reuse after retries/restarts, or unsafe
  handling of invalid packages;
- malicious corpus entries or build dependencies compromising a runner;
- accidental publication of secrets or identifying transaction data;
- flaky or non-reproducible findings that waste maintainer time.

## Out of scope for ordinary fuzzing

- proof of constant-time execution;
- formal proof of circuit or consensus soundness;
- cryptographic key compromise or real-wallet testing;
- production network scanning, peer abuse, or denial-of-service campaigns;
- declaring an upstream vulnerability publicly.

## Security controls

- Run harnesses in disposable, least-privilege, network-disabled sandboxes by
  default.
- Use synthetic deterministic keys and a test-only RNG. Never load secrets from
  environment variables or the host filesystem.
- Enforce CPU, wall-clock, memory, file-size, process-count, and output limits.
- Verify upstream source and corpus checksums before use; pin hosted images by
  digest and generate SBOMs for release images.
- Keep dependency review separate from fuzz findings; use lockfiles and
  vulnerability scanners as supporting controls, not as proof of safety.
- Redact before upload and require a human review for corpus promotion.
- Quarantine a target on repeated flakiness or unexplained nondeterminism.

## Trust boundaries

```text
untrusted input/corpus
        |
 disposable runner  -- no secrets, no network --> target process
        |
 normalized observation --> artifact redactor --> public/private store
```

The target under test is not trusted. A sanitizer report, stack trace, or
stdout stream may contain sensitive data and must pass through redaction before
leaving the runner.
