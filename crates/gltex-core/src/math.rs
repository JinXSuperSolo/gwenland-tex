//! Math expression parser.
//!
//! A small recursive-descent parser over a byte cursor. The grammar is largely
//! *data driven*: backslash commands map to a [`CmdKind`] describing how many
//! arguments to read and which [`MathNode`] to build, so adding a command is a
//! one-line table entry rather than new control flow.
//!
//! Layering:
//!  - `parse_node` parses one atom, then attaches postfix `_`/`^` scripts.
//!  - `parse_command` classifies a `\name` via [`classify_command`] and builds
//!    the corresponding node, reading arguments with `parse_single_arg`.
//!  - Unknown commands and `\begin{env}` blocks delegate to [`crate::addons`],
//!    preserving feature-gated matrix/align/cases/symbols support and hints.

use crate::addons;
use crate::error::{AddonHint, ErrorCode, ParseError};
use crate::ir::MathNode;
#[cfg(feature = "alloc")]
use alloc::{boxed::Box, vec::Vec};

pub fn parse_math<'a>(input: &'a str) -> Result<MathNode<'a>, ParseError> {
    let mut parser = MathParser::new(input.as_bytes(), input);
    let nodes = parser.parse_sequence(SeqStop::Eof)?;
    Ok(collapse(nodes))
}

/// Collapse a node list: a single node stays bare, otherwise wrap in a `Row`.
fn collapse(mut nodes: Vec<MathNode<'_>>) -> MathNode<'_> {
    if nodes.len() == 1 {
        nodes.pop().unwrap()
    } else {
        MathNode::Row(nodes)
    }
}

/// Where a `parse_sequence` loop should stop.
#[derive(Clone, Copy, PartialEq)]
enum SeqStop {
    /// End of input.
    Eof,
    /// A closing `}`.
    Group,
    /// A `\right` command (delimited group body).
    Right,
}

pub struct MathParser<'a> {
    pub bytes: &'a [u8],
    pub source: &'a str,
    pub pos: usize,
}

