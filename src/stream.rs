//! Deterministic nonce streams.
//!
//! Production entropy comes from the host: bindings pass 32-byte draws in
//! (Node `crypto.getRandomValues`, WebCrypto, or the platform CSPRNG). This
//! crate never reaches for an RNG itself, which keeps it wasm-clean and lets
//! the parity harness replay an identical stream.
//!
//! A stream must yield the same values, in the same order, as the reference
//! implementation: each scalar consumes one 32-byte draw, the draw is reduced
//! mod N, and a zero result is discarded (consuming another draw).

use k256::Scalar;
use sha2::{Digest, Sha256};

use crate::proof::Error;
use crate::scalar::reduce_bytes;

/// Tag used by the golden-vector stream. Test-only.
pub const VECTOR_STREAM_TAG: &[u8] = b"rp-vector-v1";

/// A source of 32-byte draws. Fallible so a failing platform RNG becomes an
/// error rather than a panic that could abort the host process.
pub trait Entropy {
    fn draw(&mut self) -> Result<[u8; 32], Error>;
}

/// Replayable stream: `draw(i) = SHA-256(tag || seed || u32be(i))`.
pub struct VectorStream {
    seed: Vec<u8>,
    counter: u32,
}

impl VectorStream {
    pub fn new(seed: &str) -> Self {
        Self { seed: seed.as_bytes().to_vec(), counter: 0 }
    }
}

impl Entropy for VectorStream {
    fn draw(&mut self) -> Result<[u8; 32], Error> {
        let mut hasher = Sha256::new();
        hasher.update(VECTOR_STREAM_TAG);
        hasher.update(&self.seed);
        hasher.update(self.counter.to_be_bytes());
        self.counter = self.counter.wrapping_add(1);
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        Ok(out)
    }
}

/// Draw a scalar in [1, N-1], discarding zeros exactly as the reference does.
pub fn random_scalar(entropy: &mut impl Entropy) -> Result<Scalar, Error> {
    loop {
        let scalar = reduce_bytes(&entropy.draw()?);
        if !bool::from(scalar.is_zero()) {
            return Ok(scalar);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scalar::encode_hex;

    #[test]
    fn stream_is_deterministic_and_ordered() {
        let mut a = VectorStream::new("seed");
        let mut b = VectorStream::new("seed");
        let first = a.draw().unwrap();
        assert_eq!(first, b.draw().unwrap());
        assert_ne!(first, a.draw().unwrap());
    }

    #[test]
    fn stream_matches_definition() {
        let mut stream = VectorStream::new("seed");
        let mut hasher = Sha256::new();
        hasher.update(b"rp-vector-v1");
        hasher.update(b"seed");
        hasher.update(0u32.to_be_bytes());
        let digest = hasher.finalize();
        assert_eq!(encode_hex(&stream.draw().unwrap()), encode_hex(&digest));
    }

    #[test]
    fn different_seeds_diverge() {
        assert_ne!(VectorStream::new("a").draw().unwrap(), VectorStream::new("b").draw().unwrap());
    }
}
