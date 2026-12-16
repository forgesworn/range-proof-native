# @forgesworn/range-proof-wasm

WebAssembly build of [`@forgesworn/range-proof`](https://www.npmjs.com/package/@forgesworn/range-proof). Proofs are byte-identical to the reference, and it runs in browsers without a native addon.

Loading the module is asynchronous, so initialise once and use the returned API synchronously:

```js
import { ready } from '@forgesworn/range-proof-wasm';

const rp = await ready();
const proof = rp.createRangeProof(25, 18, 150, 'subject-pubkey');
rp.verifyRangeProof(proof, 18, 150, 'subject-pubkey'); // true
```

About 20x faster than the TypeScript reference, and about 2.8x slower than the native addon. The wasm binary is 170 KB, roughly 52 KB gzipped.

## Verification caveat

`verifyRangeProof` takes the commitment from the proof itself. Anchor it to externally known state, and take the expected range and binding context from your own policy.
