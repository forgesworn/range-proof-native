# @forgesworn/range-proof-native

Native implementation of [`@forgesworn/range-proof`](https://www.npmjs.com/package/@forgesworn/range-proof), built in Rust. Same API, and proofs are byte-identical to the reference for the same inputs.

Roughly 58x faster at proving and 82x at verifying a 32-bit range (5.7 ms and 5.0 ms against 333 ms and 408 ms).

```js
const { createRangeProof, verifyRangeProof } = require('@forgesworn/range-proof-native');

const proof = createRangeProof(25, 18, 150, 'subject-pubkey');
verifyRangeProof(proof, 18, 150, 'subject-pubkey'); // true
```

The reference's `serializeRangeProof`, `deserializeRangeProof` and error classes are all present, and an ESM entry is available for `import` users.

## Verification caveat

`verifyRangeProof` takes the commitment from the proof itself. Anchor `proof.commitment` to externally known state, and take the expected range and binding context from your own policy. A `true` result alone does not say whose commitment it is.

## Platforms

Prebuilt binaries ship for darwin-arm64, darwin-x64, linux-x64-gnu, linux-arm64-gnu and win32-x64-msvc, selected at load time. A locally built `range-proof.node` is used as a fallback in development. Linux musl and other architectures are not built; use the wasm package there.

## Test-only entry

`@forgesworn/range-proof-native/testing` exposes `createRangeProofSeeded`, which replays a fixed nonce stream. Never use it in production: reproducible proofs destroy unlinkability for the prover.
