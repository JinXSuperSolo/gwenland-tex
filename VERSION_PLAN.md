# GLTeX Version Plan

## Versioning Strategy

GLTeX uses small milestone releases.

Version meaning:

| Version Type | Meaning                                                                  |
| ------------ | ------------------------------------------------------------------------ |
| `v0.1.x`     | Core stabilization, parser hardening, size baseline, browser demo polish |
| `v0.2`       | Renderer architecture split                                              |
| `v0.3`       | Matrix addon                                                             |
| `v0.4`       | Align and cases addons                                                   |
| `v0.5`       | Symbols addon                                                            |
| `v0.6`       | AMS Lite preset                                                          |
| `v0.7`       | Macros addon                                                             |
| `v0.8`       | LaTeX compatibility mode                                                 |

Core rule:

```txt
GLTeX Core must stay tiny.
Advanced TeX behavior must be optional.
```

Current baseline:

| Metric                 |                     Value |
| ---------------------- | ------------------------: |
| Raw optimized WASM     |                   11.6 KB |
| Brotli compressed WASM |                   ~4.7 KB |
| Core hard limit        | <50 KB raw optimized WASM |

---

# v0.1.0 — Core Prototype

## Goal

Establish the first working GLTeX core.

## Scope

* Rust parser prototype
* WASM build target
* browser loading proof-of-concept
* basic `.gtex` input support
* minimal HTML rendering through `gltex-js`
* initial size measurement

## Supported Syntax

```gtex
# Heading

Inline math: $E = mc^2$.

$$
\frac{x^2 + 1}{y}
$$
```

## Deliverables

* `gltex-core`
* `gltex-wasm`
* `gltex-js`
* browser demo
* initial README
* size report

## Acceptance Criteria

* GLTeX builds to WASM.
* Browser demo can load the WASM.
* Basic document preview works.
* WASM size is measured after optimization.
* No PDF logic exists.
* No full LaTeX compatibility exists.

---

# v0.1.1 — Core Hardening

## Goal

Make the core more reliable before adding larger features.

## Scope

* improve lexer stability
* improve parser recovery
* add compact error codes
* handle malformed inline math
* handle malformed block math
* improve basic math AST
* improve IR consistency
* add snapshot tests

## Error Cases

Must handle:

```gtex
$x^2

$$
\frac{a}
```

Expected behavior:

```txt
No crash.
Return compact error.
Renderer shows readable warning.
```

## Deliverables

* parser recovery rules
* error code table
* test fixtures
* invalid input tests
* updated size report

## Acceptance Criteria

* Invalid input never crashes the parser.
* Errors include code and byte position.
* Core still stays under 50KB raw optimized WASM.
* Normal documents still render correctly.

---

# v0.1.2 — Core Baseline Lock

## Goal

Lock GLTeX Core as a stable tiny baseline.

## Scope

* freeze v0.1 core syntax
* define compact IR format
* add size budget script
* add CI size check
* document architecture
* document non-goals
* polish browser demo

## Core Syntax Baseline

Supported:

```txt
headings
paragraphs
lists
inline math
block math
superscript
subscript
fraction
square root
basic symbols
```

Not supported:

```txt
matrix
align
cases
macros
LaTeX packages
PDF generation
TikZ
BibTeX
```

## Deliverables

* `SIZE_BUDGET.md`
* `ARCHITECTURE.md`
* `SYNTAX.md`
* `VERSION_PLAN.md`
* browser demo polish
* CI size check

## Acceptance Criteria

* Optimized raw WASM stays under 50KB.
* Size check fails if core exceeds budget.
* Public docs clearly state GLTeX is not full LaTeX.
* v0.1 core is stable enough for GwenLand preview integration.

---

# v0.2 — Renderer Split

## Goal

Separate rendering from `gltex-js`.

Currently, HTML rendering is still inside `gltex-js`. In v0.2, `gltex-js` should become the loader/wrapper package, while rendering moves into dedicated packages.

## Scope

Create separate renderer packages:

```txt
gltex-render-html
gltex-render-svg
```

`gltex-js` should handle:

```txt
WASM loading
input transfer
parse call
IR decoding
public JS API
```

