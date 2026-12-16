# Release notes and packaging plan

Neither package is published. This records what publishing requires so the
decision is made deliberately rather than as a side effect of merging.

## What is published

`@forgesworn/range-proof-wasm` 0.1.1 is on npm, published through anvil with a
SLSA provenance attestation. 0.1.0 was a one-off manual publish to claim the
name, because npm has no pending-publisher mechanism: a trusted publisher can
only be configured once the package exists. 0.1.1 is the first release to carry
provenance, and every later release goes the same way.

The trusted publisher is configured for repository `forgesworn/range-proof-native`
and workflow `release.yml`, with direct publish granted (`--allow-publish`) so
anvil does not have to stage and wait for a maintainer approval.

Releases are dispatched by hand for now:

```sh
gh workflow run release.yml -f tag=vX.Y.Z
```

Adding `auto-release.yml` would let anvil derive versions from the conventional
commits on main; that is a choice, not a requirement.

`@forgesworn/range-proof-native` 0.1.0 is on npm: 15 files, 3.2 MB unpacked, all
five prebuilds included, with an integrity matching the local build exactly. It
now carries prebuilt binaries for five targets
in `bindings/node/prebuilds`, selected by a loader at require time, so nothing
is compiled at install. CI runs the parity suite against the committed prebuild
on Linux and Windows before building from source, and the macOS arm64 binary is
what the M4 itself runs. The package name does not exist on npm yet, so its
first publish has the same manual bootstrap as the wasm package had.

## The decision for the native package

Native releases are manual for now. Anvil packs from the repository root, so it
can publish the wasm package but never `bindings/node`; until the addon has its
own repository, releases run `scripts/publish-native.sh` and cannot carry a
provenance attestation. Configuring a trusted publisher for it against this
repo's `release.yml` would be wrong, because that workflow would publish the
wasm package instead.

Settled: one package with all five binaries, not one package per platform. The
per-platform convention would need a trusted publisher and a manual first
publish for each of five new packages; bundling costs about 3 MB of tarball and
one trust instead. Revisit only if the tarball size starts to matter.

## Before publishing anything

- Decide the option above.
- Create the repository and set up the release path through anvil, which
  publishes with OIDC trusted publishing. No tokens, no OTP.
- Check tags: anvil bumps versions on a `feat:`/`fix:` merge to main. Verify the
  release tag rather than reusing an old one.
- `npm pack --dry-run` both packages and read the file list. A previous pass
  caught two defects this way: missing READMEs, and a wasm export whose module
  needed a directory that was not shipped.
- Re-run all four suites on the M4 before tagging: core, Node binding, wasm
  Node, wasm browser.

## Versioning note

Adding the `./testing` subpath to `@forgesworn/range-proof` is additive, so a
minor bump is correct and every caret range in the ecosystem tolerates it.
