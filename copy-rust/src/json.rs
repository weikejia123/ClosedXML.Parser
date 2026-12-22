//! Self-contained JSON value, parser and encoder.
//!
//! The crate deliberately has no third-party dependencies, so this module
//! provides the small subset needed by the CLI and AST serialization.

use crate::ast::{AstNode, NodeKind, ScalarValue, SymbolRange};
use crate::reference::{ReferenceArea, ReferenceAxisType, RowCol, StructuredReferenceArea};

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn object(entries: Vec<(&str, JsonValue)>) -> Self {
        JsonValue::Object(
            entries
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            JsonValue::Object(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            JsonValue::Array(v) => Some(v),
            _ => None,
        }
    }
}

pub fn parse_json(input: &str) -> Result<JsonValue, String> {
    let mut parser = JsonParser {
        chars: input.chars().collect(),
        index: 0,
    };
    parser.skip_ws();
    let value = parser.value()?;
    parser.skip_ws();
    if parser.index != parser.chars.len() {
        return Err(format!("Trailing data at char {}.", parser.index));
    }
    Ok(value)
}

struct JsonParser {
    chars: Vec<char>,
    index: usize,
}

impl JsonParser {
    fn skip_ws(&mut self) {
        while self.index < self.chars.len()
            && matches!(self.chars[self.index], ' ' | '\t' | '\r' | '\n')
        {
            self.index += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        match self.peek() {
            Some('n') => {
                self.expect_word("null")?;
                Ok(JsonValue::Null)
            }
            Some('t') => {
                self.expect_word("true")?;
                Ok(JsonValue::Bool(true))
            }
            Some('f') => {
                self.expect_word("false")?;
                Ok(JsonValue::Bool(false))
            }
            Some('"') => Ok(JsonValue::String(self.string()?)),
            Some('[') => self.array(),
            Some('{') => self.object(),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(),
            _ => Err(format!("Unexpected character at char {}.", self.index)),
        }
    }

    fn expect_word(&mut self, word: &str) -> Result<(), String> {
        for expected in word.chars() {
            if self.peek() != Some(expected) {
                return Err(format!("Expected '{}' at char {}.", word, self.index));
            }
            self.index += 1;
        }
        Ok(())
    }

    fn string(&mut self) -> Result<String, String> {
        if self.peek() != Some('"') {
            return Err(format!("Expected string at char {}.", self.index));
        }
        self.index += 1;
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.index += 1;
                return Ok(out);
            }
            if c == '\\' {
                self.index += 1;
                let esc = self
                    .peek()
                    .ok_or_else(|| "Unterminated escape.".to_string())?;
                self.index += 1;
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000C}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let cp = self.hex4()?;
                        if (0xD800..=0xDBFF).contains(&cp) {
                            if self.peek() != Some('\\') {
                                return Err("Unpaired high surrogate.".to_string());
                            }
                            self.index += 1;
                            if self.peek() != Some('u') {
                                return Err("Unpaired high surrogate.".to_string());
                            }
                            self.index += 1;
                            let low = self.hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err("Unpaired high surrogate.".to_string());
                            }
                            let scalar = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00);
                            out.push(
                                char::from_u32(scalar)
                                    .ok_or_else(|| "Invalid surrogate pair.".to_string())?,
                            );
                        } else if (0xDC00..=0xDFFF).contains(&cp) {
                            return Err("Unpaired low surrogate.".to_string());
                        } else {
                            out.push(
                                char::from_u32(cp)
                                    .ok_or_else(|| "Invalid Unicode escape.".to_string())?,
                            );
                        }
                    }
                    _ => return Err(format!("Invalid escape '\\{}'.", esc)),
                }
                continue;
            }
            if (c as u32) < 0x20 {
                return Err("Control character in string.".to_string());
            }
            out.push(c);
            self.index += 1;
        }
        Err("Unterminated string.".to_string())
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..4 {
            let c = self
                .peek()
                .ok_or_else(|| "Unterminated Unicode escape.".to_string())?;
            self.index += 1;
            let digit = c
                .to_digit(16)
                .ok_or_else(|| format!("Invalid hex digit '{}'.", c))?;
            value = value * 16 + digit;
        }
        Ok(value)
    }

    fn array(&mut self) -> Result<JsonValue, String> {
        self.index += 1; // [
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(']') {
            self.index += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.index += 1;
                }
                Some(']') => {
                    self.index += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(format!("Expected ',' or ']' at char {}.", self.index)),
            }
        }
    }

    fn object(&mut self) -> Result<JsonValue, String> {
        self.index += 1; // {
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some('}') {
            self.index += 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.string()?;
            self.skip_ws();
            if self.peek() != Some(':') {
                return Err(format!("Expected ':' at char {}.", self.index));
            }
            self.index += 1;
            let value = self.value()?;
            entries.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.index += 1;
                }
                Some('}') => {
                    self.index += 1;
                    return Ok(JsonValue::Object(entries));
                }
                _ => return Err(format!("Expected ',' or '}}' at char {}.", self.index)),
            }
        }
    }

    fn number(&mut self) -> Result<JsonValue, String> {
        let start = self.index;
        if self.peek() == Some('-') {
            self.index += 1;
        }
        while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            self.index += 1;
        }
        if self.peek() == Some('.') {
            self.index += 1;
            while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.index += 1;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.index += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.index += 1;
            }
            while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.index += 1;
            }
        }
        let text: String = self.chars[start..self.index].iter().collect();
        text.parse::<f64>()
            .map(JsonValue::Number)
            .map_err(|_| format!("Invalid number '{}'.", text))
    }
}

