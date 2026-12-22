//! AST factory trait and the default typed-AST factory.
//!
//! The trait mirrors the upstream `IAstFactory<TScalarValue, TNode, TContext>`.
//! Rust generic parameters become associated types, which lets the same parser
//! be used with the typed AST below or with the formula-transformation
//! `TransformedSymbol` factory in `visitor.rs`.

use crate::ast::{AstNode, NodeKind, ScalarValue, SymbolRange, UnaryOperation};
use crate::reference::{ReferenceArea, RowCol, StructuredReferenceArea};

pub trait AstFactory {
    type Scalar;
    type Node;
    type Context;

    fn logical_value(&self, ctx: &Self::Context, range: SymbolRange, value: bool) -> Self::Scalar;
    fn number_value(&self, ctx: &Self::Context, range: SymbolRange, value: f64) -> Self::Scalar;
    fn text_value(&self, ctx: &Self::Context, range: SymbolRange, text: &str) -> Self::Scalar;
    fn error_value(&self, ctx: &Self::Context, range: SymbolRange, error: &str) -> Self::Scalar;

    fn array_node(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        rows: i32,
        columns: i32,
        elements: Vec<Self::Scalar>,
    ) -> Self::Node;

    fn blank_node(&self, ctx: &Self::Context, range: SymbolRange) -> Self::Node;
    fn logical_node(&self, ctx: &Self::Context, range: SymbolRange, value: bool) -> Self::Node;
    fn number_node(&self, ctx: &Self::Context, range: SymbolRange, value: f64) -> Self::Node;
    fn text_node(&self, ctx: &Self::Context, range: SymbolRange, text: &str) -> Self::Node;
    fn error_node(&self, ctx: &Self::Context, range: SymbolRange, error: &str) -> Self::Node;

