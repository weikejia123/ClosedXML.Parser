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

#[derive(Debug)]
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
        // upstream C# AST records, which do not store ranges.  Traverse
        // iteratively so deep left-associative trees cannot overflow the stack.
        let mut stack: Vec<(&AstNode, &AstNode)> = vec![(self, other)];
        while let Some((left, right)) = stack.pop() {
            if !shallow_kind_eq(&left.kind, &right.kind) {
                return false;
            }
            match (&left.kind, &right.kind) {
                (
                    NodeKind::Binary {
                        left: left_child,
                        right: right_child,
                        ..
                    },
                    NodeKind::Binary {
                        left: other_left,
                        right: other_right,
                        ..
                    },
                ) => {
                    stack.push((left_child, other_left));
                    stack.push((right_child, other_right));
                }
                (
                    NodeKind::Unary { operand, .. },
                    NodeKind::Unary {
                        operand: other_operand,
                        ..
                    },
                ) => {
                    stack.push((operand, other_operand));
                }
                (
                    NodeKind::Function { arguments, .. },
                    NodeKind::Function {
                        arguments: other_arguments,
                        ..
                    },
                ) => {
                    if arguments.len() != other_arguments.len() {
                        return false;
                    }
                    for (a, b) in arguments.iter().zip(other_arguments.iter()) {
                        stack.push((a, b));
                    }
                }
                (
                    NodeKind::ExternalFunction { arguments, .. },
                    NodeKind::ExternalFunction {
                        arguments: other_arguments,
                        ..
                    },
                ) => {
                    if arguments.len() != other_arguments.len() {
                        return false;
                    }
                    for (a, b) in arguments.iter().zip(other_arguments.iter()) {
                        stack.push((a, b));
                    }
                }
                (
                    NodeKind::CellFunction { arguments, .. },
                    NodeKind::CellFunction {
                        arguments: other_arguments,
                        ..
                    },
                ) => {
                    if arguments.len() != other_arguments.len() {
                        return false;
                    }
                    for (a, b) in arguments.iter().zip(other_arguments.iter()) {
                        stack.push((a, b));
                    }
                }
                _ => {}
            }
        }
        true
    }
}

fn shallow_kind_eq(left: &NodeKind, right: &NodeKind) -> bool {
    match (left, right) {
        (NodeKind::Value(a), NodeKind::Value(b)) => a == b,
        (
            NodeKind::Array {
                rows: r1,
                columns: c1,
                elements: e1,
            },
            NodeKind::Array {
                rows: r2,
                columns: c2,
                elements: e2,
            },
        ) => r1 == r2 && c1 == c2 && e1 == e2,
        (NodeKind::Reference(a), NodeKind::Reference(b)) => a == b,
        (
            NodeKind::SheetReference {
                sheet: s1,
                reference: r1,
            },
            NodeKind::SheetReference {
                sheet: s2,
                reference: r2,
            },
        ) => s1 == s2 && r1 == r2,
        (NodeKind::BangReference(a), NodeKind::BangReference(b)) => a == b,
        (
            NodeKind::Reference3D {
                first_sheet: f1,
                last_sheet: l1,
                reference: r1,
            },
            NodeKind::Reference3D {
                first_sheet: f2,
                last_sheet: l2,
                reference: r2,
            },
        ) => f1 == f2 && l1 == l2 && r1 == r2,
        (
            NodeKind::ExternalSheetReference {
                workbook_index: w1,
                sheet: s1,
                reference: r1,
            },
            NodeKind::ExternalSheetReference {
                workbook_index: w2,
                sheet: s2,
                reference: r2,
            },
        ) => w1 == w2 && s1 == s2 && r1 == r2,
        (
            NodeKind::ExternalReference3D {
                workbook_index: w1,
                first_sheet: f1,
                last_sheet: l1,
                reference: r1,
            },
            NodeKind::ExternalReference3D {
                workbook_index: w2,
                first_sheet: f2,
                last_sheet: l2,
                reference: r2,
            },
        ) => w1 == w2 && f1 == f2 && l1 == l2 && r1 == r2,
        (
            NodeKind::Function {
                sheet: s1,
                name: n1,
                ..
            },
            NodeKind::Function {
                sheet: s2,
                name: n2,
                ..
            },
        ) => s1 == s2 && n1 == n2,
        (
            NodeKind::ExternalFunction {
                workbook_index: w1,
                sheet: s1,
                name: n1,
                ..
            },
            NodeKind::ExternalFunction {
                workbook_index: w2,
                sheet: s2,
                name: n2,
                ..
            },
        ) => w1 == w2 && s1 == s2 && n1 == n2,
        (NodeKind::CellFunction { cell: c1, .. }, NodeKind::CellFunction { cell: c2, .. }) => {
            c1 == c2
        }
        (
            NodeKind::StructureReference {
                table: t1,
                area: a1,
                first_column: f1,
                last_column: l1,
            },
            NodeKind::StructureReference {
                table: t2,
                area: a2,
                first_column: f2,
                last_column: l2,
            },
        ) => t1 == t2 && a1 == a2 && f1 == f2 && l1 == l2,
        (
            NodeKind::ExternalStructureReference {
                workbook_index: w1,
                table: t1,
                area: a1,
                first_column: f1,
                last_column: l1,
            },
            NodeKind::ExternalStructureReference {
                workbook_index: w2,
                table: t2,
                area: a2,
                first_column: f2,
                last_column: l2,
            },
        ) => w1 == w2 && t1 == t2 && a1 == a2 && f1 == f2 && l1 == l2,
        (NodeKind::Name(a), NodeKind::Name(b)) => a == b,
        (
            NodeKind::SheetName {
                sheet: s1,
                name: n1,
            },
            NodeKind::SheetName {
                sheet: s2,
                name: n2,
            },
        ) => s1 == s2 && n1 == n2,
        (NodeKind::BangName(a), NodeKind::BangName(b)) => a == b,
        (
            NodeKind::ExternalName {
                workbook_index: w1,
                name: n1,
            },
            NodeKind::ExternalName {
                workbook_index: w2,
                name: n2,
            },
        ) => w1 == w2 && n1 == n2,
        (
            NodeKind::ExternalSheetName {
                workbook_index: w1,
                sheet: s1,
                name: n1,
            },
            NodeKind::ExternalSheetName {
                workbook_index: w2,
                sheet: s2,
                name: n2,
            },
        ) => w1 == w2 && s1 == s2 && n1 == n2,
        (NodeKind::Binary { operation: o1, .. }, NodeKind::Binary { operation: o2, .. }) => {
            o1 == o2
        }
        (NodeKind::Unary { operation: o1, .. }, NodeKind::Unary { operation: o2, .. }) => o1 == o2,
        _ => false,
    }
}

