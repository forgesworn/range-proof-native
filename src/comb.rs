//! Fixed-base multiplication by H using an unsigned radix-16 comb.
//!
//! A 32-bit proof asks for `k*H` about sixty times. k256's general
//! multiplication walks 128 doublings and 66 additions; the comb turns the
//! same product into 64 mixed additions against precomputed affine multiples,
//! with no doublings and no secret-dependent branch.
//!
//! Constant-time properties: the table holds public points derived from H; the
//! secret scalar selects an entry through a full 16-way scan of `ct_eq`, never
//! by indexing; k256's mixed addition is the complete Renes-Costello-Batina
//! formula, which has no exceptional cases, so a zero digit adds the identity
//! without a branch.

use std::sync::OnceLock;

use k256::elliptic_curve::subtle::{Choice, ConditionallySelectable, ConstantTimeEq};
use k256::{AffinePoint, ProjectivePoint, Scalar};

use crate::point::generator_h;

const WINDOWS: usize = 64;

struct Comb {
    /// `entries[j][d]` is `d * 16^j * H`, with `d = 0` stored as the identity.
    entries: Vec<[AffinePoint; 16]>,
}

fn derive() -> Comb {
    let mut base = generator_h();
    let mut entries = Vec::with_capacity(WINDOWS);
    for _ in 0..WINDOWS {
        let mut row = [AffinePoint::IDENTITY; 16];
        let mut acc = ProjectivePoint::IDENTITY;
        for slot in row.iter_mut() {
            *slot = acc.to_affine();
            acc += base;
        }
        entries.push(row);
        // base *= 16
        for _ in 0..4 {
            base = base.double();
        }
    }
    Comb { entries }
}

fn table() -> &'static Comb {
    static TABLE: OnceLock<Comb> = OnceLock::new();
    TABLE.get_or_init(derive)
}

/// `k * H`, computed from the comb. Identical arithmetic result to
/// `safe_mul(&generator_h(), &k)`, which the golden vectors check.
pub fn mul_h(k: &Scalar) -> ProjectivePoint {
    let comb = table();
    let bytes = k.to_bytes();
    let mut sum = ProjectivePoint::IDENTITY;

    for window in 0..WINDOWS {
        let byte = bytes[31 - window / 2];
        let digit = if window % 2 == 0 { byte & 0x0f } else { byte >> 4 };

        let row = &comb.entries[window];
        let mut selected = row[0];
        for (d, candidate) in row.iter().enumerate().skip(1) {
            let choice: Choice = digit.ct_eq(&(d as u8));
            selected = AffinePoint::conditional_select(&selected, candidate, choice);
        }
        sum += selected;
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::point::{encode_point, generator_h, safe_mul};
    use crate::scalar::reduce_bytes;

    fn scalars() -> Vec<Scalar> {
        let mut out = vec![Scalar::ONE, Scalar::from(2u64), Scalar::from(15u64), Scalar::from(16u64)];
        for seed in 0u8..64 {
            let mut bytes = [0u8; 32];
            for (i, b) in bytes.iter_mut().enumerate() {
                *b = seed.wrapping_mul(37).wrapping_add(i as u8);
            }
            out.push(reduce_bytes(&bytes));
        }
        out
    }

    #[test]
    fn agrees_with_general_multiplication() {
        let h = generator_h();
        for k in scalars() {
            assert_eq!(mul_h(&k), safe_mul(&h, &k), "comb and general multiplication disagree");
        }
    }

    #[test]
    fn adding_the_identity_is_branch_safe() {
        // The comb adds an identity entry whenever a digit is zero.
        let g = ProjectivePoint::GENERATOR;
        assert_eq!(g + AffinePoint::IDENTITY, g);
        assert_eq!(ProjectivePoint::IDENTITY + AffinePoint::IDENTITY, ProjectivePoint::IDENTITY);
    }

    #[test]
    fn zero_scalar_is_the_identity() {
        assert_eq!(mul_h(&Scalar::ZERO), ProjectivePoint::IDENTITY);
    }

    #[test]
    fn encodes_the_same_point() {
        let k = Scalar::from(123_456_789u64);
        assert_eq!(encode_point(&mul_h(&k)), encode_point(&safe_mul(&generator_h(), &k)));
    }
}
