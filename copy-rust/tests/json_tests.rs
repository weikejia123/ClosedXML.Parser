mod support;

use closedxml_parser::json::{ast_to_json, encode_json, parse_json, JsonValue};
use support::*;

#[test]
fn json_parser_roundtrip() {
    let input = r#"{"formulas":["SUM(A1)","\"x\""],"n":1.5,"b":true,"z":null,"a":[1,2,"three"],"esc":"a\nb"}"#;
    let value = parse_json(input).unwrap();
    let encoded = encode_json(&value, false);
    let reparsed = parse_json(&encoded).unwrap();
    assert_eq!(value, reparsed);
    assert_eq!(
        Some("SUM(A1)"),
        value.get("formulas").unwrap().as_array().unwrap()[0].as_str()
    );
}

#[test]
fn json_rejects_trailing_data() {
    assert!(parse_json("{} x").is_err());
    assert!(parse_json("[1,2,").is_err());
    assert!(parse_json("\"unterminated").is_err());
}

#[test]
fn ast_json_contract_for_reference() {
    let node = parse("Sheet!$A$1:$B$2");
    let json = ast_to_json(&node);
    assert_eq!(Some("sheetReference"), json.get("type").unwrap().as_str());
    assert_eq!(Some("Sheet"), json.get("sheet").unwrap().as_str());
    let area = json.get("area").unwrap();
    assert_eq!(Some("A1"), area.get("style").unwrap().as_str());
    let first = area.get("first").unwrap();
    assert_eq!(
        Some("absolute"),
        first.get("row").unwrap().get("type").unwrap().as_str()
    );
    assert_eq!(
        Some("absolute"),
        first.get("column").unwrap().get("type").unwrap().as_str()
    );
}

#[test]
fn ast_json_contract_for_function_and_array() {
    let node = parse("SUM({1,2;3,4})");
    let json = ast_to_json(&node);
    assert_eq!(Some("function"), json.get("type").unwrap().as_str());
    assert_eq!(Some("SUM"), json.get("name").unwrap().as_str());
    let args = json.get("arguments").unwrap().as_array().unwrap();
    assert_eq!(1, args.len());
    assert_eq!(Some("array"), args[0].get("type").unwrap().as_str());
    assert_eq!(
        Some(2.0),
        match args[0].get("rows").unwrap() {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    );
    assert_eq!(
        Some(2.0),
        match args[0].get("columns").unwrap() {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    );
}

#[test]
fn ast_json_contract_for_structure_reference() {
    let node = parse("Table1[[#Data],[Column]]");
    let json = ast_to_json(&node);
    assert_eq!(
        Some("structureReference"),
        json.get("type").unwrap().as_str()
    );
    assert_eq!(Some("Table1"), json.get("table").unwrap().as_str());
    let area = json.get("area").unwrap();
    assert_eq!(
        Some(2.0),
        match area.get("flags").unwrap() {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    );
    let items = area.get("items").unwrap().as_array().unwrap();
    assert_eq!(1, items.len());
    assert_eq!(Some("Data"), items[0].as_str());
}

#[test]
fn ast_json_contains_source_ranges() {
    let node = parse("A1");
    let json = ast_to_json(&node);
    let range = json.get("range").unwrap();
    assert_eq!(
        Some(0.0),
        match range.get("start").unwrap() {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    );
    assert_eq!(
        Some(2.0),
        match range.get("end").unwrap() {
            JsonValue::Number(n) => Some(*n),
            _ => None,
        }
    );
}
