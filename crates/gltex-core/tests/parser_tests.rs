use gltex_core::error::{AddonHint, ErrorCode};
use gltex_core::ir::*;
use gltex_core::parse;

#[test]
fn parses_heading() {
    let doc = parse("# Hello World\n").unwrap();
    let Node::Document(blocks) = doc;

    assert_eq!(blocks.len(), 1);
    match &blocks[0] {
        BlockNode::Heading { level, text } => {
            assert_eq!(*level, 1);
            assert_eq!(*text, "Hello World");
        }
        _ => panic!("Expected heading"),
    }
}

#[test]
fn parses_math_inline() {
    let doc = parse("Inline $E=mc^2$").unwrap();
    let Node::Document(blocks) = doc;

    assert_eq!(blocks.len(), 1);
    match &blocks[0] {
        BlockNode::Paragraph(inlines) => {
            assert_eq!(inlines.len(), 2);
            assert!(matches!(inlines[0], InlineNode::Text("Inline ")));
            assert!(matches!(inlines[1], InlineNode::MathInline(_)));
        }
        _ => panic!("Expected paragraph"),
    }
}

#[test]
fn parses_list_items_once() {
    let doc = parse("- one\n- two\n").unwrap();
    let Node::Document(blocks) = doc;

    assert_eq!(blocks.len(), 1);
    match &blocks[0] {
        BlockNode::List(items) => {
            assert_eq!(items.len(), 2);
            assert_eq!(items[0], vec![InlineNode::Text("one")]);
            assert_eq!(items[1], vec![InlineNode::Text("two")]);
        }
        _ => panic!("Expected list"),
    }
}

/// Helper: parse a `$...$` inline math string down to its root MathNode.
fn math(src: &str) -> MathNode<'_> {
    let doc = parse(src).unwrap();
    let Node::Document(blocks) = doc;
    match blocks.into_iter().next() {
        Some(BlockNode::Paragraph(inlines)) => match inlines.into_iter().next() {
            Some(InlineNode::MathInline(m)) => m,
            other => panic!("expected inline math, got {other:?}"),
        },
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn parses_named_function() {
    // `\sin` is an upright named op; `x` follows it in a row.
    match math(r"$\sin x$") {
        MathNode::Row(nodes) => {
            assert!(matches!(nodes[0], MathNode::NamedOp("sin")));
            assert!(matches!(nodes[1], MathNode::Text("x")));
        }
        other => panic!("expected row, got {other:?}"),
    }
}

#[test]
fn parses_lim_with_subscript() {
    // `\lim` is a limit-style op: it uses the Operator node so its subscript
    // stacks below (same machinery as `\sum`/`\int`).
    match math(r"$\lim_{x} y$") {
        MathNode::Row(nodes) => match &nodes[0] {
            MathNode::Operator { op, sub, sup } => {
                assert_eq!(*op, "lim");
                assert!(sub.is_some());
                assert!(sup.is_none());
            }
            other => panic!("expected operator, got {other:?}"),
        },
        other => panic!("expected row, got {other:?}"),
    }
}

#[test]
fn parses_accent() {
    match math(r"$\hat{x}$") {
        MathNode::Accent { accent, base } => {
            assert_eq!(accent, "hat");
            assert!(matches!(*base, MathNode::Text("x")));
        }
        other => panic!("expected accent, got {other:?}"),
    }
}

#[test]
fn parses_styled_span() {
    match math(r"$\mathbb{R}$") {
        MathNode::Styled { style, inner } => {
            assert_eq!(style, "mathbb");
            assert!(matches!(*inner, MathNode::Text("R")));
        }
        other => panic!("expected styled, got {other:?}"),
    }
}

#[test]
fn parses_binom() {
    match math(r"$\binom{n}{k}$") {
        MathNode::Binom { top, bottom } => {
            assert!(matches!(*top, MathNode::Text("n")));
            assert!(matches!(*bottom, MathNode::Text("k")));
        }
        other => panic!("expected binom, got {other:?}"),
    }
}

#[test]
fn parses_left_right_delimiters() {
    match math(r"$\left( x \right)$") {
        MathNode::Delimited { left, right, inner } => {
            assert_eq!(left, "(");
            assert_eq!(right, ")");
            assert!(matches!(*inner, MathNode::Text("x")));
        }
        other => panic!("expected delimited, got {other:?}"),
    }
}

#[test]
fn parses_spacing_commands() {
    match math(r"$a\,b$") {
        MathNode::Row(nodes) => {
            assert!(matches!(nodes[0], MathNode::Text("a")));
            assert!(matches!(nodes[1], MathNode::Spacing(0)));
            assert!(matches!(nodes[2], MathNode::Text("b")));
        }
        other => panic!("expected row, got {other:?}"),
    }
}

#[test]
fn unknown_command_falls_back_to_symbol() {
    // `\Omega` is not a core symbol; it gracefully becomes a symbol node so the
    // renderer's table can resolve it.
    assert!(matches!(math(r"$\Omega$"), MathNode::Symbol("Omega")));
}

#[cfg(not(feature = "matrix"))]
#[test]
fn suggests_matrix_addon_when_matrix_feature_is_missing() {
    let err = parse(r"$$\begin{pmatrix} a & b \end{pmatrix}$$").unwrap_err();

    assert_eq!(err.code, ErrorCode::UnsupportedEnvironment);
    assert_eq!(err.addon_hint, AddonHint::Matrix);
}

#[cfg(feature = "matrix")]
#[test]
fn parses_matrix_when_matrix_feature_is_enabled() {
    let doc = parse(r"$$\begin{pmatrix} a & b \\ c & d \end{pmatrix}$$").unwrap();
    let Node::Document(blocks) = doc;

    match &blocks[0] {
        BlockNode::MathBlock(MathNode::Matrix { kind, rows }) => {
            assert_eq!(*kind, 1);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].len(), 2);
            assert_eq!(rows[1].len(), 2);
        }
        _ => panic!("Expected matrix math block"),
    }
}
