//! Rolex DFA lexer.
//!
//! This is a direct port of `RolexLexer.GetTokens` from the upstream C# code.
//! The lexer walks UTF-8 code points; the upstream code walks UTF-16 code
//! units and combines surrogate pairs.  Rust strings cannot contain lone
//! surrogates, so that unreachable upstream branch has no Rust equivalent.

use crate::dfa::{DfaTable, A1_DFA, R1C1_DFA};
use crate::token::{Token, EOF_SYMBOL_ID, ERROR_SYMBOL_ID};

/// Tokenize a formula using A1 reference semantics.
pub fn tokenize_a1(formula: &str) -> Vec<Token> {
    tokenize(formula, &A1_DFA)
}

/// Tokenize a formula using R1C1 reference semantics.
pub fn tokenize_r1c1(formula: &str) -> Vec<Token> {
    tokenize(formula, &R1C1_DFA)
}

/// Tokenize a formula with an explicit DFA table.
pub fn tokenize(formula: &str, dfa: &DfaTable) -> Vec<Token> {
    let mut tokens = Vec::with_capacity(formula.len() / 2 + 1);
    let mut i = 0usize;
    while i < formula.len() {
        let (symbol, length) = get_token(formula, i, dfa);
        tokens.push(Token::new(symbol, i, length));
        if symbol < 0 {
            return tokens;
        }
        debug_assert!(length > 0);
        i += length;
    }
    tokens.push(Token::eof(formula.len()));
    tokens
}

/// Find one token beginning at `start`.  Returns `(symbol_id, length)`.
///
/// Symbol ids from the DFA are ANTLR ids minus one, so the upstream code adds
/// one before returning.  The error id is returned as-is.
pub fn get_token(formula: &str, start: usize, dfa: &DfaTable) -> (i32, usize) {
    let mut state = 0usize;
    let mut best_symbol = ERROR_SYMBOL_ID;
    let mut best_end = 0usize;
    let mut idx = start;

    while idx < formula.len() {
        let ch = formula[idx..].chars().next().expect("valid UTF-8 boundary");
        let cp = ch as u32;
        idx += ch.len_utf8();

        match dfa.next_state(state, cp) {
            None => {
                if best_symbol < 0 {
                    return (ERROR_SYMBOL_ID, 0);
                }
                return (best_symbol + 1, best_end - start);
            }
            Some(next) => {
                state = next;
                let accept = dfa.accept(state);
                if accept != -1 {
                    best_symbol = accept as i32;
                    best_end = idx;
                }
            }
        }
    }

    if best_symbol >= 0 {
        return (best_symbol + 1, best_end - start);
    }
    (ERROR_SYMBOL_ID, 0)
}

/// Tokenize after trimming trailing whitespace, matching the upstream parser
/// constructor (spaces at the end must not become an intersection operator).
pub fn tokenize_parser_input(formula: &str, a1: bool) -> Vec<Token> {
    let trimmed = formula.trim_end();
    if a1 {
        tokenize_a1(trimmed)
    } else {
        tokenize_r1c1(trimmed)
    }
}

/// Number of tokens produced for a formula (including EOF).
pub fn token_count(formula: &str, a1: bool) -> usize {
    tokenize_parser_input(formula, a1).len()
}

// EOF is referenced by generated tests and users; keep it visible here too.
pub const _EOF: i32 = EOF_SYMBOL_ID;
