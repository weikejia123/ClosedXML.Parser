//! Language-independent AST JSON contract and deserialization.
//!
//! `CONTRACT_VERSION` is stable: additive fields may appear, existing field
//! names and meanings do not change.  Deserialization validates the payload and
//! rejects malformed or inconsistent data instead of silently constructing an
//! AST that cannot be displayed or safely consumed.

use crate::ast::{AstNode, BinaryOperation, NodeKind, ScalarValue, SymbolRange, UnaryOperation};
use crate::error::{ErrorCode, ParseError};
use crate::json::{ast_to_json, JsonValue};
use crate::reference::{
    ReferenceArea, ReferenceAxisType, ReferenceStyle, RowCol, StructuredReferenceArea,
};

pub const CONTRACT_VERSION: &str = "1.0";

/// Serialize an AST with the contract envelope, including the original formula
/// and reference mode.  This is the recommended shape for persisted documents
/// and cross-system exchange.
pub fn ast_document_json(node: &AstNode, formula: &str, style: ReferenceStyle) -> JsonValue {
    JsonValue::object(vec![
        (
            "contractVersion",
            JsonValue::String(CONTRACT_VERSION.to_string()),
        ),
        ("formula", JsonValue::String(formula.to_string())),
        (
            "mode",
            JsonValue::String(
                match style {
                    ReferenceStyle::A1 => "A1",
                    ReferenceStyle::R1C1 => "R1C1",
                }
                .to_string(),
            ),
        ),
        ("ast", ast_to_json(node)),
    ])
}

/// Read the `ast` field from a document produced by `ast_document_json`.
pub fn document_to_ast(document: &JsonValue) -> Result<AstNode, ParseError> {
    let obj = expect_object(document, "AST document")?;
    let version = required_str(obj, "contractVersion")?;
    if version != CONTRACT_VERSION {
        return Err(json_error(format!(
            "Unsupported AST contract version '{}' (expected '{}').",
            version, CONTRACT_VERSION
        )));
    }
    let formula = required_str(obj, "formula")?;
    if formula.is_empty() {
        return Err(json_error("Document formula must not be empty."));
    }
    let mode = required_str(obj, "mode")?;
    if mode != "A1" && mode != "R1C1" {
        return Err(json_error(format!(
            "Unknown document mode '{}'; expected 'A1' or 'R1C1'.",
            mode
        )));
    }
    let ast = json_to_ast(required(obj, "ast")?);
    let ast = ast?;
    validate_ast_ranges(&ast, formula)?;
    Ok(ast)
}

/// Deserialize one AST node from the stable JSON contract.
pub fn json_to_ast(value: &JsonValue) -> Result<AstNode, ParseError> {
    json_to_ast_with_limit(value, 512)
}

/// Deserialize one AST node with an explicit recursion-depth limit.
pub fn json_to_ast_with_limit(value: &JsonValue, max_depth: usize) -> Result<AstNode, ParseError> {
    enum Task<'a> {
        Enter(&'a JsonValue, usize),
        Exit(ParseFrame<'a>),
    }

    let mut tasks: Vec<Task<'_>> = vec![Task::Enter(value, 0)];
    let mut results: Vec<AstNode> = Vec::new();

    while let Some(task) = tasks.pop() {
        match task {
            Task::Enter(value, depth) => {
                if depth > max_depth {
                    return Err(ParseError::with_code(
                        ErrorCode::NestingTooDeep,
                        format!(
                            "AST JSON depth {} exceeds the configured maximum {}.",
                            depth, max_depth
                        ),
                    ));
                }
                let frame = parse_frame(value)?;
                let children = frame.children.clone();
                tasks.push(Task::Exit(frame));
                for child in children.iter().rev() {
                    tasks.push(Task::Enter(child, depth + 1));
                }
            }
            Task::Exit(mut frame) => {
                for (slot, _start, count) in frame.groups.iter().rev() {
                    let mut values = Vec::with_capacity(*count);
                    for _ in 0..*count {
                        values.push(results.pop().expect("parsed child result"));
                    }
                    values.reverse();
                    attach_parsed_children(&mut frame.kind, *slot, values);
                }
                results.push(AstNode::new(frame.range, frame.kind));
            }
        }
    }

    results
        .pop()
        .ok_or_else(|| json_error("AST JSON produced no root node."))
}

#[derive(Debug, Clone, Copy)]
enum ParseChildSlot {
    Left,
    Right,
    Operand,
    Arguments,
}

struct ParseFrame<'a> {
    range: SymbolRange,
    kind: NodeKind,
    children: Vec<&'a JsonValue>,
    groups: Vec<(ParseChildSlot, usize, usize)>,
}

