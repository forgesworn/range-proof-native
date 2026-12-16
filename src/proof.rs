//! Pedersen commitments and CDS OR-composition range proofs.
//!
//! This is a byte-compatible port of `@forgesworn/range-proof`. Every field,
//! domain separator, draw order and hash input matches the reference, so a
//! proof created here from the same nonce stream is identical.

use k256::elliptic_curve::ops::LinearCombination;
use k256::elliptic_curve::subtle::{Choice, ConditionallySelectable, ConstantTimeEq};
use k256::{AffinePoint, ProjectivePoint, Scalar};

use crate::hash::{
    hash_to_scalar, DOMAIN_BIT_PROOF, DOMAIN_COMMITMENT_BINDING, DOMAIN_SUM_BINDING,
};
use crate::point::{decode_commitment_point, decode_point, encode_point, generator_g, generator_h, safe_mul};
use crate::scalar::{hex_to_scalar, to_hex};
use crate::stream::{random_scalar, Entropy};

/// Maximum binding context length in bytes.
pub const MAX_CONTEXT_BYTES: usize = 1024;

/// The reference only admits JavaScript safe integers, so the core does too:
/// a bound the bindings cannot express in an f64 would yield proofs they could
/// never verify.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidInput(&'static str),
    RangeTooLarge,
    MalformedProof(&'static str),
    EntropyUnavailable,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::InvalidInput(m) => write!(f, "{m}"),
            Error::RangeTooLarge => f.write_str("Range too large for range proof (max 2^32)"),
            Error::MalformedProof(m) => write!(f, "Invalid range proof: {m}"),
            Error::EntropyUnavailable => f.write_str("Randomness source unavailable"),
        }
    }
}

impl std::error::Error for Error {}

/// OR-proof that a committed bit is 0 or 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BitProof {
    pub commitment: String,
    pub e0: String,
    pub s0: String,
    pub e1: String,
    pub s1: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    pub commitment: String,
    pub min: u64,
    pub max: u64,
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

/// Number of bits needed to represent a value, matching `bitsNeeded` in the
/// reference (which uses `Math.ceil(Math.log2(maxVal + 1))`). The integer form
/// agrees for every value the API admits.
pub fn bits_needed(max_val: u64) -> u32 {
    if max_val == 0 {
        return 1;
    }
    64 - max_val.leading_zeros()
}

/// Normalise and validate a binding context. The empty string means "none".
pub fn context_bytes(context: Option<&str>) -> Result<Option<Vec<u8>>, Error> {
    match context {
        None | Some("") => Ok(None),
        Some(s) => {
            if s.len() > MAX_CONTEXT_BYTES {
                return Err(Error::InvalidInput("Binding context exceeds maximum length (1024 bytes)"));
            }
            let bytes = s.as_bytes().to_vec();
            if bytes.len() > MAX_CONTEXT_BYTES {
                return Err(Error::InvalidInput("Binding context exceeds maximum length (1024 bytes)"));
            }
            Ok(Some(bytes))
        }
    }
}

fn context_slice(context: &Option<Vec<u8>>) -> &[u8] {
    context.as_deref().unwrap_or(&[])
}

/// C = value*G + blinding*H, compressed hex.
///
/// A zero blinding factor is rejected: with it the commitment reveals the
/// value to anyone who guesses it, which the reference treats as invalid.
pub fn commit(value: u64, blinding: &Scalar) -> Result<String, Error> {
    if blinding == &Scalar::ZERO {
        return Err(Error::InvalidInput("Blinding factor must be non-zero"));
    }
    let point = safe_mul(&generator_g(), &Scalar::from(value)) + safe_mul(&generator_h(), blinding);
    let bytes = encode_point(&point).ok_or(Error::InvalidInput("commitment is the identity"))?;
    Ok(crate::scalar::encode_hex(&bytes))
}

