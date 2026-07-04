#[cfg(feature = "alloc")]
use alloc::{boxed::Box, vec::Vec};

#[derive(Debug, Clone, PartialEq)]
pub enum Node<'a> {
    Document(Vec<BlockNode<'a>>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BlockNode<'a> {
    Heading { level: u8, text: &'a str },
    Paragraph(Vec<InlineNode<'a>>),
    List(Vec<Vec<InlineNode<'a>>>),
    MathBlock(MathNode<'a>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum InlineNode<'a> {
    Text(&'a str),
    MathInline(MathNode<'a>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum MathNode<'a> {
    Text(&'a str),
    Symbol(&'a str),
    Superscript {
        base: Box<MathNode<'a>>,
        sup: Box<MathNode<'a>>,
    },
    Subscript {
        base: Box<MathNode<'a>>,
        sub: Box<MathNode<'a>>,
    },
    Fraction {
        num: Box<MathNode<'a>>,
        den: Box<MathNode<'a>>,
    },
    SquareRoot(Box<MathNode<'a>>),
    Operator {
        op: &'a str,
        sub: Option<Box<MathNode<'a>>>,
        sup: Option<Box<MathNode<'a>>>,
    },
    Row(Vec<MathNode<'a>>),

    /// Named function rendered upright, e.g. `\sin`, `\cos`, `\log`.
    /// Limit-style functions (`\lim`, `\max`, `\det`) use [`MathNode::Operator`]
    /// instead so their scripts stack above/below.
    NamedOp(&'a str),

    /// An accent over a base, e.g. `\hat{x}`, `\vec{v}`, `\overline{AB}`.
    /// `accent` is the command name (`hat`, `vec`, `bar`, `tilde`, `dot`,
    /// `overline`, `underline`).
    Accent {
        accent: &'a str,
        base: Box<MathNode<'a>>,
    },

    /// A styled span, e.g. `\mathbb{R}`, `\mathbf{x}`, `\text{if}`.
    /// `style` is the command name (`mathbb`, `mathbf`, `mathrm`, `mathcal`,
    /// `mathfrak`, `text`).
    Styled {
        style: &'a str,
        inner: Box<MathNode<'a>>,
    },

    /// A delimited group from `\left<d> ... \right<d>`.
    /// `left`/`right` hold the delimiter strings (`(`, `]`, `\|`, `.` for none).
    Delimited {
        left: &'a str,
        right: &'a str,
        inner: Box<MathNode<'a>>,
    },

    /// Binomial coefficient, `\binom{n}{k}`.
    Binom {
        top: Box<MathNode<'a>>,
        bottom: Box<MathNode<'a>>,
    },

    /// Explicit spacing command. `kind`: 0=`\,` thin, 1=`\:` med, 2=`\;` thick,
    /// 3=`\!` negative, 4=`\quad`, 5=`\qquad`.
    Spacing(u8),

    /// Matrix environment.
    /// `kind` maps to MatrixKind: 0=plain, 1=paren, 2=bracket, 3=vbar, 4=VVbar.
    #[cfg(feature = "matrix")]
    Matrix {
        kind: u8,
        rows: Vec<Vec<MathNode<'a>>>,
    },

    /// Align environment.
    #[cfg(feature = "align")]
    Align {
        rows: Vec<Vec<MathNode<'a>>>,
    },

    /// Cases environment.
    #[cfg(feature = "cases")]
    Cases {
        rows: Vec<Vec<MathNode<'a>>>,
    },
}

pub mod opcodes {
    // Document opcodes.
    pub const DOC_START: u8 = 0x01;
    pub const HEADING: u8 = 0x02;
    pub const PARAGRAPH: u8 = 0x03;
    pub const LIST: u8 = 0x04;
    pub const TEXT: u8 = 0x05;

    // Math opcodes (core).
    pub const MATH_INLINE: u8 = 0x10;
    pub const MATH_BLOCK: u8 = 0x11;
    pub const MATH_TEXT: u8 = 0x1F;
    pub const MATH_SYMBOL: u8 = 0x20;
    pub const MATH_SUPERSCRIPT: u8 = 0x21;
    pub const MATH_SUBSCRIPT: u8 = 0x22;
    pub const MATH_FRACTION: u8 = 0x23;
    pub const MATH_SQRT: u8 = 0x24;
    pub const MATH_OPERATOR: u8 = 0x25;
    pub const MATH_ROW: u8 = 0x26;
    pub const MATH_NAMED_OP: u8 = 0x27;
    pub const MATH_ACCENT: u8 = 0x28;
    pub const MATH_STYLED: u8 = 0x29;
    pub const MATH_DELIMITED: u8 = 0x2A;
    pub const MATH_BINOM: u8 = 0x2B;
    pub const MATH_SPACING: u8 = 0x2C;

    // Math opcodes (addons).
    pub const MATH_MATRIX: u8 = 0x30;
    pub const MATH_ALIGN: u8 = 0x31;
    pub const MATH_CASES: u8 = 0x32;

    // Error opcodes.
    pub const ERROR_WITH_HINT: u8 = 0xFE;
    pub const ERROR: u8 = 0xFF;
}

#[cfg(feature = "alloc")]
pub fn encode_string(s: &str, out: &mut Vec<u8>) {
    let bytes = s.as_bytes();
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

#[cfg(feature = "alloc")]
pub fn encode_math(node: &MathNode, out: &mut Vec<u8>) {
    match node {
        MathNode::Text(t) => {
            out.push(opcodes::MATH_TEXT);
            encode_string(t, out);
        }
        MathNode::Symbol(s) => {
            out.push(opcodes::MATH_SYMBOL);
            encode_string(s, out);
        }
        MathNode::Superscript { base, sup } => {
            out.push(opcodes::MATH_SUPERSCRIPT);
            encode_math(base, out);
            encode_math(sup, out);
        }
        MathNode::Subscript { base, sub } => {
            out.push(opcodes::MATH_SUBSCRIPT);
            encode_math(base, out);
            encode_math(sub, out);
        }
        MathNode::Fraction { num, den } => {
            out.push(opcodes::MATH_FRACTION);
            encode_math(num, out);
            encode_math(den, out);
        }
        MathNode::SquareRoot(inner) => {
            out.push(opcodes::MATH_SQRT);
            encode_math(inner, out);
        }
        MathNode::Operator { op, sub, sup } => {
            out.push(opcodes::MATH_OPERATOR);
            encode_string(op, out);

            out.push(u8::from(sub.is_some()));
            if let Some(sub) = sub {
                encode_math(sub, out);
            }

            out.push(u8::from(sup.is_some()));
            if let Some(sup) = sup {
                encode_math(sup, out);
            }
        }
        MathNode::Row(nodes) => {
            out.push(opcodes::MATH_ROW);
            out.extend_from_slice(&(nodes.len() as u32).to_le_bytes());
            for node in nodes {
                encode_math(node, out);
            }
        }
        MathNode::NamedOp(name) => {
            out.push(opcodes::MATH_NAMED_OP);
            encode_string(name, out);
        }
        MathNode::Accent { accent, base } => {
            out.push(opcodes::MATH_ACCENT);
            encode_string(accent, out);
            encode_math(base, out);
        }
        MathNode::Styled { style, inner } => {
            out.push(opcodes::MATH_STYLED);
            encode_string(style, out);
            encode_math(inner, out);
        }
        MathNode::Delimited { left, right, inner } => {
            out.push(opcodes::MATH_DELIMITED);
            encode_string(left, out);
            encode_string(right, out);
            encode_math(inner, out);
        }
        MathNode::Binom { top, bottom } => {
            out.push(opcodes::MATH_BINOM);
            encode_math(top, out);
            encode_math(bottom, out);
        }
        MathNode::Spacing(kind) => {
            out.push(opcodes::MATH_SPACING);
            out.push(*kind);
        }
        #[cfg(feature = "matrix")]
        MathNode::Matrix { kind, rows } => {
            out.push(opcodes::MATH_MATRIX);
            out.push(*kind);
            encode_math_rows(rows, out);
        }
        #[cfg(feature = "align")]
        MathNode::Align { rows } => {
            out.push(opcodes::MATH_ALIGN);
            encode_math_rows(rows, out);
        }
        #[cfg(feature = "cases")]
        MathNode::Cases { rows } => {
            out.push(opcodes::MATH_CASES);
            encode_math_rows(rows, out);
        }
    }
}

#[cfg(all(
    feature = "alloc",
    any(feature = "matrix", feature = "align", feature = "cases")
))]
fn encode_math_rows(rows: &[Vec<MathNode<'_>>], out: &mut Vec<u8>) {
    out.extend_from_slice(&(rows.len() as u32).to_le_bytes());
    for row in rows {
        out.extend_from_slice(&(row.len() as u32).to_le_bytes());
        for cell in row {
            encode_math(cell, out);
        }
    }
}

#[cfg(feature = "alloc")]
pub fn encode_inline(node: &InlineNode, out: &mut Vec<u8>) {
    match node {
        InlineNode::Text(t) => {
            out.push(opcodes::TEXT);
            encode_string(t, out);
        }
        InlineNode::MathInline(m) => {
            out.push(opcodes::MATH_INLINE);
            encode_math(m, out);
        }
    }
}

#[cfg(feature = "alloc")]
pub fn encode_block(node: &BlockNode, out: &mut Vec<u8>) {
    match node {
        BlockNode::Heading { level, text } => {
            out.push(opcodes::HEADING);
            out.push(*level);
            encode_string(text, out);
        }
        BlockNode::Paragraph(inlines) => {
            out.push(opcodes::PARAGRAPH);
            out.extend_from_slice(&(inlines.len() as u32).to_le_bytes());
            for inline in inlines {
                encode_inline(inline, out);
            }
        }
        BlockNode::List(items) => {
            out.push(opcodes::LIST);
            out.extend_from_slice(&(items.len() as u32).to_le_bytes());
            for item in items {
                out.extend_from_slice(&(item.len() as u32).to_le_bytes());
                for inline in item {
                    encode_inline(inline, out);
                }
            }
        }
        BlockNode::MathBlock(math) => {
            out.push(opcodes::MATH_BLOCK);
            encode_math(math, out);
        }
    }
}

#[cfg(feature = "alloc")]
pub fn encode_ir(node: &Node, out: &mut Vec<u8>) {
    let Node::Document(blocks) = node;
    out.push(opcodes::DOC_START);
    out.extend_from_slice(&(blocks.len() as u32).to_le_bytes());
    for block in blocks {
        encode_block(block, out);
    }
}
