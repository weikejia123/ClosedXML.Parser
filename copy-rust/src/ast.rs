//! Abstract syntax tree for Excel formulas.
//!
//! The node model carries the same semantic fields as the upstream C# AST.
//! `AstNode` also stores a source `SymbolRange` for traceability; equality
//! (`PartialEq`) compares only the semantic kind, because the upstream AST
//! records do not store ranges.

use crate::reference::{ReferenceArea, ReferenceStyle, RowCol, StructuredReferenceArea};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SymbolRange {
    pub start: usize,
    pub end: usize,
}

impl SymbolRange {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }

    pub fn extend_right(self, right: SymbolRange) -> SymbolRange {
        SymbolRange::new(self.start, right.end)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOperation {
    Concat,
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Power,
    GreaterOrEqualThan,
    LessOrEqualThan,
    LessThan,
    GreaterThan,
    NotEqual,
    Equal,
    Union,
    Intersection,
    Range,
}

impl BinaryOperation {
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOperation::Concat => "&",
            BinaryOperation::Addition => "+",
            BinaryOperation::Subtraction => "-",
            BinaryOperation::Multiplication => "*",
            BinaryOperation::Division => "/",
            BinaryOperation::Power => "^",
            BinaryOperation::GreaterOrEqualThan => ">=",
            BinaryOperation::LessOrEqualThan => "<=",
            BinaryOperation::LessThan => "<",
            BinaryOperation::GreaterThan => ">",
            BinaryOperation::NotEqual => "!=",
            BinaryOperation::Equal => "=",
            BinaryOperation::Union => "union",
            BinaryOperation::Intersection => "intersection",
            BinaryOperation::Range => "range",
        }
    }

    pub fn json_name(self) -> &'static str {
        match self {
            BinaryOperation::Concat => "concat",
            BinaryOperation::Addition => "add",
            BinaryOperation::Subtraction => "subtract",
            BinaryOperation::Multiplication => "multiply",
            BinaryOperation::Division => "divide",
            BinaryOperation::Power => "power",
            BinaryOperation::GreaterOrEqualThan => "greaterOrEqual",
            BinaryOperation::LessOrEqualThan => "lessOrEqual",
            BinaryOperation::LessThan => "less",
            BinaryOperation::GreaterThan => "greater",
            BinaryOperation::NotEqual => "notEqual",
            BinaryOperation::Equal => "equal",
            BinaryOperation::Union => "union",
            BinaryOperation::Intersection => "intersection",
            BinaryOperation::Range => "range",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOperation {
    Plus,
    Minus,
    Percent,
    ImplicitIntersection,
    SpillRange,
}

impl UnaryOperation {
    pub fn display(self) -> &'static str {
        match self {
            UnaryOperation::Plus => "+",
            UnaryOperation::Minus => "-",
            UnaryOperation::Percent => "%",
            UnaryOperation::ImplicitIntersection => "Implicit intersection",
            UnaryOperation::SpillRange => "Spill",
        }
    }

    pub fn json_name(self) -> &'static str {
        match self {
            UnaryOperation::Plus => "plus",
            UnaryOperation::Minus => "minus",
            UnaryOperation::Percent => "percent",
            UnaryOperation::ImplicitIntersection => "implicitIntersection",
            UnaryOperation::SpillRange => "spill",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScalarValue {
    Blank,
    Logical(bool),
    Number(f64),
    Text(String),
    Error(String),
}

impl ScalarValue {
    pub fn display(&self) -> String {
        match self {
            ScalarValue::Blank => String::new(),
            ScalarValue::Logical(v) => if *v { "True" } else { "False" }.to_string(),
            ScalarValue::Number(v) => format_number(*v),
            ScalarValue::Text(v) => v.clone(),
            ScalarValue::Error(v) => v.clone(),
        }
    }

    pub fn text_type(&self) -> &'static str {
        match self {
            ScalarValue::Blank => "blank",
            ScalarValue::Logical(_) => "logical",
            ScalarValue::Number(_) => "number",
            ScalarValue::Text(_) => "text",
            ScalarValue::Error(_) => "error",
        }
    }
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let abs = value.abs();
    // The upstream C# `double.ToString()` uses general formatting: decimal
    // notation for 1e-4 <= |v| < 1e17, scientific notation outside that range.
    if abs != 0.0 && (abs < 1e-4 || abs >= 1e17) {
        let raw = format!("{:e}", value);
        let (mantissa, exponent) = raw.split_once('e').unwrap_or((raw.as_str(), "0"));
        let exp_value: i32 = exponent.parse().unwrap_or(0);
        return format!(
            "{}E{}{:02}",
            mantissa,
            if exp_value >= 0 { "+" } else { "-" },
            exp_value.abs()
        );
    }
    value.to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    Value(ScalarValue),
    Array {
        rows: i32,
        columns: i32,
        elements: Vec<ScalarValue>,
    },
    Reference(ReferenceArea),
    SheetReference {
        sheet: String,
        reference: ReferenceArea,
    },
    BangReference(ReferenceArea),
    Reference3D {
        first_sheet: String,
        last_sheet: String,
        reference: ReferenceArea,
    },
    ExternalSheetReference {
        workbook_index: i32,
        sheet: String,
        reference: ReferenceArea,
    },
    ExternalReference3D {
        workbook_index: i32,
        first_sheet: String,
        last_sheet: String,
        reference: ReferenceArea,
    },
    Function {
        sheet: Option<String>,
        name: String,
        arguments: Vec<AstNode>,
    },
    ExternalFunction {
        workbook_index: i32,
        sheet: Option<String>,
        name: String,
        arguments: Vec<AstNode>,
    },
    CellFunction {
        cell: RowCol,
        arguments: Vec<AstNode>,
    },
    StructureReference {
        table: Option<String>,
        area: StructuredReferenceArea,
        first_column: Option<String>,
        last_column: Option<String>,
    },
    ExternalStructureReference {
        workbook_index: i32,
        table: String,
        area: StructuredReferenceArea,
        first_column: Option<String>,
        last_column: Option<String>,
    },
    Name(String),
    SheetName {
        sheet: String,
        name: String,
    },
    BangName(String),
    ExternalName {
        workbook_index: i32,
        name: String,
    },
    ExternalSheetName {
        workbook_index: i32,
        sheet: String,
        name: String,
    },
    Binary {
        operation: BinaryOperation,
        left: Box<AstNode>,
        right: Box<AstNode>,
    },
    Unary {
        operation: UnaryOperation,
        operand: Box<AstNode>,
    },
}

#[derive(Debug, Clone)]
pub struct AstNode {
    pub range: SymbolRange,
    pub kind: NodeKind,
}

impl AstNode {
    pub fn new(range: SymbolRange, kind: NodeKind) -> Self {
        Self { range, kind }
    }

    pub fn type_name(&self) -> &'static str {
        match &self.kind {
            NodeKind::Value(_) => "value",
            NodeKind::Array { .. } => "array",
            NodeKind::Reference(_) => "reference",
            NodeKind::SheetReference { .. } => "sheetReference",
            NodeKind::BangReference(_) => "bangReference",
            NodeKind::Reference3D { .. } => "reference3D",
            NodeKind::ExternalSheetReference { .. } => "externalSheetReference",
            NodeKind::ExternalReference3D { .. } => "externalReference3D",
            NodeKind::Function { .. } => "function",
            NodeKind::ExternalFunction { .. } => "externalFunction",
            NodeKind::CellFunction { .. } => "cellFunction",
            NodeKind::StructureReference { .. } => "structureReference",
            NodeKind::ExternalStructureReference { .. } => "externalStructureReference",
            NodeKind::Name(_) => "name",
            NodeKind::SheetName { .. } => "sheetName",
            NodeKind::BangName(_) => "bangName",
            NodeKind::ExternalName { .. } => "externalName",
            NodeKind::ExternalSheetName { .. } => "externalSheetName",
            NodeKind::Binary { .. } => "binary",
            NodeKind::Unary { .. } => "unary",
        }
    }

    pub fn children(&self) -> Vec<&AstNode> {
        match &self.kind {
            NodeKind::Function { arguments, .. }
            | NodeKind::ExternalFunction { arguments, .. }
            | NodeKind::CellFunction { arguments, .. } => arguments.iter().collect(),
            NodeKind::Binary { left, right, .. } => vec![left, right],
            NodeKind::Unary { operand, .. } => vec![operand],
            _ => Vec::new(),
        }
    }

    /// Render the node in the same way as the upstream `GetDisplayString`.
    pub fn display(&self, style: ReferenceStyle) -> String {
        match &self.kind {
            NodeKind::Value(v) => v.display(),
            NodeKind::Array {
                rows,
                columns,
                elements,
            } => {
                let mut out = String::from("{");
                let mut idx = 0usize;
                if let Some(value) = elements.get(idx) {
                    out.push_str(&value.display());
                }
                idx += 1;
                for _ in 1..*columns {
                    out.push(',');
                    if let Some(value) = elements.get(idx) {
                        out.push_str(&value.display());
                    }
                    idx += 1;
                }
                for _ in 1..*rows {
                    out.push(';');
                    if let Some(value) = elements.get(idx) {
                        out.push_str(&value.display());
                    }
                    idx += 1;
                    for _ in 1..*columns {
                        out.push(',');
                        if let Some(value) = elements.get(idx) {
                            out.push_str(&value.display());
                        }
                        idx += 1;
                    }
                }
                out.push('}');
                out
            }
            NodeKind::Reference(r) => r.display(style),
            NodeKind::SheetReference { sheet, reference } => {
                format!("{}!{}", sheet, reference.display(style))
            }
            NodeKind::BangReference(r) => format!("!{}", r.display(style)),
            NodeKind::Reference3D {
                first_sheet,
                last_sheet,
                reference,
            } => format!(
                "{}:{}!{}",
                first_sheet,
                last_sheet,
                reference.display(style)
            ),
            NodeKind::ExternalSheetReference {
                workbook_index,
                sheet,
                reference,
            } => format!("[{}]{}!{}", workbook_index, sheet, reference.display(style)),
            NodeKind::ExternalReference3D {
                workbook_index,
                first_sheet,
                last_sheet,
                reference,
            } => format!(
                "[{}]{}:{}!{}",
                workbook_index,
                first_sheet,
                last_sheet,
                reference.display(style)
            ),
            NodeKind::Function { sheet, name, .. } => match sheet {
                Some(s) => format!("{}!{}", s, name),
                None => name.clone(),
            },
            NodeKind::ExternalFunction {
                workbook_index,
                sheet,
                name,
                ..
            } => match sheet {
                Some(s) => format!("[{}]{}!{}", workbook_index, s, name),
                None => format!("[{}]!{}", workbook_index, name),
            },
            NodeKind::CellFunction { cell, .. } => cell.display(style),
            NodeKind::StructureReference {
                table,
                area,
                first_column,
                last_column,
            } => structure_reference_display(
                table.as_ref(),
                *area,
                first_column.as_ref(),
                last_column.as_ref(),
            ),
            NodeKind::ExternalStructureReference {
                workbook_index,
                table,
                area,
                first_column,
                last_column,
            } => {
                let mut out = format!("[{}]{}", workbook_index, table);
                if area.is_none() && first_column.is_none() && last_column.is_none() {
                    out.push_str("[]");
                    return out;
                }
                out.push_str(&structure_reference_display(
                    None,
                    *area,
                    first_column.as_ref(),
                    last_column.as_ref(),
                ));
                out
            }
            NodeKind::Name(name) => name.clone(),
            NodeKind::SheetName { sheet, name } => {
                let sheet_text = crate::name_utils::quote_sheet_name(sheet);
                format!("{}!{}", sheet_text, name)
            }
            NodeKind::BangName(name) => format!("!{}", name),
            NodeKind::ExternalName {
                workbook_index,
                name,
            } => format!("[{}]!{}", workbook_index, name),
            NodeKind::ExternalSheetName {
                workbook_index,
                sheet,
                name,
            } => format!("[{}]{}!{}", workbook_index, sheet, name),
            NodeKind::Binary { operation, .. } => operation.symbol().to_string(),
            NodeKind::Unary { operation, .. } => operation.display().to_string(),
        }
    }
}

