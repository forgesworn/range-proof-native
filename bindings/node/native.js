'use strict';

// Resolves the addon: a committed prebuild for this platform, else a local
// cargo build. Shared by the package entry and the test-only entry.

const fs = require('node:fs');
const path = require('node:path');

// Prebuilt binaries ship for each supported target; a local build is the
// fallback for development.
function targetKeys() {
  const platform = process.platform;
  const arch = process.arch;
  if (platform === 'linux') {
    const report = process.report?.getReport?.();
    const libc = report?.header?.glibcVersionRuntime ? 'gnu' : 'musl';
    // Try the detected libc first, then the other, so a runner with a
    // stripped report still finds a usable binary.
    return [`linux-${arch}-${libc}`, `linux-${arch}-${libc === 'gnu' ? 'musl' : 'gnu'}`];
  }
  if (platform === 'win32') return [`win32-${arch}-msvc`];
  return [`${platform}-${arch}`];
}

function loadNative() {
  for (const key of targetKeys()) {
    const prebuilt = path.join(__dirname, 'prebuilds', key, 'range-proof.node');
    if (fs.existsSync(prebuilt)) return require(prebuilt);
  }
  const local = path.join(__dirname, 'range-proof.node');
  if (fs.existsSync(local)) return require(local);
  const available = fs.existsSync(path.join(__dirname, 'prebuilds'))
    ? fs.readdirSync(path.join(__dirname, 'prebuilds')).join(', ')
    : 'none';
  throw new Error(
    `No native build for ${targetKeys()[0]} (available: ${available}). ` +
      'Build it with cargo, or use @forgesworn/range-proof-wasm.'
  );
}

const native = loadNative();
module.exports = native;
