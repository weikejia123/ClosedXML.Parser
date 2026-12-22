use std::fmt;

/// Stable machine-readable error classification.
///
/// The codes are part of the public contract: they never change meaning and
/// new codes are added, never renamed.  Human-readable messages remain for
/// diagnostics and are intentionally not part of the stable contract (they may
/// change when upstream-compatible wording is refined).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    /// Generic parse error without a more specific classification.
    ParseError,
    /// The input formula is empty or only whitespace.
    EmptyFormula,
    /// The formula exceeded `ParseOptions::max_input_len`.
    InputTooLong,
    /// The token stream exceeded `ParseOptions::max_tokens`.
    TokenLimitExceeded,
    /// The lexer could not determine a token.
    LexicalError,
    /// A token appeared where the grammar did not allow it.
    UnexpectedToken,
    /// The whole input was not consumed by the parser.
    TrailingInput,
    /// A reference payload is malformed.
    InvalidReference,
    /// A reference coordinate is outside the Excel worksheet bounds.
    ReferenceOutOfRange,
    /// A transformation produced a reference with an empty sheet name.
    EmptySheetName,
    /// An array constant is malformed or exceeds configured limits.
    InvalidArray,
    /// Recursion/nesting exceeded the configured safety limit.
    NestingTooDeep,
    /// A JSON document or AST JSON payload is invalid.
    JsonError,
    /// A conversion failed (e.g. a relative R1C1 coordinate is out of range).
    ConversionError,
    /// A numeric literal is malformed.
    InvalidNumber,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::ParseError => "parse_error",
            ErrorCode::EmptyFormula => "empty_formula",
            ErrorCode::InputTooLong => "input_too_long",
            ErrorCode::TokenLimitExceeded => "token_limit_exceeded",
            ErrorCode::LexicalError => "lexical_error",
            ErrorCode::UnexpectedToken => "unexpected_token",
            ErrorCode::TrailingInput => "trailing_input",
            ErrorCode::InvalidReference => "invalid_reference",
            ErrorCode::ReferenceOutOfRange => "reference_out_of_range",
            ErrorCode::EmptySheetName => "empty_sheet_name",
            ErrorCode::InvalidArray => "invalid_array",
            ErrorCode::NestingTooDeep => "nesting_too_deep",
            ErrorCode::JsonError => "json_error",
            ErrorCode::ConversionError => "conversion_error",
            ErrorCode::InvalidNumber => "invalid_number",
        }
    }
}

/// Error raised by the formula parser and lexer.
///
/// Messages follow the upstream C# parser where practical, because the
/// migrated regression tests assert substrings of those messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    message: String,
    position: Option<usize>,
    code: ErrorCode,
}

impl ParseError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            position: None,
            code: ErrorCode::ParseError,
        }
    }

    pub fn at(message: impl Into<String>, position: usize) -> Self {
        Self {
            message: message.into(),
            position: Some(position),
            code: ErrorCode::ParseError,
        }
    }

    pub fn with_code(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            position: None,
            code,
        }
    }

    pub fn at_with_code(code: ErrorCode, message: impl Into<String>, position: usize) -> Self {
        Self {
            message: message.into(),
            position: Some(position),
            code,
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn position(&self) -> Option<usize> {
        self.position
    }

    pub fn code(&self) -> ErrorCode {
        self.code
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

/// Error raised by reference constructors and conversions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceError {
    message: String,
    code: ErrorCode,
}

impl ReferenceError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code: ErrorCode::InvalidReference,
        }
    }

    pub fn with_code(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            code,
        }
    }

    pub fn code(&self) -> ErrorCode {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ReferenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ReferenceError {}

impl From<ReferenceError> for ParseError {
    fn from(value: ReferenceError) -> Self {
        let position = None;
        ParseError {
            message: value.message,
            position,
            code: value.code,
        }
    }
}
