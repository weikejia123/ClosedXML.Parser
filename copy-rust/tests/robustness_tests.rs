mod support;

use closedxml_parser::factory::AstFactoryImpl;
use closedxml_parser::parser::parse_a1;
use closedxml_parser::parser::{parse_a1_default, ParseOptions};

#[test]
fn deep_nesting_is_rejected_not_crashed() {
    let depth = 2000;
    let formula = format!("{}A1{}", "(".repeat(depth), ")".repeat(depth));
    let err = parse_a1_default(&formula).unwrap_err();
    assert!(err.message().contains("Maximum parse depth"));
}

#[test]
fn configured_depth_limit_is_honoured() {
    let options = ParseOptions {
        max_depth: 4,
        max_input_len: None,
        max_tokens: None,
        max_array_cells: None,
    };
    let err = parse_a1("((((A1))))", &(), &AstFactoryImpl, options).unwrap_err();
    assert!(err.message().contains("Maximum parse depth 4 exceeded"));
}

#[test]
fn long_flat_formula_parses() {
    let mut formula = String::from("1");
    for _ in 0..20_000 {
        formula.push_str("+1");
    }
    let node = parse_a1_default(&formula).unwrap();
    assert_eq!("binary", node.type_name());
}

#[test]
fn input_length_limit_is_honoured() {
    let options = ParseOptions {
        max_depth: 256,
        max_input_len: Some(4),
        max_tokens: None,
        max_array_cells: None,
    };
    let err = parse_a1("SUM(1,2)", &(), &AstFactoryImpl, options).unwrap_err();
    assert!(err.message().contains("exceeds the configured maximum"));
}

#[test]
fn random_inputs_do_not_panic() {
    let alphabet: Vec<char> = "ABCabc0123+-*/^&%<>="
        .chars()
        .chain([
            '(',
            ')',
            '{',
            '}',
            ',',
            ';',
            ':',
            '!',
            '#',
            '@',
            ' ',
            '\'',
            '"',
            '[',
            ']',
            '.',
            '?',
            '\\',
            '\u{05D0}',
            '\u{1F600}',
        ])
        .collect();
    let mut state: u64 = 0x1234_5678_9ABC_DEF0;
    for _ in 0..5_000 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let len = (state % 80) as usize;
        let mut formula = String::with_capacity(len);
        for _ in 0..len {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            formula.push(alphabet[(state % alphabet.len() as u64) as usize]);
        }
        // Must return Ok or Err; a panic would fail the test.
        let _ = parse_a1_default(&formula);
    }
}

#[test]
fn extreme_references_are_validated() {
    assert!(parse_a1_default("XFD1048576").is_ok());
    assert!(parse_a1_default("$1048576:$1").is_ok());
    // These are lexed as defined names by the A1 lexer, not as invalid cells.
    assert!(parse_a1_default("XFE1048577").is_ok());
    assert!(parse_a1_default("A0").is_ok());
    assert!(closedxml_parser::token_parser::ReferenceParser::parse_a1("XFE1048577").is_err());
    assert!(closedxml_parser::token_parser::ReferenceParser::parse_a1("A0").is_err());
}

#[test]
fn unicode_text_and_names_survive() {
    assert!(parse_a1_default("\"😀 and \u{05E9}\u{05DC}\u{05D5}\u{05DD}\"").is_ok());
    assert!(parse_a1_default("\u{05E9}\u{05DC}\u{05D5}\u{05DD}").is_ok());
    assert!(parse_a1_default("'😀 Sheet'!A1").is_ok());
}