fn placeholder_json_node() -> AstNode {
    AstNode::new(SymbolRange::default(), NodeKind::Name(String::new()))
}

fn parse_frame(value: &JsonValue) -> Result<ParseFrame<'_>, ParseError> {
    let obj = expect_object(value, "AST node")?;
    let type_name = required_str(obj, "type")?;
    let range = parse_range(required(obj, "range")?)?;
    let mut children: Vec<&JsonValue> = Vec::new();
    let mut groups: Vec<(ParseChildSlot, usize, usize)> = Vec::new();

    let kind = match type_name {
        "value" => {
            let value_type = required_str(obj, "valueType")?;
            let value = required(obj, "value")?;
            NodeKind::Value(match value_type {
                "blank" => {
                    if !matches!(value, JsonValue::Null) {
                        return Err(json_error("A blank value must be null."));
                    }
                    ScalarValue::Blank
                }
                "logical" => ScalarValue::Logical(
                    value
                        .as_bool()
                        .ok_or_else(|| json_error("A logical value must be a boolean."))?,
                ),
                "number" => ScalarValue::Number(
                    value
                        .as_f64()
                        .ok_or_else(|| json_error("A number value must be numeric."))?,
                ),
                "text" => ScalarValue::Text(
                    value
                        .as_str()
                        .ok_or_else(|| json_error("A text value must be a string."))?
                        .to_string(),
                ),
                "error" => ScalarValue::Error(
                    value
                        .as_str()
                        .ok_or_else(|| json_error("An error value must be a string."))?
                        .to_string(),
                ),
                other => return Err(json_error(format!("Unknown valueType '{}'.", other))),
            })
        }
        "array" => {
            let rows = required_i32(obj, "rows")?;
            let columns = required_i32(obj, "columns")?;
            if rows <= 0 || columns <= 0 {
                return Err(json_error("Array dimensions must be positive."));
            }
            let elements = required(obj, "elements")?;
            let elements = elements
                .as_array()
                .ok_or_else(|| json_error("Array elements must be an array."))?;
            let expected = rows as i64 * columns as i64;
            if elements.len() as i64 != expected {
                return Err(json_error(format!(
                    "Array has {} elements but {} rows x {} columns requires {}.",
                    elements.len(),
                    rows,
                    columns,
                    expected
                )));
            }
            let mut values = Vec::with_capacity(elements.len());
            for element in elements {
                values.push(parse_scalar_object(element)?);
            }
            NodeKind::Array {
                rows,
                columns,
                elements: values,
            }
        }
        "reference" => NodeKind::Reference(parse_area(required(obj, "area")?)?),
        "sheetReference" => NodeKind::SheetReference {
            sheet: required_str(obj, "sheet")?.to_string(),
            reference: parse_area(required(obj, "area")?)?,
        },
        "bangReference" => NodeKind::BangReference(parse_area(required(obj, "area")?)?),
        "reference3D" => NodeKind::Reference3D {
            first_sheet: required_str(obj, "firstSheet")?.to_string(),
            last_sheet: required_str(obj, "lastSheet")?.to_string(),
            reference: parse_area(required(obj, "area")?)?,
        },
        "externalSheetReference" => NodeKind::ExternalSheetReference {
            workbook_index: required_i32(obj, "workbookIndex")?,
            sheet: required_str(obj, "sheet")?.to_string(),
            reference: parse_area(required(obj, "area")?)?,
        },
        "externalReference3D" => NodeKind::ExternalReference3D {
            workbook_index: required_i32(obj, "workbookIndex")?,
            first_sheet: required_str(obj, "firstSheet")?.to_string(),
            last_sheet: required_str(obj, "lastSheet")?.to_string(),
            reference: parse_area(required(obj, "area")?)?,
        },
        "function" => {
            let arguments = required(obj, "arguments")?
                .as_array()
                .ok_or_else(|| json_error("Arguments must be a JSON array."))?;
            for argument in arguments {
                children.push(argument);
            }
            if !arguments.is_empty() {
                groups.push((ParseChildSlot::Arguments, 0, arguments.len()));
            }
            NodeKind::Function {
                sheet: optional_str(obj, "sheet")?.map(|s| s.to_string()),
                name: required_str(obj, "name")?.to_string(),
                arguments: Vec::new(),
            }
        }
        "externalFunction" => {
            let arguments = required(obj, "arguments")?
                .as_array()
                .ok_or_else(|| json_error("Arguments must be a JSON array."))?;
            for argument in arguments {
                children.push(argument);
            }
            if !arguments.is_empty() {
                groups.push((ParseChildSlot::Arguments, 0, arguments.len()));
            }
            NodeKind::ExternalFunction {
                workbook_index: required_i32(obj, "workbookIndex")?,
                sheet: optional_str(obj, "sheet")?.map(|s| s.to_string()),
                name: required_str(obj, "name")?.to_string(),
                arguments: Vec::new(),
            }
        }
        "cellFunction" => {
            let arguments = required(obj, "arguments")?
                .as_array()
                .ok_or_else(|| json_error("Arguments must be a JSON array."))?;
            for argument in arguments {
                children.push(argument);
            }
            if !arguments.is_empty() {
                groups.push((ParseChildSlot::Arguments, 0, arguments.len()));
            }
            NodeKind::CellFunction {
                cell: parse_rowcol(required(obj, "cell")?)?,
                arguments: Vec::new(),
            }
        }
        "structureReference" => NodeKind::StructureReference {
            table: optional_str(obj, "table")?.map(|s| s.to_string()),
            area: parse_structured_area(required(obj, "area")?)?,
            first_column: optional_str(obj, "firstColumn")?.map(|s| s.to_string()),
            last_column: optional_str(obj, "lastColumn")?.map(|s| s.to_string()),
        },
        "externalStructureReference" => NodeKind::ExternalStructureReference {
            workbook_index: required_i32(obj, "workbookIndex")?,
            table: required_str(obj, "table")?.to_string(),
            area: parse_structured_area(required(obj, "area")?)?,
            first_column: optional_str(obj, "firstColumn")?.map(|s| s.to_string()),
            last_column: optional_str(obj, "lastColumn")?.map(|s| s.to_string()),
        },
        "name" => NodeKind::Name(required_str(obj, "name")?.to_string()),
        "sheetName" => NodeKind::SheetName {
            sheet: required_str(obj, "sheet")?.to_string(),
            name: required_str(obj, "name")?.to_string(),
        },
        "bangName" => NodeKind::BangName(required_str(obj, "name")?.to_string()),
        "externalName" => NodeKind::ExternalName {
            workbook_index: required_i32(obj, "workbookIndex")?,
            name: required_str(obj, "name")?.to_string(),
        },
        "externalSheetName" => NodeKind::ExternalSheetName {
            workbook_index: required_i32(obj, "workbookIndex")?,
            sheet: required_str(obj, "sheet")?.to_string(),
            name: required_str(obj, "name")?.to_string(),
        },
        "binary" => {
            children.push(required(obj, "left")?);
            children.push(required(obj, "right")?);
            groups.push((ParseChildSlot::Left, 0, 1));
            groups.push((ParseChildSlot::Right, 1, 1));
            NodeKind::Binary {
                operation: parse_binary_operation(required_str(obj, "operator")?)?,
                left: Box::new(placeholder_json_node()),
                right: Box::new(placeholder_json_node()),
            }
        }
        "unary" => {
            children.push(required(obj, "operand")?);
            groups.push((ParseChildSlot::Operand, 0, 1));
            NodeKind::Unary {
                operation: parse_unary_operation(required_str(obj, "operator")?)?,
                operand: Box::new(placeholder_json_node()),
            }
        }
        other => return Err(json_error(format!("Unknown AST node type '{}'.", other))),
    };

    Ok(ParseFrame {
        range,
        kind,
        children,
        groups,
    })
}

