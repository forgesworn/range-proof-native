//! Timing harness. Run with `cargo run --release --example bench`.
//!
//! Proving uses a deterministic stream so runs are comparable; verification
//! uses a proof created once up front.

use std::time::Instant;

use range_proof::{create_range_proof, verify_range_proof, VectorStream};

fn bench(label: &str, iterations: u32, mut f: impl FnMut()) -> f64 {
    for _ in 0..2 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iterations {
        f();
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / iterations as f64;
    println!("{:<34} {:>8.2} ms/op", label, ms);
    ms
}

fn main() {
    let context = Some("ctx");
    let mut entropy = VectorStream::new("bench");
    let big = create_range_proof(&mut entropy, 1234567890, 0, 4294967295, context).unwrap();
    println!("32-bit range: bits={}, bit proofs={}", big.bits, big.lower_proof.len() * 2);
    bench("prove 32-bit range", 20, || {
        let mut e = VectorStream::new("bench");
        let _ = create_range_proof(&mut e, 1234567890, 0, 4294967295, context).unwrap();
    });
    bench("verify 32-bit range", 50, || {
        assert!(verify_range_proof(&big, 0, 4294967295, context));
    });

    let mut entropy = VectorStream::new("bench-small");
    let small = create_range_proof(&mut entropy, 25, 18, 150, Some("subject")).unwrap();
    println!("18+ range: bits={}", small.bits);
    bench("prove 18+ (132 range)", 50, || {
        let mut e = VectorStream::new("bench-small");
        let _ = create_range_proof(&mut e, 25, 18, 150, Some("subject")).unwrap();
    });
    bench("verify 18+", 100, || {
        assert!(verify_range_proof(&small, 18, 150, Some("subject")));
    });
}
