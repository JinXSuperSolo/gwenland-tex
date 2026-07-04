#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum ErrorCode {
    InvalidUtf8 = 0,
    UnclosedMathInline = 1,
    UnclosedMathBlock = 2,
    MissingDenominator = 3,
    UnclosedGroup = 4,
    UnknownCommand = 5,
    UnexpectedEof = 6,
    UnsupportedEnvironment = 7,
    UnsupportedCommand = 8,
}

/// Hint about which addon would resolve the error.
/// When the core encounters syntax it cannot handle,
/// it returns the appropriate hint so the JS layer
/// can suggest loading the right addon.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(u8)]
pub enum AddonHint {
    None = 0,
    Matrix = 1,
    Align = 2,
    Cases = 3,
    Symbols = 4,
    Macros = 5,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub code: ErrorCode,
    pub position: usize,
    pub length: Option<usize>,
    pub addon_hint: AddonHint,
}

impl ParseError {
    pub fn new(code: ErrorCode, position: usize) -> Self {
        Self {
            code,
            position,
            length: None,
            addon_hint: AddonHint::None,
        }
    }

    pub fn with_hint(code: ErrorCode, position: usize, hint: AddonHint) -> Self {
        Self {
            code,
            position,
            length: None,
            addon_hint: hint,
        }
    }
}
