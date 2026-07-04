//! Compile-time addon dispatch.
//!
//! The core parser delegates unknown commands and environments through this
//! module. Feature-gated submodules can claim syntax, otherwise the caller can
//! return an addon hint.

#[cfg(any(feature = "matrix", feature = "align", feature = "cases"))]
use alloc::vec::Vec;

use crate::error::AddonHint;
#[cfg(any(feature = "matrix", feature = "align", feature = "cases"))]
use crate::error::ParseError;
use crate::ir::MathNode;
#[cfg(any(feature = "matrix", feature = "align", feature = "cases"))]
use crate::math;

#[cfg(feature = "matrix")]
pub mod matrix;

#[cfg(feature = "align")]
pub mod align;

#[cfg(feature = "cases")]
pub mod cases;

/// Attempt to handle an unknown backslash command via addons.
/// Returns `Some(result)` if an addon claimed the command.
pub fn try_command<'a>(
    _cmd: &'a str,
    _bytes: &'a [u8],
    _source: &'a str,
    _pos: &mut usize,
) -> Option<Result<MathNode<'a>, crate::error::ParseError>> {
    #[cfg(feature = "symbols")]
    {
        if let Some(node) = try_extended_symbol(_cmd) {
            return Some(Ok(node));
        }
    }

    None
}

/// Attempt to handle a `\begin{env}...\end{env}` block via addons.
#[cfg(feature = "alloc")]
pub fn try_environment<'a>(
    _env_name: &'a str,
    _bytes: &'a [u8],
    _source: &'a str,
    _pos: &mut usize,
) -> Option<Result<MathNode<'a>, crate::error::ParseError>> {
    #[cfg(feature = "matrix")]
    {
        if let Some(result) = matrix::try_matrix_env(_env_name, _bytes, _source, _pos) {
            return Some(result);
        }
    }
    #[cfg(feature = "align")]
    {
        if let Some(result) = align::try_align_env(_env_name, _bytes, _source, _pos) {
            return Some(result);
        }
    }
    #[cfg(feature = "cases")]
    {
        if let Some(result) = cases::try_cases_env(_env_name, _bytes, _source, _pos) {
            return Some(result);
        }
    }

    None
}

/// Given an unrecognized command name, return the addon that would provide it.
pub fn addon_hint_for_command(cmd: &str) -> AddonHint {
    match cmd {
        "mathbb" | "mathcal" | "mathfrak" | "leq" | "geq" | "neq" | "infty" | "partial"
        | "nabla" | "forall" | "exists" | "in" | "notin" | "subset" | "subseteq" => {
            AddonHint::Symbols
        }

        "newcommand" | "renewcommand" | "def" => AddonHint::Macros,

        _ => AddonHint::None,
    }
}

/// Given an unrecognized environment name, return the addon that would provide it.
pub fn addon_hint_for_environment(env: &str) -> AddonHint {
    match env {
        "matrix" | "pmatrix" | "bmatrix" | "vmatrix" | "Vmatrix" | "smallmatrix" => {
            AddonHint::Matrix
        }
        "align" | "align*" | "gather" | "gather*" | "split" | "multline" => AddonHint::Align,
        "cases" => AddonHint::Cases,
        _ => AddonHint::None,
    }
}

#[cfg(any(feature = "matrix", feature = "align", feature = "cases"))]
pub(crate) fn take_environment_body<'a>(
    env_name: &str,
    bytes: &[u8],
    source: &'a str,
    pos: &mut usize,
) -> Option<&'a str> {
    let body_start = *pos;
    let mut search = *pos;
    let end_tag = br"\end{";

    while search + end_tag.len() + env_name.len() < bytes.len() {
        if bytes[search..].starts_with(end_tag) {
            let name_start = search + end_tag.len();
            let name_end = name_start + env_name.len();

            if source.get(name_start..name_end) == Some(env_name) && bytes[name_end] == b'}' {
                *pos = name_end + 1;
                return source.get(body_start..search);
            }
        }

        search += 1;
    }

    None
}

#[cfg(any(feature = "matrix", feature = "align", feature = "cases"))]
pub(crate) fn parse_math_rows<'a>(body: &'a str) -> Result<Vec<Vec<MathNode<'a>>>, ParseError> {
    let mut rows = Vec::new();

    for row_str in body.split("\\\\") {
        let trimmed = row_str.trim();
        if trimmed.is_empty() {
            continue;
        }

        let mut cells = Vec::new();
        for cell_str in trimmed.split('&') {
            let cell = cell_str.trim();
            let node = if cell.is_empty() {
                MathNode::Text("")
            } else {
                math::parse_math(cell)?
            };
            cells.push(node);
        }
        rows.push(cells);
    }

    Ok(rows)
}

#[cfg(feature = "symbols")]
fn try_extended_symbol<'a>(cmd: &'a str) -> Option<MathNode<'a>> {
    match cmd {
        "mathbb" | "mathcal" | "mathfrak" | "leq" | "geq" | "neq" | "infty" | "partial"
        | "nabla" | "forall" | "exists" | "in" | "notin" | "subset" | "subseteq" | "cdot"
        | "times" | "div" | "pm" | "mp" | "cup" | "cap" | "setminus" | "rightarrow"
        | "leftarrow" | "Rightarrow" | "Leftarrow" | "leftrightarrow" | "Leftrightarrow" | "to"
        | "mapsto" | "approx" | "equiv" | "sim" | "simeq" | "cong" | "propto" | "perp"
        | "parallel" | "pi" | "sigma" | "omega" | "phi" | "psi" | "delta" | "epsilon" | "zeta"
        | "eta" | "iota" | "kappa" | "mu" | "nu" | "xi" | "rho" | "tau" | "upsilon" | "chi"
        | "Pi" | "Sigma" | "Omega" | "Phi" | "Psi" | "Delta" | "Gamma" | "Lambda" | "Theta"
        | "Xi" => Some(MathNode::Symbol(cmd)),
        _ => None,
    }
}
