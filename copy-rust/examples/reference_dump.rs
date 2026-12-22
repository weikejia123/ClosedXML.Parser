//! Development-only reference dump used by tools/reference_compare.py.
//!
//! It emits the same compact JSONL shape as tools/csharp-reference/Program.cs,
//! so the upstream C# parser and the Rust parser can be compared line by line.

use std::io::{self, BufRead, Write};

use closedxml_parser::ast::AstNode;
use closedxml_parser::json::{encode_json, parse_json, JsonValue};
use closedxml_parser::parser::{parse_a1_default, parse_r1c1_default};
use closedxml_parser::reference::ReferenceStyle;
use closedxml_parser::FormulaConverter;

fn main() {
    let mut mode = "compact".to_string();
    let mut a1 = true;
    let mut convert_to = String::new();
    let mut row = 1i32;
    let mut col = 1i32;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--tokens" => mode = "tokens".to_string(),
            "--compact" => mode = "compact".to_string(),
            "--convert" => {
                mode = "convert".to_string();
                i += 1;
                if i < args.len() {
                    convert_to = args[i].clone();
                }
            }
            "--mode" => {
                i += 1;
                if i < args.len() {
                    a1 = args[i].eq_ignore_ascii_case("a1");
                }
            }
            "--row" => {
                i += 1;
                if i < args.len() {
                    row = args[i].parse().unwrap_or(1);
                }
            }
            "--col" => {
                i += 1;
                if i < args.len() {
                    col = args[i].parse().unwrap_or(1);
                }
            }
            _ => {}
        }
        i += 1;
    }

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        let mut formula = line.trim().to_string();
        if formula.starts_with('{') {
            if let Ok(value) = parse_json(&formula) {
                if let Some(f) = value.get("formula").and_then(|v| v.as_str()) {
                    formula = f.to_string();
                }
            }
        }

        let mut fields: Vec<(&str, JsonValue)> = vec![
            ("formula", JsonValue::String(formula.clone())),
            (
                "mode",
                JsonValue::String(if a1 { "a1" } else { "r1c1" }.to_string()),
            ),
        ];

        match mode.as_str() {
            "tokens" => {
                let tokens = if a1 {
                    closedxml_parser::tokenize_a1(&formula)
                } else {
                    closedxml_parser::tokenize_r1c1(&formula)
                };
                let arr = tokens
                    .iter()
                    .map(|t| {
                        JsonValue::object(vec![
                            ("symbol", JsonValue::Number(t.symbol as f64)),
                            ("start", JsonValue::Number(t.start as f64)),
                            ("length", JsonValue::Number(t.len as f64)),
                        ])
                    })
                    .collect();
                fields.push(("tokens", JsonValue::Array(arr)));
            }
            "convert" => {
                let result = if convert_to == "to-a1" {
                    FormulaConverter::to_a1(&formula, row, col)
                } else {
                    FormulaConverter::to_r1c1(&formula, row, col)
                };
                match result {
                    Ok(text) => {
                        fields.push(("ok", JsonValue::Bool(true)));
                        fields.push(("result", JsonValue::String(text)));
                    }
                    Err(e) => {
                        fields.push(("ok", JsonValue::Bool(false)));
                        fields.push(("error", JsonValue::String(e.message().to_string())));
                    }
                }
            }
            _ => {
                let style = if a1 {
                    ReferenceStyle::A1
                } else {
                    ReferenceStyle::R1C1
                };
                let node = if a1 {
                    parse_a1_default(&formula)
                } else {
                    parse_r1c1_default(&formula)
                };
                match node {
                    Ok(node) => {
                        fields.push(("ok", JsonValue::Bool(true)));
                        fields.push(("display", JsonValue::String(node.display(style))));
                        fields.push(("tree", JsonValue::String(compact(&node, style))));
                    }
                    Err(e) => {
                        fields.push(("ok", JsonValue::Bool(false)));
                        fields.push(("error", JsonValue::String(e.message().to_string())));
                    }
                }
            }
        }

        writeln!(
            out,
            "{}",
            encode_json(
                &JsonValue::Object(
                    fields
                        .into_iter()
                        .map(|(k, v)| (k.to_string(), v))
                        .collect()
                ),
                false
            )
        )
        .unwrap();
    }
}

fn compact(node: &AstNode, style: ReferenceStyle) -> String {
    let children: Vec<String> = node
        .children()
        .iter()
        .map(|child| compact(child, style))
        .collect();
    if children.is_empty() {
        format!("{}[{}]", node.type_name(), node.display(style))
    } else {
        format!(
            "{}[{}]{{{}}}",
            node.type_name(),
            node.display(style),
            children.join(",")
        )
    }
}
