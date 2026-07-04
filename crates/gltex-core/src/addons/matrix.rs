//! Matrix addon: parses `\begin{matrix|pmatrix|bmatrix}...\end{...}`.

use crate::error::{AddonHint, ErrorCode, ParseError};
use crate::ir::MathNode;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum MatrixKind {
    Plain = 0,
    Paren = 1,
    Bracket = 2,
    Vbar = 3,
    VVbar = 4,
}

#[cfg(feature = "alloc")]
pub fn try_matrix_env<'a>(
    env_name: &'a str,
    bytes: &'a [u8],
    source: &'a str,
    pos: &mut usize,
) -> Option<Result<MathNode<'a>, ParseError>> {
    let kind = match env_name {
        "matrix" => MatrixKind::Plain,
        "pmatrix" => MatrixKind::Paren,
        "bmatrix" => MatrixKind::Bracket,
        "vmatrix" => MatrixKind::Vbar,
        "Vmatrix" => MatrixKind::VVbar,
        _ => return None,
    };

    Some(parse_matrix_body(kind, env_name, bytes, source, pos))
}

#[cfg(feature = "alloc")]
fn parse_matrix_body<'a>(
    kind: MatrixKind,
    env_name: &str,
    bytes: &[u8],
    source: &'a str,
    pos: &mut usize,
) -> Result<MathNode<'a>, ParseError> {
    let body_start = *pos;
    let Some(body) = super::take_environment_body(env_name, bytes, source, pos) else {
        return Err(ParseError::with_hint(
            ErrorCode::UnsupportedEnvironment,
            body_start,
            AddonHint::Matrix,
        ));
    };

    Ok(MathNode::Matrix {
        kind: kind as u8,
        rows: super::parse_math_rows(body)?,
    })
}
