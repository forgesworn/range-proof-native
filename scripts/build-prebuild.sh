#!/usr/bin/env bash
# build-prebuild.sh — build one platform's addon binary reproducibly.
#
# Used by CI to prove the committed prebuilds are exactly what this source
# produces, and by the M4 for the two macOS binaries. Byte-equality across
# machines needs three things, all of which live here or in
# rust-toolchain.toml:
#
#   1. the same rustc (rust-toolchain.toml pins the channel);
#   2. no absolute build paths in the binary (RUSTFLAGS remaps the
#      workspace onto "." so /home/runner/work/... never lands in a panic
#      message);
#   3. the same cargo profile (the workspace sets lto, codegen-units 1,
#      panic abort).
#
# Usage: scripts/build-prebuild.sh <key> [target]
#   key      one of darwin-arm64, darwin-x64, linux-x64-gnu,
#            linux-arm64-gnu, win32-x64-msvc
#   target   optional rust target triple when cross-compiling
#
# Writes the binary to bindings/node/prebuilds/<key>/range-proof.node and
# prints its sha256 on the last line.

set -euo pipefail

key="${1:?usage: build-prebuild.sh <key> [target]}"
target="${2:-}"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# Absolute paths must not reach the binary. Remapping the workspace (and
# the cargo registry, which lives outside it) onto relative roots makes
# two machines build the same bytes.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$root=. --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"

binary_name() {
  case "$key" in
    darwin-*)      printf 'librange_proof_node.dylib' ;;
    win32-x64-msvc) printf 'range_proof_node.dll' ;;
    *)              printf 'librange_proof_node.so' ;;
  esac
}

if [[ -n "$target" ]]; then
  case "$target" in
    aarch64-unknown-linux-gnu)
      export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER:-aarch64-linux-gnu-gcc}"
      ;;
  esac
  cargo build --release --locked -p range-proof-node --target "$target"
  built="target/$target/release/$(binary_name)"
else
  cargo build --release --locked -p range-proof-node
  built="target/release/$(binary_name)"
fi

[[ -f "$built" ]] || { echo "error: expected binary at $built" >&2; exit 1; }

out="bindings/node/prebuilds/$key/range-proof.node"
mkdir -p "$(dirname "$out")"
cp "$built" "$out"

# A PE image carries the linker's build time and a per-build PDB GUID, so two
# otherwise identical builds never match byte for byte. Blank those fields;
# the PDB is not shipped, so nothing that loads the addon is affected.
if [[ "$key" == win32-* ]]; then
  python="$(command -v python3 || command -v python)"
  "$python" "$root/scripts/normalise-pe.py" "$out"
fi

case "$(uname -s)" in
  Darwin) shasum -a 256 "$out" | awk '{print $1}' ;;
  *)      sha256sum "$out" | awk '{print $1}' ;;
esac
