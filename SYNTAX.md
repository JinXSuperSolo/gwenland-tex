# GLTeX Syntax Specifications

This document outlines the syntax supported by the GLTeX Core and its modular addons.

## 1. Core Syntax (v0.1.x)

The baseline parser supports standard document hierarchy and simple mathematical constructs.

### Headers
Standard markdown hash headers:
```markdown
# Header 1
## Header 2
###### Header 6
```

### Lists
Unordered list items separated by newlines:
```markdown
- Item 1
- Item 2
```

### Math Blocks
Math symbols can be written inline or in separate blocks:
- **Inline**: `$E = mc^2$`
- **Block**: `$$ \frac{a}{b} $$`

### Core Math Commands

As of v0.3 the core uses a recursive-descent parser with a data-driven command
table, so the math grammar nests arbitrarily and is easy to extend.

- **Fractions**: `\frac{num}{den}` (also `\dfrac`, `\tfrac`)
- **Binomials**: `\binom{n}{k}` (also `\dbinom`, `\tbinom`)
- **Roots**: `\sqrt{inner}`
- **Superscript / Subscript**: `x^2`, `x_{ij}`, `x_i^2` (any order)
- **Large operators** (scripts stack as limits): `\sum`, `\int`, `\iint`,
  `\oint`, `\prod`, `\coprod`, `\bigcup`, `\bigcap`, `\bigoplus`, … plus
  limit-style functions `\lim`, `\limsup`, `\max`, `\min`, `\sup`, `\inf`,
  `\det`, `\gcd`.
- **Named functions** (upright): `\sin`, `\cos`, `\tan`, `\log`, `\ln`, `\exp`,
  `\arcsin`, `\sinh`, … (full trig/log set).
- **Accents**: `\hat`, `\widehat`, `\bar`, `\vec`, `\tilde`, `\dot`, `\ddot`,
  `\acute`, `\grave`, `\check`, `\breve`, `\overline`, `\underline`.
- **Styled spans**: `\mathbb`, `\mathbf`, `\mathrm`, `\mathcal`, `\mathfrak`,
  `\mathsf`, `\mathtt`, `\mathit`, `\boldsymbol`, `\text`, `\operatorname`.
- **Delimiters**: `\left( … \right)` with auto-sizing — supports `(` `)` `[` `]`
  `\{` `\}` `|` `\|` `\langle` `\rangle` `\lceil` `\lfloor` … and `.` for none.
- **Spacing**: `\,` `\:` `\;` `\!` `\quad` `\qquad`.
- **Greek Letters (Core)**: `\alpha`, `\beta`, `\gamma`, `\theta`, `\lambda`.
  Other Greek letters and relation symbols fall back to symbol nodes that the
  renderer resolves (the full table lives in `@gwenland/gltex`).

---

## 2. Addon Syntax

Advanced environments and extended symbol tables must be enabled using feature flags during compilation or by loading the respective WASM preset.

### Matrix Addon (`matrix` feature / `gltex-addon-matrix`)
Supports matrix environments. Rows are separated by `\\` and cells by `&`.

- **Plain Matrix**:
  ```gtex
  \begin{matrix}
  a & b \\
  c & d
  \end{matrix}
  ```
- **Parenthesized Matrix**:
  ```gtex
  \begin{pmatrix}
  a & b \\
  c & d
  \end{pmatrix}
  ```
- **Bracketed Matrix**:
  ```gtex
  \begin{bmatrix}
  a & b \\
  c & d
  \end{bmatrix}
  ```

### Align Addon (`align` feature) — *Planned*
Supports aligned equation blocks:
```gtex
\begin{align}
a &= b + c \\
x &= y + z
\end{align}
```

### Cases Addon (`cases` feature) — *Planned*
Supports piecewise conditional cases:
```gtex
\begin{cases}
x^2, & x > 0 \\
0, & x = 0
\end{cases}
```
