mod support;

use closedxml_parser::contract::{
    ast_document_json, document_to_ast, json_to_ast, json_to_ast_with_limit, CONTRACT_VERSION,
};
use closedxml_parser::json::{ast_to_json, encode_json, parse_json};
use closedxml_parser::parser::parse_a1_default;
use closedxml_parser::position::PositionMapper;
use closedxml_parser::pratt::parse_formula_a1_default;
use closedxml_parser::reference::ReferenceStyle;

#[test]
fn ast_json_round_trips_for_supported_node_types() {
    let formulas = [
        "A1",
        "$A$1:$B$2",
        "Sheet1!$A$1",
        "[2]Sheet1!A1",
        "'My Sheet'!A1",
        "First:Last!A1",
        "[2]First:Last!A1",
        "SUM(A1,2,TRUE,\"x\")",
        "{1,2;3,4}",
        "Table1[#Data]",
        "MyName",
        "Sheet1!MyName",
        "1+2*3",
        "-A1",
        "A1%",
        "A1^2",
        "A1:A2 B1:B2",
        "A1 B2",
    ];

    for formula in formulas {
        let node = parse_a1_default(formula).unwrap();
        let json = ast_to_json(&node);
        let restored = json_to_ast(&json).unwrap();
        assert_eq!(node, restored, "semantic round-trip failed for {}", formula);
        assert_eq!(
            node.range, restored.range,
            "range round-trip failed for {}",
            formula
        );
    }
}

#[test]
fn r1c1_ast_json_round_trips() {
    for formula in ["R1C1", "R[-1]C[2]", "Sheet1!R1C1", "R1C1:R2C2"] {
        let node = closedxml_parser::parser::parse_r1c1_default(formula).unwrap();
        let restored = json_to_ast(&ast_to_json(&node)).unwrap();
        assert_eq!(node, restored, "round-trip failed for {}", formula);
    }
}

#[test]
fn document_envelope_round_trips_and_checks_version() {
    let node = parse_a1_default("SUM(A1:B2)").unwrap();
    let document = ast_document_json(&node, "SUM(A1:B2)", ReferenceStyle::A1);
    assert_eq!(
        document.get("contractVersion").and_then(|v| v.as_str()),
        Some(CONTRACT_VERSION)
    );
    let restored = document_to_ast(&document).unwrap();
    assert_eq!(node, restored);

    let mut bad = document.clone();
    if let closedxml_parser::json::JsonValue::Object(entries) = &mut bad {
        for (key, value) in entries.iter_mut() {
            if key == "contractVersion" {
                *value = closedxml_parser::json::JsonValue::String("9.9".to_string());
            }
        }
    }
    assert!(document_to_ast(&bad).is_err());
}