Renderer packages should handle:

```txt
HTML document rendering
SVG math rendering
theme classes
error display
```

## Package Direction

```txt
gltex-js
├── load WASM
├── call parser
└── decode IR

gltex-render-html
├── headings
├── paragraphs
├── lists
└── inline nodes

gltex-render-svg
├── math symbols
├── fractions
├── roots
├── superscript
└── subscript
```

## Deliverables

* `gltex-render-html`
* `gltex-render-svg`
* updated `gltex-js`
* renderer API docs
* renderer demo
* migration note from v0.1

## Acceptance Criteria

* `gltex-js` no longer owns renderer logic directly.
* HTML and SVG renderers can be imported independently.
* Browser demo still works.
* Existing v0.1 syntax renders correctly.
* Core WASM size remains under 50KB.

---

# v0.3 — Matrix Addon

## Goal

Add optional matrix rendering without bloating the default core.

## Scope

Create:

```txt
gltex-addon-matrix
```

Support:

```gtex
\begin{matrix}
a & b \\
c & d
\end{matrix}
```

```gtex
\begin{pmatrix}
a & b \\
c & d
\end{pmatrix}
```

```gtex
\begin{bmatrix}
a & b \\
c & d
\end{bmatrix}
```

## Features

* matrix row parsing
* column separator parsing
* line break parsing
* normal matrix
* parenthesized matrix
* bracketed matrix
* SVG renderer support

## Non-Goals

* no full `array`
* no complex column alignment syntax
* no nested advanced environments
* no full AMS compatibility yet

## Deliverables

* matrix parser addon
* matrix renderer support
* examples
* tests
* size impact report

## Acceptance Criteria

* Matrix syntax works only when addon is enabled.
* Core-only build remains small.
* Unsupported matrix syntax in core returns addon hint.
* Matrix rendering works in browser demo.

---

# v0.4 — Align and Cases Addons

## Goal

Add optional support for multi-line equations and piecewise math.

## Scope

Create:

```txt
gltex-addon-align
gltex-addon-cases
```

## Align Syntax

```gtex
\begin{align}
a &= b + c \\
x &= y + z
\end{align}
```

## Cases Syntax

```gtex
\begin{cases}
x^2, & x > 0 \\
0, & x = 0
\end{cases}
```

## Features

Align addon:

* multi-line equation parsing
* alignment marker support
* row layout
* SVG rendering

Cases addon:

* piecewise condition parsing
* left brace rendering
* two-column layout
* SVG rendering

## Non-Goals

* no equation numbering
* no labels/references
* no full AMS `align*` semantics yet
* no page layout behavior

## Deliverables

* align addon
* cases addon
* renderer support
* examples
* tests
* addon hint support
* size impact report

## Acceptance Criteria

* `align` and `cases` are opt-in.
* Core build does not include them by default.
* Browser demo can enable these addons.
* Invalid align/cases input returns safe errors.

---

# v0.5 — Symbols Addon

## Goal

Expand math symbol coverage without growing the core symbol table.

## Scope

Create:

```txt
gltex-addon-symbols
```

## Symbol Groups

Support expanded symbols for:

```txt
Greek letters
arrows
relations
set notation
logic
calculus
operators
```

Examples:

```gtex
\Delta
\Omega
\rightarrow
\Leftarrow
\leq
\geq
\neq
\infty
\partial
\nabla
\forall
\exists
\in
\notin
\subseteq
```

## Design Rule

The core should only keep a minimal symbol set.

Large symbol tables belong in this addon.

## Deliverables

* symbol table
* symbol lookup logic
* renderer mapping
* documentation table
* tests
* size impact report

## Acceptance Criteria

* Extended symbols work only when addon is enabled.
* Unknown symbols return clean errors or fallback behavior.
* Core size remains protected.
* Symbol docs are searchable and easy to scan.

---

# v0.6 — AMS Lite Preset

## Goal

Create a practical bundled preset for research notes.

## Scope

Create:

```txt
gltex-ams-lite
```

This preset bundles:

```txt
matrix
align
cases
symbols
```

## Purpose

AMS Lite is for users who want common math-document features without manually enabling every addon.

