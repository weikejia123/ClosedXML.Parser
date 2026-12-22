//! Generic reference extraction from an AST.
//!
//! This is deliberately workbook-independent: it reports what the formula
//! literally contains, and how much context is needed to resolve it.  It does
//! not perform dependency solving or calculation.
//!
//! The model distinguishes three things that are easy to conflate:
//! * a direct literal reference (`A1`, `Sheet!A1`, `Table[#Data]`, a name),
//! * a reference used as an argument of a dynamic function (`INDIRECT`, `OFFSET`),
//! * the dynamic target produced by that function.

use crate::ast::{AstNode, NodeKind, SymbolRange};
use crate::reference::{
    ReferenceArea, ReferenceAxisType, ReferenceStyle, RowCol, StructuredReferenceArea,
};

/// How much external context is needed to turn an occurrence into cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    /// A fixed area; no anchor or table context is needed.
    Static,
    /// Resolves only with a formula anchor (relative R1C1) or table context
    /// (structured `#This Row`).
    Contextual,
    /// Symbolic or computed: defined names and dynamic function targets.
    Dynamic,
}

impl ReferenceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ReferenceKind::Static => "static",
            ReferenceKind::Contextual => "contextual",
            ReferenceKind::Dynamic => "dynamic",
        }
    }
}

/// The role of an occurrence in the formula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceRole {
    /// The occurrence is itself the reference being used.
    Direct,
    /// The occurrence is an argument that feeds a dynamic target.
    DynamicArgument,
    /// The occurrence is the dynamic target produced by `INDIRECT`/`OFFSET`.
    DynamicTarget,
}

impl ReferenceRole {
    pub fn as_str(self) -> &'static str {
        match self {
            ReferenceRole::Direct => "direct",
            ReferenceRole::DynamicArgument => "dynamicArgument",
            ReferenceRole::DynamicTarget => "dynamicTarget",
        }
    }
}

/// One literal reference occurrence in the AST.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtractedReference {
    pub kind: ReferenceKind,
    pub role: ReferenceRole,
    pub node_type: &'static str,
    pub range: SymbolRange,
    pub sheet: Option<String>,
    pub first_sheet: Option<String>,
    pub last_sheet: Option<String>,
    pub workbook_index: Option<i32>,
    pub area: Option<ReferenceArea>,
    pub cell: Option<RowCol>,
    pub structured_area: Option<StructuredReferenceArea>,
    pub table: Option<String>,
    pub first_column: Option<String>,
    pub last_column: Option<String>,
    pub is_external: bool,
    pub is_3d: bool,
    pub name: Option<String>,
    pub dynamic_parent: Option<String>,
}

impl ExtractedReference {
    fn base(
        node_type: &'static str,
        range: SymbolRange,
        kind: ReferenceKind,
        role: ReferenceRole,
    ) -> Self {
        Self {
            kind,
            role,
            node_type,
            range,
            sheet: None,
            first_sheet: None,
            last_sheet: None,
            workbook_index: None,
            area: None,
            cell: None,
            structured_area: None,
            table: None,
            first_column: None,
            last_column: None,
            is_external: false,
            is_3d: false,
            name: None,
            dynamic_parent: None,
        }
    }
}

fn area_kind(area: ReferenceArea) -> ReferenceKind {
    if area.style() == ReferenceStyle::R1C1
        && (area.first.row_type == ReferenceAxisType::Relative
            || area.first.column_type == ReferenceAxisType::Relative
            || area.second.row_type == ReferenceAxisType::Relative
            || area.second.column_type == ReferenceAxisType::Relative)
    {
        ReferenceKind::Contextual
    } else {
        ReferenceKind::Static
    }
}

fn cell_kind(cell: RowCol) -> ReferenceKind {
    if cell.style == ReferenceStyle::R1C1
        && (cell.row_type == ReferenceAxisType::Relative
            || cell.column_type == ReferenceAxisType::Relative)
    {
        ReferenceKind::Contextual
    } else {
        ReferenceKind::Static
    }
}

fn dynamic_function(name: &str) -> bool {
    name.eq_ignore_ascii_case("INDIRECT") || name.eq_ignore_ascii_case("OFFSET")
}

fn occurrence_kind(
    parent: Option<&String>,
    base_kind: ReferenceKind,
    direct_role: ReferenceRole,
) -> (ReferenceKind, ReferenceRole) {
    if parent.is_some() {
        (ReferenceKind::Dynamic, ReferenceRole::DynamicArgument)
    } else {
        (base_kind, direct_role)
    }
}

