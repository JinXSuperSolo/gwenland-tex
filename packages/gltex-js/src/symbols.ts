/**
 * Canonical math symbol table shared across renderers.
 *
 * Maps a GLTeX command name (e.g. `alpha`, `rightarrow`) to the single Unicode
 * glyph that represents it. Keeping this in one place avoids shipping a
 * duplicated ~90-entry table inside every renderer package.
 *
 * Renderers consume the Unicode glyph directly:
 *  - SVG renderer draws it as `<text>` content.
 *  - HTML renderer emits it as a UTF-8 text node (no named entities needed).
 */
export const SYMBOLS: Record<string, string> = {
    alpha: 'α',
    beta: 'β',
    gamma: 'γ',
    theta: 'θ',
    lambda: 'λ',
    Delta: 'Δ',
    Gamma: 'Γ',
    Lambda: 'Λ',
    Theta: 'Θ',
    Xi: 'Ξ',
    Pi: 'Π',
    Sigma: 'Σ',
    Omega: 'Ω',
    Phi: 'Φ',
    Psi: 'Ψ',
    pi: 'π',
    sigma: 'σ',
    omega: 'ω',
    phi: 'φ',
    psi: 'ψ',
    delta: 'δ',
    epsilon: 'ε',
    zeta: 'ζ',
    eta: 'η',
    iota: 'ι',
    kappa: 'κ',
    mu: 'μ',
    nu: 'ν',
    xi: 'ξ',
    rho: 'ρ',
    tau: 'τ',
    upsilon: 'υ',
    chi: 'χ',
    infty: '∞',
    partial: '∂',
    nabla: '∇',
    forall: '∀',
    exists: '∃',
    in: '∈',
    notin: '∉',
    subset: '⊂',
    subseteq: '⊆',
    leq: '≤',
    geq: '≥',
    neq: '≠',
    approx: '≈',
    equiv: '≡',
    cdot: '·',
    times: '×',
    div: '÷',
    pm: '±',
    mp: '∓',
    cup: '∪',
    cap: '∩',
    setminus: '∖',
    rightarrow: '→',
    leftarrow: '←',
    Rightarrow: '⇒',
    Leftarrow: '⇐',
    leftrightarrow: '↔',
    Leftrightarrow: '⇔',
    Bigleftrightarrow: '⇔',
    to: '→',
    mapsto: '↦',
    sim: '~',
    simeq: '≃',
    cong: '≅',
    propto: '∝',
    perp: '⊥',
    parallel: '∥',
    sum: '∑',
    int: '∫',
};

/** Resolve a command name to its Unicode glyph, falling back to the raw name. */
export function symbolChar(name: string): string {
    return SYMBOLS[name] ?? name;
}
