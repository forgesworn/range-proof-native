//! Scalar field helpers, matching the reference implementation exactly.

use k256::elliptic_curve::ops::Reduce;
use k256::elliptic_curve::PrimeField;
use k256::{FieldBytes, U256};
pub use k256::Scalar;

/// Curve order N, big-endian. Kept for documentation and tests; arithmetic
/// itself is done by k256's field implementation.
pub const N_BE: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe,
    0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36, 0x41, 0x41,
];

/// Reduce a 32-byte big-endian integer modulo N. This mirrors `mod(BigInt)`
/// in the reference: values at or above N are reduced, not rejected.
pub fn reduce_bytes(bytes: &[u8; 32]) -> Scalar {
    let mut fb = FieldBytes::default();
    fb.copy_from_slice(bytes);
    <Scalar as Reduce<U256>>::reduce_bytes(&fb)
}

/// Canonical 32-byte big-endian form.
pub fn to_bytes(s: &Scalar) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(&s.to_bytes());
    out
}

pub fn to_hex(s: &Scalar) -> String {
    encode_hex(&to_bytes(s))
}

/// Parse hex that must be at most 64 digits and canonical (< N).
///
/// Nibbles are consumed from the right, so an odd-length string like "abc"
/// means 0x0abc, matching `BigInt('0x' + hex)` in the reference. Pairing the
/// string from the left would put the lone nibble in the high position and
/// yield 0xa0bc.
pub fn hex_to_scalar(hex: &str) -> Option<Scalar> {
    if hex.is_empty() || hex.len() > 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut buf = [0u8; 32];
    for (index, &byte) in hex.as_bytes().iter().rev().enumerate() {
        let nibble = hex_val(byte)?;
        let offset = index / 2;
        if offset >= 32 {
            return None;
        }
        if index % 2 == 0 {
            buf[31 - offset] |= nibble;
        } else {
            buf[31 - offset] |= nibble << 4;
        }
    }
    let mut fb = FieldBytes::default();
    fb.copy_from_slice(&buf);
    Option::<Scalar>::from(Scalar::from_repr(fb))
}

/// Interpret exactly 32 bytes as a canonical scalar, rejecting values >= N.
pub fn from_canonical_bytes(bytes: &[u8; 32]) -> Option<Scalar> {
    let mut fb = FieldBytes::default();
    fb.copy_from_slice(bytes);
    Option::<Scalar>::from(Scalar::from_repr(fb))
}

/// Strict 64-digit lowercase-or-uppercase hex, no length tolerance.
pub fn is_scalar_hex_64(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    let bytes = hex.as_bytes();
    for pair in bytes.chunks_exact(2) {
        out.push((hex_val(pair[0])? << 4) | hex_val(pair[1])?);
    }
    Some(out)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let bytes = [0u8; 32];
        assert_eq!(decode_hex(&encode_hex(&bytes)).unwrap(), bytes.to_vec());
        let mut one = [0u8; 32];
        one[31] = 1;
        assert_eq!(to_hex(&reduce_bytes(&one)), "0".repeat(63) + "1");
    }

    #[test]
    fn reduction_matches_reference_semantics() {
        // N itself reduces to zero; N+2 reduces to two.
        assert!(bool::from(reduce_bytes(&N_BE).is_zero()));
        let mut n_plus_two = N_BE;
        n_plus_two[31] += 2; // no carry: N's last byte is 0x41
        let mut two = [0u8; 32];
        two[31] = 2;
        assert_eq!(reduce_bytes(&n_plus_two), reduce_bytes(&two));
    }

    #[test]
    fn rejects_non_canonical() {
        assert!(hex_to_scalar(&encode_hex(&N_BE)).is_none());
        assert!(hex_to_scalar(&"g".repeat(64)).is_none());
        assert!(hex_to_scalar("").is_none());
    }

    #[test]
    fn odd_length_hex_is_right_aligned() {
        let mut one = [0u8; 32];
        one[31] = 1;
        assert_eq!(hex_to_scalar("1"), Some(reduce_bytes(&one)));
        let mut sixteen = [0u8; 32];
        sixteen[31] = 16;
        assert_ne!(hex_to_scalar("1"), Some(reduce_bytes(&sixteen)));

        let mut expected = [0u8; 32];
        expected[30] = 0x0a;
        expected[31] = 0xbc;
        assert_eq!(hex_to_scalar("abc"), Some(reduce_bytes(&expected)));

        let mut fifteen = [0u8; 32];
        fifteen[31] = 15;
        assert_eq!(hex_to_scalar("f"), Some(reduce_bytes(&fifteen)));

        // 63 digits: the leading zero is implied, not shifted into the value.
        let mut sixtythree = [0u8; 32];
        sixtythree[0] = 0x0f;
        for b in &mut sixtythree[1..] {
            *b = 0xff;
        }
        let hex = "f".repeat(63);
        assert_eq!(hex_to_scalar(&hex), Some(reduce_bytes(&sixtythree)));
    }

    #[test]
    fn canonical_bytes_reject_at_order() {
        assert!(from_canonical_bytes(&N_BE).is_none());
        assert!(from_canonical_bytes(&[0u8; 32]).is_some());
    }
}
