// Browser entry. The module must be initialised before use, because loading the
// wasm binary is asynchronous; call ready() once, then use the returned API
// synchronously.
//
//   import { ready } from '@forgesworn/range-proof-wasm';
//   const rp = await ready();
//   const proof = rp.createRangeProof(42, 0, 255);

import init, * as wasm from '../pkg-web/range_proof.js';
import { makeApi } from './api.mjs';
import { RangeProofError, ValidationError, CryptoError } from './errors.mjs';

let api = null;

/** Initialise the module. Optional argument is a URL or the wasm bytes. */
export async function ready(moduleOrPath) {
  if (moduleOrPath === undefined) {
    await init();
  } else {
    await init({ module_or_path: moduleOrPath });
  }
  api = makeApi(wasm);
  return api;
}

function current() {
  if (api === null) throw new Error('range-proof wasm: call ready() before using the API');
  return api;
}

export const createRangeProof = (...args) => current().createRangeProof(...args);
export const verifyRangeProof = (...args) => current().verifyRangeProof(...args);
export const createAgeRangeProof = (...args) => current().createAgeRangeProof(...args);
export const verifyAgeRangeProof = (...args) => current().verifyAgeRangeProof(...args);
export const commit = (...args) => current().commit(...args);
export const verifyCommitment = (...args) => current().verifyCommitment(...args);
export const serializeRangeProof = (...args) => current().serializeRangeProof(...args);
export const deserializeRangeProof = (...args) => current().deserializeRangeProof(...args);
export { RangeProofError, ValidationError, CryptoError };
