#!/usr/bin/env bash
# release-native.sh — cut a native addon release from a machine with the
# Apple SDK, and refuse to cut one that CI cannot verify.
#
# CI verifies the three hosted prebuilds on every run, but this account has no
# hosted macOS runners (GitHub rejects `macos-14` for the repository), so the
# two darwin binaries are only ever built here. This script closes that gap by
# making the local check the gate for the tag: it rebuilds both darwin keys and
# stops unless the committed binaries are exactly what it just produced.
#
# Usage:
#   scripts/release-native.sh 0.1.3            # bump, tag, push, release
#   scripts/release-native.sh 0.1.3 --dry-run  # everything except the publish
#   scripts/release-native.sh --check          # only rebuild and compare
#
# The version must already have a `## X.Y.Z` section in
# bindings/node/CHANGELOG.md; the release body is extracted from it.

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

check_darwin() {
  bash scripts/build-prebuild.sh darwin-arm64 >/dev/null
  bash scripts/build-prebuild.sh darwin-x64 x86_64-apple-darwin >/dev/null
  if [[ -n "$(git status --porcelain bindings/node/prebuilds)" ]]; then
    printf '%s\n' "$(git status --porcelain bindings/node/prebuilds)" >&2
    fail "darwin prebuilds changed: the committed binaries are not what this source produces. Commit the rebuilt binaries, in a commit of their own, before releasing."
  fi
  echo "darwin prebuilds match a fresh build"
}

if [[ "${1:-}" == "--check" ]]; then
  check_darwin
  exit 0
fi

version="${1:?usage: release-native.sh <version> [--dry-run]}"
dry_run="${2:-}"

[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "version must look like 0.1.3"
[[ "$(git rev-parse --abbrev-ref HEAD)" == "main" ]] || fail "release from main"
[[ -z "$(git status --porcelain)" ]] || fail "working tree is not clean"

grep -q "^## $version$" bindings/node/CHANGELOG.md \
  || fail "bindings/node/CHANGELOG.md has no '## $version' section; write the notes first"

git fetch --quiet origin main
[[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] || fail "main is not up to date with origin"

tag="native-v$version"
[[ -z "$(git tag --list "$tag")" ]] || fail "tag $tag already exists"
[[ -z "$(git ls-remote --tags origin "refs/tags/$tag")" ]] || fail "tag $tag already exists on the remote"

check_darwin

python="$(command -v python3 || command -v python)"
"$python" - "$version" <<'PY'
import json
import sys

path = "bindings/node/package.json"
with open(path) as handle:
    manifest = json.load(handle)
manifest["version"] = sys.argv[1]
with open(path, "w") as handle:
    json.dump(manifest, handle, indent=2)
    handle.write("\n")
PY

git add bindings/node/package.json
git commit --quiet -m "chore(release): native addon $version"
git tag "$tag"

# Tag the commit that is on main. Rebase during push must not leave the tag on
# an orphan commit, which is exactly how native-v0.1.2 nearly shipped wrong.
for attempt in 1 2 3; do
  if git pull --rebase --quiet && git push --quiet origin main && git push --quiet origin "$tag"; then
    break
  fi
  [[ "$attempt" == 3 ]] && fail "could not push main and $tag"
  sleep 4
done

[[ "$(git ls-remote origin "refs/tags/$tag" | cut -f1)" == "$(git rev-parse HEAD)" ]] \
  || fail "remote $tag does not point at HEAD; refusing to dispatch"

echo "pushed $tag at $(git rev-parse --short HEAD)"

dispatch_args=(-f "tag=$tag")
[[ "$dry_run" == "--dry-run" ]] && dispatch_args+=(-f dry-run=true)
gh workflow run release-native.yml "${dispatch_args[@]}" >/dev/null
echo "dispatched release-native.yml for $tag"
