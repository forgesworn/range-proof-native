//! Pedersen commitment range proofs on secp256k1.
//!
//! Byte-compatible with the TypeScript reference, `@forgesworn/range-proof`.
//! The core is deterministic: callers supply nonces through [`stream::Entropy`],
//! so the same stream reproduces the reference's proofs exactly. Bindings pass
//! platform entropy in; nothing here reaches for an RNG.
//!
//! Security notes:
//! - Secret-scalar multiplications use k256's constant-time arithmetic. No
//!   secret scalar indexes a table.
//! - Fiat-Shamir domain separators are fixed; changing one invalidates every
//!   existing proof.
//! - `verify_range_proof` takes the commitment from the proof. Callers must
//!   anchor it to externally known state.

pub mod comb;
pub mod hash;
pub mod point;
pub mod proof;
pub mod scalar;
pub mod stream;

pub use proof::{
    bits_needed, commit, create_range_proof, verify_commitment, verify_range_proof, BitProof, Error,
    Proof, MAX_CONTEXT_BYTES,
};
pub use scalar::Scalar;
pub use stream::{Entropy, VectorStream};