/// Open and verify a commitment.
pub fn verify_commitment(commitment: &str, value: u64, blinding: &Scalar) -> bool {
    let Some(point) = crate::scalar::decode_hex(commitment).and_then(|b| decode_commitment_point(&b)) else {
        return false;
    };
    let expected = safe_mul(&generator_g(), &Scalar::from(value)) + safe_mul(&generator_h(), blinding);
    bool::from(point.ct_eq(&expected))
}

struct BitProofValues {
    commitment: [u8; 33],
    e0: Scalar,
    s0: Scalar,
    e1: Scalar,
    s1: Scalar,
}

/// 0*G or 1*G selected without branching, since the bit is secret. A full
/// scalar multiplication by 0 or 1 costs the same as by a random scalar.
fn bit_point(bit: u8) -> ProjectivePoint {
    ProjectivePoint::from(AffinePoint::conditional_select(
        &AffinePoint::IDENTITY,
        &AffinePoint::GENERATOR,
        Choice::from(bit),
    ))
}

fn prove_bit(bit: u8, blinding: &Scalar, commitment: &ProjectivePoint, context: &[u8], entropy: &mut impl Entropy) -> Result<BitProof, Error> {
    let g = generator_g();
    let h = generator_h();
    let commit_bytes = encode_point(commitment).ok_or(Error::InvalidInput("commitment is the identity"))?;

    let (r0, r1, fake_e, fake_s);
    let k = random_scalar(entropy)?;
    if bit == 0 {
        // Real branch: C = r*H. Simulated branch: C - G = r*H.
        r0 = safe_mul(&h, &k);
        fake_e = random_scalar(entropy)?;
        fake_s = random_scalar(entropy)?;
        let c_minus_g = *commitment - g;
        r1 = safe_mul(&h, &fake_s) + safe_mul(&c_minus_g, &fake_e);
    } else {
        // Real branch: C - G = r*H. Simulated branch: C = r*H.
        r1 = safe_mul(&h, &k);
        fake_e = random_scalar(entropy)?;
        fake_s = random_scalar(entropy)?;
        r0 = safe_mul(&h, &fake_s) + safe_mul(commitment, &fake_e);
    }

    let r0_bytes = encode_point(&r0).ok_or(Error::InvalidInput("R0 is the identity"))?;
    let r1_bytes = encode_point(&r1).ok_or(Error::InvalidInput("R1 is the identity"))?;
    let e = hash_to_scalar(DOMAIN_BIT_PROOF, &[context, &commit_bytes, &r0_bytes, &r1_bytes]);

    if bit == 0 {
        let e0 = e - fake_e;
        let s0 = k - e0 * blinding;
        Ok(BitProof {
            commitment: crate::scalar::encode_hex(&commit_bytes),
            e0: to_hex(&e0),
            s0: to_hex(&s0),
            e1: to_hex(&fake_e),
            s1: to_hex(&fake_s),
        })
    } else {
        let e1 = e - fake_e;
        let s1 = k - e1 * blinding;
        Ok(BitProof {
            commitment: crate::scalar::encode_hex(&commit_bytes),
            e0: to_hex(&fake_e),
            s0: to_hex(&fake_s),
            e1: to_hex(&e1),
            s1: to_hex(&s1),
        })
    }
}

fn parse_bit_proof(proof: &BitProof) -> Option<(ProjectivePoint, BitProofValues)> {
    let commitment = crate::scalar::decode_hex(&proof.commitment).and_then(|b| decode_point(&b))?;
    let values = BitProofValues {
        commitment: encode_point(&commitment)?,
        e0: hex_to_scalar(&proof.e0)?,
        s0: hex_to_scalar(&proof.s0)?,
        e1: hex_to_scalar(&proof.e1)?,
        s1: hex_to_scalar(&proof.s1)?,
    };
    Some((commitment, values))
}

