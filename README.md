# range-proof (native)

Rust core for Pedersen commitment range proofs on secp256k1, byte-compatible
with `@forgesworn/range-proof`. The browser build is published as
`@forgesworn/range-proof-wasm`.

```sh
npm install @forgesworn/range-proof-wasm      # browser, anywhere
npm install @forgesworn/range-proof-native    # Node, prebuilt for five targets
```

```js
import { ready } from '@forgesworn/range-proof-wasm';

const rp = await ready();
const proof = rp.createRangeProof(25, 18, 150, 'subject-pubkey');
rp.verifyRangeProof(proof, 18, 150, 'subject-pubkey'); // true
```

## Status

The core and both bindings are complete and parity-tested against the
TypeScript reference:

- All 11 golden vectors reproduce byte for byte, including the 1024-byte
  context case and the 32-bit boundary cases, through the core, the Node
  binding and the wasm binding.
- All 7 tampered vectors fail verification.
- Commitments match the reference for fixed blinding factors.
- A proof created by the reference verifies under both bindings.
- Malformed metadata is rejected rather than coerced: fractional bits, NaN or
  fractional bounds, null contexts, non-canonical scalars and malformed proof
  objects all fail instead of passing.

Layout: the core crate at the root, `bindings/node` (napi-rs) and
`bindings/wasm` (wasm-bindgen). The core is deterministic: it never reaches for
an RNG, and callers pass entropy in through `stream::Entropy`. That keeps the
core wasm-clean and lets the parity harness replay an identical stream.

The Node package exports `serializeRangeProof`, `deserializeRangeProof` and the
`RangeProofError`/`ValidationError`/`CryptoError` classes, and has both a
CommonJS and an ESM entry (`index.js` and `index.mjs`) sharing one addon
instance. CI builds and tests the core, both bindings and both parity suites.

The npm package lives at the repository root, because anvil packs and publishes
from the root. Its ESM modules are in `js`, and `pkg-web` carries the committed
browser build: `import { ready }` then `const rp = await ready()`, which
initialises the module once and returns the same synchronous API. CI rebuilds
that artifact and requires it, like a fresh build, to reproduce every golden
vector, so the tarball cannot quietly drift from the source. `pkg-node` holds the Node test build and is not
shipped.

Not done yet: npm packaging and publishing, including per-platform prebuilds for
the native addon or compilation at install time.

## Measured speed

Same machine (M4 Max), single-threaded, light load, Node v24.14.0:

| operation | TypeScript | Rust core | Node binding | wasm |
|---|---|---|---|---|
| prove 32-bit range | 333.3 ms | 4.14 ms | 4.03 ms | 11.1 ms |
| verify 32-bit range | 408.5 ms | 4.80 ms | 4.95 ms | 12.5 ms |
| prove 18+ (132 range) | 89.0 ms | 1.11 ms | | |
| verify 18+ | 114.8 ms | 1.29 ms | | |

The gap comes from fixed-base work: the reference performs roughly 390 scalar
multiplications per 32-bit verification, 130 of them by H, every one through a
generic window-1 routine. The
wasm build gives up about 2.8x to native and still beats the reference by
20-30x; the wasm artifact is 155 KB, 52 KB gzipped.

Hultiplications by H go through a fixed-base radix-16 comb (`src/comb.rs`):
64 mixed additions against precomputed affine multiples instead of k256's 128
doublings and 66 additions, with a constant-time 16-way scan per digit and a
complete, exception-free addition formula. The table costs roughly 100 KB and
about 20 ms once per process to derive.

Remaining headroom is small: about 1.5 ms of the wasm gap is JavaScript hex
handling in the codec, and the verifier's variable-base multiplications cannot
be batched because each Fiat-Shamir challenge depends on its own R1 and R2.

## Correctness and security notes

- Secret-scalar multiplications use k256's arithmetic; no secret scalar indexes
  a lookup table. Verification multiplies only public data.
- Fiat-Shamir domain separators, the H derivation seed and the hash layout are
  fixed and must match the reference exactly. Changing any of them invalidates
  every existing proof.
- Proof fields are compressed-only (0x02/0x03), matching the reference's
  validation; sec1 alone is laxer about the tag byte. The standalone
  commitment-opening API also accepts 65-byte uncompressed points, because the
  reference's `Point.fromHex` does, and rejects hybrid as it does.
- `verify_range_proof` takes the commitment from the proof. Callers must anchor
  it to externally known state, exactly as the reference's documentation warns.

## Dependencies

The core has two direct dependencies: `k256` (RustCrypto) and `sha2`. No RNG
crate, since the core takes entropy from its caller. This was an explicit
decision: hand-rolled field arithmetic would have meant owning an audit of
roughly 3,000 lines of elliptic-curve code.

The bindings add their own: `napi` and `napi-derive` plus `getrandom` for Node,
and `wasm-bindgen` plus `js-sys` for wasm.

## Building and testing

```bash
cargo test --release                                  # core and parity
cargo run --release --example bench                   # core timings

cargo build --release -p range-proof-node
cp target/release/librange_proof_node.dylib bindings/node/range-proof.node
node bindings/node/test/parity.mjs                    # 44 checks

cargo build --release --target wasm32-unknown-unknown -p range-proof-wasm
wasm-bindgen --target nodejs --out-dir pkg-node \
  --out-name range_proof target/wasm32-unknown-unknown/release/range_proof_wasm.wasm
node test/parity.mjs                                 # 52 checks

wasm-bindgen --target web --out-dir pkg-web \
  --out-name range_proof target/wasm32-unknown-unknown/release/range_proof_wasm.wasm
node test/web.mjs                                    # 8 checks
```

Heavy builds belong on the M4, not the 16 GB M1.

## Golden vectors

`vectors/range-proof-v1.rs` is generated by `scripts/generate-vectors.mjs` in
the `range-proof` repository and copied here. Regenerate there after any change
to proof construction:

```bash
cd ../range-proof && npm run build && node scripts/generate-vectors.mjs
cp vectors/range-proof-v1.rs ../range-proof-native/vectors/
```

The stream is `sha256(utf8('rp-vector-v1') || utf8(seed) || u32be(i))`.

## Reference benchmark

`scripts/bench-reference.mjs` runs the TypeScript implementation. Point it at a
built `range-proof` checkout with runtime dependencies installed:

```bash
cd ../range-proof && npm install --omit=dev
node ../range-proof-native/scripts/bench-reference.mjs
```
