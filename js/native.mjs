// Node build of the wasm binding, for testing and for servers that prefer wasm
// to the native addon.

import { createRequire } from 'node:module';
import { makeApi } from './api.mjs';

const require = createRequire(import.meta.url);
const wasm = require('../pkg-node/range_proof.js');
const api = makeApi(wasm);

export const {
  createRangeProof,
  verifyRangeProof,
  createAgeRangeProof,
  verifyAgeRangeProof,
  commit,
  verifyCommitment,
  serializeRangeProof,
  deserializeRangeProof,
  RangeProofError,
  ValidationError,
  CryptoError,
} = api;

export default api;
