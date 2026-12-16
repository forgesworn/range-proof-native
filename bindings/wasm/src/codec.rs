//! Compact big-endian encoding for proofs crossing the WebAssembly boundary.
//!
//! Layout (all integers big-endian):
//!
//! ```text
//! proof    := commitment:33 || lowerC:33 || upperC:33
//!             || min:u64 || max:u64 || bits:u32 || ctxLen:u32 || context
//!             || sumE:32 || sumS:32 || commitE:32 || commitS:32
//!             || lowerCount:u32 || bitProof* || upperCount:u32 || bitProof*
//! bitProof := commitment:33 || e0:32 || s0:32 || e1:32 || s1:32
//! create   := value:u64 || min:u64 || max:u64 || ctxLen:u32 || context
//! commit   := value:u64 || blinding:32
//! ```
//!
//! The JavaScript side in `index.js` implements the same layout. Any change
//! must be made in both places.

use range_proof::scalar::{decode_hex, encode_hex, hex_to_scalar, to_bytes};
use range_proof::{BitProof, Proof, Scalar};

const POINT_LEN: usize = 33;
const SCALAR_LEN: usize = 32;

#[derive(Debug)]
pub struct DecodeError(pub &'static str);

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "malformed proof encoding: {}", self.0)
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], DecodeError> {
        let end = self.pos.checked_add(len).ok_or(DecodeError("length overflow"))?;
        if end > self.bytes.len() {
            return Err(DecodeError("unexpected end of input"));
        }
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_be_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn point_hex(&mut self) -> Result<String, DecodeError> {
        let bytes = self.take(POINT_LEN)?;
        Ok(encode_hex(bytes))
    }

    fn scalar_hex(&mut self) -> Result<String, DecodeError> {
        let bytes = self.take(SCALAR_LEN)?;
        let array: [u8; SCALAR_LEN] = bytes.try_into().unwrap();
        // The reference rejects values >= N; reducing them would make this
        // binding laxer than the Node one for the same proof.
        let scalar = range_proof::scalar::from_canonical_bytes(&array)
            .ok_or(DecodeError("non-canonical scalar"))?;
        Ok(encode_hex(&to_bytes(&scalar)))
    }

    fn done(&self) -> Result<(), DecodeError> {
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(DecodeError("trailing bytes"))
        }
    }
}

pub fn decode_create_input(input: &[u8]) -> Result<(u64, u64, u64, Option<String>), DecodeError> {
    let mut r = Reader::new(input);
    let value = r.u64()?;
    let min = r.u64()?;
    let max = r.u64()?;
    let ctx_len = r.u32()? as usize;
    let context_bytes = r.take(ctx_len)?;
    let context = if context_bytes.is_empty() {
        None
    } else {
        Some(
            std::str::from_utf8(context_bytes)
                .map_err(|_| DecodeError("context is not UTF-8"))?
                .to_string(),
        )
    };
    r.done()?;
    Ok((value, min, max, context))
}

pub fn decode_commit_input(input: &[u8]) -> Result<(u64, Scalar), DecodeError> {
    let mut r = Reader::new(input);
    let value = r.u64()?;
    let bytes: [u8; SCALAR_LEN] = r.take(SCALAR_LEN)?.try_into().unwrap();
    r.done()?;
    let blinding = range_proof::scalar::from_canonical_bytes(&bytes)
        .ok_or(DecodeError("non-canonical blinding factor"))?;
    Ok((value, blinding))
}

pub fn encode_proof(proof: &Proof) -> Vec<u8> {
    let mut out = Vec::with_capacity(256 + proof.lower_proof.len() * 161 + proof.upper_proof.len() * 161);
    push_point(&mut out, &proof.commitment);
    push_point(&mut out, &proof.lower_commitment);
    push_point(&mut out, &proof.upper_commitment);
    out.extend_from_slice(&proof.min.to_be_bytes());
    out.extend_from_slice(&proof.max.to_be_bytes());
    out.extend_from_slice(&proof.bits.to_be_bytes());
    let context = proof.context.as_deref().unwrap_or("");
    out.extend_from_slice(&(context.len() as u32).to_be_bytes());
    out.extend_from_slice(context.as_bytes());
    push_scalar(&mut out, &proof.sum_binding_e);
    push_scalar(&mut out, &proof.sum_binding_s);
    push_scalar(&mut out, &proof.commit_binding_e);
    push_scalar(&mut out, &proof.commit_binding_s);
    out.extend_from_slice(&(proof.lower_proof.len() as u32).to_be_bytes());
    for bit in &proof.lower_proof {
        push_bit(&mut out, bit);
    }
    out.extend_from_slice(&(proof.upper_proof.len() as u32).to_be_bytes());
    for bit in &proof.upper_proof {
        push_bit(&mut out, bit);
    }
    out
}

