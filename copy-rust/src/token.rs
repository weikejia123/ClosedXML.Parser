//! Token symbol ids, matching the ANTLR token ids used by the upstream
//! `FormulaLexer.tokens` file.  Symbol ids are `i32` because `-1` is EOF and
//! `-2` is the lexer error token, exactly like the C# implementation.

pub const ERROR_SYMBOL_ID: i32 = -2;
pub const EOF_SYMBOL_ID: i32 = -1;

pub const REF_CONSTANT: i32 = 1;
pub const NONREF_ERRORS: i32 = 2;
pub const LOGICAL_CONSTANT: i32 = 3;
pub const NUMERICAL_CONSTANT: i32 = 4;
pub const STRING_CONSTANT: i32 = 5;
pub const POW: i32 = 6;
pub const MULT: i32 = 7;
pub const DIV: i32 = 8;
pub const PLUS: i32 = 9;
pub const MINUS: i32 = 10;
pub const CONCAT: i32 = 11;
pub const EQUAL: i32 = 12;
pub const NOT_EQUAL: i32 = 13;
pub const LESS_OR_EQUAL_THAN: i32 = 14;
pub const LESS_THAN: i32 = 15;
pub const GREATER_OR_EQUAL_THAN: i32 = 16;
pub const GREATER_THAN: i32 = 17;
pub const PERCENT: i32 = 18;
pub const SEMICOLON: i32 = 19;
pub const COLON: i32 = 20;
pub const OPEN_BRACE: i32 = 21;
pub const CLOSE_BRACE: i32 = 22;
pub const OPEN_CURLY: i32 = 23;
pub const CLOSE_CURLY: i32 = 24;
pub const COMMA: i32 = 25;
pub const SPACE: i32 = 26;
pub const INTERSECT: i32 = 27;
pub const SPILL: i32 = 28;
pub const BOOK_PREFIX: i32 = 29;
pub const BANG_REFERENCE: i32 = 30;
pub const SHEET_RANGE_PREFIX: i32 = 31;
pub const SINGLE_SHEET_PREFIX: i32 = 32;
pub const A1_CELL: i32 = 33;
pub const A1_SPAN_REFERENCE: i32 = 34;
pub const REF_FUNCTION_LIST: i32 = 35;
pub const CELL_FUNCTION_LIST: i32 = 36;
pub const USER_DEFINED_FUNCTION_NAME: i32 = 37;
pub const NAME: i32 = 38;
pub const INTRA_TABLE_REFERENCE: i32 = 39;

/// One lexed token.  `start` and `len` are UTF-8 byte offsets/lengths in the
/// formula text ("code units" in the upstream C# implementation; Rust uses
/// UTF-8 bytes, which is the natural equivalent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub symbol: i32,
    pub start: usize,
    pub len: usize,
}

impl Token {
    pub fn new(symbol: i32, start: usize, len: usize) -> Self {
        Self { symbol, start, len }
    }

    pub fn eof(start: usize) -> Self {
        Self {
            symbol: EOF_SYMBOL_ID,
            start,
            len: 0,
        }
    }

    pub fn is_error(&self) -> bool {
        self.symbol == ERROR_SYMBOL_ID
    }
}

/// Stable name for a token symbol.  These names are used in parser error
/// messages and match the upstream `Token.GetSymbolName` output.
pub fn symbol_name(symbol: i32) -> &'static str {
    match symbol {
        REF_CONSTANT => "REF_CONSTANT",
        NONREF_ERRORS => "NONREF_ERRORS",
        LOGICAL_CONSTANT => "LOGICAL_CONSTANT",
        NUMERICAL_CONSTANT => "NUMERICAL_CONSTANT",
        STRING_CONSTANT => "STRING_CONSTANT",
        POW => "POW",
        MULT => "MULT",
        DIV => "DIV",
        PLUS => "PLUS",
        MINUS => "MINUS",
        CONCAT => "CONCAT",
        EQUAL => "EQUAL",
        NOT_EQUAL => "NOT_EQUAL",
        LESS_OR_EQUAL_THAN => "LESS_OR_EQUAL_THAN",
        LESS_THAN => "LESS_THAN",
        GREATER_OR_EQUAL_THAN => "GREATER_OR_EQUAL_THAN",
        GREATER_THAN => "GREATER_THAN",
        PERCENT => "PERCENT",
        SEMICOLON => "SEMICOLON",
        COLON => "COLON",
        OPEN_BRACE => "OPEN_BRACE",
        CLOSE_BRACE => "CLOSE_BRACE",
        OPEN_CURLY => "OPEN_CURLY",
        CLOSE_CURLY => "CLOSE_CURLY",
        COMMA => "COMMA",
        SPACE => "SPACE",
        INTERSECT => "INTERSECT",
        SPILL => "SPILL",
        BOOK_PREFIX => "BOOK_PREFIX",
        BANG_REFERENCE => "BANG_REFERENCE",
        SHEET_RANGE_PREFIX => "SHEET_RANGE_PREFIX",
        SINGLE_SHEET_PREFIX => "SINGLE_SHEET_PREFIX",
        A1_CELL => "A1_CELL",
        A1_SPAN_REFERENCE => "A1_SPAN_REFERENCE",
        REF_FUNCTION_LIST => "REF_FUNCTION_LIST",
        CELL_FUNCTION_LIST => "CELL_FUNCTION_LIST",
        USER_DEFINED_FUNCTION_NAME => "USER_DEFINED_FUNCTION_NAME",
        NAME => "NAME",
        INTRA_TABLE_REFERENCE => "INTRA_TABLE_REFERENCE",
        EOF_SYMBOL_ID => "EofSymbolId",
        ERROR_SYMBOL_ID => "ErrorSymbolId",
        _ => "UNKNOWN",
    }
}
