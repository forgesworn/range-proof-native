import type { RangeProof } from './index.js';

/**
 * Test-only: replay the golden-vector stream instead of the OS RNG.
 * Never use in production: reproducible proofs destroy unlinkability.
 */
export function createRangeProofSeeded(
  value: number,
  min: number,
  max: number,
  bindingContext: string | undefined,
  seed: string
): RangeProof;