fn push_point(out: &mut Vec<u8>, hex: &str) {
    // Callers pass proofs produced by this crate, so decoding cannot fail; a
    // malformed field becomes 33 zero bytes, which verification rejects.
    let bytes = decode_hex(hex).unwrap_or_default();
    let mut point = [0u8; POINT_LEN];
    let len = bytes.len().min(POINT_LEN);
    point[..len].copy_from_slice(&bytes[..len]);
    out.extend_from_slice(&point);
}

fn push_scalar(out: &mut Vec<u8>, hex: &str) {
    let scalar = hex_to_scalar(hex).unwrap_or(Scalar::ZERO);
    out.extend_from_slice(&to_bytes(&scalar));
}

fn push_bit(out: &mut Vec<u8>, bit: &BitProof) {
    push_point(out, &bit.commitment);
    push_scalar(out, &bit.e0);
    push_scalar(out, &bit.s0);
    push_scalar(out, &bit.e1);
    push_scalar(out, &bit.s1);
}

pub fn decode_proof(bytes: &[u8]) -> Result<Proof, DecodeError> {
    let mut r = Reader::new(bytes);
    let commitment = r.point_hex()?;
    let lower_commitment = r.point_hex()?;
    let upper_commitment = r.point_hex()?;
    let min = r.u64()?;
    let max = r.u64()?;
    let bits = r.u32()?;
    let ctx_len = r.u32()? as usize;
    let context_bytes = r.take(ctx_len)?;
    let context = if context_bytes.is_empty() {
        None
    } else {
        Some(
            std::str::from_utf8(context_bytes)
                .map_err(|_| DecodeError("context is not UTF-8"))?
                .to_string(),
        )
    };
    let sum_binding_e = r.scalar_hex()?;
    let sum_binding_s = r.scalar_hex()?;
    let commit_binding_e = r.scalar_hex()?;
    let commit_binding_s = r.scalar_hex()?;

    let mut read_bits = |r: &mut Reader<'_>| -> Result<Vec<BitProof>, DecodeError> {
        let count = r.u32()? as usize;
        // Each bit proof is 161 bytes; reject implausible counts before
        // allocating.
        if count > bytes.len() / 161 {
            return Err(DecodeError("bit proof count exceeds input"));
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(BitProof {
                commitment: r.point_hex()?,
                e0: r.scalar_hex()?,
                s0: r.scalar_hex()?,
                e1: r.scalar_hex()?,
                s1: r.scalar_hex()?,
            });
        }
        Ok(out)
    };

    let lower_proof = read_bits(&mut r)?;
    let upper_proof = read_bits(&mut r)?;
    r.done()?;

    Ok(Proof {
        commitment,
        min,
        max,
        bits,
        lower_proof,
        upper_proof,
        lower_commitment,
        upper_commitment,
        sum_binding_e,
        sum_binding_s,
        commit_binding_e,
        commit_binding_s,
        context,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use range_proof::{create_range_proof, VectorStream};

    #[test]
    fn round_trip() {
        let mut entropy = VectorStream::new("codec");
        let proof = create_range_proof(&mut entropy, 42, 0, 255, Some("ctx")).unwrap();
        let bytes = encode_proof(&proof);
        let decoded = decode_proof(&bytes).unwrap();
        assert_eq!(decoded, proof);
    }

    #[test]
    fn rejects_truncated_and_padded() {
        let mut entropy = VectorStream::new("codec");
        let proof = create_range_proof(&mut entropy, 42, 0, 255, None).unwrap();
        let bytes = encode_proof(&proof);
        assert!(decode_proof(&bytes[..bytes.len() - 1]).is_err());
        let mut padded = bytes.clone();
        padded.push(0);
        assert!(decode_proof(&padded).is_err());
    }

    #[test]
    fn rejects_non_canonical_scalars() {
        let mut entropy = VectorStream::new("codec");
        let proof = create_range_proof(&mut entropy, 42, 0, 255, Some("ctx")).unwrap();
        let mut bytes = encode_proof(&proof);
        // sumBindingE follows three points, min, max, bits, ctxLen and "ctx".
        let offset = 33 * 3 + 8 + 8 + 4 + 4 + 3;
        bytes[offset..offset + 32].copy_from_slice(&range_proof::scalar::N_BE);
        assert!(decode_proof(&bytes).is_err(), "scalar at N must be rejected, not reduced");
    }

    #[test]
    fn create_input_round_trip() {
        let mut input = Vec::new();
        input.extend_from_slice(&42u64.to_be_bytes());
        input.extend_from_slice(&0u64.to_be_bytes());
        input.extend_from_slice(&255u64.to_be_bytes());
        input.extend_from_slice(&3u32.to_be_bytes());
        input.extend_from_slice(b"ctx");
        assert_eq!(decode_create_input(&input).unwrap(), (42, 0, 255, Some("ctx".to_string())));
    }
}
