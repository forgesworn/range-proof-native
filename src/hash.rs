//! Fiat-Shamir hashing: SHA-256 over length-prefixed parts, reduced mod N.

use k256::Scalar;
use sha2::{Digest, Sha256};

use crate::scalar::reduce_bytes;

/// Domain separators. These must never change: altering one invalidates every
/// existing proof.
pub const DOMAIN_BIT_PROOF: &[u8] = b"pedersen-bit-proof-v1";
pub const DOMAIN_SUM_BINDING: &[u8] = b"pedersen-sum-binding-v1";
pub const DOMAIN_COMMITMENT_BINDING: &[u8] = b"pedersen-commitment-binding-v1";

/// `SHA-256(domain || (u32be(len) || part)*) mod N`.
///
/// The length prefix prevents ambiguous concatenation; the domain separator is
/// not length-prefixed, matching the reference byte for byte.
pub fn hash_to_scalar(domain: &[u8], parts: &[&[u8]]) -> Scalar {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    for part in parts {
        debug_assert!(part.len() <= u32::MAX as usize);
        hasher.update((part.len() as u32).to_be_bytes());
        hasher.update(part);
    }
    let digest = hasher.finalize();
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&digest);
    reduce_bytes(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scalar::to_hex;

    #[test]
    fn empty_parts_hash_the_domain_alone() {
        let one = hash_to_scalar(DOMAIN_BIT_PROOF, &[]);
        let two = hash_to_scalar(DOMAIN_BIT_PROOF, &[b""]);
        // A zero-length part still contributes its length prefix.
        assert_ne!(one, two);
    }

    #[test]
    fn parts_are_not_concatenated() {
        let a = hash_to_scalar(DOMAIN_BIT_PROOF, &[b"ab", b"c"]);
        let b = hash_to_scalar(DOMAIN_BIT_PROOF, &[b"a", b"bc"]);
        assert_ne!(a, b);
    }

    #[test]
    fn domains_separate() {
        assert_ne!(
            to_hex(&hash_to_scalar(DOMAIN_BIT_PROOF, &[b"x"])),
            to_hex(&hash_to_scalar(DOMAIN_SUM_BINDING, &[b"x"]))
        );
    }
}