pub fn encode_json(value: &JsonValue, pretty: bool) -> String {
    let mut out = String::new();
    encode_value(value, pretty, 0, &mut out);
    out
}

fn encode_value(value: &JsonValue, pretty: bool, depth: usize, out: &mut String) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Number(n) => out.push_str(&format_json_number(*n)),
        JsonValue::String(s) => encode_string(s, out),
        JsonValue::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    indent(depth + 1, out);
                }
                encode_value(item, pretty, depth + 1, out);
            }
            if pretty && !items.is_empty() {
                out.push('\n');
                indent(depth, out);
            }
            out.push(']');
        }
        JsonValue::Object(entries) => {
            out.push('{');
            for (i, (key, item)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if pretty {
                    out.push('\n');
                    indent(depth + 1, out);
                }
                encode_string(key, out);
                out.push(':');
                if pretty {
                    out.push(' ');
                }
                encode_value(item, pretty, depth + 1, out);
            }
            if pretty && !entries.is_empty() {
                out.push('\n');
                indent(depth, out);
            }
            out.push('}');
        }
    }
}

fn indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn format_json_number(n: f64) -> String {
    if !n.is_finite() {
        return "null".to_string();
    }
    if n == n.trunc() && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    n.to_string()
}

pub fn encode_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---------------------------------------------------------------------------
// AST serialization
// ---------------------------------------------------------------------------

pub fn ast_to_json(node: &AstNode) -> JsonValue {
    node_to_json(node)
}

pub fn ast_to_json_pretty(node: &AstNode) -> String {
    encode_json(&node_to_json(node), true)
}

