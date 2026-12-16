# Changelog

## 0.1.1

First release published from CI through anvil, with an SLSA provenance
attestation and a reproducible-tarball check across two runners.

- Packaging now runs in `bindings/node`, so `npm pack` and `npm publish`
  operate on the addon rather than the wasm package at the repository
  root.
- Adds `serializeRangeProof` and `deserializeRangeProof`, mirroring the
  reference validations.
- Adds `RangeProofError`, `ValidationError` and `CryptoError`, mapped
  onto native failures.
- Adds an ESM entry point that shares the CommonJS addon.

## 0.1.0

First manual publish, to claim the package name before a trusted
publisher could be configured. Contains the napi-rs binding for the Rust
core with byte-identical proofs against `@forgesworn/range-proof`.
