<p align="center">
  <img src="examples/docs/public/logo-dark.png" width="48" alt="GLTeX Logo"><br>
  <strong>GLTeX</strong><br>
  <em>Tiny TeX core, modular math addons.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/core-~15.7KB-brightgreen" alt="Core Size">
  <img src="https://img.shields.io/badge/brotli-~6KB-blue" alt="Brotli Size">
  <img src="https://img.shields.io/badge/rust-no__std-orange" alt="no_std">
  <img src="https://img.shields.io/badge/allocator-bump-purple" alt="Bump Allocator">
</p>

---

**GLTeX** is a tiny Rust/WASM TeX-like engine with Radix-style modular addons.  
The core stays extremely small (~15.7KB), while advanced math and LaTeX-like features are opt-in.

Built for [GwenLand](https://github.com/JinXSuperSolo/gwenland-ide).

## Features

- 🦀 **Pure Rust** — `no_std` core, zero dependencies
- ⚡ **Zero-Copy Parser** — AST holds `&str` slices, no heap string allocations
- 🧠 **Custom Bump Allocator** — No `dlmalloc`, instant memory reset per parse cycle
- 📦 **~15.7KB optimized WASM** (~6KB over the wire with Brotli)
- 🧩 **Modular Addons** — Matrix, Align, Cases, Symbols via Cargo feature flags
- 🔗 **Binary IR Protocol** — Compact opcode-based output, decoded in JS
- 💡 **Addon Hints** — Core suggests which addon to load for unsupported syntax

## Architecture

```mermaid
graph TD
    Input["Input Text: '# Hello\n\n$\frac{a}{b}$'"] --> Core["gltex-core: Rust no_std zero-copy parser"]
    Core -->|Binary IR opcodes| Bridge["gltex-wasm: FFI Bridge, custom bump allocator"]
    Bridge -->|WASM memory buffer| JS["gltex-js: TypeScript Decoder & Renderer"]
    JS --> Output["HTML + SVG Preview Output"]
```

## Quick Start

### Browser (Vanilla JS/TS)

```ts
import { WasmEngine, Decoder, renderHtml } from '@gwenland/gltex';

// 1. Load the WASM engine
const engine = await WasmEngine.load('/gltex.wasm');

// 2. Parse TeX-like input → binary IR
const ir = engine.parse(`
# Introduction

The equation $E = mc^2$ changed physics.

$$
\\frac{\\partial f}{\\partial x} = \\lim_{h \\to 0} \\frac{f(x+h) - f(x)}{h}
$$
`);

// 3. Decode binary IR → document AST
const decoder = new Decoder(ir);
const doc = decoder.decodeDocument();

// 4. Render AST → HTML string
const html = renderHtml(doc);
document.getElementById('preview').innerHTML = html;
```

### Rust

```rust
use gltex::parse;

let doc = parse("# Hello\n\n$E = mc^2$").unwrap();

// doc is a zero-copy AST:
// Node::Document([
//   BlockNode::Heading { level: 1, text: "Hello" },
//   BlockNode::Paragraph([
//     InlineNode::MathInline(
//       MathNode::Row([
//         MathNode::Text("E"),
//         MathNode::Text("="),
//         ...
//       ])
//     )
//   ])
// ])
```

### Rust with Addons

```toml
# Cargo.toml
[dependencies]
gltex-core = { version = "0.1", features = ["matrix"] }
```

```rust
use gltex_core::parse;

// Matrix syntax is now supported
let doc = parse(r"$$\begin{pmatrix} a & b \\ c & d \end{pmatrix}$$").unwrap();
```

## Supported Syntax

### Core (always available)

| Syntax | Example | Description |
|--------|---------|-------------|
| Headings | `# Title` | Levels 1-6 |
| Paragraphs | `Text here` | Double newline separated |
| Lists | `- item` | Unordered lists |
| Inline math | `$E = mc^2$` | Single dollar delimiters |
| Block math | `$$...$$` | Double dollar delimiters |
| Fractions | `\frac{a}{b}` | Numerator / denominator |
| Square root | `\sqrt{x}` | Radical sign |
| Superscript | `x^2` or `x^{2n}` | Power notation |
| Subscript | `x_i` or `x_{ij}` | Index notation |
| Operators | `\sum`, `\int` | With optional limits |
| Greek letters | `\alpha`, `\beta`, `\gamma`, `\theta`, `\lambda` | Core set |
| Groups | `{a + b}` | Curly brace grouping |

### Matrix Addon (`--features matrix`)

| Syntax | Description |
|--------|-------------|
| `\begin{matrix}...\end{matrix}` | Plain matrix |
| `\begin{pmatrix}...\end{pmatrix}` | Parenthesized matrix |
| `\begin{bmatrix}...\end{bmatrix}` | Bracketed matrix |
| `\begin{vmatrix}...\end{vmatrix}` | Determinant matrix |
| `\begin{Vmatrix}...\end{Vmatrix}` | Double-bar matrix |

Cells separated by `&`, rows by `\\`.

### Symbols Addon (`--features symbols`)

Extended Greek, arrows, relations, set notation:

```
\infty  \partial  \nabla  \forall  \exists
\leq  \geq  \neq  \approx  \equiv
\rightarrow  \leftarrow  \Rightarrow
\subset  \subseteq  \cup  \cap
\pi  \sigma  \omega  \phi  \delta  ...
```

### Feature Flag Presets

```toml
# Individual addons
gltex-core = { features = ["matrix"] }
gltex-core = { features = ["symbols"] }

# Bundle: matrix + align + cases + symbols
gltex-core = { features = ["ams-lite"] }

# Everything including macros
gltex-core = { features = ["latex-compat"] }
```

## API Reference

### JavaScript / TypeScript

#### `WasmEngine`

```ts
class WasmEngine {
  // Load WASM from URL
  static async load(url: string): Promise<WasmEngine>;

  // Parse input text → binary IR buffer
  parse(input: string): Uint8Array;
}
```

#### `Decoder`

```ts
class Decoder {
  constructor(buffer: Uint8Array);

  // Decode binary IR → document AST
  // Throws GLTeXError on parse errors
  decodeDocument(): DocumentNode;
}
```

#### `GLTeXError`

```ts
class GLTeXError extends Error {
  code: number;           // Error code (see ErrorCode enum)
  position: number;       // Byte position in input
  suggestedAddon?: string; // e.g. "matrix", "align", "symbols"
}
```

When the core encounters unsupported syntax, it throws a `GLTeXError` with a `suggestedAddon` field:

```ts
try {
  const doc = decoder.decodeDocument();
} catch (e) {
  if (e instanceof GLTeXError && e.suggestedAddon) {
    console.log(`Enable @gltex/addon-${e.suggestedAddon} for this syntax`);
  }
}
```

#### `renderHtml`

```ts
// Render document AST to HTML string
function renderHtml(doc: DocumentNode): string;
```

#### AST Types

```ts
type DocumentNode = { blocks: BlockNode[] };

type BlockNode =
  | { type: 'heading'; level: number; text: string }
  | { type: 'paragraph'; inlines: InlineNode[] }
  | { type: 'list'; items: InlineNode[][] }
  | { type: 'math_block'; expr: MathNode };

type InlineNode =
  | { type: 'text'; value: string }
  | { type: 'math_inline'; expr: MathNode };

type MathNode =
  | { type: 'text'; value: string }
  | { type: 'symbol'; value: string }
  | { type: 'sup'; base: MathNode; sup: MathNode }
  | { type: 'sub'; base: MathNode; sub: MathNode }
  | { type: 'frac'; num: MathNode; den: MathNode }
  | { type: 'sqrt'; inner: MathNode }
  | { type: 'op'; op: string; sub?: MathNode; sup?: MathNode }
  | { type: 'row'; nodes: MathNode[] }
  | { type: 'matrix'; kind: number; rows: MathNode[][] };
```

### Rust

#### Core Parser

```rust
use gltex_core::parse;
use gltex_core::ir::{Node, BlockNode, InlineNode, MathNode};
use gltex_core::error::{ParseError, ErrorCode, AddonHint};

// Parse returns a zero-copy AST with lifetime tied to input
fn parse<'a>(input: &'a str) -> Result<Node<'a>, ParseError>;
```

#### Binary IR Encoding

```rust
use gltex_core::ir::{encode_ir, opcodes};

let doc = parse(input)?;
let mut buffer = Vec::new();
encode_ir(&doc, &mut buffer);
// buffer now contains compact binary IR
```

#### Error Handling

```rust
match parse(input) {
    Ok(doc) => { /* use doc */ }
    Err(e) => {
        println!("Error: {:?} at position {}", e.code, e.position);
        if e.addon_hint != AddonHint::None {
            println!("Suggested addon: {:?}", e.addon_hint);
        }
    }
}
```

## Build

### Prerequisites

- Rust toolchain with `wasm32-unknown-unknown` target
- Node.js (for `wasm-opt` via npx)
- pnpm (for JS workspace)

### Build WASM

```bash
# Build all presets (core, matrix, ams-lite)
powershell -File scripts/build.ps1

# Build specific preset
powershell -File scripts/build.ps1 -Preset core
powershell -File scripts/build.ps1 -Preset matrix
```

### Run Browser Demo

```bash
cd examples/browser
pnpm install
pnpm dev
```

### Run Tests

```bash
# Core tests
cargo test

# With matrix addon
cargo test --features matrix

# All features
cargo test --features ams-lite
```

## Size Budget

| Preset | Raw WASM | Brotli (est.) | Budget |
|--------|----------|---------------|--------|
| Core | 12.4 KB | ~5 KB | ≤ 50 KB ✅ |
| Matrix | 15.6 KB | ~6 KB | +10-25 KB ✅ |
| AMS-Lite | 16.6 KB | ~7 KB | ≤ 150 KB ✅ |

## Binary IR Protocol

GLTeX uses a compact binary protocol between WASM and JS:

| Opcode | Hex | Description |
|--------|-----|-------------|
| `DOC_START` | `0x01` | Document root |
| `HEADING` | `0x02` | Heading block |
| `PARAGRAPH` | `0x03` | Paragraph block |
| `LIST` | `0x04` | List block |
| `TEXT` | `0x05` | Text node |
| `MATH_INLINE` | `0x10` | Inline math |
| `MATH_BLOCK` | `0x11` | Block math |
| `MATH_TEXT` | `0x1F` | Math text |
| `MATH_SYMBOL` | `0x20` | Math symbol |
| `MATH_SUPERSCRIPT` | `0x21` | Superscript |
| `MATH_SUBSCRIPT` | `0x22` | Subscript |
| `MATH_FRACTION` | `0x23` | Fraction |
| `MATH_SQRT` | `0x24` | Square root |
| `MATH_OPERATOR` | `0x25` | Operator |
| `MATH_ROW` | `0x26` | Row of nodes |
| `MATH_MATRIX` | `0x30` | Matrix (addon) |
| `ERROR_WITH_HINT` | `0xFE` | Error + addon hint |
| `ERROR` | `0xFF` | Parse error |

Strings are encoded as `[u32le length][utf8 bytes]`.

## Project Structure

```
GwenLandTeX/
├── crates/
│   ├── gltex-core/          # Pure Rust parser engine
│   │   └── src/
│   │       ├── lib.rs        # Module exports
│   │       ├── parser.rs     # Document parser
│   │       ├── math.rs       # Math expression parser
│   │       ├── ir.rs         # AST types + binary IR encoder
│   │       ├── error.rs      # Error types + addon hints
│   │       └── addons/       # Feature-gated addon modules
│   │           ├── mod.rs    # Addon dispatch
│   │           └── matrix.rs # Matrix addon
│   ├── gltex-wasm/          # WASM FFI bridge
│   │   └── src/lib.rs       # Bump allocator + C exports
│   └── gltex/               # Public Rust crate
├── packages/
│   └── gltex-js/            # TypeScript package
│       └── src/
│           ├── wasm.ts       # WASM loader
│           ├── decoder.ts    # Binary IR decoder
│           ├── renderer.ts   # HTML renderer
│           └── index.ts      # Public exports
├── examples/
│   └── browser/             # Vite dev server demo
├── scripts/
│   └── build.ps1            # Multi-preset WASM builder
└── Cargo.toml               # Workspace root
```

## Roadmap

- [x] v0.1 — Core parser + binary IR + browser demo
- [x] Zero-copy parsing (`&'a str` AST)
- [x] Custom bump allocator (no dlmalloc)
- [x] Modular addon system (feature flags)
- [x] Matrix addon
- [ ] v0.2 — HTML/SVG renderer split
- [ ] v0.3 — Align + Cases addons
- [ ] v0.4 — Extended symbols addon
- [ ] v0.5 — AMS-Lite preset bundle
- [ ] v0.6 — Macros addon
- [ ] v0.7 — LaTeX compat subset

## Philosophy

```
Small by default.
Powerful by composition.
Never monolithic.
```

## License

MIT