#[derive(Debug, Clone, Copy)]
enum ChildSlot {
    Left,
    Right,
    Operand,
    Arguments,
}

struct CloneFrame<'a> {
    range: SymbolRange,
    kind: NodeKind,
    children: Vec<&'a AstNode>,
    groups: Vec<(ChildSlot, usize, usize)>,
}

impl Clone for AstNode {
    fn clone(&self) -> Self {
        enum Task<'a> {
            Enter(&'a AstNode),
            Exit(CloneFrame<'a>),
        }

        let mut tasks: Vec<Task<'_>> = vec![Task::Enter(self)];
        let mut results: Vec<AstNode> = Vec::new();

        while let Some(task) = tasks.pop() {
            match task {
                Task::Enter(node) => {
                    let frame = clone_frame(node);
                    let children = frame.children.clone();
                    tasks.push(Task::Exit(frame));
                    for child in children.iter().rev() {
                        tasks.push(Task::Enter(child));
                    }
                }
                Task::Exit(mut frame) => {
                    for (slot, _start, count) in frame.groups.iter().rev() {
                        let mut values = Vec::with_capacity(*count);
                        for _ in 0..*count {
                            values.push(results.pop().expect("cloned child result"));
                        }
                        values.reverse();
                        attach_children(&mut frame.kind, *slot, values);
                    }
                    results.push(AstNode::new(frame.range, frame.kind));
                }
            }
        }

        results.pop().expect("cloned root result")
    }
}

fn placeholder_node() -> AstNode {
    AstNode::new(SymbolRange::default(), NodeKind::Name(String::new()))
}

fn clone_frame<'a>(node: &'a AstNode) -> CloneFrame<'a> {
    let mut children: Vec<&'a AstNode> = Vec::new();
    let mut groups: Vec<(ChildSlot, usize, usize)> = Vec::new();

    let kind = match &node.kind {
        NodeKind::Value(value) => NodeKind::Value(value.clone()),
        NodeKind::Array {
            rows,
            columns,
            elements,
        } => NodeKind::Array {
            rows: *rows,
            columns: *columns,
            elements: elements.clone(),
        },
        NodeKind::Reference(reference) => NodeKind::Reference(*reference),
        NodeKind::SheetReference { sheet, reference } => NodeKind::SheetReference {
            sheet: sheet.clone(),
            reference: *reference,
        },
        NodeKind::BangReference(reference) => NodeKind::BangReference(*reference),
        NodeKind::Reference3D {
            first_sheet,
            last_sheet,
            reference,
        } => NodeKind::Reference3D {
            first_sheet: first_sheet.clone(),
            last_sheet: last_sheet.clone(),
            reference: *reference,
        },
        NodeKind::ExternalSheetReference {
            workbook_index,
            sheet,
            reference,
        } => NodeKind::ExternalSheetReference {
            workbook_index: *workbook_index,
            sheet: sheet.clone(),
            reference: *reference,
        },
        NodeKind::ExternalReference3D {
            workbook_index,
            first_sheet,
            last_sheet,
            reference,
        } => NodeKind::ExternalReference3D {
            workbook_index: *workbook_index,
            first_sheet: first_sheet.clone(),
            last_sheet: last_sheet.clone(),
            reference: *reference,
        },
        NodeKind::Function {
            sheet,
            name,
            arguments,
        } => {
            for argument in arguments {
                children.push(argument);
            }
            if !arguments.is_empty() {
                groups.push((ChildSlot::Arguments, 0, arguments.len()));
            }
            NodeKind::Function {
                sheet: sheet.clone(),
                name: name.clone(),
                arguments: Vec::new(),
            }
        }
        NodeKind::ExternalFunction {
            workbook_index,
            sheet,
            name,
            arguments,
        } => {
            for argument in arguments {
                children.push(argument);
            }
            if !arguments.is_empty() {
                groups.push((ChildSlot::Arguments, 0, arguments.len()));
            }
            NodeKind::ExternalFunction {
                workbook_index: *workbook_index,
                sheet: sheet.clone(),
                name: name.clone(),
                arguments: Vec::new(),
            }
        }
        NodeKind::CellFunction { cell, arguments } => {
            for argument in arguments {
                children.push(argument);
            }
            if !arguments.is_empty() {
                groups.push((ChildSlot::Arguments, 0, arguments.len()));
            }
            NodeKind::CellFunction {
                cell: *cell,
                arguments: Vec::new(),
            }
        }
        NodeKind::StructureReference {
            table,
            area,
            first_column,
            last_column,
        } => NodeKind::StructureReference {
            table: table.clone(),
            area: *area,
            first_column: first_column.clone(),
            last_column: last_column.clone(),
        },
        NodeKind::ExternalStructureReference {
            workbook_index,
            table,
            area,
            first_column,
            last_column,
        } => NodeKind::ExternalStructureReference {
            workbook_index: *workbook_index,
            table: table.clone(),
            area: *area,
            first_column: first_column.clone(),
            last_column: last_column.clone(),
        },
        NodeKind::Name(name) => NodeKind::Name(name.clone()),
        NodeKind::SheetName { sheet, name } => NodeKind::SheetName {
            sheet: sheet.clone(),
            name: name.clone(),
        },
        NodeKind::BangName(name) => NodeKind::BangName(name.clone()),
        NodeKind::ExternalName {
            workbook_index,
            name,
        } => NodeKind::ExternalName {
            workbook_index: *workbook_index,
            name: name.clone(),
        },
        NodeKind::ExternalSheetName {
            workbook_index,
            sheet,
            name,
        } => NodeKind::ExternalSheetName {
            workbook_index: *workbook_index,
            sheet: sheet.clone(),
            name: name.clone(),
        },
        NodeKind::Binary {
            operation,
            left,
            right,
        } => {
            children.push(left);
            children.push(right);
            groups.push((ChildSlot::Left, 0, 1));
            groups.push((ChildSlot::Right, 1, 1));
            NodeKind::Binary {
                operation: *operation,
                left: Box::new(placeholder_node()),
                right: Box::new(placeholder_node()),
            }
        }
        NodeKind::Unary { operation, operand } => {
            children.push(operand);
            groups.push((ChildSlot::Operand, 0, 1));
            NodeKind::Unary {
                operation: *operation,
                operand: Box::new(placeholder_node()),
            }
        }
    };

    CloneFrame {
        range: node.range,
        kind,
        children,
        groups,
    }
}

fn attach_children(kind: &mut NodeKind, slot: ChildSlot, mut values: Vec<AstNode>) {
    match (slot, kind) {
        (ChildSlot::Left, NodeKind::Binary { left, .. }) => {
            *left = Box::new(values.pop().expect("left child"));
        }
        (ChildSlot::Right, NodeKind::Binary { right, .. }) => {
            *right = Box::new(values.pop().expect("right child"));
        }
        (ChildSlot::Operand, NodeKind::Unary { operand, .. }) => {
            *operand = Box::new(values.pop().expect("operand"));
        }
        (
            ChildSlot::Arguments,
            NodeKind::Function { arguments, .. }
            | NodeKind::ExternalFunction { arguments, .. }
            | NodeKind::CellFunction { arguments, .. },
        ) => {
            *arguments = values;
        }
        _ => {}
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
