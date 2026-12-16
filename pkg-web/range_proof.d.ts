/* tslint:disable */
/* eslint-disable */

/**
 * Create a Pedersen commitment. `input` is `value: u64 || blinding: 32 bytes`,
 * big-endian. Returns the 33-byte compressed commitment.
 */
export function commit(input: Uint8Array): Uint8Array;

/**
 * Create a range proof. `input` is `value: u64 || min: u64 || max: u64 ||
 * context_length: u32 || context`, all big-endian. Returns the encoded proof.
 */
export function create_range_proof(input: Uint8Array): Uint8Array;

/**
 * Test-only: replay the golden-vector stream instead of the platform RNG.
 * `input` has the same layout as `create_range_proof`.
 */
export function create_range_proof_seeded(input: Uint8Array, seed: string): Uint8Array;

/**
 * True for exactly 64 hex digits denoting a canonical scalar (< N).
 */
export function is_canonical_scalar_hex(hex: string): boolean;

/**
 * True for a 33-byte compressed SEC1 point that decodes and is on the curve.
 */
export function is_valid_compressed_point(hex: string): boolean;

/**
 * Parses a 64-character hex scalar, for bindings that take hex from JS.
 */
export function parse_scalar_hex(hex: string): Uint8Array | undefined;

/**
 * Draw 32 random bytes from the platform CSPRNG, for callers that manage their
 * own blinding factors.
 */
export function random_scalar(): Uint8Array;

export function verify_commitment(commitment: string, value: number, blinding: Uint8Array): boolean;

/**
 * Verify an encoded proof. Never throws; malformed input returns false.
 */
export function verify_range_proof(proof: Uint8Array, expected_min: number, expected_max: number, expected_context?: string | null): boolean;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly commit: (a: number, b: number) => [number, number, number, number];
    readonly create_range_proof: (a: number, b: number) => [number, number, number, number];
    readonly create_range_proof_seeded: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly is_canonical_scalar_hex: (a: number, b: number) => number;
    readonly is_valid_compressed_point: (a: number, b: number) => number;
    readonly parse_scalar_hex: (a: number, b: number) => [number, number];
    readonly random_scalar: () => [number, number, number, number];
    readonly verify_commitment: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly verify_range_proof: (a: number, b: number, c: number, d: number, e: number, f: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
