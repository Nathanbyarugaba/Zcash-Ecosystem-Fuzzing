# zcashd adapter

The zcashd adapter is deliberately separate from the Rust workspace. Start
with small native parsing and serialization targets under the upstream
`src/fuzzing` boundary, using a pinned source revision and a reproducible
Autotools build.

Primary references:

- [zcashd repository](https://github.com/zcash/zcash)
- [Autotools fuzz configuration](https://github.com/zcash/zcash/blob/master/configure.ac)

The repository status and maintenance path must be checked before treating this
as an actively maintained continuous integration target. Do not silently use a
moving `master` checkout. Begin with ASan/UBSan native parsing, then add
consensus comparisons only after the source revision and activation context are
explicit.
