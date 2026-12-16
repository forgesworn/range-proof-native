//! Node binding for `@forgesworn/range-proof`.
//!
//! Exposes the same surface as the TypeScript reference, with the same field
//! names and shapes. `createRangeProofSeeded` exists for tests: it replays the
//! golden-vector stream so the native output can be compared byte for byte.

use napi_derive::napi;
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
    pub bits: u32,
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
    fn draw(&mut self) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        getrandom::getrandom(&mut bytes).expect("operating system RNG failed");
        bytes
    }
}

fn int_arg(value: f64, name: &str) -> napi::Result<u64> {
    if !value.is_finite() || value.fract() != 0.0 || value < 0.0 || value > MAX_SAFE_INTEGER {
        return Err(napi::Error::from_reason(format!(
            "{name} must be a non-negative safe integer"
        )));
    }
    Ok(value as u64)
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
        bits: proof.bits,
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

fn from_js(proof: &Proof) -> range_proof::Proof {
    let map_bit = |b: &BitProof| range_proof::BitProof {
        commitment: b.commitment.clone(),
        e0: b.e0.clone(),
        s0: b.s0.clone(),
        e1: b.e1.clone(),
        s1: b.s1.clone(),
    };
    range_proof::Proof {
        commitment: proof.commitment.clone(),
        min: proof.min.max(0.0) as u64,
        max: proof.max.max(0.0) as u64,
        bits: proof.bits,
        lower_proof: proof.lower_proof.iter().map(map_bit).collect(),
        upper_proof: proof.upper_proof.iter().map(map_bit).collect(),
        lower_commitment: proof.lower_commitment.clone(),
        upper_commitment: proof.upper_commitment.clone(),
        sum_binding_e: proof.sum_binding_e.clone(),
        sum_binding_s: proof.sum_binding_s.clone(),
        commit_binding_e: proof.commit_binding_e.clone(),
        commit_binding_s: proof.commit_binding_s.clone(),
        context: proof.context.clone(),
    }
}

fn err_to_napi(e: range_proof::Error) -> napi::Error {
    napi::Error::from_reason(e.to_string())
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
        .map_err(err_to_napi)
}

/// Test-only: replay the golden-vector stream instead of using the OS RNG.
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
        .map_err(err_to_napi)
}

/// Verify a range proof. Never throws: malformed input returns false.
#[napi]
pub fn verify_range_proof(proof: Proof, expected_min: f64, expected_max: f64, expected_context: Option<String>) -> bool {
    if expected_min < 0.0 || expected_max < 0.0 || expected_max < expected_min {
        return false;
    }
    if !expected_min.is_finite() || !expected_max.is_finite() {
        return false;
    }
    let core = from_js(&proof);
    core_verify(&core, expected_min as u64, expected_max as u64, expected_context.as_deref())
}

/// Create a Pedersen commitment C = value*G + blinding*H.
#[napi]
pub fn commit(value: f64, blinding: Option<String>) -> napi::Result<PedersenCommitment> {
    let value_u64 = int_arg(value, "value")?;
    let blinding_scalar = match blinding {
        Some(hex) => range_proof::scalar::hex_to_scalar(&hex)
            .ok_or_else(|| napi::Error::from_reason("Blinding factor must be a canonical scalar in [0, N-1]"))?,
        None => {
            let mut entropy = OsEntropy;
            range_proof::stream::random_scalar(&mut entropy)
        }
    };
    if blinding_scalar == range_proof::Scalar::ZERO {
        return Err(napi::Error::from_reason("Blinding factor must be non-zero"));
    }
    Ok(PedersenCommitment {
        commitment: core_commit(value_u64, &blinding_scalar),
        blinding: range_proof::scalar::to_hex(&blinding_scalar),
        value,
    })
}

#[napi]
pub fn verify_commitment(commitment: String, value: f64, blinding: String) -> bool {
    let Ok(value) = int_arg(value, "value") else {
        return false;
    };
    let Some(scalar) = range_proof::scalar::hex_to_scalar(&blinding) else {
        return false;
    };
    core_verify_commitment(&commitment, value, &scalar)
}
