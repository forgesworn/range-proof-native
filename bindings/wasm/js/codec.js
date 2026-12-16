'use strict';

// Wire codec shared by the wasm wrapper. Must match
// bindings/wasm/src/codec.rs byte for byte.

const N = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;
const encoder = new TextEncoder();
// ignoreBOM: true means the decoder does NOT strip a leading U+FEFF.
// Stripping it would silently alter a context string the prover committed to.
const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

function scalarBytes(hex) {
  if (typeof hex !== 'string' || !/^[0-9a-f]{1,64}$/i.test(hex)) {
    throw new Error('Invalid scalar hex');
  }
  const value = BigInt('0x' + hex);
  if (value >= N) throw new Error('Non-canonical scalar: value >= curve order N');
  const out = new Uint8Array(32);
  for (let i = 31; i >= 0; i--) {
    out[i] = Number(value >> BigInt((31 - i) * 8) & 0xffn);
  }
  return out;
}

function pointBytes(hex) {
  if (typeof hex !== 'string' || !/^(02|03)[0-9a-f]{64}$/i.test(hex)) {
    throw new Error('Invalid compressed point hex');
  }
  return Uint8Array.from(hex.match(/../g).map((b) => parseInt(b, 16)));
}

function scalarHex(bytes) {
  return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

function u64(value, name) {
  if (!Number.isSafeInteger(value) || value < 0) throw new Error(`${name} must be a non-negative safe integer`);
  const out = new Uint8Array(8);
  new DataView(out.buffer).setBigUint64(0, BigInt(value), false);
  return out;
}

function u32(value) {
  const out = new Uint8Array(4);
  new DataView(out.buffer).setUint32(0, value, false);
  return out;
}

function assertBits(bits) {
  if (!Number.isSafeInteger(bits) || bits < 1 || bits > 32) {
    throw new Error('bits must be an integer between 1 and 32');
  }
  return bits;
}

function concat(parts) {
  const total = parts.reduce((n, p) => n + p.length, 0);
  const out = new Uint8Array(total);
  let offset = 0;
  for (const part of parts) {
    out.set(part, offset);
    offset += part.length;
  }
  return out;
}

function contextBytes(context) {
  // Only undefined and '' mean "no context", as in the reference. null must
  // throw: silently producing an unbound proof is worse than failing.
  if (context === undefined || context === '') return new Uint8Array(0);
  if (typeof context !== 'string') throw new TypeError('Binding context must be a string');
  const bytes = encoder.encode(context);
  if (bytes.length > 1024) throw new Error('Binding context exceeds maximum length (1024 bytes)');
  return bytes;
}

function encodeCreateInput(value, min, max, context) {
  const ctx = contextBytes(context);
  return concat([u64(value, 'value'), u64(min, 'min'), u64(max, 'max'), u32(ctx.length), ctx]);
}

function encodeBitProof(bit) {
  return concat([
    pointBytes(bit.commitment),
    scalarBytes(bit.e0),
    scalarBytes(bit.s0),
    scalarBytes(bit.e1),
    scalarBytes(bit.s1),
  ]);
}

function encodeProof(proof) {
  if (proof === null || typeof proof !== 'object') throw new TypeError('proof must be an object');
  if (!Array.isArray(proof.lowerProof) || !Array.isArray(proof.upperProof)) {
    throw new TypeError('proof.lowerProof and proof.upperProof must be arrays');
  }
  // Bound the arrays before building a buffer: a hostile object must not make
  // this allocate 161 bytes per element before Rust rejects the length.
  if (proof.lowerProof.length > 32 || proof.upperProof.length > 32) {
    throw new Error('proof arrays exceed 32 entries');
  }
  const ctx = contextBytes(proof.context);
  return concat([
    pointBytes(proof.commitment),
    pointBytes(proof.lowerCommitment),
    pointBytes(proof.upperCommitment),
    u64(proof.min, 'min'),
    u64(proof.max, 'max'),
    u32(assertBits(proof.bits)),
    u32(ctx.length),
    ctx,
    scalarBytes(proof.sumBindingE),
    scalarBytes(proof.sumBindingS),
    scalarBytes(proof.commitBindingE),
    scalarBytes(proof.commitBindingS),
    u32(proof.lowerProof.length),
    ...proof.lowerProof.map(encodeBitProof),
    u32(proof.upperProof.length),
    ...proof.upperProof.map(encodeBitProof),
  ]);
}

function decodeProof(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let offset = 0;
  const point = () => {
    const hex = scalarHex(bytes.subarray(offset, offset + 33));
    offset += 33;
    return hex;
  };
  const scalar = () => {
    const hex = scalarHex(bytes.subarray(offset, offset + 32));
    offset += 32;
    return hex;
  };
  const readU64 = () => {
    const value = view.getBigUint64(offset, false);
    offset += 8;
    return Number(value);
  };
  const readU32 = () => {
    const value = view.getUint32(offset, false);
    offset += 4;
    return value;
  };

  const commitment = point();
  const lowerCommitment = point();
  const upperCommitment = point();
  const min = readU64();
  const max = readU64();
  const bits = readU32();
  const ctxLength = readU32();
  const rawContext = bytes.subarray(offset, offset + ctxLength);
  offset += ctxLength;
  const context = ctxLength === 0 ? undefined : decoder.decode(rawContext);
  const sumBindingE = scalar();
  const sumBindingS = scalar();
  const commitBindingE = scalar();
  const commitBindingS = scalar();

  const readBits = () => {
    const count = readU32();
    const out = [];
    for (let i = 0; i < count; i++) {
      out.push({ commitment: point(), e0: scalar(), s0: scalar(), e1: scalar(), s1: scalar() });
    }
    return out;
  };

  const lowerProof = readBits();
  const upperProof = readBits();
  if (offset !== bytes.length) throw new Error('trailing bytes in proof encoding');

  return {
    commitment,
    min,
    max,
    bits,
    lowerProof,
    upperProof,
    lowerCommitment,
    upperCommitment,
    sumBindingE,
    sumBindingS,
    commitBindingE,
    commitBindingS,
    ...(context !== undefined ? { context } : {}),
  };
}

function encodeCommitInput(value, blinding) {
  if (typeof blinding !== 'bigint') throw new Error('Blinding factor must be a bigint');
  if (blinding <= 0n || blinding >= N) {
    throw new Error('Blinding factor must be a canonical scalar in [1, N-1]');
  }
  return concat([u64(value, 'value'), scalarBytes(blinding.toString(16))]);
}

module.exports = { encodeCreateInput, encodeProof, decodeProof, encodeCommitInput, scalarHex, scalarBytes, N };