fn verify_bit(proof: &BitProof, context: &[u8]) -> bool {
    let Some((c, v)) = parse_bit_proof(proof) else {
        return false;
    };
    let g = generator_g();
    let h = generator_h();

    // R0 = s0*H + e0*C,  R1 = s1*H + e1*(C - G).
    // k256's single multiplication is itself a one-term linear combination, so
    // this uses the same constant-time machinery; two terms simply share the
    // doubling chain.
    let r0 = ProjectivePoint::lincomb(&h, &v.s0, &c, &v.e0);
    let r1 = ProjectivePoint::lincomb(&h, &v.s1, &(c - g), &v.e1);

    let (Some(r0_bytes), Some(r1_bytes)) = (encode_point(&r0), encode_point(&r1)) else {
        return false;
    };
    let e = hash_to_scalar(DOMAIN_BIT_PROOF, &[context, &v.commitment, &r0_bytes, &r1_bytes]);
    bool::from((v.e0 + v.e1).ct_eq(&e))
}

fn prove_dlog(domain: &[u8], secret: &Scalar, point: &ProjectivePoint, context: &[u8], entropy: &mut impl Entropy) -> Result<(String, String), Error> {
    let h = generator_h();
    let k = random_scalar(entropy)?;
    let r = safe_mul(&h, &k);
    let point_bytes = encode_point(point).ok_or(Error::InvalidInput("binding point is the identity"))?;
    let r_bytes = encode_point(&r).ok_or(Error::InvalidInput("R is the identity"))?;
    let e = hash_to_scalar(domain, &[context, &point_bytes, &r_bytes]);
    let s = k - e * secret;
    Ok((to_hex(&e), to_hex(&s)))
}

fn verify_dlog(domain: &[u8], point: &ProjectivePoint, e_hex: &str, s_hex: &str, context: &[u8]) -> bool {
    let (Some(e), Some(s)) = (hex_to_scalar(e_hex), hex_to_scalar(s_hex)) else {
        return false;
    };
    let h = generator_h();
    let r = ProjectivePoint::lincomb(&h, &s, point, &e);
    let (Some(point_bytes), Some(r_bytes)) = (encode_point(point), encode_point(&r)) else {
        return false;
    };
    let check = hash_to_scalar(domain, &[context, &point_bytes, &r_bytes]);
    bool::from(e.ct_eq(&check))
}

