# GLTeX Core Architecture

GLTeX splits the document parsing and rendering process between **Rust** (for parsing speed and memory safety) and **JavaScript** (for native browser rendering).

```mermaid
graph TD
    Input[Input Text: .gtex / markdown / math] --> Core[gltex-core: Pure Rust parser]
    Core -->|AST: zero-copy slices| Encoder[ir.rs: Binary IR Encoder]
    Encoder -->|WASM memory pointer| Bridge[gltex-wasm: Custom Bump Allocator & FFI]
    Bridge -->|Memory ArrayBuffer| JS[gltex-js: TypeScript Decoder]
    JS -->|TS AST Node Tree| Renderer[gltex-js: HTML/SVG Renderer]
    Renderer -->|HTML String| Output[Browser DOM Preview]
```

## 1. gltex-core (Pure Rust)

The core is written in pure Rust with `#![no_std]` compatibility.

### Zero-Copy Parser
The parser uses a lifetime-bound AST (`Node<'a>`, `MathNode<'a>`) which stores references (`&'a str`) pointing directly to the original input buffer. 
- **No heap allocations** are made for string values during parsing.
- Highly optimized with minimal stack usage.

### Binary Intermediate Representation (IR)
To pass the AST across the WebAssembly FFI boundary without the overhead of JSON serialization, `gltex-core` encodes the AST into a custom, compact binary format (bytecode).
- Strings are encoded as `[u32 length (little endian)][utf8 bytes]`.
- Nodes are prefixed with single-byte opcodes.
- Parse errors are encoded as `ERROR (0xFF)` or `ERROR_WITH_HINT (0xFE)` followed by error code and position bytes.

---

## 2. gltex-wasm (WASM Bridge)

The WASM bridge wraps the core parser and exposes standard FFI functions.

### Custom Bump Allocator
To keep the WASM binary under 50KB, `gltex-wasm` bypasses `wee_alloc` and `dlmalloc` entirely by implementing a lightweight, static **Bump Allocator** (approx. 20 lines of code).
- Allocates memory sequentially from a pre-allocated static 1MB heap buffer.
- The allocator is reset (`HEAP_POS` set to `0`) at the beginning of each parse cycle.
- Avoids memory leaks, fragmentation, and heap compaction overhead.

---

## 3. gltex-js (TypeScript Wrapper)

The JS layer acts as the user-facing SDK.

- **WasmEngine**: Dynamically instantiates the compiled WASM, copies input strings into the WebAssembly memory buffer, triggers the parser, and reads the returned IR bytes.
- **Decoder**: Reads the binary bytecode sequentially, converting it into a clean JavaScript AST tree structure.
- **Renderer**: Translates the JS AST into semantic HTML tags with warm styling classes (`gltex-h`, `gl-mfrac`, `gl-matrix`).
