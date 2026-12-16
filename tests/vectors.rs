//! Parity harness: every golden vector from `@forgesworn/range-proof` must be
//! reproduced byte for byte, and every tampered vector must fail.

#[path = "../vectors/range-proof-v1.rs"]
mod vectors;

use range_proof::scalar::hex_to_scalar;
use range_proof::{
    commit, create_range_proof, verify_commitment, verify_range_proof, BitProof, Proof,
    VectorStream,
};

fn to_bit(b: &vectors::BitProof) -> BitProof {
    BitProof {
        commitment: b.c.to_string(),
        e0: b.e0.to_string(),
        s0: b.s0.to_string(),
        e1: b.e1.to_string(),
        s1: b.s1.to_string(),
    }
}

fn to_proof(p: &vectors::Proof) -> Proof {
    Proof {
        commitment: p.commitment.to_string(),
        min: p.min,
        max: p.max,
        bits: p.bits,
        lower_proof: p.lower.iter().map(to_bit).collect(),
        upper_proof: p.upper.iter().map(to_bit).collect(),
        lower_commitment: p.lower_commitment.to_string(),
        upper_commitment: p.upper_commitment.to_string(),
        sum_binding_e: p.sum_binding_e.to_string(),
        sum_binding_s: p.sum_binding_s.to_string(),
        commit_binding_e: p.commit_binding_e.to_string(),
        commit_binding_s: p.commit_binding_s.to_string(),
        context: p.context.map(str::to_string),
    }
}

#[test]
fn proofs_are_byte_identical() {
    assert!(!vectors::CASES.is_empty());
    for case in vectors::CASES {
        let mut entropy = VectorStream::new(case.seed);
        let actual = create_range_proof(&mut entropy, case.value, case.min, case.max, case.context)
            .unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let expected = to_proof(&case.proof);

        assert_eq!(actual.bits, expected.bits, "{}: bits", case.name);
        assert_eq!(actual.commitment, expected.commitment, "{}: C", case.name);
        assert_eq!(actual.lower_commitment, expected.lower_commitment, "{}: lowerC", case.name);
        assert_eq!(actual.upper_commitment, expected.upper_commitment, "{}: upperC", case.name);
        assert_eq!(actual.sum_binding_e, expected.sum_binding_e, "{}: sum e", case.name);
        assert_eq!(actual.sum_binding_s, expected.sum_binding_s, "{}: sum s", case.name);
        assert_eq!(actual.commit_binding_e, expected.commit_binding_e, "{}: commit e", case.name);
        assert_eq!(actual.commit_binding_s, expected.commit_binding_s, "{}: commit s", case.name);
        assert_eq!(actual.context, expected.context, "{}: context", case.name);
        assert_eq!(actual.lower_proof, expected.lower_proof, "{}: lower bit proofs", case.name);
        assert_eq!(actual.upper_proof, expected.upper_proof, "{}: upper bit proofs", case.name);
    }
}

#[test]
fn golden_proofs_verify() {
    for case in vectors::CASES {
        let proof = to_proof(&case.proof);
        assert!(
            verify_range_proof(&proof, case.min, case.max, case.context),
            "{}: golden proof must verify",
            case.name
        );
    }
}

#[test]
fn tampered_proofs_fail() {
    assert!(!vectors::TAMPERED.is_empty());
    for t in vectors::TAMPERED {
        let proof = to_proof(&t.proof);
        assert!(
            !verify_range_proof(&proof, 0, 255, Some("tamper")),
            "{}: tampered proof must not verify",
            t.name
        );
    }
}

#[test]
fn commitments_match() {
    for c in vectors::COMMITMENTS {
        let blinding = hex_to_scalar(c.blinding).expect("valid blinding");
        assert_eq!(commit(c.value, &blinding).expect("commit"), c.commitment, "commitment for {}", c.value);
        assert!(verify_commitment(c.commitment, c.value, &blinding));
    }
}

#[test]
fn cross_implementation_agreement() {
    // A proof produced here must verify under the same policies the reference
    // would apply, and a change of context must break it.
    let mut entropy = VectorStream::new("cross-check");
    let proof = create_range_proof(&mut entropy, 12345, 0, 65535, Some("subject")).unwrap();
    assert!(verify_range_proof(&proof, 0, 65535, Some("subject")));
    assert!(!verify_range_proof(&proof, 0, 65535, Some("other")));
    assert!(!verify_range_proof(&proof, 0, 65536, Some("subject")));
    assert!(!verify_range_proof(&proof, 1, 65535, Some("subject")));
}

#[test]
fn wrong_bits_is_rejected() {
    let mut entropy = VectorStream::new("bits");
    let mut proof = create_range_proof(&mut entropy, 5, 0, 15, None).unwrap();
    proof.bits -= 1;
    assert!(!verify_range_proof(&proof, 0, 15, None));
}