    fn reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        reference: ReferenceArea,
    ) -> Self::Node;
    fn sheet_reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        sheet: &str,
        reference: ReferenceArea,
    ) -> Self::Node;
    fn bang_reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        reference: ReferenceArea,
    ) -> Self::Node;
    fn reference_3d(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> Self::Node;
    fn external_sheet_reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        reference: ReferenceArea,
    ) -> Self::Node;
    fn external_reference_3d(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        workbook_index: i32,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> Self::Node;

    fn function(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        function_name: &str,
        arguments: Vec<Self::Node>,
    ) -> Self::Node;
    fn sheet_function(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        sheet_name: &str,
        function_name: &str,
        arguments: Vec<Self::Node>,
    ) -> Self::Node;
    fn external_function(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        workbook_index: i32,
        sheet_name: Option<&str>,
        function_name: &str,
        arguments: Vec<Self::Node>,
    ) -> Self::Node;

    fn cell_function(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        cell: RowCol,
        arguments: Vec<Self::Node>,
    ) -> Self::Node;

    fn structure_reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> Self::Node;
    fn table_structure_reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> Self::Node;
    fn external_structure_reference(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        workbook_index: i32,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> Self::Node;

    fn name(&self, ctx: &Self::Context, range: SymbolRange, name: &str) -> Self::Node;
    fn sheet_name(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        sheet: &str,
        name: &str,
    ) -> Self::Node;
    fn bang_name(&self, ctx: &Self::Context, range: SymbolRange, name: &str) -> Self::Node;
    fn external_name(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        workbook_index: i32,
        name: &str,
    ) -> Self::Node;
    fn external_sheet_name(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        name: &str,
    ) -> Self::Node;

    fn binary_node(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        operation: crate::ast::BinaryOperation,
        left_node: Self::Node,
        right_node: Self::Node,
    ) -> Self::Node;
    fn unary(
        &self,
        ctx: &Self::Context,
        range: SymbolRange,
        operation: UnaryOperation,
        node: Self::Node,
    ) -> Self::Node;
    fn nested(&self, ctx: &Self::Context, range: SymbolRange, node: Self::Node) -> Self::Node;
}

/// Default factory implementing the upstream typed AST (`ScalarValue`,
/// `AstNode`, empty context).
#[derive(Debug, Default, Clone, Copy)]
pub struct AstFactoryImpl;

impl AstFactory for AstFactoryImpl {
    type Scalar = ScalarValue;
    type Node = AstNode;
    type Context = ();

    fn logical_value(&self, _: &(), range: SymbolRange, value: bool) -> ScalarValue {
        let _ = range;
        ScalarValue::Logical(value)
    }

    fn number_value(&self, _: &(), range: SymbolRange, value: f64) -> ScalarValue {
        let _ = range;
        ScalarValue::Number(value)
    }

    fn text_value(&self, _: &(), range: SymbolRange, text: &str) -> ScalarValue {
        let _ = range;
        ScalarValue::Text(text.to_string())
    }

    fn error_value(&self, _: &(), range: SymbolRange, error: &str) -> ScalarValue {
        let _ = range;
        ScalarValue::Error(error.to_string())
    }

    fn array_node(
        &self,
        _: &(),
        range: SymbolRange,
        rows: i32,
        columns: i32,
        elements: Vec<ScalarValue>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Array {
                rows,
                columns,
                elements,
            },
        )
    }

    fn blank_node(&self, _: &(), range: SymbolRange) -> AstNode {
        AstNode::new(range, NodeKind::Value(ScalarValue::Blank))
    }

    fn logical_node(&self, _: &(), range: SymbolRange, value: bool) -> AstNode {
        AstNode::new(range, NodeKind::Value(ScalarValue::Logical(value)))
    }

    fn number_node(&self, _: &(), range: SymbolRange, value: f64) -> AstNode {
        AstNode::new(range, NodeKind::Value(ScalarValue::Number(value)))
    }

    fn text_node(&self, _: &(), range: SymbolRange, text: &str) -> AstNode {
        AstNode::new(range, NodeKind::Value(ScalarValue::Text(text.to_string())))
    }

    fn error_node(&self, _: &(), range: SymbolRange, error: &str) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Value(ScalarValue::Error(error.to_string())),
        )
    }

    fn reference(&self, _: &(), range: SymbolRange, reference: ReferenceArea) -> AstNode {
        AstNode::new(range, NodeKind::Reference(reference))
    }

    fn sheet_reference(
        &self,
        _: &(),
        range: SymbolRange,
        sheet: &str,
        reference: ReferenceArea,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::SheetReference {
                sheet: sheet.to_string(),
                reference,
            },
        )
    }

    fn bang_reference(&self, _: &(), range: SymbolRange, reference: ReferenceArea) -> AstNode {
        AstNode::new(range, NodeKind::BangReference(reference))
    }

    fn reference_3d(
        &self,
        _: &(),
        range: SymbolRange,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Reference3D {
                first_sheet: first_sheet.to_string(),
                last_sheet: last_sheet.to_string(),
                reference,
            },
        )
    }

    fn external_sheet_reference(
        &self,
        _: &(),
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        reference: ReferenceArea,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::ExternalSheetReference {
                workbook_index,
                sheet: sheet.to_string(),
                reference,
            },
        )
    }

    fn external_reference_3d(
        &self,
        _: &(),
        range: SymbolRange,
        workbook_index: i32,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::ExternalReference3D {
                workbook_index,
                first_sheet: first_sheet.to_string(),
                last_sheet: last_sheet.to_string(),
                reference,
            },
        )
    }

    fn function(
        &self,
        _: &(),
        range: SymbolRange,
        function_name: &str,
        arguments: Vec<AstNode>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Function {
                sheet: None,
                name: function_name.to_string(),
                arguments,
            },
        )
    }

    fn sheet_function(
        &self,
        _: &(),
        range: SymbolRange,
        sheet_name: &str,
        function_name: &str,
        arguments: Vec<AstNode>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Function {
                sheet: Some(sheet_name.to_string()),
                name: function_name.to_string(),
                arguments,
            },
        )
    }

    fn external_function(
        &self,
        _: &(),
        range: SymbolRange,
        workbook_index: i32,
        sheet_name: Option<&str>,
        function_name: &str,
        arguments: Vec<AstNode>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::ExternalFunction {
                workbook_index,
                sheet: sheet_name.map(|s| s.to_string()),
                name: function_name.to_string(),
                arguments,
            },
        )
    }

    fn cell_function(
        &self,
        _: &(),
        range: SymbolRange,
        cell: RowCol,
        arguments: Vec<AstNode>,
    ) -> AstNode {
        AstNode::new(range, NodeKind::CellFunction { cell, arguments })
    }

    fn structure_reference(
        &self,
        _: &(),
        range: SymbolRange,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::StructureReference {
                table: None,
                area,
                first_column: first_column.map(|s| s.to_string()),
                last_column: last_column.map(|s| s.to_string()),
            },
        )
    }

    fn table_structure_reference(
        &self,
        _: &(),
        range: SymbolRange,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::StructureReference {
                table: Some(table.to_string()),
                area,
                first_column: first_column.map(|s| s.to_string()),
                last_column: last_column.map(|s| s.to_string()),
            },
        )
    }

    fn external_structure_reference(
        &self,
        _: &(),
        range: SymbolRange,
        workbook_index: i32,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::ExternalStructureReference {
                workbook_index,
                table: table.to_string(),
                area,
                first_column: first_column.map(|s| s.to_string()),
                last_column: last_column.map(|s| s.to_string()),
            },
        )
    }

    fn name(&self, _: &(), range: SymbolRange, name: &str) -> AstNode {
        AstNode::new(range, NodeKind::Name(name.to_string()))
    }

    fn sheet_name(&self, _: &(), range: SymbolRange, sheet: &str, name: &str) -> AstNode {
        AstNode::new(
            range,
            NodeKind::SheetName {
                sheet: sheet.to_string(),
                name: name.to_string(),
            },
        )
    }

    fn bang_name(&self, _: &(), range: SymbolRange, name: &str) -> AstNode {
        AstNode::new(range, NodeKind::BangName(name.to_string()))
    }

    fn external_name(
        &self,
        _: &(),
        range: SymbolRange,
        workbook_index: i32,
        name: &str,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::ExternalName {
                workbook_index,
                name: name.to_string(),
            },
        )
    }

    fn external_sheet_name(
        &self,
        _: &(),
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        name: &str,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::ExternalSheetName {
                workbook_index,
                sheet: sheet.to_string(),
                name: name.to_string(),
            },
        )
    }

    fn binary_node(
        &self,
        _: &(),
        range: SymbolRange,
        operation: crate::ast::BinaryOperation,
        left_node: AstNode,
        right_node: AstNode,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Binary {
                operation,
                left: Box::new(left_node),
                right: Box::new(right_node),
            },
        )
    }

    fn unary(
        &self,
        _: &(),
        range: SymbolRange,
        operation: UnaryOperation,
        node: AstNode,
    ) -> AstNode {
        AstNode::new(
            range,
            NodeKind::Unary {
                operation,
                operand: Box::new(node),
            },
        )
    }

    fn nested(&self, _: &(), range: SymbolRange, node: AstNode) -> AstNode {
        // The upstream typed AST omits nested nodes; keep that behaviour.
        let _ = range;
        node
    }
}
