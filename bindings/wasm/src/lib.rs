//! WebAssembly binding for `@forgesworn/range-proof`.
//!
//! Proofs cross the boundary in a compact big-endian encoding (see `codec`),
//! so the wasm build needs no JSON or serialisation dependency. Entropy comes
//! from `globalThis.crypto.getRandomValues`, which exists in browsers and in
//! Node 19 and later.

use wasm_bindgen::prelude::*;

use range_proof::scalar::hex_to_scalar;
use range_proof::{
    commit as core_commit, create_range_proof as core_create, verify_commitment as core_verify_commitment,
    verify_range_proof as core_verify, Entropy, VectorStream,
};

mod codec;
use codec::{decode_proof, encode_proof};

/// Entropy from the platform CSPRNG exposed as `globalThis.crypto`.
struct WebEntropy;

impl Entropy for WebEntropy {
    fn draw(&mut self) -> [u8; 32] {
        let mut buf = [0u8; 32];
        let global = js_sys::global();
        let crypto = js_sys::Reflect::get(&global, &JsValue::from_str("crypto"))
            .expect("globalThis.crypto is unavailable");
        let get_random_values = js_sys::Reflect::get(&crypto, &JsValue::from_str("getRandomValues"))
            .expect("crypto.getRandomValues is unavailable");
        let function: js_sys::Function = get_random_values
            .dyn_into()
            .expect("crypto.getRandomValues is not a function");
        let view = js_sys::Uint8Array::from(&buf[..]);
        function
            .call1(&crypto, &view)
            .expect("crypto.getRandomValues threw");
        view.copy_to(&mut buf);
        buf
    }
}

fn js_error(message: impl AsRef<str>) -> JsValue {
    js_sys::Error::new(message.as_ref()).into()
}

/// Create a range proof. `input` is `value: u64 || min: u64 || max: u64 ||
/// context_length: u32 || context`, all big-endian. Returns the encoded proof.
#[wasm_bindgen]
pub fn create_range_proof(input: &[u8]) -> Result<Vec<u8>, JsValue> {
    let (value, min, max, context) = codec::decode_create_input(input).map_err(|e| js_error(e.to_string()))?;
    let mut entropy = WebEntropy;
    let proof = core_create(&mut entropy, value, min, max, context.as_deref()).map_err(|e| js_error(e.to_string()))?;
    Ok(encode_proof(&proof))
}

/// Test-only: replay the golden-vector stream instead of the platform RNG.
/// `input` has the same layout as `create_range_proof`.
#[wasm_bindgen]
pub fn create_range_proof_seeded(input: &[u8], seed: &str) -> Result<Vec<u8>, JsValue> {
    let (value, min, max, context) = codec::decode_create_input(input).map_err(|e| js_error(e.to_string()))?;
    let mut entropy = VectorStream::new(seed);
    let proof = core_create(&mut entropy, value, min, max, context.as_deref()).map_err(|e| js_error(e.to_string()))?;
    Ok(encode_proof(&proof))
}

/// Verify an encoded proof. Never throws; malformed input returns false.
#[wasm_bindgen]
pub fn verify_range_proof(proof: &[u8], expected_min: f64, expected_max: f64, expected_context: Option<String>) -> bool {
    if !expected_min.is_finite() || !expected_max.is_finite() || expected_min < 0.0 || expected_max < 0.0 || expected_max < expected_min {
        return false;
    }
    let Ok(decoded) = decode_proof(proof) else {
        return false;
    };
    core_verify(&decoded, expected_min as u64, expected_max as u64, expected_context.as_deref())
}

/// Create a Pedersen commitment. `input` is `value: u64 || blinding: 32 bytes`,
/// big-endian. Returns the 33-byte compressed commitment.
#[wasm_bindgen]
pub fn commit(input: &[u8]) -> Result<Vec<u8>, JsValue> {
    let (value, blinding) = codec::decode_commit_input(input).map_err(|e| js_error(e.to_string()))?;
    let commitment = core_commit(value, &blinding);
    let bytes = range_proof::scalar::decode_hex(&commitment)
        .ok_or_else(|| js_error("commitment encoding failed"))?;
    Ok(bytes)
}

#[wasm_bindgen]
pub fn verify_commitment(commitment: &str, value: f64, blinding: &[u8]) -> bool {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 {
        return false;
    }
    let Some(blinding) = decode_scalar(blinding) else {
        return false;
    };
    core_verify_commitment(commitment, value as u64, &blinding)
}

/// Draw 32 random bytes from the platform CSPRNG, for callers that manage their
/// own blinding factors.
#[wasm_bindgen]
pub fn random_scalar() -> Vec<u8> {
    let mut entropy = WebEntropy;
    let scalar = range_proof::stream::random_scalar(&mut entropy);
    range_proof::scalar::to_bytes(&scalar).to_vec()
}

fn decode_scalar(bytes: &[u8]) -> Option<range_proof::Scalar> {
    let array: [u8; 32] = bytes.try_into().ok()?;
    Some(range_proof::scalar::reduce_bytes(&array))
}

/// Parses a 64-character hex scalar, for bindings that take hex from JS.
#[wasm_bindgen]
pub fn parse_scalar_hex(hex: &str) -> Option<Vec<u8>> {
    hex_to_scalar(hex).map(|s| range_proof::scalar::to_bytes(&s).to_vec())
}

