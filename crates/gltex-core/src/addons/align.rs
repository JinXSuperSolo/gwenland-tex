//! Align addon: parses `\begin{align|align*}...\end{...}`.

use crate::error::{AddonHint, ErrorCode, ParseError};
use crate::ir::MathNode;

#[cfg(feature = "alloc")]
pub fn try_align_env<'a>(
    env_name: &'a str,
    bytes: &'a [u8],
    source: &'a str,
    pos: &mut usize,
) -> Option<Result<MathNode<'a>, ParseError>> {
    if env_name != "align" && env_name != "align*" {
        return None;
    }

    Some(parse_align_body(env_name, bytes, source, pos))
}

#[cfg(feature = "alloc")]
fn parse_align_body<'a>(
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
            AddonHint::Align,
        ));
    };

    Ok(MathNode::Align {
        rows: super::parse_math_rows(body)?,
    })
}
