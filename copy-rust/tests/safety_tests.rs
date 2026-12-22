mod support;

use closedxml_parser::ast::{AstNode, NodeKind, SymbolRange};
use closedxml_parser::factory::AstFactoryImpl;
use closedxml_parser::json::{
    ast_to_json, encode_json, parse_json, parse_json_with_limit, JsonValue,
};
use closedxml_parser::parser::{parse_a1, parse_a1_default, ParseOptions};

#[test]
fn token_limit_is_enforced() {
    let options = ParseOptions {
        max_depth: 128,
        max_input_len: None,
        max_tokens: Some(3),
        max_array_cells: None,
    };
    let error = parse_a1("1+2+3+4", &(), &AstFactoryImpl, options).unwrap_err();
    assert_eq!(error.code().as_str(), "token_limit_exceeded");
}

#[test]
fn array_cell_limit_is_enforced() {
    let options = ParseOptions {
        max_depth: 128,
        max_input_len: None,
        max_tokens: None,
        max_array_cells: Some(3),
    };
    let error = parse_a1("{1,2;3,4}", &(), &AstFactoryImpl, options).unwrap_err();
    assert_eq!(error.code().as_str(), "invalid_array");
}

#[test]
fn excel_safe_profile_rejects_oversized_input() {
    let options = ParseOptions::excel_safe();
    let formula = "1".repeat(9000);
    let error = parse_a1(&formula, &(), &AstFactoryImpl, options).unwrap_err();
    assert_eq!(error.code().as_str(), "input_too_long");
}

#[test]
fn excel_safe_is_a_resource_policy_not_a_legality_oracle() {
    // The parser can accept these as names/lexical forms; excel_safe must not
    // pretend to be a complete Excel reference validator.
    let options = ParseOptions::excel_safe();
    assert!(parse_a1("A0", &(), &AstFactoryImpl, options).is_ok());
    assert!(parse_a1("XFE1048577", &(), &AstFactoryImpl, options).is_ok());
    assert_eq!(ParseOptions::resource_safe(), ParseOptions::excel_safe());
}

#[test]
fn depth_error_has_stable_code() {
    let formula = format!("{}A1{}", "(".repeat(500), ")".repeat(500));
    let error = parse_a1_default(&formula).unwrap_err();
    assert_eq!(error.code().as_str(), "nesting_too_deep");
}

#[test]
fn deep_ast_json_serialization_does_not_overflow() {
    let mut formula = String::from("1");
    for _ in 0..5_000 {
        formula.push_str("+1");
    }
    let node = parse_a1_default(&formula).unwrap();
    let json = ast_to_json(&node);
    let compact = encode_json(&json, false);
    assert!(compact.starts_with('{'));
    assert!(compact.len() > 100_000);

    let pretty = encode_json(&json, true);
    // Pretty output must stay bounded: indentation has a hard cap, so this is
    // O(depth), not O(depth^2).
    assert!(pretty.len() < compact.len() * 10);
}

#[test]
fn deep_ast_clone_and_equality_do_not_overflow() {
    let mut formula = String::from("1");
    for _ in 0..20_000 {
        formula.push_str("+1");
    }
    let node = parse_a1_default(&formula).unwrap();
    let cloned = node.clone();
    assert_eq!(node, cloned);
    assert_eq!(node.range, cloned.range);
    assert!(node == cloned);
}

#[test]
fn deep_json_value_drop_does_not_overflow() {
    let mut value = JsonValue::Null;
    for _ in 0..20_000 {
        value = JsonValue::Array(vec![value]);
    }
    drop(value);
}

#[test]
fn json_depth_limit_rejects_hostile_nesting() {
    let input = "[".repeat(2_000);
    let error = parse_json_with_limit(&input, 64).unwrap_err();
    assert!(error.contains("Maximum JSON nesting depth"));
    assert!(parse_json(&input).is_err());
}

#[test]
fn malformed_array_display_is_panic_free() {
    let node = AstNode::new(
        SymbolRange::new(0, 0),
        NodeKind::Array {
            rows: 2,
            columns: 2,
            elements: Vec::new(),
        },
    );
    // Public factories can construct inconsistent arrays; display must not
    // panic even though JSON deserialization rejects them.
    let _ = node.display(closedxml_parser::reference::ReferenceStyle::A1);
}

#[test]
fn random_json_strings_do_not_panic() {
    let alphabet: Vec<char> = "{}[]\",:0123456789-+.eEtruefalsn\\ \t\n".chars().collect();
    let mut state: u64 = 0xDEAD_BEEF_1234_5678;
    for _ in 0..2_000 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let len = (state % 60) as usize;
        let mut input = String::with_capacity(len);
        for _ in 0..len {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            input.push(alphabet[(state % alphabet.len() as u64) as usize]);
        }
        let _ = parse_json(&input);
    }
}

#[test]
fn large_formula_chain_parses_and_displays() {
    let mut formula = String::from("1");
    for _ in 0..20_000 {
        formula.push_str("+1");
    }
    let node = parse_a1_default(&formula).unwrap();
    assert_eq!(node.type_name(), "binary");
    assert_eq!(
        node.display(closedxml_parser::reference::ReferenceStyle::A1),
        "+"
    );
}