fn attach_parsed_children(kind: &mut NodeKind, slot: ParseChildSlot, mut values: Vec<AstNode>) {
    match (slot, kind) {
        (ParseChildSlot::Left, NodeKind::Binary { left, .. }) => {
            *left = Box::new(values.pop().expect("left child"));
        }
        (ParseChildSlot::Right, NodeKind::Binary { right, .. }) => {
            *right = Box::new(values.pop().expect("right child"));
        }
        (ParseChildSlot::Operand, NodeKind::Unary { operand, .. }) => {
            *operand = Box::new(values.pop().expect("operand"));
        }
        (
            ParseChildSlot::Arguments,
            NodeKind::Function { arguments, .. }
            | NodeKind::ExternalFunction { arguments, .. }
            | NodeKind::CellFunction { arguments, .. },
        ) => {
            *arguments = values;
        }
        _ => {}
    }
}

fn json_error(message: impl Into<String>) -> ParseError {
    ParseError::with_code(ErrorCode::JsonError, message)
}

fn expect_object<'a>(
    value: &'a JsonValue,
    what: &str,
) -> Result<&'a [(String, JsonValue)], ParseError> {
    match value {
        JsonValue::Object(entries) => Ok(entries),
        _ => Err(json_error(format!("{} must be a JSON object.", what))),
    }
}

