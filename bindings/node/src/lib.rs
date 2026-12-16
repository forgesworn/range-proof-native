//! Node binding for `@forgesworn/range-proof`.
//!
//! Exposes the same surface as the TypeScript reference, with the same field
//! names and shapes. Verification validates its inputs strictly and returns
//! false rather than throwing, as the reference does.

use napi_derive::napi;
use range_proof::scalar::{hex_to_scalar, to_hex};
use range_proof::{
    commit as core_commit, create_range_proof as core_create, verify_commitment as core_verify_commitment,
    verify_range_proof as core_verify, Entropy, VectorStream,
};

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

#[napi(object)]
pub struct BitProof {
    pub commitment: String,
    pub e0: String,
    pub s0: String,
    pub e1: String,
    pub s1: String,
}

#[napi(object)]
pub struct Proof {
    pub commitment: String,
    pub min: f64,
    pub max: f64,
    /// f64, not u32: napi would silently truncate 8.5 to 8 before we could
    /// reject it, and the reference rejects non-integer `bits`.
    pub bits: f64,
    pub lower_proof: Vec<BitProof>,
    pub upper_proof: Vec<BitProof>,
    pub lower_commitment: String,
    pub upper_commitment: String,
    pub sum_binding_e: String,
    pub sum_binding_s: String,
    pub commit_binding_e: String,
    pub commit_binding_s: String,
    pub context: Option<String>,
}

#[napi(object)]
pub struct PedersenCommitment {
    pub commitment: String,
    pub blinding: String,
    pub value: f64,
}

/// Draws from the operating system CSPRNG.
struct OsEntropy;

impl Entropy for OsEntropy {
    fn draw(&mut self) -> Result<[u8; 32], range_proof::Error> {
        let mut bytes = [0u8; 32];
        getrandom::getrandom(&mut bytes).map_err(|_| range_proof::Error::EntropyUnavailable)?;
        Ok(bytes)
    }
}

/// A non-negative safe integer, or None.
fn safe_int(value: f64) -> Option<u64> {
    if value.is_finite() && value.fract() == 0.0 && (0.0..=MAX_SAFE_INTEGER).contains(&value) {
        Some(value as u64)
    } else {
        None
    }
}

fn int_arg(value: f64, name: &str) -> napi::Result<u64> {
    safe_int(value).ok_or_else(|| napi::Error::from_reason(format!("{name} must be a non-negative safe integer")))
}

fn to_js(proof: range_proof::Proof) -> Proof {
    let map_bit = |b: range_proof::BitProof| BitProof {
        commitment: b.commitment,
        e0: b.e0,
        s0: b.s0,
        e1: b.e1,
        s1: b.s1,
    };
    Proof {
        commitment: proof.commitment,
        min: proof.min as f64,
        max: proof.max as f64,
        bits: proof.bits as f64,
        lower_proof: proof.lower_proof.into_iter().map(map_bit).collect(),
        upper_proof: proof.upper_proof.into_iter().map(map_bit).collect(),
        lower_commitment: proof.lower_commitment,
        upper_commitment: proof.upper_commitment,
        sum_binding_e: proof.sum_binding_e,
        sum_binding_s: proof.sum_binding_s,
        commit_binding_e: proof.commit_binding_e,
        commit_binding_s: proof.commit_binding_s,
        context: proof.context,
    }
}

/// Strict conversion of an untrusted proof object. Any malformed metadata
/// must fail verification rather than be coerced into something valid.
fn from_js(proof: &Proof) -> Option<range_proof::Proof> {
    let min = safe_int(proof.min)?;
    let max = safe_int(proof.max)?;
    if !(proof.bits >= 1.0 && proof.bits <= 32.0) || proof.bits.fract() != 0.0 {
        return None;
    }
    let map_bit = |b: &BitProof| range_proof::BitProof {
        commitment: b.commitment.clone(),
        e0: b.e0.clone(),
        s0: b.s0.clone(),
        e1: b.e1.clone(),
        s1: b.s1.clone(),
    };
    Some(range_proof::Proof {
        commitment: proof.commitment.clone(),
        min,
        max,
        bits: proof.bits as u32,
        lower_proof: proof.lower_proof.iter().map(map_bit).collect(),
        upper_proof: proof.upper_proof.iter().map(map_bit).collect(),
        lower_commitment: proof.lower_commitment.clone(),
        upper_commitment: proof.upper_commitment.clone(),
        sum_binding_e: proof.sum_binding_e.clone(),
        sum_binding_s: proof.sum_binding_s.clone(),
        commit_binding_e: proof.commit_binding_e.clone(),
        commit_binding_s: proof.commit_binding_s.clone(),
        context: proof.context.clone(),
    })
}

