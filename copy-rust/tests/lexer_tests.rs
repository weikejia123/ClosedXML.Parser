mod support;

use closedxml_parser::lexer::{tokenize_a1, tokenize_r1c1};
use closedxml_parser::token::{
    A1_CELL, A1_SPAN_REFERENCE, BANG_REFERENCE, BOOK_PREFIX, CELL_FUNCTION_LIST, CLOSE_BRACE,
    COLON, COMMA, EOF_SYMBOL_ID, INTRA_TABLE_REFERENCE, LOGICAL_CONSTANT, NAME, NONREF_ERRORS,
    NUMERICAL_CONSTANT, REF_CONSTANT, REF_FUNCTION_LIST, SHEET_RANGE_PREFIX, SINGLE_SHEET_PREFIX,
    STRING_CONSTANT, USER_DEFINED_FUNCTION_NAME,
};

fn symbols(tokens: &[closedxml_parser::token::Token]) -> Vec<i32> {
    tokens.iter().map(|t| t.symbol).collect()
}

fn assert_symbols(formula: &str, expected: &[i32], a1: bool) {
    let tokens = if a1 {
        tokenize_a1(formula)
    } else {
        tokenize_r1c1(formula)
    };
    assert_eq!(expected, symbols(&tokens).as_slice(), "formula {}", formula);
}

#[test]
fn a1_cells_and_spans() {
    assert_symbols("A1", &[A1_CELL, EOF_SYMBOL_ID], true);
    assert_symbols("$B$3", &[A1_CELL, EOF_SYMBOL_ID], true);
    assert_symbols("XFD1048576", &[A1_CELL, EOF_SYMBOL_ID], true);
    assert_symbols("A:B", &[A1_SPAN_REFERENCE, EOF_SYMBOL_ID], true);
    assert_symbols("1:7", &[A1_SPAN_REFERENCE, EOF_SYMBOL_ID], true);
    assert_symbols("$C:$F", &[A1_SPAN_REFERENCE, EOF_SYMBOL_ID], true);
    assert_symbols("A5:B6C7", &[A1_CELL, COLON, NAME, EOF_SYMBOL_ID], true);
}

#[test]
fn functions_and_names() {
    assert_symbols("SUM(", &[USER_DEFINED_FUNCTION_NAME, EOF_SYMBOL_ID], true);
    assert_symbols("IF(", &[REF_FUNCTION_LIST, EOF_SYMBOL_ID], true);
    assert_symbols("B$3(", &[CELL_FUNCTION_LIST, EOF_SYMBOL_ID], true);
    assert_symbols("A", &[NAME, EOF_SYMBOL_ID], true);
    assert_symbols("_xlfn.ACOT", &[NAME, EOF_SYMBOL_ID], true);
}

#[test]
fn constants() {
    assert_symbols("#REF!", &[REF_CONSTANT, EOF_SYMBOL_ID], true);
    assert_symbols("#DIV/0!", &[NONREF_ERRORS, EOF_SYMBOL_ID], true);
    assert_symbols("TRUE", &[LOGICAL_CONSTANT, EOF_SYMBOL_ID], true);
    assert_symbols("1.5e2", &[NUMERICAL_CONSTANT, EOF_SYMBOL_ID], true);
    assert_symbols(
        "\"Tom \"\"Ben\"\"\"",
        &[STRING_CONSTANT, EOF_SYMBOL_ID],
        true,
    );
    assert_symbols("{\"\"}", &[23, STRING_CONSTANT, 24, EOF_SYMBOL_ID], true);
}

#[test]
fn sheet_and_book_prefixes() {
    assert_symbols(
        "Sheet!A1",
        &[SINGLE_SHEET_PREFIX, A1_CELL, EOF_SYMBOL_ID],
        true,
    );
    assert_symbols(
        "[2]First:Second!B3",
        &[SHEET_RANGE_PREFIX, A1_CELL, EOF_SYMBOL_ID],
        true,
    );
    assert_symbols("[2]!Func", &[BOOK_PREFIX, NAME, EOF_SYMBOL_ID], true);
    assert_symbols("!A1", &[BANG_REFERENCE, EOF_SYMBOL_ID], true);
    assert_symbols("[Column]", &[INTRA_TABLE_REFERENCE, EOF_SYMBOL_ID], true);
}

#[test]
fn operators() {
    assert_symbols(
        "A1 B2",
        &[A1_CELL, 26, A1_CELL, EOF_SYMBOL_ID], // SPACE
        true,
    );
    assert_symbols("A1,B2", &[A1_CELL, COMMA, A1_CELL, EOF_SYMBOL_ID], true);
    assert_symbols("A1:B2", &[A1_CELL, COLON, A1_CELL, EOF_SYMBOL_ID], true);
    assert_symbols(
        "SUM(1,2)",
        &[
            USER_DEFINED_FUNCTION_NAME,
            4,
            COMMA,
            4,
            CLOSE_BRACE,
            EOF_SYMBOL_ID,
        ],
        true,
    );
}

#[test]
fn r1c1_tokens() {
    assert_symbols("r1c1", &[A1_CELL, EOF_SYMBOL_ID], false);
    assert_symbols("R[2]C[1]", &[A1_CELL, EOF_SYMBOL_ID], false);
    assert_symbols("R[-1]C[-2]", &[A1_CELL, EOF_SYMBOL_ID], false);
    assert_symbols("RC", &[A1_CELL, EOF_SYMBOL_ID], false);
    assert_symbols("C75", &[A1_SPAN_REFERENCE, EOF_SYMBOL_ID], false);
    assert_symbols("R75", &[A1_SPAN_REFERENCE, EOF_SYMBOL_ID], false);
    assert_symbols(
        "C:R",
        &[A1_SPAN_REFERENCE, COLON, A1_SPAN_REFERENCE, EOF_SYMBOL_ID],
        false,
    );
}

#[test]
fn r1c1_out_of_bounds_relative_is_split() {
    assert_symbols(
        "R[1048576]C1",
        &[
            A1_SPAN_REFERENCE,
            INTRA_TABLE_REFERENCE,
            A1_SPAN_REFERENCE,
            EOF_SYMBOL_ID,
        ],
        false,
    );
    assert_symbols(
        "R1C[16384]",
        &[A1_CELL, INTRA_TABLE_REFERENCE, EOF_SYMBOL_ID],
        false,
    );
}

#[test]
fn astral_code_points_in_strings() {
    assert_symbols("\"\u{1F600}\"", &[STRING_CONSTANT, EOF_SYMBOL_ID], false);
}

#[test]
fn lexer_error_token() {
    let tokens = tokenize_a1("\"unterminated");
    assert_eq!(-2, tokens[0].symbol);
    assert_eq!(1, tokens.len());
}

#[test]
fn trailing_whitespace_is_trimmed_by_parser_input() {
    let tokens = closedxml_parser::lexer::tokenize_parser_input("A1   ", true);
    assert_eq!(vec![A1_CELL, EOF_SYMBOL_ID], symbols(&tokens));
}
