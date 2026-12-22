#![allow(dead_code)]

use closedxml_parser::ast::{
    AstNode, BinaryOperation, NodeKind, ScalarValue, SymbolRange, UnaryOperation,
};
use closedxml_parser::factory::AstFactoryImpl;
use closedxml_parser::parser::{parse_a1, parse_r1c1, ParseOptions};
use closedxml_parser::reference::{
    ReferenceArea, ReferenceAxisType, ReferenceStyle, RowCol, StructuredReferenceArea,
};

pub fn dummy() -> SymbolRange {
    SymbolRange::new(0, 0)
}

pub fn rowcol(
    row_type: ReferenceAxisType,
    row: i32,
    col_type: ReferenceAxisType,
    col: i32,
    style: ReferenceStyle,
) -> RowCol {
    RowCol::new(row_type, row, col_type, col, style).unwrap()
}

pub fn a1_relative(row: i32, col: i32) -> RowCol {
    RowCol::cell(row, col, ReferenceStyle::A1)
}

pub fn a1_axes(row_abs: bool, row: i32, col_abs: bool, col: i32) -> RowCol {
    RowCol::cell_axes(row_abs, row, col_abs, col, ReferenceStyle::A1)
}

pub fn r1c1_relative(row: i32, col: i32) -> RowCol {
    RowCol::cell(row, col, ReferenceStyle::R1C1)
}

pub fn a1_row_endpoint(abs: bool, row: i32) -> RowCol {
    RowCol::row_endpoint(abs, row, ReferenceStyle::A1)
}

pub fn a1_col_endpoint(abs: bool, col: i32) -> RowCol {
    RowCol::column_endpoint(abs, col, ReferenceStyle::A1)
}

pub fn r1c1_row_endpoint(abs: bool, row: i32) -> RowCol {
    RowCol::row_endpoint(abs, row, ReferenceStyle::R1C1)
}

pub fn r1c1_col_endpoint(abs: bool, col: i32) -> RowCol {
    RowCol::column_endpoint(abs, col, ReferenceStyle::R1C1)
}

pub fn area(first: RowCol, second: RowCol) -> ReferenceArea {
    ReferenceArea::new(first, second).unwrap()
}

pub fn single_area(cell: RowCol) -> ReferenceArea {
    ReferenceArea::single(cell)
}

pub fn node(kind: NodeKind) -> AstNode {
    AstNode::new(dummy(), kind)
}

pub fn number(value: f64) -> AstNode {
    node(NodeKind::Value(ScalarValue::Number(value)))
}

pub fn logical(value: bool) -> AstNode {
    node(NodeKind::Value(ScalarValue::Logical(value)))
}

pub fn text(value: &str) -> AstNode {
    node(NodeKind::Value(ScalarValue::Text(value.to_string())))
}

pub fn error(value: &str) -> AstNode {
    node(NodeKind::Value(ScalarValue::Error(value.to_string())))
}

pub fn blank() -> AstNode {
    node(NodeKind::Value(ScalarValue::Blank))
}

pub fn reference(reference: ReferenceArea) -> AstNode {
    node(NodeKind::Reference(reference))
}

pub fn sheet_reference(sheet: &str, reference: ReferenceArea) -> AstNode {
    node(NodeKind::SheetReference {
        sheet: sheet.to_string(),
        reference,
    })
}

pub fn bang_reference(reference: ReferenceArea) -> AstNode {
    node(NodeKind::BangReference(reference))
}

pub fn reference_3d(first: &str, last: &str, reference: ReferenceArea) -> AstNode {
    node(NodeKind::Reference3D {
        first_sheet: first.to_string(),
        last_sheet: last.to_string(),
        reference,
    })
}

pub fn external_sheet_reference(wb: i32, sheet: &str, reference: ReferenceArea) -> AstNode {
    node(NodeKind::ExternalSheetReference {
        workbook_index: wb,
        sheet: sheet.to_string(),
        reference,
    })
}

