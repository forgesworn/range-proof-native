# Release notes and packaging plan

Neither package is published. This records what publishing requires so the
decision is made deliberately rather than as a side effect of merging.

## What is ready

`@forgesworn/range-proof-wasm` is publishable as it stands. It is a single
browser artifact: about 69 KB packed, no native binaries, no install script, no
platform matrix. It passes 52 parity checks through the Node wasm build and 8
through the browser build.

`@forgesworn/range-proof-native` is built and tested, but the tarball contains a
single `range-proof.node` for the machine that built it. Publishing that alone
would install a binary that cannot load on any other platform.

## The decision for the native package

Three options, in order of how much machinery they cost:

1. Platform packages, the napi-rs convention. Publish
   `@forgesworn/range-proof-native-<platform>-<arch>` for each target and list
   them in `optionalDependencies`, with a loader that picks the right one. Needs
   a CI matrix over darwin-arm64, darwin-x64, linux-x64-gnu, linux-arm64-gnu and
   win32-x64-msvc, and roughly doubles the release surface.

   The matrix exists in `.github/workflows/ci.yml` and compiles and runs the Node
   parity suite on ubuntu-latest, macos-13, macos-14 and windows-latest. It has
   not run yet because there is no remote. As a local stand-in, the addon
   cross-checks clean from the M4 for x86_64-unknown-linux-gnu,
   aarch64-unknown-linux-gnu and x86_64-pc-windows-msvc. Linux arm64 and the
   Windows runner are not covered by that check, so the first CI run is the
   evidence that matters.
2. Wasm only for cross-platform use, native addon for local and server builds.
   Ship the wasm package, leave the addon unpublished or published as a
   source build for the owner's machines. Least machinery, but Node users pay
   the 2.8x wasm penalty.
3. Compile at install time. napi-rs does not do this by default; it means a
   build toolchain on every install and the failures that follow. Not
   recommended.

The wasm package makes option 2 usable immediately.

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
