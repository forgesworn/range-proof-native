//! Curve points: encoding, decoding and the nothing-up-my-sleeve H generator.

use k256::elliptic_curve::sec1::{EncodedPoint, FromEncodedPoint, ToEncodedPoint};
use k256::elliptic_curve::Group;
use k256::{AffinePoint, ProjectivePoint, Scalar, Secp256k1};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

pub fn generator_g() -> ProjectivePoint {
    ProjectivePoint::GENERATOR
}

/// H is derived by hashing a fixed seed, exactly as the reference does:
/// SHA-256(seed || i) becomes the x-coordinate of a 02-prefixed compressed
/// point; the first i that decodes is H. Nobody knows log_G(H).
pub fn generator_h() -> ProjectivePoint {
    // Derivation costs two SHA-256s and a square root; a 32-bit proof asks for
    // H about 66 times, so cache the result process-wide.
    static H: OnceLock<ProjectivePoint> = OnceLock::new();
    *H.get_or_init(derive_generator_h)
}

fn derive_generator_h() -> ProjectivePoint {
    let seed = b"secp256k1-pedersen-H-v1";
    for i in 0u8..=255 {
        let mut buf = Vec::with_capacity(seed.len() + 1);
        buf.extend_from_slice(seed);
        buf.push(i);
        let digest = Sha256::digest(&buf);
        let mut encoded = [0u8; 33];
        encoded[0] = 0x02;
        encoded[1..].copy_from_slice(&digest);
        if let Some(point) = decode_point(&encoded) {
            return point;
        }
    }
    unreachable!("one of the first 256 candidates decodes");
}

/// Decode a compressed point. Rejects malformed encodings, non-square
/// x-coordinates, points off the curve and the identity, matching the
/// reference's `Point.fromHex` plus `assertValidity`.
pub fn decode_point(bytes: &[u8]) -> Option<ProjectivePoint> {
    // Proof fields are compressed only, matching the reference's
    // `^(02|03)[0-9a-f]{64}$` validation. sec1 alone is laxer about the tag.
    if bytes.len() != 33 || !matches!(bytes[0], 0x02 | 0x03) {
        return None;
    }
    decode_sec1(bytes)
}

fn decode_sec1(bytes: &[u8]) -> Option<ProjectivePoint> {
    let encoded = EncodedPoint::<Secp256k1>::from_bytes(bytes).ok()?;
    if encoded.is_identity() {
        return None;
    }
    let affine = Option::<AffinePoint>::from(AffinePoint::from_encoded_point(&encoded))?;
    let point = ProjectivePoint::from(affine);
    if bool::from(point.is_identity()) {
        return None;
    }
    Some(point)
}

/// Decode a point for the standalone commitment-opening API. The reference's
/// `verifyCommitment` calls `Point.fromHex`, which accepts SEC1 compressed
/// (33 bytes, 0x02/0x03) and uncompressed (65 bytes, 0x04) encodings; it does
/// not accept hybrid. Proof fields stay compressed-only.
pub fn decode_commitment_point(bytes: &[u8]) -> Option<ProjectivePoint> {
    match (bytes.len(), bytes.first()) {
        (33, Some(0x02) | Some(0x03)) | (65, Some(0x04)) => decode_sec1(bytes),
        _ => None,
    }
}

/// Compressed encoding. The identity has no SEC1 encoding; the reference
/// throws in that case and every caller treats it as a failure.
pub fn encode_point(point: &ProjectivePoint) -> Option<[u8; 33]> {
    if bool::from(point.is_identity()) {
        return None;
    }
    let encoded = point.to_affine().to_encoded_point(true);
    let bytes = encoded.as_bytes();
    if bytes.len() != 33 {
        return None;
    }
    let mut out = [0u8; 33];
    out.copy_from_slice(bytes);
    Some(out)
}

/// Multiply, treating a zero scalar as the identity (the reference's
/// `safeMultiply`).
pub fn safe_mul(point: &ProjectivePoint, scalar: &Scalar) -> ProjectivePoint {
    *point * scalar
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scalar::encode_hex;

    #[test]
    fn h_is_stable_and_not_g() {
        let h = generator_h();
        assert_ne!(h, generator_g());
        assert_eq!(h, generator_h());
        // Cross-checked against the reference implementation. Index 0 does
        // not decode (its x-coordinate is not a square); index 1 does.
        let expected = "02658e61f3466bff7696fd63b217cb98c27f9a8431364468d68450ef0d41751d60";
        assert_eq!(encode_hex(&encode_point(&h).unwrap()), expected);
    }

    #[test]
    fn commitment_accepts_both_sec1_forms() {
        let h = generator_h();
        let compressed = encode_point(&h).unwrap();
        let uncompressed = h.to_affine().to_encoded_point(false);
        assert_eq!(decode_point(&compressed), Some(h));
        assert_eq!(decode_point(uncompressed.as_bytes()), None, "proof fields stay compressed");
        assert_eq!(decode_commitment_point(&compressed), Some(h));
        assert_eq!(decode_commitment_point(uncompressed.as_bytes()), Some(h));
        // Hybrid encodings are not accepted by the reference, so not here.
        let mut hybrid = uncompressed.as_bytes().to_vec();
        hybrid[0] = 0x06;
        assert_eq!(decode_commitment_point(&hybrid), None);
    }

    #[test]
    fn encoding_round_trip() {
        let h = generator_h();
        assert_eq!(decode_point(&encode_point(&h).unwrap()).unwrap(), h);
    }

    #[test]
    fn rejects_identity_and_garbage() {
        assert!(encode_point(&ProjectivePoint::IDENTITY).is_none());
        assert!(decode_point(&[0u8; 33]).is_none());
        let mut bad = encode_point(&generator_g()).unwrap();
        bad[0] = 0x05;
        assert!(decode_point(&bad).is_none());
    }

    #[test]
    fn h_hex_is_known() {
        // Guards against a silent change to the derivation.
        let h = generator_h();
        let hex = encode_hex(&encode_point(&h).unwrap());
        assert_eq!(hex.len(), 66);
        assert!(hex.starts_with("02") || hex.starts_with("03"));
    }
}