impl<'a> MathParser<'a> {
    pub fn new(bytes: &'a [u8], source: &'a str) -> Self {
        Self {
            bytes,
            source,
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    pub fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn consume_whitespace(&mut self) {
        while let Some(b) = self.peek() {
            if b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn slice(&self, start: usize, end: usize) -> &'a str {
        &self.source[start..end]
    }

    /// True when the cursor sits on the given backslash command, e.g. `\right`.
    fn at_command(&self, name: &str) -> bool {
        if self.peek() != Some(b'\\') {
            return false;
        }
        let after = self.pos + 1;
        let end = after + name.len();
        self.source.get(after..end) == Some(name)
            && self
                .bytes
                .get(end)
                .map_or(true, |b| !b.is_ascii_alphabetic())
    }

    /// Parse a flat sequence of atoms until the stop condition is met.
    /// For `Group`/`Right` the terminator is consumed by the caller.
    fn parse_sequence(&mut self, stop: SeqStop) -> Result<Vec<MathNode<'a>>, ParseError> {
        let mut nodes = Vec::new();
        loop {
            self.consume_whitespace();
            if self.is_eof() {
                break;
            }
            if stop == SeqStop::Group && self.peek() == Some(b'}') {
                break;
            }
            if stop == SeqStop::Right && self.at_command("right") {
                break;
            }
            if let Some(node) = self.parse_node()? {
                nodes.push(node);
            } else {
                break;
            }
        }
        Ok(nodes)
    }

    /// Parse a single atom plus any trailing `_`/`^` scripts.
    pub fn parse_node(&mut self) -> Result<Option<MathNode<'a>>, ParseError> {
        self.consume_whitespace();
        let Some(c) = self.peek() else {
            return Ok(None);
        };

        let atom = match c {
            b'\\' => self.parse_command()?,
            b'{' => self.parse_group()?,
            b'}' => return Ok(None),
            _ if c.is_ascii_alphabetic() => {
                let start = self.pos;
                self.advance();
                MathNode::Text(self.slice(start, self.pos))
            }
            _ if c.is_ascii_digit() => {
                let start = self.pos;
                while let Some(b) = self.peek() {
                    if b.is_ascii_digit() || b == b'.' {
                        self.advance();
                    } else {
                        break;
                    }
                }
                MathNode::Text(self.slice(start, self.pos))
            }
            _ => {
                let start = self.pos;
                self.advance_char();
                MathNode::Text(self.slice(start, self.pos))
            }
        };

        Ok(Some(self.attach_scripts(atom)?))
    }

    /// Attach postfix subscript/superscript (in either order) to `base`.
    fn attach_scripts(&mut self, base: MathNode<'a>) -> Result<MathNode<'a>, ParseError> {
        let mut node = base;
        let mut sub: Option<Box<MathNode<'a>>> = None;
        let mut sup: Option<Box<MathNode<'a>>> = None;

        loop {
            self.consume_whitespace();
            match self.peek() {
                Some(b'_') if sub.is_none() => {
                    self.advance();
                    sub = Some(Box::new(self.parse_arg_or_empty()?));
                }
                Some(b'^') if sup.is_none() => {
                    self.advance();
                    sup = Some(Box::new(self.parse_arg_or_empty()?));
                }
                _ => break,
            }
        }

        if sub.is_none() && sup.is_none() {
            return Ok(node);
        }

        // Operators and limit-style named ops carry scripts inline so the
        // renderer can stack them above/below.
        node = match node {
            MathNode::Operator { op, .. } => MathNode::Operator { op, sub, sup },
            other => {
                if let Some(sub) = sub {
                    node = MathNode::Subscript {
                        base: Box::new(other),
                        sub,
                    };
                } else {
                    node = other;
                }
                if let Some(sup) = sup {
                    node = MathNode::Superscript {
                        base: Box::new(node),
                        sup,
                    };
                }
                return Ok(node);
            }
        };
        Ok(node)
    }

    /// Parse a `{...}` argument, a single following atom, or empty.
    fn parse_arg_or_empty(&mut self) -> Result<MathNode<'a>, ParseError> {
        Ok(self.parse_single_arg()?.unwrap_or(MathNode::Text("")))
    }

    fn parse_single_arg(&mut self) -> Result<Option<MathNode<'a>>, ParseError> {
        self.consume_whitespace();
        if self.peek() == Some(b'{') {
            self.parse_group().map(Some)
        } else {
            self.parse_node()
        }
    }

