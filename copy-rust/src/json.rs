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

impl Drop for JsonValue {
    fn drop(&mut self) {
        // Deep AST JSON trees can be tens of thousands of levels deep.  Drain
        // them iteratively instead of relying on recursive drop glue.  Values
        // are `forget`ed after their children are taken: dropping them here
        // would re-enter this `Drop` implementation.
        let mut value = std::mem::replace(self, JsonValue::Null);
        let mut stack: Vec<JsonValue> = Vec::new();
        drain_children(&mut value, &mut stack);
        std::mem::forget(value);
        while let Some(mut child) = stack.pop() {
            drain_children(&mut child, &mut stack);
            std::mem::forget(child);
        }
    }
}

fn drain_children(value: &mut JsonValue, stack: &mut Vec<JsonValue>) {
    match value {
        JsonValue::Array(items) => stack.extend(std::mem::take(items)),
        JsonValue::Object(entries) => {
            stack.extend(std::mem::take(entries).into_iter().map(|(_, value)| value));
        }
        JsonValue::String(text) => {
            let _ = std::mem::take(text);
        }
        _ => {}
    }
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

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            JsonValue::Number(value) => Some(*value),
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
    parse_json_with_limit(input, 512)
}

/// Parse JSON while bounding nesting depth, so a hostile document cannot
/// overflow the process stack.
pub fn parse_json_with_limit(input: &str, max_depth: usize) -> Result<JsonValue, String> {
    let mut parser = JsonParser {
        chars: input.chars().collect(),
        index: 0,
        depth: 0,
        max_depth,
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
    depth: usize,
    max_depth: usize,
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
            Some('[') => {
                self.depth += 1;
                if self.depth > self.max_depth {
                    return Err(format!(
                        "Maximum JSON nesting depth {} exceeded.",
                        self.max_depth
                    ));
                }
                let value = self.array();
                self.depth -= 1;
                value
            }
            Some('{') => {
                self.depth += 1;
                if self.depth > self.max_depth {
                    return Err(format!(
                        "Maximum JSON nesting depth {} exceeded.",
                        self.max_depth
                    ));
                }
                let value = self.object();
                self.depth -= 1;
                value
            }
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
    let mut stack: Vec<EncodeFrame<'_>> = vec![EncodeFrame::Value(value, 0)];
    while let Some(frame) = stack.pop() {
        match frame {
            EncodeFrame::Value(value, depth) => match value {
                JsonValue::Null => out.push_str("null"),
                JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
                JsonValue::Number(n) => out.push_str(&format_json_number(*n)),
                JsonValue::String(s) => encode_string(s, &mut out),
                JsonValue::Array(items) => {
                    out.push('[');
                    if items.is_empty() {
                        out.push(']');
                    } else {
                        stack.push(EncodeFrame::Array(items, 0, depth));
                    }
                }
                JsonValue::Object(entries) => {
                    out.push('{');
                    if entries.is_empty() {
                        out.push('}');
                    } else {
                        stack.push(EncodeFrame::Object(entries, 0, depth));
                    }
                }
            },
            EncodeFrame::Array(items, next, depth) => {
                if next == items.len() {
                    if pretty {
                        out.push('\n');
                        indent(depth, &mut out);
                    }
                    out.push(']');
                } else {
                    if next > 0 {
                        out.push(',');
                    }
                    if pretty {
                        out.push('\n');
                        indent(depth + 1, &mut out);
                    }
                    stack.push(EncodeFrame::Array(items, next + 1, depth));
                    stack.push(EncodeFrame::Value(&items[next], depth + 1));
                }
            }
            EncodeFrame::Object(entries, next, depth) => {
                if next == entries.len() {
                    if pretty {
                        out.push('\n');
                        indent(depth, &mut out);
                    }
                    out.push('}');
                } else {
                    if next > 0 {
                        out.push(',');
                    }
                    if pretty {
                        out.push('\n');
                        indent(depth + 1, &mut out);
                    }
                    let (key, value) = &entries[next];
                    encode_string(key, &mut out);
                    out.push(':');
                    if pretty {
                        out.push(' ');
                    }
                    stack.push(EncodeFrame::Object(entries, next + 1, depth));
                    stack.push(EncodeFrame::Value(value, depth + 1));
                }
            }
        }
    }
    out
}

enum EncodeFrame<'a> {
    Value(&'a JsonValue, usize),
    Array(&'a [JsonValue], usize, usize),
    Object(&'a [(String, JsonValue)], usize, usize),
}

fn indent(depth: usize, out: &mut String) {
    // Bound indentation so pretty-printing a very deep AST remains O(depth)
    // instead of O(depth^2) bytes.  Deep JSON is diagnostic output; readability
    // beyond this level adds no value.
    for _ in 0..depth.min(32) {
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

/// Iterative post-order conversion.  A flat left-associative formula chain can
/// produce an AST tens of thousands of levels deep; recursion here is exactly
/// the failure mode that aborts the CLI.
fn node_to_json(root: &AstNode) -> JsonValue {
    enum Task<'a> {
        Enter(&'a AstNode),
        Exit(NodeFrame<'a>),
    }

    let mut tasks: Vec<Task<'_>> = vec![Task::Enter(root)];
    let mut results: Vec<JsonValue> = Vec::new();

    while let Some(task) = tasks.pop() {
        match task {
            Task::Enter(node) => {
                let frame = frame_for(node);
                let children = frame.children.clone();
                tasks.push(Task::Exit(frame));
                for child in children.iter().rev() {
                    tasks.push(Task::Enter(child));
                }
            }
            Task::Exit(mut frame) => {
                for (slot, _start, count, is_list) in frame.groups.iter().rev() {
                    let mut values = Vec::with_capacity(*count);
                    for _ in 0..*count {
                        values.push(results.pop().expect("child result is available"));
                    }
                    values.reverse();
                    frame.fields[*slot].1 = if *is_list {
                        JsonValue::Array(values)
                    } else {
                        values.pop().expect("one child result")
                    };
                }
                results.push(JsonValue::Object(frame.fields));
            }
        }
    }

    results.pop().expect("root result")
}

struct NodeFrame<'a> {
    fields: Vec<(String, JsonValue)>,
    children: Vec<&'a AstNode>,
    /// (field index, child start, child count)
    groups: Vec<(usize, usize, usize, bool)>,
}

fn frame_for(node: &AstNode) -> NodeFrame<'_> {
    let mut fields: Vec<(String, JsonValue)> = vec![
        (
            "type".to_string(),
            JsonValue::String(node.type_name().to_string()),
        ),
        ("range".to_string(), range_to_json(node.range)),
    ];
    let mut children: Vec<&AstNode> = Vec::new();
    let mut groups: Vec<(usize, usize, usize, bool)> = Vec::new();

    match &node.kind {
        NodeKind::Value(value) => {
            push_field(
                &mut fields,
                "valueType",
                JsonValue::String(value.text_type().to_string()),
            );
            push_field(&mut fields, "value", scalar_value_json(value));
        }
        NodeKind::Array {
            rows,
            columns,
            elements,
        } => {
            push_field(&mut fields, "rows", JsonValue::Number(*rows as f64));
            push_field(&mut fields, "columns", JsonValue::Number(*columns as f64));
            push_field(
                &mut fields,
                "elements",
                JsonValue::Array(elements.iter().map(scalar_object_json).collect()),
            );
        }
        NodeKind::Reference(reference) => {
            push_field(&mut fields, "area", area_to_json(*reference));
        }
        NodeKind::SheetReference { sheet, reference } => {
            push_field(&mut fields, "sheet", JsonValue::String(sheet.clone()));
            push_field(&mut fields, "area", area_to_json(*reference));
        }
        NodeKind::BangReference(reference) => {
            push_field(&mut fields, "area", area_to_json(*reference));
        }
        NodeKind::Reference3D {
            first_sheet,
            last_sheet,
            reference,
        } => {
            push_field(
                &mut fields,
                "firstSheet",
                JsonValue::String(first_sheet.clone()),
            );
            push_field(
                &mut fields,
                "lastSheet",
                JsonValue::String(last_sheet.clone()),
            );
            push_field(&mut fields, "area", area_to_json(*reference));
        }
        NodeKind::ExternalSheetReference {
            workbook_index,
            sheet,
            reference,
        } => {
            push_field(
                &mut fields,
                "workbookIndex",
                JsonValue::Number(*workbook_index as f64),
            );
            push_field(&mut fields, "sheet", JsonValue::String(sheet.clone()));
            push_field(&mut fields, "area", area_to_json(*reference));
        }
        NodeKind::ExternalReference3D {
            workbook_index,
            first_sheet,
            last_sheet,
            reference,
        } => {
            push_field(
                &mut fields,
                "workbookIndex",
                JsonValue::Number(*workbook_index as f64),
            );
            push_field(
                &mut fields,
                "firstSheet",
                JsonValue::String(first_sheet.clone()),
            );
            push_field(
                &mut fields,
                "lastSheet",
                JsonValue::String(last_sheet.clone()),
            );
            push_field(&mut fields, "area", area_to_json(*reference));
        }
        NodeKind::Function {
            sheet,
            name,
            arguments,
        } => {
            push_field(&mut fields, "sheet", option_string_json(sheet));
            push_field(&mut fields, "name", JsonValue::String(name.clone()));
            let slot = fields.len();
            push_field(&mut fields, "arguments", JsonValue::Array(Vec::new()));
            if !arguments.is_empty() {
                for argument in arguments {
                    children.push(argument);
                }
                groups.push((slot, 0, arguments.len(), true));
            }
        }
        NodeKind::ExternalFunction {
            workbook_index,
            sheet,
            name,
            arguments,
        } => {
            push_field(
                &mut fields,
                "workbookIndex",
                JsonValue::Number(*workbook_index as f64),
            );
            push_field(&mut fields, "sheet", option_string_json(sheet));
            push_field(&mut fields, "name", JsonValue::String(name.clone()));
            let slot = fields.len();
            push_field(&mut fields, "arguments", JsonValue::Array(Vec::new()));
            if !arguments.is_empty() {
                for argument in arguments {
                    children.push(argument);
                }
                groups.push((slot, 0, arguments.len(), true));
            }
        }
        NodeKind::CellFunction { cell, arguments } => {
            push_field(&mut fields, "cell", rowcol_to_json(*cell));
            let slot = fields.len();
            push_field(&mut fields, "arguments", JsonValue::Array(Vec::new()));
            if !arguments.is_empty() {
                for argument in arguments {
                    children.push(argument);
                }
                groups.push((slot, 0, arguments.len(), true));
            }
        }
        NodeKind::StructureReference {
            table,
            area,
            first_column,
            last_column,
        } => {
            push_field(&mut fields, "table", option_string_json(table));
            push_field(&mut fields, "area", structured_area_to_json(*area));
            push_field(&mut fields, "firstColumn", option_string_json(first_column));
            push_field(&mut fields, "lastColumn", option_string_json(last_column));
        }
        NodeKind::ExternalStructureReference {
            workbook_index,
            table,
            area,
            first_column,
            last_column,
        } => {
            push_field(
                &mut fields,
                "workbookIndex",
                JsonValue::Number(*workbook_index as f64),
            );
            push_field(&mut fields, "table", JsonValue::String(table.clone()));
            push_field(&mut fields, "area", structured_area_to_json(*area));
            push_field(&mut fields, "firstColumn", option_string_json(first_column));
            push_field(&mut fields, "lastColumn", option_string_json(last_column));
        }
        NodeKind::Name(name) => push_field(&mut fields, "name", JsonValue::String(name.clone())),
        NodeKind::SheetName { sheet, name } => {
            push_field(&mut fields, "sheet", JsonValue::String(sheet.clone()));
            push_field(&mut fields, "name", JsonValue::String(name.clone()));
        }
        NodeKind::BangName(name) => {
            push_field(&mut fields, "name", JsonValue::String(name.clone()))
        }
        NodeKind::ExternalName {
            workbook_index,
            name,
        } => {
            push_field(
                &mut fields,
                "workbookIndex",
                JsonValue::Number(*workbook_index as f64),
            );
            push_field(&mut fields, "name", JsonValue::String(name.clone()));
        }
        NodeKind::ExternalSheetName {
            workbook_index,
            sheet,
            name,
        } => {
            push_field(
                &mut fields,
                "workbookIndex",
                JsonValue::Number(*workbook_index as f64),
            );
            push_field(&mut fields, "sheet", JsonValue::String(sheet.clone()));
            push_field(&mut fields, "name", JsonValue::String(name.clone()));
        }
        NodeKind::Binary {
            operation,
            left,
            right,
        } => {
            push_field(
                &mut fields,
                "operator",
                JsonValue::String(operation.json_name().to_string()),
            );
            let left_slot = fields.len();
            push_field(&mut fields, "left", JsonValue::Null);
            let right_slot = fields.len();
            push_field(&mut fields, "right", JsonValue::Null);
            children.push(left);
            children.push(right);
            groups.push((left_slot, 0, 1, false));
            groups.push((right_slot, 1, 1, false));
        }
        NodeKind::Unary { operation, operand } => {
            push_field(
                &mut fields,
                "operator",
                JsonValue::String(operation.json_name().to_string()),
            );
            let slot = fields.len();
            push_field(&mut fields, "operand", JsonValue::Null);
            children.push(operand);
            groups.push((slot, 0, 1, false));
        }
    }

    NodeFrame {
        fields,
        children,
        groups,
    }
}

fn push_field(fields: &mut Vec<(String, JsonValue)>, key: &str, value: JsonValue) {
    fields.push((key.to_string(), value));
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

pub fn rowcol_to_json(row_col: RowCol) -> JsonValue {
    JsonValue::object(vec![
        ("style", JsonValue::String(style_name(row_col.style))),
        ("row", axis_to_json(row_col.row_type, row_col.row_value)),
        (
            "column",
            axis_to_json(row_col.column_type, row_col.column_value),
        ),
    ])
}

pub fn area_to_json(area: ReferenceArea) -> JsonValue {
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

pub fn structured_area_to_json(area: StructuredReferenceArea) -> JsonValue {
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
