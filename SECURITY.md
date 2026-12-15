# Security policy

This repository is fuzzing infrastructure, not a vulnerability disclosure
channel. Do not publish a newly discovered consensus, cryptographic, wallet,
or privacy vulnerability in a public issue or pull request.

Before reporting, reproduce the behavior against the latest supported upstream
release or the current upstream main branch, record exact revisions and build
flags, and reduce the artifact without including secrets or personal data.

For a suspected vulnerability in an upstream project, use that project’s
security policy. If no policy is available, contact the maintainers privately
and provide only the minimum reproducible information. For platform bugs that
do not affect an upstream security boundary, open a public issue after
removing sensitive artifacts.

Never commit wallet seeds, private keys, FROST secret shares, real user data,
or artifacts derived from non-public transactions. Public corpora must use
synthetic keys and protocol fixtures.
