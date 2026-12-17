# Release notes

Both packages publish through anvil with OIDC trusted publishing and a SLSA
provenance attestation. No tokens, no OTP.

## Published

| package | version | workflow | tag form |
|---|---|---|---|
| `@forgesworn/range-proof-wasm` | 0.2.2 | `release.yml` | `vX.Y.Z` |
| `@forgesworn/range-proof-native` | 0.1.1 | `release-native.yml` | `native-vX.Y.Z` |

Both trusted publishers are configured for repository
`forgesworn/range-proof-native` with direct publish granted
(`--allow-publish`). Verify with `npm trust list <package>` rather than
assuming.

Each package's first publish was manual, because npm has no pending-publisher
mechanism: a trusted publisher can only be created once the package exists.
Everything after that goes through CI. `scripts/publish-native.sh` exists only
for a future bootstrap and is not used for normal releases.

## Releasing the native addon

```sh
gh workflow run release-native.yml -f tag=native-vX.Y.Z
```

The workflow passes `package-json: bindings/node/package.json` so anvil packs
the addon rather than the wasm package at the repository root, and
`tag-prefix: native-` so the two packages' versions can share one tag
namespace. Both inputs landed in anvil v0.11.0 and v0.11.1.

Use a dry run first when anything about the inputs has changed:

```sh
gh workflow run release-native.yml -f tag=native-vX.Y.Z -f dry-run=true
```

A dry run executes every gate and skips the publish, but it still writes the
GitHub Release body from `bindings/node/CHANGELOG.md`.

Releases are dispatched by hand. `auto-release.yml` covers the wasm package
only; deriving native versions from commits would need its own tag-prefix
handling.

## What provenance covers

The attestation covers the tarball CI packed, not the binaries inside it. The
five prebuilds are committed artefacts, so the claim is "this tarball was built
from this repository at this commit", not "these binaries were compiled by this
workflow". Closing that gap means rebuilding the prebuilds on the runner and
diffing them against the committed ones before packing, which is a separate
change.

## Settled: one package, five prebuilds

Not one package per platform. The convention would need a trusted publisher and
a manual first publish for each of five new packages; bundling costs about
1.4 MB packed and one trust. Revisit if the tarball size starts to matter.

## Before tagging

- Re-run the suites on the M4: core, Node binding, wasm Node, wasm browser.
- `npm pack --dry-run` the package and read the file list. An earlier pass
  caught a missing README and an export pointing at a directory that was not
  shipped.
- Check the tag does not already exist. Versions are not reusable.
