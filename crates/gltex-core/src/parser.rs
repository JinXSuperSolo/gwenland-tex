use crate::error::{ErrorCode, ParseError};
use crate::ir::{BlockNode, InlineNode, Node};
use crate::math;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

pub struct Cursor<'a> {
    pub bytes: &'a [u8],
    pub source: &'a str,
    pub pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            bytes: source.as_bytes(),
            source,
            pos: 0,
        }
    }
    pub fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    pub fn peek_next(&self) -> Option<u8> {
        self.bytes.get(self.pos + 1).copied()
    }
    pub fn advance(&mut self) {
        if self.pos < self.bytes.len() {
            self.pos += 1;
        }
    }
    pub fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }
    pub fn slice(&self, start: usize, end: usize) -> &'a str {
        &self.source[start..end]
    }
    pub fn consume_whitespace_inline(&mut self) {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\r' {
                self.advance();
            } else {
                break;
            }
        }
    }
    pub fn consume_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                self.advance();
            } else {
                break;
            }
        }
    }
}

pub fn parse<'a>(input: &'a str) -> Result<Node<'a>, ParseError> {
    let mut cursor = Cursor::new(input);
    let mut blocks = Vec::new();

    while !cursor.is_eof() {
        cursor.consume_whitespace();
        if cursor.is_eof() {
            break;
        }

        blocks.push(parse_block(&mut cursor)?);
    }
    Ok(Node::Document(blocks))
}

fn parse_block<'a>(c: &mut Cursor<'a>) -> Result<BlockNode<'a>, ParseError> {
    let peek = c.peek().unwrap_or(0);
    if peek == b'#' {
        return parse_heading(c);
    }
    if peek == b'-' {
        if c.peek_next() == Some(b' ') {
            return parse_list(c);
        }
    }
    if peek == b'$' {
        if c.peek_next() == Some(b'$') {
            return parse_math_block(c);
        }
    }
    parse_paragraph(c)
}

fn parse_heading<'a>(c: &mut Cursor<'a>) -> Result<BlockNode<'a>, ParseError> {
    let mut level = 0;
    while c.peek() == Some(b'#') {
        level += 1;
        c.advance();
    }
    c.consume_whitespace_inline();
    let start = c.pos;
    while let Some(b) = c.peek() {
        if b == b'\n' {
            break;
        }
        c.advance();
    }
    let text = c.slice(start, c.pos).trim();
    Ok(BlockNode::Heading {
        level: level as u8,
        text,
    })
}

fn parse_list<'a>(c: &mut Cursor<'a>) -> Result<BlockNode<'a>, ParseError> {
    let mut items = Vec::new();
    while !c.is_eof() {
        c.consume_whitespace();
        if c.peek() == Some(b'-') && c.peek_next() == Some(b' ') {
            c.advance(); // skip '-'
            c.advance(); // skip ' '
            c.consume_whitespace_inline();
            let item_inlines = parse_inline_until_newline(c)?;
            items.push(item_inlines);
        } else {
            break;
        }
    }
    Ok(BlockNode::List(items))
}

fn parse_paragraph<'a>(c: &mut Cursor<'a>) -> Result<BlockNode<'a>, ParseError> {
    let inlines = parse_inline_until_double_newline(c)?;
    Ok(BlockNode::Paragraph(inlines))
}

fn parse_math_block<'a>(c: &mut Cursor<'a>) -> Result<BlockNode<'a>, ParseError> {
    let start_pos = c.pos;
    c.advance(); // $
    c.advance(); // $

    let mut end_pos = c.pos;
    let mut found = false;
    while c.pos + 1 < c.bytes.len() {
        if c.bytes[c.pos] == b'$' && c.bytes[c.pos + 1] == b'$' {
            end_pos = c.pos;
            found = true;
            c.advance(); // $
            c.advance(); // $
            break;
        }
        c.advance();
    }
    if !found {
        return Err(ParseError::new(ErrorCode::UnclosedMathBlock, start_pos));
    }

    let math_str = c.slice(start_pos + 2, end_pos);
    let math_node = math::parse_math(math_str)?;
    Ok(BlockNode::MathBlock(math_node))
}

fn parse_inline_until_newline<'a>(c: &mut Cursor<'a>) -> Result<Vec<InlineNode<'a>>, ParseError> {
    parse_inlines_until(c, InlineStop::Newline)
}

fn parse_inline_until_double_newline<'a>(
    c: &mut Cursor<'a>,
) -> Result<Vec<InlineNode<'a>>, ParseError> {
    parse_inlines_until(c, InlineStop::BlankLine)
}

#[derive(Clone, Copy)]
enum InlineStop {
    Newline,
    BlankLine,
}

fn parse_inlines_until<'a>(
    c: &mut Cursor<'a>,
    stop: InlineStop,
) -> Result<Vec<InlineNode<'a>>, ParseError> {
    let mut inlines = Vec::new();
    let mut start_pos = c.pos;

    while let Some(b) = c.peek() {
        if should_stop_inline(c, stop, b) {
            push_text_inline(c, &mut inlines, start_pos);
            if matches!(stop, InlineStop::Newline) {
                c.advance();
            }
            return Ok(inlines);
        }

        if b == b'$' {
            push_text_inline(c, &mut inlines, start_pos);
            let math_node = parse_math_inline(c)?;
            inlines.push(InlineNode::MathInline(math_node));
            start_pos = c.pos;
            continue;
        }

        advance_char(c);
    }

    push_text_inline(c, &mut inlines, start_pos);
    Ok(inlines)
}

fn should_stop_inline(c: &Cursor<'_>, stop: InlineStop, b: u8) -> bool {
    match stop {
        InlineStop::Newline => b == b'\n',
        InlineStop::BlankLine => b == b'\n' && c.peek_next() == Some(b'\n'),
    }
}

fn push_text_inline<'a>(c: &Cursor<'a>, inlines: &mut Vec<InlineNode<'a>>, start_pos: usize) {
    if start_pos < c.pos {
        inlines.push(InlineNode::Text(c.slice(start_pos, c.pos)));
    }
}

fn advance_char(c: &mut Cursor<'_>) {
    if let Some(ch) = c.source[c.pos..].chars().next() {
        c.pos += ch.len_utf8();
    } else {
        c.advance();
    }
}

fn parse_math_inline<'a>(c: &mut Cursor<'a>) -> Result<crate::ir::MathNode<'a>, ParseError> {
    let start_pos = c.pos;
    c.advance(); // skip $
    let mut end_pos = c.pos;
    let mut found = false;
    while c.pos < c.bytes.len() {
        if c.bytes[c.pos] == b'$' {
            end_pos = c.pos;
            found = true;
            c.advance();
            break;
        }
        c.advance();
    }
    if !found {
        return Err(ParseError::new(ErrorCode::UnclosedMathInline, start_pos));
    }
    let math_str = c.slice(start_pos + 1, end_pos);
    math::parse_math(math_str)
}
