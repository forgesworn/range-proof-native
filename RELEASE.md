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

The attestation covers the tarball CI packed. Since 0.1.2 it also covers the
binaries inside it, because they are reproducible: `release-native.yml` refuses
to publish unless every hosted prebuild rebuilds byte for byte from that tag.

Three things make the bytes reproducible: `rust-toolchain.toml` pins rustc,
`scripts/build-prebuild.sh` remaps absolute build paths out of the binary, and
Windows PE timestamps plus the CodeView GUID are blanked
(`scripts/normalise-pe.py`) because the PDB never ships.

The macOS pair runs on a self-hosted runner (`m4-darwin`), because this
account has no hosted macOS runners: GitHub rejects `macos-14` as an
unsupported configuration. One arm64 machine builds both keys, since the Apple
SDK cross-compiles to x86_64.

That job is reachable only from the release workflow, which a maintainer
dispatches. Never put the `m4-darwin` label on a `pull_request` job: on a
public repository that would let a fork run code on the machine.

The darwin binaries are path-dependent. Cargo mixes the workspace path into
each crate's metadata hash, so a build under `~/actions-runner/_work` does not
match one under `~/WebstormProjects`, even with paths remapped. The runner's
checkout is therefore the canonical build location: if the runner is reinstalled
somewhere else, the gate will report a mismatch and the darwin binaries need
rebuilding and committing from the new path.

Cut releases with the script rather than by hand:

```sh
scripts/release-native.sh 0.1.3             # bump, tag, push, dispatch
scripts/release-native.sh 0.1.3 --dry-run   # same, but publish nothing
scripts/release-native.sh --check           # local darwin rebuild only
```

The script rebuilds both darwin keys and refuses to tag unless the committed
binaries are exactly what it produced, checks the version has a changelog
section, that main is clean and level with origin, that the tag is unused, and
finally that the pushed tag points at the commit it just pushed. That last check
exists because `native-v0.1.2` was first tagged on a commit that a rebase had
left behind.

Runner setup, once per machine:

```sh
mkdir -p ~/actions-runner && cd ~/actions-runner
curl -fsSLO https://github.com/actions/runner/releases/download/v2.334.0/actions-runner-osx-arm64-2.334.0.tar.gz
tar -xzf actions-runner-osx-arm64-2.334.0.tar.gz
./config.sh --url https://github.com/forgesworn/range-proof-native \
  --token <registration token> --labels m4-darwin --unattended --replace
./svc.sh install && ./svc.sh start
```

`gh api -X POST repos/forgesworn/range-proof-native/actions/runners/registration-token --jq .token`
prints the token, which expires within an hour.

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