fn node_to_json(node: &AstNode) -> JsonValue {
    let mut fields: Vec<(&str, JsonValue)> = vec![
        ("type", JsonValue::String(node.type_name().to_string())),
        ("range", range_to_json(node.range)),
    ];
    match &node.kind {
        NodeKind::Value(value) => {
            fields.push((
                "valueType",
                JsonValue::String(value.text_type().to_string()),
            ));
            fields.push(("value", scalar_value_json(value)));
        }
        NodeKind::Array {
            rows,
            columns,
            elements,
        } => {
            fields.push(("rows", JsonValue::Number(*rows as f64)));
            fields.push(("columns", JsonValue::Number(*columns as f64)));
            fields.push((
                "elements",
                JsonValue::Array(elements.iter().map(scalar_object_json).collect()),
            ));
        }
        NodeKind::Reference(reference) => {
            fields.push(("area", area_to_json(*reference)));
        }
        NodeKind::SheetReference { sheet, reference } => {
            fields.push(("sheet", JsonValue::String(sheet.clone())));
            fields.push(("area", area_to_json(*reference)));
        }
        NodeKind::BangReference(reference) => {
            fields.push(("area", area_to_json(*reference)));
        }
        NodeKind::Reference3D {
            first_sheet,
            last_sheet,
            reference,
        } => {
            fields.push(("firstSheet", JsonValue::String(first_sheet.clone())));
            fields.push(("lastSheet", JsonValue::String(last_sheet.clone())));
            fields.push(("area", area_to_json(*reference)));
        }
        NodeKind::ExternalSheetReference {
            workbook_index,
            sheet,
            reference,
        } => {
            fields.push(("workbookIndex", JsonValue::Number(*workbook_index as f64)));
            fields.push(("sheet", JsonValue::String(sheet.clone())));
            fields.push(("area", area_to_json(*reference)));
        }
        NodeKind::ExternalReference3D {
            workbook_index,
            first_sheet,
            last_sheet,
            reference,
        } => {
            fields.push(("workbookIndex", JsonValue::Number(*workbook_index as f64)));
            fields.push(("firstSheet", JsonValue::String(first_sheet.clone())));
            fields.push(("lastSheet", JsonValue::String(last_sheet.clone())));
            fields.push(("area", area_to_json(*reference)));
        }
        NodeKind::Function {
            sheet,
            name,
            arguments,
        } => {
            fields.push(("sheet", option_string_json(sheet)));
            fields.push(("name", JsonValue::String(name.clone())));
            fields.push(("arguments", nodes_to_json(arguments)));
        }
        NodeKind::ExternalFunction {
            workbook_index,
            sheet,
            name,
            arguments,
        } => {
            fields.push(("workbookIndex", JsonValue::Number(*workbook_index as f64)));
            fields.push(("sheet", option_string_json(sheet)));
            fields.push(("name", JsonValue::String(name.clone())));
            fields.push(("arguments", nodes_to_json(arguments)));
        }
        NodeKind::CellFunction { cell, arguments } => {
            fields.push(("cell", rowcol_to_json(*cell)));
            fields.push(("arguments", nodes_to_json(arguments)));
        }
        NodeKind::StructureReference {
            table,
            area,
            first_column,
            last_column,
        } => {
            fields.push(("table", option_string_json(table)));
            fields.push(("area", structured_area_to_json(*area)));
            fields.push(("firstColumn", option_string_json(first_column)));
            fields.push(("lastColumn", option_string_json(last_column)));
        }
        NodeKind::ExternalStructureReference {
            workbook_index,
            table,
            area,
            first_column,
            last_column,
        } => {
            fields.push(("workbookIndex", JsonValue::Number(*workbook_index as f64)));
            fields.push(("table", JsonValue::String(table.clone())));
            fields.push(("area", structured_area_to_json(*area)));
            fields.push(("firstColumn", option_string_json(first_column)));
            fields.push(("lastColumn", option_string_json(last_column)));
        }
        NodeKind::Name(name) => fields.push(("name", JsonValue::String(name.clone()))),
        NodeKind::SheetName { sheet, name } => {
            fields.push(("sheet", JsonValue::String(sheet.clone())));
            fields.push(("name", JsonValue::String(name.clone())));
        }
        NodeKind::BangName(name) => fields.push(("name", JsonValue::String(name.clone()))),
        NodeKind::ExternalName {
            workbook_index,
            name,
        } => {
            fields.push(("workbookIndex", JsonValue::Number(*workbook_index as f64)));
            fields.push(("name", JsonValue::String(name.clone())));
        }
        NodeKind::ExternalSheetName {
            workbook_index,
            sheet,
            name,
        } => {
            fields.push(("workbookIndex", JsonValue::Number(*workbook_index as f64)));
            fields.push(("sheet", JsonValue::String(sheet.clone())));
            fields.push(("name", JsonValue::String(name.clone())));
        }
        NodeKind::Binary {
            operation,
            left,
            right,
        } => {
            fields.push((
                "operator",
                JsonValue::String(operation.json_name().to_string()),
            ));
            fields.push(("left", node_to_json(left)));
            fields.push(("right", node_to_json(right)));
        }
        NodeKind::Unary { operation, operand } => {
            fields.push((
                "operator",
                JsonValue::String(operation.json_name().to_string()),
            ));
            fields.push(("operand", node_to_json(operand)));
        }
    }
    JsonValue::Object(
        fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

fn nodes_to_json(nodes: &[AstNode]) -> JsonValue {
    JsonValue::Array(nodes.iter().map(node_to_json).collect())
}

fn range_to_json(range: SymbolRange) -> JsonValue {
    JsonValue::object(vec![
        ("start", JsonValue::Number(range.start as f64)),
        ("end", JsonValue::Number(range.end as f64)),
    ])
}

fn scalar_value_json(value: &ScalarValue) -> JsonValue {
    match value {
        ScalarValue::Blank => JsonValue::Null,
        ScalarValue::Logical(v) => JsonValue::Bool(*v),
        ScalarValue::Number(v) => JsonValue::Number(*v),
        ScalarValue::Text(v) => JsonValue::String(v.clone()),
        ScalarValue::Error(v) => JsonValue::String(v.clone()),
    }
}

fn scalar_object_json(value: &ScalarValue) -> JsonValue {
    JsonValue::object(vec![
        ("type", JsonValue::String(value.text_type().to_string())),
        ("value", scalar_value_json(value)),
    ])
}

fn option_string_json(value: &Option<String>) -> JsonValue {
    match value {
        Some(s) => JsonValue::String(s.clone()),
        None => JsonValue::Null,
    }
}

fn axis_to_json(ty: ReferenceAxisType, value: i32) -> JsonValue {
    JsonValue::object(vec![
        (
            "type",
            JsonValue::String(
                match ty {
                    ReferenceAxisType::Relative => "relative",
                    ReferenceAxisType::Absolute => "absolute",
                    ReferenceAxisType::None => "none",
                }
                .to_string(),
            ),
        ),
        ("value", JsonValue::Number(value as f64)),
    ])
}

fn rowcol_to_json(row_col: RowCol) -> JsonValue {
    JsonValue::object(vec![
        ("style", JsonValue::String(style_name(row_col.style))),
        ("row", axis_to_json(row_col.row_type, row_col.row_value)),
        (
            "column",
            axis_to_json(row_col.column_type, row_col.column_value),
        ),
    ])
}

fn area_to_json(area: ReferenceArea) -> JsonValue {
    JsonValue::object(vec![
        ("style", JsonValue::String(style_name(area.style()))),
        ("first", rowcol_to_json(area.first)),
        ("second", rowcol_to_json(area.second)),
    ])
}

fn style_name(style: crate::reference::ReferenceStyle) -> String {
    match style {
        crate::reference::ReferenceStyle::A1 => "A1",
        crate::reference::ReferenceStyle::R1C1 => "R1C1",
    }
    .to_string()
}

fn structured_area_to_json(area: StructuredReferenceArea) -> JsonValue {
    let mut items: Vec<JsonValue> = Vec::new();
    let add = |name: &str, items: &mut Vec<JsonValue>| {
        items.push(JsonValue::String(name.to_string()));
    };
    if area.contains(StructuredReferenceArea::ALL) {
        add("All", &mut items);
    } else {
        if area.contains(StructuredReferenceArea::HEADERS) {
            add("Headers", &mut items);
        }
        if area.contains(StructuredReferenceArea::DATA) {
            add("Data", &mut items);
        }
        if area.contains(StructuredReferenceArea::TOTALS) {
            add("Totals", &mut items);
        }
    }
    if area.contains(StructuredReferenceArea::THIS_ROW) {
        add("This Row", &mut items);
    }
    JsonValue::object(vec![
        ("flags", JsonValue::Number(area.0 as f64)),
        ("items", JsonValue::Array(items)),
    ])
}