/// Create a range proof proving `value` lies in `[min, max]`.
#[napi]
pub fn create_range_proof(value: f64, min: f64, max: f64, context: Option<String>) -> napi::Result<Proof> {
    let value = int_arg(value, "value")?;
    let min = int_arg(min, "min")?;
    let max = int_arg(max, "max")?;
    let mut entropy = OsEntropy;
    core_create(&mut entropy, value, min, max, context.as_deref())
        .map(to_js)
        .map_err(|e| napi::Error::from_reason(e.to_string()))
}

/// Test-only: replay the golden-vector stream instead of using the OS RNG.
/// Exported through the `./testing` subpath, never from the package root.
#[napi]
pub fn create_range_proof_seeded(
    value: f64,
    min: f64,
    max: f64,
    context: Option<String>,
    seed: String,
) -> napi::Result<Proof> {
    let value = int_arg(value, "value")?;
    let min = int_arg(min, "min")?;
    let max = int_arg(max, "max")?;
    let mut entropy = VectorStream::new(&seed);
    core_create(&mut entropy, value, min, max, context.as_deref())
        .map(to_js)
        .map_err(|e| napi::Error::from_reason(e.to_string()))
}

/// Verify a range proof. Never throws and never coerces: malformed metadata
/// returns false.
#[napi]
pub fn verify_range_proof(proof: Proof, expected_min: f64, expected_max: f64, expected_context: Option<String>) -> bool {
    let (Some(expected_min), Some(expected_max)) = (safe_int(expected_min), safe_int(expected_max)) else {
        return false;
    };
    if expected_max < expected_min {
        return false;
    }
    let Some(core) = from_js(&proof) else {
        return false;
    };
    core_verify(&core, expected_min, expected_max, expected_context.as_deref())
}

/// Create a Pedersen commitment C = value*G + blinding*H.
#[napi]
pub fn commit(value: f64, blinding: Option<String>) -> napi::Result<PedersenCommitment> {
    let value_u64 = int_arg(value, "value")?;
    let blinding_scalar = match blinding {
        Some(hex) => hex_to_scalar(&hex)
            .ok_or_else(|| napi::Error::from_reason("Blinding factor must be a canonical scalar in [1, N-1]"))?,
        None => {
            let mut entropy = OsEntropy;
            range_proof::stream::random_scalar(&mut entropy)
                .map_err(|e| napi::Error::from_reason(e.to_string()))?
        }
    };
    let commitment = core_commit(value_u64, &blinding_scalar)
        .map_err(|e| napi::Error::from_reason(e.to_string()))?;
    Ok(PedersenCommitment { commitment, blinding: to_hex(&blinding_scalar), value })
}

/// True for a 33-byte compressed SEC1 point that decodes and is on the curve,
/// matching the reference's isValidCurvePointHex.
#[napi]
pub fn is_valid_compressed_point(hex: String) -> bool {
    if hex.len() != 66 || !(hex.starts_with("02") || hex.starts_with("03")) {
        return false;
    }
    let Some(bytes) = range_proof::scalar::decode_hex(&hex) else {
        return false;
    };
    range_proof::point::decode_point(&bytes).is_some()
}

/// True for exactly 64 hex digits denoting a canonical scalar (< N).
#[napi]
pub fn is_canonical_scalar_hex(hex: String) -> bool {
    range_proof::scalar::is_scalar_hex_64(&hex) && hex_to_scalar(&hex).is_some()
}

#[napi]
pub fn verify_commitment(commitment: String, value: f64, blinding: String) -> bool {
    let Some(value) = safe_int(value) else {
        return false;
    };
    let Some(scalar) = hex_to_scalar(&blinding) else {
        return false;
    };
    core_verify_commitment(&commitment, value, &scalar)
}
