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
            "--semantic" => mode = "semantic".to_string(),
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
                        if mode == "semantic" {
                            fields.push(("semantic", semantic_json(&node, style)));
                        }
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

fn semantic_json(node: &AstNode, style: ReferenceStyle) -> JsonValue {
    let mut fields: Vec<(String, JsonValue)> = vec![
        (
            "type".to_string(),
            JsonValue::String(node.type_name().to_string()),
        ),
        (
            "display".to_string(),
            JsonValue::String(node.display(style)),
        ),
        (
            "children".to_string(),
            JsonValue::Array(
                node.children()
                    .iter()
                    .map(|child| semantic_json(child, style))
                    .collect(),
            ),
        ),
    ];

    match &node.kind {
        closedxml_parser::ast::NodeKind::Value(value) => {
            fields.push((
                "valueType".to_string(),
                JsonValue::String(value.text_type().to_string()),
            ));
            fields.push(("value".to_string(), scalar_json(value)));
        }
        closedxml_parser::ast::NodeKind::Array {
            rows,
            columns,
            elements,
        } => {
            fields.push(("rows".to_string(), JsonValue::Number(*rows as f64)));
            fields.push(("columns".to_string(), JsonValue::Number(*columns as f64)));
            fields.push((
                "elements".to_string(),
                JsonValue::Array(elements.iter().map(scalar_object_json).collect()),
            ));
        }
        closedxml_parser::ast::NodeKind::Reference(reference) => {
            fields.push((
                "area".to_string(),
                closedxml_parser::json::area_to_json(*reference),
            ));
        }
        closedxml_parser::ast::NodeKind::SheetReference { sheet, reference } => {
            fields.push(("sheet".to_string(), JsonValue::String(sheet.clone())));
            fields.push((
                "area".to_string(),
                closedxml_parser::json::area_to_json(*reference),
            ));
        }
        closedxml_parser::ast::NodeKind::BangReference(reference) => {
            fields.push((
                "area".to_string(),
                closedxml_parser::json::area_to_json(*reference),
            ));
        }
        closedxml_parser::ast::NodeKind::Reference3D {
            first_sheet,
            last_sheet,
            reference,
        } => {
            fields.push((
                "firstSheet".to_string(),
                JsonValue::String(first_sheet.clone()),
            ));
            fields.push((
                "lastSheet".to_string(),
                JsonValue::String(last_sheet.clone()),
            ));
            fields.push((
                "area".to_string(),
                closedxml_parser::json::area_to_json(*reference),
            ));
        }
        closedxml_parser::ast::NodeKind::ExternalSheetReference {
            workbook_index,
            sheet,
            reference,
        } => {
            fields.push((
                "workbookIndex".to_string(),
                JsonValue::Number(*workbook_index as f64),
            ));
            fields.push(("sheet".to_string(), JsonValue::String(sheet.clone())));
            fields.push((
                "area".to_string(),
                closedxml_parser::json::area_to_json(*reference),
            ));
        }
        closedxml_parser::ast::NodeKind::ExternalReference3D {
            workbook_index,
            first_sheet,
            last_sheet,
            reference,
        } => {
            fields.push((
                "workbookIndex".to_string(),
                JsonValue::Number(*workbook_index as f64),
            ));
            fields.push((
                "firstSheet".to_string(),
                JsonValue::String(first_sheet.clone()),
            ));
            fields.push((
                "lastSheet".to_string(),
                JsonValue::String(last_sheet.clone()),
            ));
            fields.push((
                "area".to_string(),
                closedxml_parser::json::area_to_json(*reference),
            ));
        }
        closedxml_parser::ast::NodeKind::Function { sheet, name, .. } => {
            fields.push(("sheet".to_string(), option_string_json(sheet)));
            fields.push(("name".to_string(), JsonValue::String(name.clone())));
        }
        closedxml_parser::ast::NodeKind::ExternalFunction {
            workbook_index,
            sheet,
            name,
            ..
        } => {
            fields.push((
                "workbookIndex".to_string(),
                JsonValue::Number(*workbook_index as f64),
            ));
            fields.push(("sheet".to_string(), option_string_json(sheet)));
            fields.push(("name".to_string(), JsonValue::String(name.clone())));
        }
        closedxml_parser::ast::NodeKind::CellFunction { cell, .. } => {
            fields.push((
                "cell".to_string(),
                closedxml_parser::json::rowcol_to_json(*cell),
            ));
        }
        closedxml_parser::ast::NodeKind::StructureReference {
            table,
            area,
            first_column,
            last_column,
        } => {
            fields.push(("table".to_string(), option_string_json(table)));
            fields.push((
                "area".to_string(),
                JsonValue::object(vec![("flags", JsonValue::Number(area.0 as f64))]),
            ));
            fields.push(("firstColumn".to_string(), option_string_json(first_column)));
            fields.push(("lastColumn".to_string(), option_string_json(last_column)));
        }
        closedxml_parser::ast::NodeKind::ExternalStructureReference {
            workbook_index,
            table,
            area,
            first_column,
            last_column,
        } => {
            fields.push((
                "workbookIndex".to_string(),
                JsonValue::Number(*workbook_index as f64),
            ));
            fields.push(("table".to_string(), JsonValue::String(table.clone())));
            fields.push((
                "area".to_string(),
                JsonValue::object(vec![("flags", JsonValue::Number(area.0 as f64))]),
            ));
            fields.push(("firstColumn".to_string(), option_string_json(first_column)));
            fields.push(("lastColumn".to_string(), option_string_json(last_column)));
        }
        closedxml_parser::ast::NodeKind::Name(name)
        | closedxml_parser::ast::NodeKind::BangName(name) => {
            fields.push(("name".to_string(), JsonValue::String(name.clone())));
        }
        closedxml_parser::ast::NodeKind::SheetName { sheet, name } => {
            fields.push(("sheet".to_string(), JsonValue::String(sheet.clone())));
            fields.push(("name".to_string(), JsonValue::String(name.clone())));
        }
        closedxml_parser::ast::NodeKind::ExternalName {
            workbook_index,
            name,
        } => {
            fields.push((
                "workbookIndex".to_string(),
                JsonValue::Number(*workbook_index as f64),
            ));
            fields.push(("name".to_string(), JsonValue::String(name.clone())));
        }
        closedxml_parser::ast::NodeKind::ExternalSheetName {
            workbook_index,
            sheet,
            name,
        } => {
            fields.push((
                "workbookIndex".to_string(),
                JsonValue::Number(*workbook_index as f64),
            ));
            fields.push(("sheet".to_string(), JsonValue::String(sheet.clone())));
            fields.push(("name".to_string(), JsonValue::String(name.clone())));
        }
        closedxml_parser::ast::NodeKind::Binary { operation, .. } => {
            fields.push((
                "operator".to_string(),
                JsonValue::String(operation.json_name().to_string()),
            ));
        }
        closedxml_parser::ast::NodeKind::Unary { operation, .. } => {
            fields.push((
                "operator".to_string(),
                JsonValue::String(operation.json_name().to_string()),
            ));
        }
    }

    JsonValue::Object(fields)
}

fn scalar_json(value: &closedxml_parser::ast::ScalarValue) -> JsonValue {
    match value {
        closedxml_parser::ast::ScalarValue::Blank => JsonValue::Null,
        closedxml_parser::ast::ScalarValue::Logical(v) => JsonValue::Bool(*v),
        closedxml_parser::ast::ScalarValue::Number(v) => JsonValue::Number(*v),
        closedxml_parser::ast::ScalarValue::Text(v) => JsonValue::String(v.clone()),
        closedxml_parser::ast::ScalarValue::Error(v) => JsonValue::String(v.clone()),
    }
}

fn scalar_object_json(value: &closedxml_parser::ast::ScalarValue) -> JsonValue {
    JsonValue::object(vec![
        ("type", JsonValue::String(value.text_type().to_string())),
        ("value", scalar_json(value)),
    ])
}

fn option_string_json(value: &Option<String>) -> JsonValue {
    match value {
        Some(s) => JsonValue::String(s.clone()),
        None => JsonValue::Null,
    }
}