fn structure_reference_display(
    table: Option<&String>,
    area: StructuredReferenceArea,
    first_column: Option<&String>,
    last_column: Option<&String>,
) -> String {
    let mut out = String::new();
    if let Some(t) = table {
        out.push_str(t);
    }
    out.push('[');
    let mut parts: Vec<String> = Vec::new();
    if !area.is_none() {
        parts.push(area.display_string());
    }
    if let Some(c) = first_column {
        parts.push(format!("[{}]", c));
    }
    if let Some(c) = last_column {
        parts.push(format!("[{}]", c));
    }
    out.push_str(&parts.join(","));
    out.push(']');
    out
}

impl PartialEq for AstNode {
    fn eq(&self, other: &Self) -> bool {
        // Ranges are diagnostic metadata; structural equality mirrors the
        // upstream C# AST records, which do not store ranges.
        self.kind == other.kind
    }
}

impl Drop for AstNode {
    fn drop(&mut self) {
        // Rust's default recursive drop would overflow on a deep left-associative
        // formula chain (e.g. 20k additions).  Drop the tree iteratively.
        let kind = std::mem::replace(&mut self.kind, NodeKind::Name(String::new()));
        let mut stack: Vec<AstNode> = Vec::new();
        collect_children(kind, &mut stack);
        while let Some(mut node) = stack.pop() {
            let kind = std::mem::replace(&mut node.kind, NodeKind::Name(String::new()));
            collect_children(kind, &mut stack);
        }
    }
}

fn collect_children(kind: NodeKind, stack: &mut Vec<AstNode>) {
    match kind {
        NodeKind::Binary { left, right, .. } => {
            stack.push(*left);
            stack.push(*right);
        }
        NodeKind::Unary { operand, .. } => stack.push(*operand),
        NodeKind::Function { arguments, .. }
        | NodeKind::ExternalFunction { arguments, .. }
        | NodeKind::CellFunction { arguments, .. } => {
            stack.extend(arguments);
        }
        _ => {}
    }
}