#[test]
fn malformed_ast_json_is_rejected() {
    // Array dimensions that do not match its element count.
    let bad_array = parse_json(
        r#"{"type":"array","range":{"start":0,"end":3},"rows":2,"columns":2,"elements":[{"type":"number","value":1}]}"#,
    )
    .unwrap();
    let error = json_to_ast(&bad_array).unwrap_err();
    assert_eq!(error.code().as_str(), "json_error");
    assert!(error.message().contains("elements"));

    // Unknown node type.
    let bad_type = parse_json(r#"{"type":"mystery","range":{"start":0,"end":1}}"#).unwrap();
    assert!(json_to_ast(&bad_type).is_err());

    // Reversed range.
    let bad_range =
        parse_json(r#"{"type":"name","range":{"start":5,"end":2},"name":"x"}"#).unwrap();
    assert!(json_to_ast(&bad_range).is_err());
}

#[test]
fn json_to_ast_rejects_missing_fields() {
    let value = parse_json(r#"{"type":"reference","range":{"start":0,"end":2}}"#).unwrap();
    let error = json_to_ast(&value).unwrap_err();
    assert_eq!(error.code().as_str(), "json_error");
    assert!(error.message().contains("area"));
}

#[test]
fn document_requires_version_formula_and_mode() {
    let valid = ast_document_json(&parse_a1_default("A1").unwrap(), "A1", ReferenceStyle::A1);

    for missing in ["contractVersion", "formula", "mode", "ast"] {
        let mut document = valid.clone();
        if let closedxml_parser::json::JsonValue::Object(entries) = &mut document {
            entries.retain(|(key, _)| key != missing);
        }
        assert!(
            document_to_ast(&document).is_err(),
            "missing {} should be rejected",
            missing
        );
    }

    let bad_mode = parse_json(
        r#"{"contractVersion":"1.0","formula":"A1","mode":"A2","ast":{"type":"name","range":{"start":0,"end":2},"name":"A1"}}"#,
    )
    .unwrap();
    assert!(document_to_ast(&bad_mode).is_err());

    let empty_formula = parse_json(
        r#"{"contractVersion":"1.0","formula":"","mode":"A1","ast":{"type":"name","range":{"start":0,"end":0},"name":"x"}}"#,
    )
    .unwrap();
    assert!(document_to_ast(&empty_formula).is_err());
}

#[test]
fn document_rejects_ranges_outside_formula_or_non_boundaries() {
    let outside = parse_json(
        r#"{"contractVersion":"1.0","formula":"A1","mode":"A1","ast":{"type":"name","range":{"start":0,"end":3},"name":"x"}}"#,
    )
    .unwrap();
    assert!(document_to_ast(&outside).is_err());

    let not_boundary = parse_json(
        r#"{"contractVersion":"1.0","formula":"😀","mode":"A1","ast":{"type":"name","range":{"start":2,"end":4},"name":"x"}}"#,
    )
    .unwrap();
    assert!(document_to_ast(&not_boundary).is_err());
}

#[test]
fn ast_json_depth_limit_rejects_deep_programmatic_value() {
    fn leaf() -> closedxml_parser::json::JsonValue {
        closedxml_parser::json::JsonValue::object(vec![
            (
                "type",
                closedxml_parser::json::JsonValue::String("value".into()),
            ),
            (
                "range",
                closedxml_parser::json::JsonValue::object(vec![
                    ("start", closedxml_parser::json::JsonValue::Number(0.0)),
                    ("end", closedxml_parser::json::JsonValue::Number(1.0)),
                ]),
            ),
            (
                "valueType",
                closedxml_parser::json::JsonValue::String("number".into()),
            ),
            ("value", closedxml_parser::json::JsonValue::Number(1.0)),
        ])
    }

    let mut value = leaf();
    for _ in 0..600 {
        value = closedxml_parser::json::JsonValue::object(vec![
            (
                "type",
                closedxml_parser::json::JsonValue::String("binary".into()),
            ),
            (
                "range",
                closedxml_parser::json::JsonValue::object(vec![
                    ("start", closedxml_parser::json::JsonValue::Number(0.0)),
                    ("end", closedxml_parser::json::JsonValue::Number(1.0)),
                ]),
            ),
            (
                "operator",
                closedxml_parser::json::JsonValue::String("add".into()),
            ),
            ("left", value),
            ("right", leaf()),
        ]);
    }

    let error = json_to_ast(&value).unwrap_err();
    assert_eq!(error.code().as_str(), "nesting_too_deep");
    assert!(json_to_ast_with_limit(&value, 2).is_err());

    // The iterative deserializer can handle a raised limit without stack overflow.
    let deep = json_to_ast_with_limit(&value, 600).unwrap();
    assert_eq!(deep.type_name(), "binary");
}

#[test]
fn position_mapper_distinguishes_utf8_and_utf16() {
    let mapper = PositionMapper::new("😀+A1");
    assert_eq!(mapper.utf16_len(), 5);
    assert_eq!(mapper.to_utf16(4), Some(2));
    assert_eq!(mapper.to_utf16(2), None);
    assert_eq!(mapper.to_byte(2), Some(4));
    assert_eq!(mapper.to_byte(1), None);

    let position = mapper.position(4).unwrap();
    assert_eq!(position.byte, 4);
    assert_eq!(position.utf16, 2);
    assert_eq!(position.line, 1);
    assert_eq!(position.column_utf16, 2);
    assert_eq!(position.column_bytes, 4);
    assert_eq!(mapper.range_to_utf16(4, 6), Some((2, 4)));
}

#[test]
fn position_mapper_handles_lines() {
    let mapper = PositionMapper::new("A1\n😀");
    let position = mapper.position(3).unwrap();
    assert_eq!(position.line, 2);
    assert_eq!(position.column_utf16, 0);
    assert_eq!(position.column_bytes, 0);
    assert!(mapper.position(5).is_none());
    assert_eq!(mapper.position(7).unwrap().column_utf16, 2);
    assert_eq!(mapper.to_byte(3), Some(3));
}

#[test]
fn pratt_and_recursive_descent_agree_on_supported_subset() {
    let formulas = [
        "A1",
        "A1:B2",
        "$A$1:$B$2",
        "Sheet1!A1",
        "First:Last!A1",
        "1+2*3",
        "2^3^2",
        "A1+A2*B2",
        "TRUE",
        "FALSE",
        "A1/A2",
    ];
    for formula in formulas {
        let rd = parse_a1_default(formula).unwrap();
        let pratt = parse_formula_a1_default(formula).unwrap();
        assert_eq!(rd, pratt, "parsers disagree for {}", formula);
    }
}

#[test]
fn pratt_rejects_trailing_input_and_depth_overflow() {
    assert!(parse_formula_a1_default("A1)").is_err());
    assert!(parse_formula_a1_default("A1 A2").is_err());

    use closedxml_parser::factory::AstFactoryImpl;
    use closedxml_parser::pratt::PrattParser;
    let factory = AstFactoryImpl;
    let mut parser = PrattParser::with_max_depth("((((A1))))", &factory, 2);
    let error = parser.parse_formula(&()).unwrap_err();
    assert_eq!(error.code().as_str(), "nesting_too_deep");
}

#[test]
fn pratt_is_documented_as_a_subset_not_a_production_default() {
    // The Pratt implementation does not support functions/arrays; the
    // recursive-descent parser is the production default.  Keeping the Pratt
    // parser as an independent cross-check is useful only if this boundary is
    // explicit and tested.
    assert!(parse_a1_default("SUM(A1)").is_ok());
    assert!(parse_formula_a1_default("SUM(A1)").is_err());
}

#[test]
fn encoded_json_is_stable_and_parseable() {
    let node = parse_a1_default("Sheet1!$A$1:$B$2").unwrap();
    let text = encode_json(&ast_to_json(&node), false);
    let parsed = parse_json(&text).unwrap();
    assert_eq!(parsed, ast_to_json(&node));
}
