# GLTeX Size Budget & Limits

GLTeX enforces a strict size budget to ensure the engine remains browser-native, loading instantly even on slow networks.

## 1. Budget Limits

The target size limits apply to the **optimized WebAssembly binaries** (after compiling with `release` profile and running `wasm-opt -Os`).

| Preset | Target Hard Limit (Raw) | Current Size (Raw) | Brotli (Compressed) | Status |
| :--- | :---: | :---: | :---: | :---: |
| **`gltex-core.wasm`** | **<50 KB** | **15.7 KB** | **~6 KB** | ✅ Passed |
| **`gltex-matrix.wasm`** | **<75 KB** | **18.7 KB** | **~7 KB** | ✅ Passed |
| **`gltex-ams-lite.wasm`** | **<100 KB** | **20.2 KB** | **~8 KB** | ✅ Passed |

> The recursive-descent math parser (v0.3) added the full command grammar —
> named functions, accents, styled spans, `\left`/`\right`, `\binom`, spacing —
> for ~3 KB of core WASM, leaving ample headroom under the 50 KB budget.

## 2. JavaScript Bundle Budget

The JS packages ship as **minified ESM bundles** (esbuild, `--minify --format=esm`).
Workspace siblings (`@gwenland/*`) are kept external so each package is imported
independently and the shared symbol table is never duplicated.

| Package | Raw (min) | Gzip | Brotli |
| :--- | :---: | :---: | :---: |
| **`@gwenland/gltex`** (loader + decoder + symbols) | 7.8 KB | ~2.8 KB | ~2.5 KB |
| **`@gwenland/gltex-render-svg`** | 8.3 KB | ~2.7 KB | ~2.4 KB |
| **`@gwenland/gltex-render-html`** | 3.8 KB | ~1.3 KB | ~1.1 KB |
| **`@gwenland/gltex-full`** (glue only; deps external) | 1.1 KB | ~0.6 KB | ~0.5 KB |
| **Full website JS (all packages)** | **21.0 KB** | **~7.4 KB** | **~6.5 KB** |

- Minimal ship (core WASM + loader + one renderer) ≈ **9 KB brotli**.
- Full website ship (`gltex-full` + all renderers + ams-lite WASM) ≈ **12.5 KB brotli**.

`@gwenland/gltex-full` is a convenience meta-package: it re-exports the others
and adds a one-call API. Its dependencies stay **external** in the bundle, so it
adds only ~1 KB of glue rather than re-bundling the whole stack.

## 3. Size Enforcement Rules

1. **Allocations Constraint**: Do not introduce `std` or heavy memory allocation packages in the core parser library. Keep the core `#![no_std]`.
2. **No Serializers**: Avoid adding JSON or serialization dependencies (such as `serde`). Keep FFI communication simple using custom binary opcodes.
3. **No Regex**: Use lightweight scanner/cursor loops instead of regex engines.
4. **Allocator Lock**: Keep using the static custom `BumpAllocator` instead of pulling in `dlmalloc` or larger generic allocator wrappers.
5. **Single Symbol Table**: Keep one canonical symbol table in `@gwenland/gltex` (`symbols.ts`). Renderers must import it — never re-declare a symbol map.
6. **Minified Bundles**: JS packages must ship through the esbuild bundle step (`scripts/build-package.mjs`), not raw `tsc` output, and keep `@gwenland/*` siblings external.