fn required<'a>(
    entries: &'a [(String, JsonValue)],
    key: &str,
) -> Result<&'a JsonValue, ParseError> {
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or_else(|| json_error(format!("Missing required field '{}'.", key)))
}

fn required_str<'a>(entries: &'a [(String, JsonValue)], key: &str) -> Result<&'a str, ParseError> {
    required(entries, key)?
        .as_str()
        .ok_or_else(|| json_error(format!("Field '{}' must be a string.", key)))
}

fn optional_str<'a>(
    entries: &'a [(String, JsonValue)],
    key: &str,
) -> Result<Option<&'a str>, ParseError> {
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .map(Some)
            .ok_or_else(|| json_error(format!("Field '{}' must be a string or null.", key))),
    }
}

fn required_i32(entries: &[(String, JsonValue)], key: &str) -> Result<i32, ParseError> {
    let value = required(entries, key)?
        .as_f64()
        .ok_or_else(|| json_error(format!("Field '{}' must be numeric.", key)))?;
    if !value.is_finite() || value.fract() != 0.0 {
        return Err(json_error(format!("Field '{}' must be an integer.", key)));
    }
    if value < i32::MIN as f64 || value > i32::MAX as f64 {
        return Err(json_error(format!(
            "Field '{}' is outside the i32 range.",
            key
        )));
    }
    Ok(value as i32)
}

fn parse_range(value: &JsonValue) -> Result<SymbolRange, ParseError> {
    let entries = expect_object(value, "range")?;
    let start = required_i32(entries, "start")?;
    let end = required_i32(entries, "end")?;
    let start =
        usize::try_from(start).map_err(|_| json_error("Range start must be non-negative."))?;
    let end = usize::try_from(end).map_err(|_| json_error("Range end must be non-negative."))?;
    if end < start {
        return Err(json_error("Range end must not be before start."));
    }
    Ok(SymbolRange::new(start, end))
}

fn parse_axis(value: &JsonValue) -> Result<(ReferenceAxisType, i32), ParseError> {
    let entries = expect_object(value, "axis")?;
    let ty = required_str(entries, "type")?;
    let value = required_i32(entries, "value")?;
    let ty = match ty {
        "relative" => ReferenceAxisType::Relative,
        "absolute" => ReferenceAxisType::Absolute,
        "none" => ReferenceAxisType::None,
        other => return Err(json_error(format!("Unknown axis type '{}'.", other))),
    };
    if ty == ReferenceAxisType::None && value != 0 {
        return Err(json_error("A 'none' axis must have value 0."));
    }
    Ok((ty, value))
}

fn parse_rowcol(value: &JsonValue) -> Result<RowCol, ParseError> {
    let entries = expect_object(value, "row/column")?;
    let style = required_str(entries, "style")?;
    let style = match style {
        "A1" => ReferenceStyle::A1,
        "R1C1" => ReferenceStyle::R1C1,
        other => return Err(json_error(format!("Unknown reference style '{}'.", other))),
    };
    let (row_type, row_value) = parse_axis(required(entries, "row")?)?;
    let (column_type, column_value) = parse_axis(required(entries, "column")?)?;
    RowCol::new(row_type, row_value, column_type, column_value, style)
        .map_err(|e| ParseError::with_code(ErrorCode::JsonError, e.message()))
}

