// ESM entry. The addon itself is CommonJS, so this re-exports the same single
// instance rather than loading it twice.

import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const api = require('./index.js');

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