/// Create a range proof proving `value` lies in `[min, max]`.
pub fn create_range_proof(
    entropy: &mut impl Entropy,
    value: u64,
    min: u64,
    max: u64,
    binding_context: Option<&str>,
) -> Result<Proof, Error> {
    if value > MAX_SAFE_INTEGER || min > MAX_SAFE_INTEGER || max > MAX_SAFE_INTEGER {
        return Err(Error::InvalidInput("Range proof values must be safe integers"));
    }
    if max < min {
        return Err(Error::InvalidInput("Maximum must be >= minimum"));
    }
    if value < min || value > max {
        return Err(Error::InvalidInput("Value is not within the specified range"));
    }

    let normalized = match binding_context {
        None | Some("") => None,
        Some(s) => Some(s),
    };
    let context = context_bytes(normalized)?;
    let ctx = context_slice(&context);

    let range = max - min;
    let bits = bits_needed(range);
    if bits > 32 {
        return Err(Error::RangeTooLarge);
    }

    let g = generator_g();
    let h = generator_h();

    let blinding = random_scalar(entropy)?;
    let c = safe_mul(&g, &Scalar::from(value)) + safe_mul(&h, &blinding);

    let mut lower_proof = Vec::with_capacity(bits as usize);
    let mut lower_blinding_sum = Scalar::ZERO;
    let lower_val = value - min;
    for i in 0..bits {
        let bit = ((lower_val >> i) & 1) as u8;
        let r_i = random_scalar(entropy)?;
        lower_blinding_sum += Scalar::from(1u64 << i) * r_i;
        let bit_commitment = bit_point(bit) + safe_mul(&h, &r_i);
        lower_proof.push(prove_bit(bit, &r_i, &bit_commitment, ctx, entropy)?);
    }
    let lower_c = safe_mul(&g, &Scalar::from(lower_val)) + safe_mul(&h, &lower_blinding_sum);

    let mut upper_proof = Vec::with_capacity(bits as usize);
    let mut upper_blinding_sum = Scalar::ZERO;
    let upper_val = max - value;
    for i in 0..bits {
        let bit = ((upper_val >> i) & 1) as u8;
        let r_i = random_scalar(entropy)?;
        upper_blinding_sum += Scalar::from(1u64 << i) * r_i;
        let bit_commitment = bit_point(bit) + safe_mul(&h, &r_i);
        upper_proof.push(prove_bit(bit, &r_i, &bit_commitment, ctx, entropy)?);
    }
    let upper_c = safe_mul(&g, &Scalar::from(upper_val)) + safe_mul(&h, &upper_blinding_sum);

    // Sum binding: lowerC + upperC - range*G = r_total*H.
    let r_total = lower_blinding_sum + upper_blinding_sum;
    let d = lower_c + upper_c - safe_mul(&g, &Scalar::from(range));
    let (sum_binding_e, sum_binding_s) = prove_dlog(DOMAIN_SUM_BINDING, &r_total, &d, ctx, entropy)?;

    // Commitment binding: C - lowerC - min*G = (r - r_lower)*H.
    let r_diff = blinding - lower_blinding_sum;
    let commit_d = c - lower_c - safe_mul(&g, &Scalar::from(min));
    let (commit_binding_e, commit_binding_s) =
        prove_dlog(DOMAIN_COMMITMENT_BINDING, &r_diff, &commit_d, ctx, entropy)?;

    let (Some(c_bytes), Some(lower_bytes), Some(upper_bytes)) =
        (encode_point(&c), encode_point(&lower_c), encode_point(&upper_c))
    else {
        return Err(Error::InvalidInput("commitment is the identity"));
    };

    Ok(Proof {
        commitment: crate::scalar::encode_hex(&c_bytes),
        min,
        max,
        bits,
        lower_proof,
        upper_proof,
        lower_commitment: crate::scalar::encode_hex(&lower_bytes),
        upper_commitment: crate::scalar::encode_hex(&upper_bytes),
        sum_binding_e,
        sum_binding_s,
        commit_binding_e,
        commit_binding_s,
        context: normalized.map(|s| s.to_string()),
    })
}