## Included Features

```txt
matrix
pmatrix
bmatrix
align
cases
expanded symbols
common math operators
```

## Non-Goals

AMS Lite is not full AMS-LaTeX.

It must not include:

```txt
full package compatibility
equation numbering system
labels/references
BibTeX
TikZ
page layout
PDF behavior
```

## Deliverables

* preset package
* preset WASM build
* preset browser demo
* docs page
* size report

## Acceptance Criteria

* AMS Lite loads as one preset.
* It includes matrix, align, cases, and symbols.
* Core-only mode remains available.
* Docs clearly explain that AMS Lite is a subset.

---

# v0.7 — Macros Addon

## Goal

Add safe limited macro support.

## Scope

Create:

```txt
gltex-addon-macros
```

Support simple:

```gtex
\newcommand{\R}{\mathbb{R}}
\newcommand{\vect}[1]{\mathbf{#1}}
```

## Safety Requirements

Macro support must have strict limits:

```txt
max macro count
max argument count
max expansion depth
max expanded output length
cycle detection
recursion protection
```

## Supported

```txt
simple aliases
limited argument macros
document-local macros
safe expansion
```

## Not Supported

```txt
arbitrary package loading
file input
shell escape
recursive unlimited macros
full TeX macro engine
catcode behavior
```

## Deliverables

* macro parser
* macro expansion engine
* safety limits
* error codes
* tests for recursion/cycles
* docs
* size impact report

## Acceptance Criteria

* Safe `\newcommand` works.
* Recursive macros do not hang.
* Macro expansion cannot explode infinitely.
* Core build remains macro-free by default.

---

# v0.8 — LaTeX Compatibility Mode

## Goal

Add an optional heavier mode for common LaTeX-like documents.

## Scope

Create:

```txt
gltex-latex-compat
```

This mode is for import convenience, not full LaTeX replacement.

## Supported Document Syntax

```gtex
\section{Introduction}
\subsection{Motivation}
\textbf{bold text}
\textit{italic text}
\emph{emphasis}
```

## Supported Environments

```gtex
\begin{itemize}
\item First item
\item Second item
\end{itemize}
```

```gtex
\begin{enumerate}
\item First item
\item Second item
\end{enumerate}
```

```gtex
\begin{equation}
E = mc^2
\end{equation}
```

## May Reuse

```txt
AMS Lite preset
Macros addon
Symbols addon
Renderer packages
```

## Explicit Non-Goals

Still not supported:

```txt
full LaTeX compatibility
\usepackage
TikZ/PGF
BibTeX/BibLaTeX
external file input
shell escape
full counters system
full page layout
PDF generation
font embedding
```

## Deliverables

* compatibility parser layer
* common LaTeX command mappings
* import demo
* compatibility docs
* unsupported feature diagnostics
* migration guide

## Acceptance Criteria

* Common simple LaTeX-like documents can render.
* Unsupported commands produce useful diagnostics.
* Compatibility mode is optional and clearly heavier.
* Core identity remains tiny and separate.
* Docs clearly say: “LaTeX compatibility subset, not full LaTeX.”

---

# Final Roadmap Summary

| Version | Focus                    | Status Target                               |
| ------- | ------------------------ | ------------------------------------------- |
| v0.1.0  | Core prototype           | Establish first working Rust/WASM engine    |
| v0.1.1  | Core hardening           | Improve parser recovery and tests           |
| v0.1.2  | Core baseline lock       | Freeze tiny baseline and size budget        |
| v0.2    | Renderer split           | Separate HTML/SVG renderers from `gltex-js` |
| v0.3    | Matrix addon             | Add optional matrix support                 |
| v0.4    | Align and cases addons   | Add multi-line equations and piecewise math |
| v0.5    | Symbols addon            | Add expanded math symbols                   |
| v0.6    | AMS Lite preset          | Bundle common research-note math features   |
| v0.7    | Macros addon             | Add safe limited `\newcommand` support      |
| v0.8    | LaTeX compatibility mode | Add optional LaTeX-like import subset       |

## Product Rule

```txt
Small by default.
Powerful by composition.
Never monolithic.
```
