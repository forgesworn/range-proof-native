#!/usr/bin/env bash
# First publish of @forgesworn/range-proof-native.
#
# npm cannot pre-register a trusted publisher for a package that does not exist,
# so the first release is manual and needs a one-time password. Run this from a
# terminal where npm can prompt:
#
#   bash scripts/publish-native.sh
#
# After it succeeds, configure the trusted publisher and release through anvil
# from the package's own repository.
set -euo pipefail
cd "$(dirname "$0")/../bindings/node"
npm pack --dry-run >/dev/null
npm publish --access public --provenance=false