/// Extract all literal reference occurrences in a deterministic traversal
/// order (arguments left-to-right, post-order over operator trees).
pub fn extract_references(root: &AstNode) -> Vec<ExtractedReference> {
    let mut out = Vec::new();
    let mut stack: Vec<(&AstNode, Option<String>)> = vec![(root, None)];

    while let Some((node, dynamic_parent)) = stack.pop() {
        match &node.kind {
            NodeKind::Reference(area) => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    area_kind(*area),
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("reference", node.range, kind, role);
                item.area = Some(*area);
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::SheetReference { sheet, reference } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    area_kind(*reference),
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("sheetReference", node.range, kind, role);
                item.sheet = Some(sheet.clone());
                item.area = Some(*reference);
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::BangReference(reference) => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    area_kind(*reference),
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("bangReference", node.range, kind, role);
                item.area = Some(*reference);
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::Reference3D {
                first_sheet,
                last_sheet,
                reference,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    area_kind(*reference),
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("reference3D", node.range, kind, role);
                item.first_sheet = Some(first_sheet.clone());
                item.last_sheet = Some(last_sheet.clone());
                item.sheet = Some(format!("{}:{}", first_sheet, last_sheet));
                item.area = Some(*reference);
                item.is_3d = true;
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::ExternalSheetReference {
                workbook_index,
                sheet,
                reference,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    area_kind(*reference),
                    ReferenceRole::Direct,
                );
                let mut item =
                    ExtractedReference::base("externalSheetReference", node.range, kind, role);
                item.workbook_index = Some(*workbook_index);
                item.sheet = Some(sheet.clone());
                item.area = Some(*reference);
                item.is_external = true;
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::ExternalReference3D {
                workbook_index,
                first_sheet,
                last_sheet,
                reference,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    area_kind(*reference),
                    ReferenceRole::Direct,
                );
                let mut item =
                    ExtractedReference::base("externalReference3D", node.range, kind, role);
                item.workbook_index = Some(*workbook_index);
                item.first_sheet = Some(first_sheet.clone());
                item.last_sheet = Some(last_sheet.clone());
                item.sheet = Some(format!("{}:{}", first_sheet, last_sheet));
                item.area = Some(*reference);
                item.is_external = true;
                item.is_3d = true;
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::StructureReference {
                table,
                area,
                first_column,
                last_column,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    ReferenceKind::Contextual,
                    ReferenceRole::Direct,
                );
                let mut item =
                    ExtractedReference::base("structureReference", node.range, kind, role);
                item.table = table.clone();
                item.structured_area = Some(*area);
                item.first_column = first_column.clone();
                item.last_column = last_column.clone();
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::ExternalStructureReference {
                workbook_index,
                table,
                area,
                first_column,
                last_column,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    ReferenceKind::Contextual,
                    ReferenceRole::Direct,
                );
                let mut item =
                    ExtractedReference::base("externalStructureReference", node.range, kind, role);
                item.workbook_index = Some(*workbook_index);
                item.table = Some(table.clone());
                item.structured_area = Some(*area);
                item.first_column = first_column.clone();
                item.last_column = last_column.clone();
                item.is_external = true;
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::Name(name) | NodeKind::BangName(name) => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    ReferenceKind::Dynamic,
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base(node.type_name(), node.range, kind, role);
                item.name = Some(name.clone());
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::SheetName { sheet, name } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    ReferenceKind::Dynamic,
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("sheetName", node.range, kind, role);
                item.sheet = Some(sheet.clone());
                item.name = Some(name.clone());
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::ExternalName {
                workbook_index,
                name,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    ReferenceKind::Dynamic,
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("externalName", node.range, kind, role);
                item.workbook_index = Some(*workbook_index);
                item.name = Some(name.clone());
                item.is_external = true;
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::ExternalSheetName {
                workbook_index,
                sheet,
                name,
            } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    ReferenceKind::Dynamic,
                    ReferenceRole::Direct,
                );
                let mut item =
                    ExtractedReference::base("externalSheetName", node.range, kind, role);
                item.workbook_index = Some(*workbook_index);
                item.sheet = Some(sheet.clone());
                item.name = Some(name.clone());
                item.is_external = true;
                item.dynamic_parent = dynamic_parent;
                out.push(item);
            }
            NodeKind::Function {
                sheet,
                name,
                arguments,
            } => {
                if dynamic_function(name) {
                    let mut target = ExtractedReference::base(
                        "function",
                        node.range,
                        ReferenceKind::Dynamic,
                        ReferenceRole::DynamicTarget,
                    );
                    target.sheet = sheet.clone();
                    target.name = Some(name.clone());
                    out.push(target);
                    for argument in arguments.iter().rev() {
                        stack.push((argument, Some(name.clone())));
                    }
                } else {
                    for argument in arguments.iter().rev() {
                        stack.push((argument, dynamic_parent.clone()));
                    }
                }
            }
            NodeKind::ExternalFunction {
                workbook_index,
                sheet,
                name,
                arguments,
            } => {
                if dynamic_function(name) {
                    let mut target = ExtractedReference::base(
                        "externalFunction",
                        node.range,
                        ReferenceKind::Dynamic,
                        ReferenceRole::DynamicTarget,
                    );
                    target.workbook_index = Some(*workbook_index);
                    target.sheet = sheet.clone();
                    target.name = Some(name.clone());
                    target.is_external = true;
                    out.push(target);
                    for argument in arguments.iter().rev() {
                        stack.push((argument, Some(name.clone())));
                    }
                } else {
                    for argument in arguments.iter().rev() {
                        stack.push((argument, dynamic_parent.clone()));
                    }
                }
            }
            NodeKind::CellFunction { cell, arguments } => {
                let (kind, role) = occurrence_kind(
                    dynamic_parent.as_ref(),
                    cell_kind(*cell),
                    ReferenceRole::Direct,
                );
                let mut item = ExtractedReference::base("cellFunction", node.range, kind, role);
                item.cell = Some(*cell);
                item.dynamic_parent = dynamic_parent.clone();
                out.push(item);
                for argument in arguments.iter().rev() {
                    stack.push((argument, dynamic_parent.clone()));
                }
            }
            NodeKind::Binary { left, right, .. } => {
                stack.push((right, dynamic_parent.clone()));
                stack.push((left, dynamic_parent.clone()));
            }
            NodeKind::Unary { operand, .. } => {
                stack.push((operand, dynamic_parent.clone()));
            }
            NodeKind::Value(_) | NodeKind::Array { .. } => {}
        }
    }

    out
}
