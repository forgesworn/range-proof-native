export interface BitProof {
  commitment: string;
  e0: string;
  s0: string;
  e1: string;
  s1: string;
}

export interface RangeProof {
  commitment: string;
  min: number;
  max: number;
  bits: number;
  lowerProof: BitProof[];
  upperProof: BitProof[];
  lowerCommitment: string;
  upperCommitment: string;
  sumBindingE: string;
  sumBindingS: string;
  commitBindingE: string;
  commitBindingS: string;
  context?: string;
}

export interface PedersenCommitment {
  commitment: string;
  blinding: string;
  value: number;
}

export function createRangeProof(value: number, min: number, max: number, bindingContext?: string): RangeProof;
export function verifyRangeProof(
  proof: RangeProof,
  expectedMin: number,
  expectedMax: number,
  expectedBindingContext?: string
): boolean;
export function createAgeRangeProof(age: number, ageRange: string, subjectPubkey?: string): RangeProof;
export function verifyAgeRangeProof(proof: RangeProof, expectedAgeRange: string, expectedSubjectPubkey?: string): boolean;
export function commit(value: number, blinding?: bigint): PedersenCommitment;
export function verifyCommitment(commitment: string, value: number, blinding: string): boolean;

/** Test-only: replay the golden-vector stream instead of the OS RNG. */
export function createRangeProofSeeded(
  value: number,
  min: number,
  max: number,
  bindingContext: string | undefined,
  seed: string
): RangeProof;