/// Verify a range proof. Returns false rather than throwing, like the
/// reference. The commitment is taken from the proof; callers must anchor it.
pub fn verify_range_proof(proof: &Proof, expected_min: u64, expected_max: u64, expected_context: Option<&str>) -> bool {
    if expected_max < expected_min {
        return false;
    }
    // An over-long expected context is a verification failure in the reference
    // (the length check throws, and the throw is swallowed).
    let Ok(proof_context) = context_bytes(proof.context.as_deref()) else {
        return false;
    };
    if context_bytes(expected_context).is_err() {
        return false;
    }
    let normalize = |c: Option<&str>| match c {
        None | Some("") => None,
        Some(s) => Some(s.to_string()),
    };
    if normalize(proof.context.as_deref()) != normalize(expected_context) {
        return false;
    }
    if proof.min != expected_min || proof.max != expected_max {
        return false;
    }
    let expected_bits = bits_needed(proof.max - proof.min);
    if proof.bits != expected_bits || proof.bits > 32 {
        return false;
    }
    if proof.lower_proof.len() != proof.bits as usize || proof.upper_proof.len() != proof.bits as usize {
        return false;
    }

    let ctx = context_slice(&proof_context);
    if !proof.lower_proof.iter().all(|bp| verify_bit(bp, ctx)) {
        return false;
    }
    if !proof.upper_proof.iter().all(|bp| verify_bit(bp, ctx)) {
        return false;
    }

    let g = generator_g();
    // Horner: sum(2^i * C_i) needs ~31 doublings and 32 additions, not 32 full
    // variable-base multiplications. All inputs are public.
    let mut lower_sum = ProjectivePoint::IDENTITY;
    for bp in proof.lower_proof.iter().rev() {
        let Some(point) = crate::scalar::decode_hex(&bp.commitment).and_then(|b| decode_point(&b)) else {
            return false;
        };
        lower_sum = lower_sum.double() + point;
    }
    let Some(lower_c) = crate::scalar::decode_hex(&proof.lower_commitment).and_then(|b| decode_point(&b)) else {
        return false;
    };
    if !bool::from(lower_sum.ct_eq(&lower_c)) {
        return false;
    }

    let mut upper_sum = ProjectivePoint::IDENTITY;
    for bp in proof.upper_proof.iter().rev() {
        let Some(point) = crate::scalar::decode_hex(&bp.commitment).and_then(|b| decode_point(&b)) else {
            return false;
        };
        upper_sum = upper_sum.double() + point;
    }
    let Some(upper_c) = crate::scalar::decode_hex(&proof.upper_commitment).and_then(|b| decode_point(&b)) else {
        return false;
    };
    if !bool::from(upper_sum.ct_eq(&upper_c)) {
        return false;
    }

    let d = lower_c + upper_c - safe_mul(&g, &Scalar::from(proof.max - proof.min));
    if !verify_dlog(DOMAIN_SUM_BINDING, &d, &proof.sum_binding_e, &proof.sum_binding_s, ctx) {
        return false;
    }

    let Some(c) = crate::scalar::decode_hex(&proof.commitment).and_then(|b| decode_point(&b)) else {
        return false;
    };
    let commit_d = c - lower_c - safe_mul(&g, &Scalar::from(proof.min));
    verify_dlog(DOMAIN_COMMITMENT_BINDING, &commit_d, &proof.commit_binding_e, &proof.commit_binding_s, ctx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::VectorStream;

    #[test]
    fn bits_needed_matches_reference() {
        assert_eq!(bits_needed(0), 1);
        assert_eq!(bits_needed(1), 1);
        assert_eq!(bits_needed(2), 2);
        assert_eq!(bits_needed(3), 2);
        assert_eq!(bits_needed(4), 3);
        assert_eq!(bits_needed(132), 8);
        assert_eq!(bits_needed(65535), 16);
        assert_eq!(bits_needed(4294967295), 32);
    }

    #[test]
    fn proof_round_trip() {
        let mut entropy = VectorStream::new("round-trip");
        let proof = create_range_proof(&mut entropy, 42, 0, 255, Some("ctx")).unwrap();
        assert_eq!(proof.bits, 8);
        assert!(verify_range_proof(&proof, 0, 255, Some("ctx")));
        assert!(!verify_range_proof(&proof, 0, 255, Some("other")));
        assert!(!verify_range_proof(&proof, 0, 255, None));
    }

    struct FailingEntropy;

    impl Entropy for FailingEntropy {
        fn draw(&mut self) -> Result<[u8; 32], Error> {
            Err(Error::EntropyUnavailable)
        }
    }

    #[test]
    fn entropy_failure_returns_an_error() {
        let result = create_range_proof(&mut FailingEntropy, 1, 0, 1, None);
        assert!(matches!(result, Err(Error::EntropyUnavailable)));
    }

    #[test]
    fn rejects_values_beyond_safe_integers() {
        let mut entropy = VectorStream::new("bounds");
        assert!(create_range_proof(&mut entropy, 1, 0, MAX_SAFE_INTEGER + 1, None).is_err());
    }

    #[test]
    fn rejects_out_of_range() {
        let mut entropy = VectorStream::new("reject");
        assert!(create_range_proof(&mut entropy, 256, 0, 255, None).is_err());
        assert!(create_range_proof(&mut entropy, 5, 10, 20, None).is_err());
        assert!(create_range_proof(&mut entropy, 5, 20, 10, None).is_err());
    }

    #[test]
    fn commitment_round_trip() {
        let blinding = Scalar::ONE;
        let c = commit(42, &blinding).unwrap();
        assert!(verify_commitment(&c, 42, &blinding));
        assert!(!verify_commitment(&c, 43, &blinding));
        assert!(commit(42, &Scalar::ZERO).is_err());
    }
}
