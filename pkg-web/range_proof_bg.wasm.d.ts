/* tslint:disable */
/* eslint-disable */
export const memory: WebAssembly.Memory;
export const commit: (a: number, b: number) => [number, number, number, number];
export const create_range_proof: (a: number, b: number) => [number, number, number, number];
export const create_range_proof_seeded: (a: number, b: number, c: number, d: number) => [number, number, number, number];
export const is_canonical_scalar_hex: (a: number, b: number) => number;
export const is_valid_compressed_point: (a: number, b: number) => number;
export const parse_scalar_hex: (a: number, b: number) => [number, number];
export const random_scalar: () => [number, number, number, number];
export const verify_commitment: (a: number, b: number, c: number, d: number, e: number) => number;
export const verify_range_proof: (a: number, b: number, c: number, d: number, e: number, f: number) => number;
export const __wbindgen_exn_store: (a: number) => void;
export const __externref_table_alloc: () => number;
export const __wbindgen_externrefs: WebAssembly.Table;
export const __wbindgen_malloc: (a: number, b: number) => number;
export const __externref_table_dealloc: (a: number) => void;
export const __wbindgen_free: (a: number, b: number, c: number) => void;
export const __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
export const __wbindgen_start: () => void;