    fn parse_group(&mut self) -> Result<MathNode<'a>, ParseError> {
        let start = self.pos;
        self.advance(); // skip {
        let nodes = self.parse_sequence(SeqStop::Group)?;
        if self.peek() != Some(b'}') {
            return Err(ParseError::new(ErrorCode::UnclosedGroup, start));
        }
        self.advance(); // skip }
        Ok(collapse(nodes))
    }

    fn parse_command(&mut self) -> Result<MathNode<'a>, ParseError> {
        let cmd_start_pos = self.pos;
        self.advance(); // skip '\'

        // Non-alphabetic commands: `\\`, `\,`, `\;`, `\!`, `\{`, `\|`, ...
        if let Some(b) = self.peek() {
            if !b.is_ascii_alphabetic() {
                return self.parse_symbol_command(b);
            }
        }

        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphabetic() {
                self.advance();
            } else {
                break;
            }
        }
        let cmd = self.slice(start, self.pos);

        match classify_command(cmd) {
            CmdKind::Frac => {
                let num = self.parse_arg_or_empty()?;
                let den = self.parse_arg_or_empty()?;
                Ok(MathNode::Fraction {
                    num: Box::new(num),
                    den: Box::new(den),
                })
            }
            CmdKind::Binom => {
                let top = self.parse_arg_or_empty()?;
                let bottom = self.parse_arg_or_empty()?;
                Ok(MathNode::Binom {
                    top: Box::new(top),
                    bottom: Box::new(bottom),
                })
            }
            CmdKind::Sqrt => {
                let inner = self.parse_arg_or_empty()?;
                Ok(MathNode::SquareRoot(Box::new(inner)))
            }
            // Large operators and limit-style functions both stack their
            // scripts, so they share the `Operator` node (which `attach_scripts`
            // fills in). Plain named functions keep the upright `NamedOp` node.
            CmdKind::Operator => Ok(MathNode::Operator {
                op: cmd,
                sub: None,
                sup: None,
            }),
            CmdKind::NamedOp => Ok(MathNode::NamedOp(cmd)),
            CmdKind::Accent => {
                let base = self.parse_arg_or_empty()?;
                Ok(MathNode::Accent {
                    accent: cmd,
                    base: Box::new(base),
                })
            }
            CmdKind::Style => {
                let inner = self.parse_arg_or_empty()?;
                Ok(MathNode::Styled {
                    style: cmd,
                    inner: Box::new(inner),
                })
            }
            CmdKind::Symbol => Ok(MathNode::Symbol(cmd)),
            CmdKind::Spacing(kind) => Ok(MathNode::Spacing(kind)),
            CmdKind::Left => self.parse_left_right(cmd_start_pos),
            CmdKind::Begin => self.parse_begin_environment(cmd_start_pos),
            CmdKind::Unknown => self.parse_unknown_command(cmd, cmd_start_pos),
        }
    }

    /// Handle a backslash followed by a non-letter (e.g. `\,`, `\{`, `\|`).
    fn parse_symbol_command(&mut self, b: u8) -> Result<MathNode<'a>, ParseError> {
        let start = self.pos;
        self.advance_char();
        let lit = self.slice(start, self.pos);
        Ok(match b {
            b',' => MathNode::Spacing(0),
            b':' => MathNode::Spacing(1),
            b';' => MathNode::Spacing(2),
            b'!' => MathNode::Spacing(3),
            // Escaped literals render as the bare character.
            _ => MathNode::Text(lit),
        })
    }

    /// Parse `\left<d> ... \right<d>`.
    fn parse_left_right(&mut self, start_pos: usize) -> Result<MathNode<'a>, ParseError> {
        let left = self.read_delimiter();
        let inner = collapse(self.parse_sequence(SeqStop::Right)?);
        if !self.at_command("right") {
            return Err(ParseError::new(ErrorCode::UnclosedGroup, start_pos));
        }
        self.pos += 1 + "right".len(); // skip `\right`
        let right = self.read_delimiter();
        Ok(MathNode::Delimited {
            left,
            right,
            inner: Box::new(inner),
        })
    }

    /// Read a delimiter token after `\left`/`\right`: a `\name`, an escaped
    /// `\|`/`\{`, a single char, or `.` (meaning "no delimiter").
    fn read_delimiter(&mut self) -> &'a str {
        self.consume_whitespace();
        let start = self.pos;
        match self.peek() {
            Some(b'\\') => {
                self.advance();
                if let Some(b) = self.peek() {
                    if b.is_ascii_alphabetic() {
                        while let Some(b) = self.peek() {
                            if b.is_ascii_alphabetic() {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    } else {
                        self.advance_char();
                    }
                }
                self.slice(start, self.pos)
            }
            Some(_) => {
                self.advance_char();
                self.slice(start, self.pos)
            }
            None => "",
        }
    }

    fn parse_unknown_command(
        &mut self,
        cmd: &'a str,
        cmd_start_pos: usize,
    ) -> Result<MathNode<'a>, ParseError> {
        if let Some(result) = addons::try_command(cmd, self.bytes, self.source, &mut self.pos) {
            return result;
        }
        let hint = addons::addon_hint_for_command(cmd);
        if hint != AddonHint::None {
            Err(ParseError::with_hint(
                ErrorCode::UnsupportedCommand,
                cmd_start_pos,
                hint,
            ))
        } else {
            // Graceful fallback: treat as a symbol so the renderer can map it.
            Ok(MathNode::Symbol(cmd))
        }
    }

    /// Parse `\begin{env_name}...\end{env_name}`, delegating to addon dispatch.
    fn parse_begin_environment(&mut self, begin_pos: usize) -> Result<MathNode<'a>, ParseError> {
        self.consume_whitespace();
        if self.peek() != Some(b'{') {
            return Err(ParseError::new(
                ErrorCode::UnsupportedEnvironment,
                begin_pos,
            ));
        }
        self.advance(); // skip {

        let name_start = self.pos;
        while let Some(b) = self.peek() {
            if b == b'}' {
                break;
            }
            self.advance();
        }
        let env_name = self.slice(name_start, self.pos);

        if self.peek() != Some(b'}') {
            return Err(ParseError::new(ErrorCode::UnclosedGroup, name_start));
        }
        self.advance(); // skip }

        if let Some(result) =
            addons::try_environment(env_name, self.bytes, self.source, &mut self.pos)
        {
            return result;
        }

        let hint = addons::addon_hint_for_environment(env_name);
        Err(ParseError::with_hint(
            ErrorCode::UnsupportedEnvironment,
            begin_pos,
            hint,
        ))
    }

    fn advance_char(&mut self) {
        if let Some(ch) = self.source[self.pos..].chars().next() {
            self.pos += ch.len_utf8();
        } else {
            self.advance();
        }
    }
}

