//! Cases addon: parses `\begin{cases}...\end{cases}`.

use crate::error::{AddonHint, ErrorCode, ParseError};
use crate::ir::MathNode;

#[cfg(feature = "alloc")]
pub fn try_cases_env<'a>(
    env_name: &'a str,
    bytes: &'a [u8],
    source: &'a str,
    pos: &mut usize,
) -> Option<Result<MathNode<'a>, ParseError>> {
    if env_name != "cases" {
        return None;
    }

    Some(parse_cases_body(env_name, bytes, source, pos))
}

#[cfg(feature = "alloc")]
fn parse_cases_body<'a>(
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
            AddonHint::Cases,
        ));
    };

    Ok(MathNode::Cases {
        rows: super::parse_math_rows(body)?,
    })
}
