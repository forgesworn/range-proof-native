// Checks a built browser artifact against the golden vectors.
//
//   node test/artifact.mjs [dir]
//
// Byte identity across rustc versions is not achievable, so the guarantee is
// behavioural: whatever is committed in pkg-web must reproduce every vector,
// and so must a fresh build.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';

import { encodeCreateInput, decodeProof } from '../js/codec.mjs';

const dir = process.argv[2] ?? new URL('../pkg-web', import.meta.url).pathname;
const base = pathToFileURL(dir.endsWith('/') ? dir : dir + '/');
const pkg = await import(new URL('range_proof.js', base).href);
await pkg.default({ module_or_path: readFileSync(new URL('range_proof_bg.wasm', base)) });

const vectors = JSON.parse(readFileSync(new URL('../vectors/range-proof-v1.json', import.meta.url)));

function canonical(proof) {
  const bit = (b) => ({ commitment: b.commitment, e0: b.e0, s0: b.s0, e1: b.e1, s1: b.s1 });
  return {
    ...proof,
    lowerProof: proof.lowerProof.map(bit),
    upperProof: proof.upperProof.map(bit),
    context: proof.context ?? null,
  };
}

for (const c of vectors.cases) {
  const bytes = pkg.create_range_proof_seeded(
    encodeCreateInput(c.value, c.min, c.max, c.context),
    c.seed
  );
  assert.deepEqual(canonical(decodeProof(bytes)), canonical(c.proof), `${c.name}: bytes`);
  assert.equal(
    pkg.verify_range_proof(bytes, c.min, c.max, c.context),
    true,
    `${c.name}: verifies`
  );
}

console.log(`artifact ${dir}: ${vectors.cases.length} golden vectors reproduced`);