pub fn external_reference_3d(
    wb: i32,
    first: &str,
    last: &str,
    reference: ReferenceArea,
) -> AstNode {
    node(NodeKind::ExternalReference3D {
        workbook_index: wb,
        first_sheet: first.to_string(),
        last_sheet: last.to_string(),
        reference,
    })
}

pub fn function(name: &str, arguments: Vec<AstNode>) -> AstNode {
    node(NodeKind::Function {
        sheet: None,
        name: name.to_string(),
        arguments,
    })
}

pub fn sheet_function(sheet: &str, name: &str, arguments: Vec<AstNode>) -> AstNode {
    node(NodeKind::Function {
        sheet: Some(sheet.to_string()),
        name: name.to_string(),
        arguments,
    })
}

pub fn external_function(
    wb: i32,
    sheet: Option<&str>,
    name: &str,
    arguments: Vec<AstNode>,
) -> AstNode {
    node(NodeKind::ExternalFunction {
        workbook_index: wb,
        sheet: sheet.map(|s| s.to_string()),
        name: name.to_string(),
        arguments,
    })
}

pub fn cell_function(cell: RowCol, arguments: Vec<AstNode>) -> AstNode {
    node(NodeKind::CellFunction { cell, arguments })
}

pub fn structure(
    table: Option<&str>,
    area: StructuredReferenceArea,
    first: Option<&str>,
    last: Option<&str>,
) -> AstNode {
    node(NodeKind::StructureReference {
        table: table.map(|s| s.to_string()),
        area,
        first_column: first.map(|s| s.to_string()),
        last_column: last.map(|s| s.to_string()),
    })
}

pub fn external_structure(
    wb: i32,
    table: &str,
    area: StructuredReferenceArea,
    first: Option<&str>,
    last: Option<&str>,
) -> AstNode {
    node(NodeKind::ExternalStructureReference {
        workbook_index: wb,
        table: table.to_string(),
        area,
        first_column: first.map(|s| s.to_string()),
        last_column: last.map(|s| s.to_string()),
    })
}

pub fn name(value: &str) -> AstNode {
    node(NodeKind::Name(value.to_string()))
}

pub fn sheet_name(sheet: &str, value: &str) -> AstNode {
    node(NodeKind::SheetName {
        sheet: sheet.to_string(),
        name: value.to_string(),
    })
}

pub fn external_name(wb: i32, value: &str) -> AstNode {
    node(NodeKind::ExternalName {
        workbook_index: wb,
        name: value.to_string(),
    })
}

pub fn external_sheet_name(wb: i32, sheet: &str, value: &str) -> AstNode {
    node(NodeKind::ExternalSheetName {
        workbook_index: wb,
        sheet: sheet.to_string(),
        name: value.to_string(),
    })
}

pub fn binary(operation: BinaryOperation, left: AstNode, right: AstNode) -> AstNode {
    node(NodeKind::Binary {
        operation,
        left: Box::new(left),
        right: Box::new(right),
    })
}

pub fn unary(operation: UnaryOperation, operand: AstNode) -> AstNode {
    node(NodeKind::Unary {
        operation,
        operand: Box::new(operand),
    })
}

pub fn parse(formula: &str) -> AstNode {
    parse_a1(formula, &(), &AstFactoryImpl, ParseOptions::default()).unwrap()
}

pub fn parse_r1(formula: &str) -> AstNode {
    parse_r1c1(formula, &(), &AstFactoryImpl, ParseOptions::default()).unwrap()
}

pub fn assert_parses(formula: &str, expected: AstNode) {
    let parsed = parse(formula);
    assert_eq!(expected, parsed, "formula: {}", formula);
}

pub fn assert_error_contains(formula: &str, needle: &str) {
    let err = parse_a1(formula, &(), &AstFactoryImpl, ParseOptions::default())
        .expect_err(&format!("expected error for {}", formula));
    assert!(
        err.message().contains(needle),
        "error for {} was {:?}, expected substring {:?}",
        formula,
        err.message(),
        needle
    );
}