fn parse_area(value: &JsonValue) -> Result<ReferenceArea, ParseError> {
    let entries = expect_object(value, "area")?;
    let area_style = match required_str(entries, "style")? {
        "A1" => ReferenceStyle::A1,
        "R1C1" => ReferenceStyle::R1C1,
        other => return Err(json_error(format!("Unknown area style '{}'.", other))),
    };
    let first = parse_rowcol(required(entries, "first")?)?;
    let second = parse_rowcol(required(entries, "second")?)?;
    if first.style != area_style || second.style != area_style {
        return Err(json_error(
            "Area style must match the style of both endpoints.",
        ));
    }
    ReferenceArea::new(first, second)
        .map_err(|e| ParseError::with_code(ErrorCode::JsonError, e.message()))
}

fn parse_structured_area(value: &JsonValue) -> Result<StructuredReferenceArea, ParseError> {
    let entries = expect_object(value, "structured area")?;
    let flags = required_i32(entries, "flags")?;
    if flags < 0 || flags > 0x1F {
        return Err(json_error(
            "Structured area flags must be between 0 and 31.",
        ));
    }
    Ok(StructuredReferenceArea(flags as u8))
}

fn parse_scalar_object(value: &JsonValue) -> Result<ScalarValue, ParseError> {
    let entries = expect_object(value, "scalar element")?;
    let ty = required_str(entries, "type")?;
    let value = required(entries, "value")?;
    match ty {
        "blank" => {
            if !matches!(value, JsonValue::Null) {
                return Err(json_error("A blank scalar must have null value."));
            }
            Ok(ScalarValue::Blank)
        }
        "logical" => {
            Ok(ScalarValue::Logical(value.as_bool().ok_or_else(|| {
                json_error("A logical scalar must be boolean.")
            })?))
        }
        "number" => {
            Ok(ScalarValue::Number(value.as_f64().ok_or_else(|| {
                json_error("A number scalar must be numeric.")
            })?))
        }
        "text" => Ok(ScalarValue::Text(
            value
                .as_str()
                .ok_or_else(|| json_error("A text scalar must be a string."))?
                .to_string(),
        )),
        "error" => Ok(ScalarValue::Error(
            value
                .as_str()
                .ok_or_else(|| json_error("An error scalar must be a string."))?
                .to_string(),
        )),
        other => Err(json_error(format!("Unknown scalar type '{}'.", other))),
    }
}

fn validate_ast_ranges(root: &AstNode, formula: &str) -> Result<(), ParseError> {
    let mut stack: Vec<&AstNode> = vec![root];
    while let Some(node) = stack.pop() {
        let range = node.range;
        if range.start > range.end {
            return Err(json_error("AST node range end must not be before start."));
        }
        if range.end > formula.len() {
            return Err(json_error(format!(
                "AST node range {}..{} is outside the formula length {}.",
                range.start,
                range.end,
                formula.len()
            )));
        }
        if !formula.is_char_boundary(range.start) || !formula.is_char_boundary(range.end) {
            return Err(json_error(
                "AST node range must fall on UTF-8 character boundaries.",
            ));
        }
        for child in node.children() {
            stack.push(child);
        }
    }
    Ok(())
}

fn parse_binary_operation(name: &str) -> Result<BinaryOperation, ParseError> {
    Ok(match name {
        "concat" => BinaryOperation::Concat,
        "add" => BinaryOperation::Addition,
        "subtract" => BinaryOperation::Subtraction,
        "multiply" => BinaryOperation::Multiplication,
        "divide" => BinaryOperation::Division,
        "power" => BinaryOperation::Power,
        "greaterOrEqual" => BinaryOperation::GreaterOrEqualThan,
        "lessOrEqual" => BinaryOperation::LessOrEqualThan,
        "less" => BinaryOperation::LessThan,
        "greater" => BinaryOperation::GreaterThan,
        "notEqual" => BinaryOperation::NotEqual,
        "equal" => BinaryOperation::Equal,
        "union" => BinaryOperation::Union,
        "intersection" => BinaryOperation::Intersection,
        "range" => BinaryOperation::Range,
        other => return Err(json_error(format!("Unknown binary operator '{}'.", other))),
    })
}

fn parse_unary_operation(name: &str) -> Result<UnaryOperation, ParseError> {
    Ok(match name {
        "plus" => UnaryOperation::Plus,
        "minus" => UnaryOperation::Minus,
        "percent" => UnaryOperation::Percent,
        "implicitIntersection" => UnaryOperation::ImplicitIntersection,
        "spill" => UnaryOperation::SpillRange,
        other => return Err(json_error(format!("Unknown unary operator '{}'.", other))),
    })
}