/// What kind of command a `\name` is, and how to parse its arguments.
enum CmdKind {
    Frac,
    Binom,
    Sqrt,
    /// Operator whose scripts stack as limits: large operators (`\sum`, `\int`,
    /// `\prod`) and limit-style functions (`\lim`, `\max`, `\det`).
    Operator,
    /// Upright named function whose scripts trail inline (`\sin`, `\log`).
    NamedOp,
    /// Accent over one argument (`\hat`, `\vec`, `\overline`...).
    Accent,
    /// Styled span over one argument (`\mathbb`, `\mathbf`, `\text`...).
    Style,
    /// A standalone symbol (core Greek letters and relations).
    Symbol,
    /// Explicit spacing; payload is the spacing kind code.
    Spacing(u8),
    /// `\left ... \right` delimited group.
    Left,
    /// `\begin{...}` environment.
    Begin,
    /// Not recognized in core; delegate to addons / symbol fallback.
    Unknown,
}

/// Classify a backslash command name. This is the single data table that
/// defines the core math grammar — extend it to teach the parser new commands.
fn classify_command(cmd: &str) -> CmdKind {
    match cmd {
        "frac" | "dfrac" | "tfrac" => CmdKind::Frac,
        "binom" | "dbinom" | "tbinom" => CmdKind::Binom,
        "sqrt" => CmdKind::Sqrt,

        // Large operators and limit-style functions (scripts stack as limits).
        "sum" | "int" | "iint" | "iiint" | "oint" | "prod" | "coprod" | "bigcup" | "bigcap"
        | "bigoplus" | "bigotimes" | "bigvee" | "bigwedge" | "lim" | "limsup" | "liminf"
        | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "injlim" | "projlim" => CmdKind::Operator,

        // Named functions rendered upright (scripts trail inline).
        "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "sinh" | "cosh" | "tanh" | "arcsin"
        | "arccos" | "arctan" | "log" | "ln" | "lg" | "exp" | "deg" | "dim" | "hom" | "ker"
        | "arg" | "Pr" => CmdKind::NamedOp,

        // Accents.
        "hat" | "widehat" | "bar" | "vec" | "tilde" | "widetilde" | "dot" | "ddot" | "acute"
        | "grave" | "check" | "breve" | "overline" | "underline" => CmdKind::Accent,

        // Styled spans.
        "mathbb" | "mathbf" | "mathrm" | "mathcal" | "mathfrak" | "mathsf" | "mathtt"
        | "mathit" | "boldsymbol" | "text" | "operatorname" => CmdKind::Style,

        // Core symbols.
        "alpha" | "beta" | "gamma" | "theta" | "lambda" => CmdKind::Symbol,

        // Spacing words.
        "quad" => CmdKind::Spacing(4),
        "qquad" => CmdKind::Spacing(5),

        "left" => CmdKind::Left,
        "begin" => CmdKind::Begin,

        _ => CmdKind::Unknown,
    }
}
