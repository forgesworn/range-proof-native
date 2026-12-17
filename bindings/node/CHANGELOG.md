# Changelog

## 0.1.3

The darwin binaries are now the ones the release gate rebuilds, so all five
prebuilds are verified on every release rather than three.

- Prebuild verification covers the macOS pair on a self-hosted runner.
- The darwin binaries were rebuilt in the runner's checkout: cargo's metadata
  hash includes the workspace path, so a build elsewhere produces different
  bytes even with paths remapped.

## 0.1.2

Binaries rebuilt so anyone can reproduce them, which is what lets the SLSA
attestation cover them and not just the tarball.

- `rust-toolchain.toml` pins rustc, and every prebuild is built by
  `scripts/build-prebuild.sh`, which remaps absolute build paths.
- Windows PE timestamps and the CodeView GUID are blanked, so two builds
  of the same source are byte-identical.
- The release workflow now rebuilds every hosted prebuild and refuses to
  publish if any differs from the committed binary.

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
