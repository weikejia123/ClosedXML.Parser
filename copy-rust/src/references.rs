//! Generic reference extraction from an AST.
//!
//! This is deliberately workbook-independent: it reports what the formula
//! literally contains and classifies how much context is needed to resolve it.
//! It does not perform dependency solving or calculation.

use crate::ast::{AstNode, NodeKind, SymbolRange};
use crate::reference::{ReferenceArea, ReferenceAxisType, ReferenceStyle, StructuredReferenceArea};

/// How much external context is needed to turn an occurrence into cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    /// A fixed area; no anchor or table context is needed.
    Static,
    /// Resolves only with a formula anchor (relative R1C1) or table context
    /// (structured `#This Row`).
    Contextual,
    /// Symbolic or computed: defined names, INDIRECT/OFFSET results, and
    /// references nested in such functions.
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

/// One literal reference occurrence in the AST.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtractedReference {
    pub kind: ReferenceKind,
    pub node_type: &'static str,
    pub range: SymbolRange,
    pub sheet: Option<String>,
    pub workbook_index: Option<i32>,
    pub area: Option<ReferenceArea>,
    pub structured_area: Option<StructuredReferenceArea>,
    pub table: Option<String>,
    pub first_column: Option<String>,
    pub last_column: Option<String>,
    pub is_external: bool,
    pub is_3d: bool,
    pub name: Option<String>,
}

impl ExtractedReference {
    fn base(node_type: &'static str, range: SymbolRange, kind: ReferenceKind) -> Self {
        Self {
            kind,
            node_type,
            range,
            sheet: None,
            workbook_index: None,
            area: None,
            structured_area: None,
            table: None,
            first_column: None,
            last_column: None,
            is_external: false,
            is_3d: false,
            name: None,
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

fn dynamic_function(name: &str) -> bool {
    name.eq_ignore_ascii_case("INDIRECT") || name.eq_ignore_ascii_case("OFFSET")
}

/// Extract all literal reference occurrences in a deterministic traversal
/// order (post-order of the AST, left-to-right arguments).
pub fn extract_references(root: &AstNode) -> Vec<ExtractedReference> {
    let mut out = Vec::new();
    let mut stack: Vec<(&AstNode, bool)> = vec![(root, false)];

    while let Some((node, dynamic_context)) = stack.pop() {
        match &node.kind {
            NodeKind::Reference(area) => {
                let kind = if dynamic_context {
                    ReferenceKind::Dynamic
                } else {
                    area_kind(*area)
                };
                let mut item = ExtractedReference::base("reference", node.range, kind);
                item.area = Some(*area);
                out.push(item);
            }
            NodeKind::SheetReference { sheet, reference } => {
                let kind = if dynamic_context {
                    ReferenceKind::Dynamic
                } else {
                    area_kind(*reference)
                };
                let mut item = ExtractedReference::base("sheetReference", node.range, kind);
                item.sheet = Some(sheet.clone());
                item.area = Some(*reference);
                out.push(item);
            }
            NodeKind::BangReference(reference) => {
                let kind = if dynamic_context {
                    ReferenceKind::Dynamic
                } else {
                    area_kind(*reference)
                };
                let mut item = ExtractedReference::base("bangReference", node.range, kind);
                item.area = Some(*reference);
                out.push(item);
            }
            NodeKind::Reference3D {
                first_sheet,
                last_sheet,
                reference,
            } => {
                let kind = if dynamic_context {
                    ReferenceKind::Dynamic
                } else {
                    area_kind(*reference)
                };
                let mut item = ExtractedReference::base("reference3D", node.range, kind);
                item.sheet = Some(format!("{}:{}", first_sheet, last_sheet));
                item.area = Some(*reference);
                item.is_3d = true;
                out.push(item);
            }
            NodeKind::ExternalSheetReference {
                workbook_index,
                sheet,
                reference,
            } => {
                let kind = if dynamic_context {
                    ReferenceKind::Dynamic
                } else {
                    area_kind(*reference)
                };
                let mut item = ExtractedReference::base("externalSheetReference", node.range, kind);
                item.workbook_index = Some(*workbook_index);
                item.sheet = Some(sheet.clone());
                item.area = Some(*reference);
                item.is_external = true;
                out.push(item);
            }
            NodeKind::ExternalReference3D {
                workbook_index,
                first_sheet,
                last_sheet,
                reference,
            } => {
                let kind = if dynamic_context {
                    ReferenceKind::Dynamic
                } else {
                    area_kind(*reference)
                };
                let mut item = ExtractedReference::base("externalReference3D", node.range, kind);
                item.workbook_index = Some(*workbook_index);
                item.sheet = Some(format!("{}:{}", first_sheet, last_sheet));
                item.area = Some(*reference);
                item.is_external = true;
                item.is_3d = true;
                out.push(item);
            }
            NodeKind::StructureReference {
                table,
                area,
                first_column,
                last_column,
            } => {
                let mut item = ExtractedReference::base(
                    "structureReference",
                    node.range,
                    if dynamic_context {
                        ReferenceKind::Dynamic
                    } else {
                        ReferenceKind::Contextual
                    },
                );
                item.table = table.clone();
                item.structured_area = Some(*area);
                item.first_column = first_column.clone();
                item.last_column = last_column.clone();
                out.push(item);
            }
            NodeKind::ExternalStructureReference {
                workbook_index,
                table,
                area,
                first_column,
                last_column,
            } => {
                let mut item = ExtractedReference::base(
                    "externalStructureReference",
                    node.range,
                    if dynamic_context {
                        ReferenceKind::Dynamic
                    } else {
                        ReferenceKind::Contextual
                    },
                );
                item.workbook_index = Some(*workbook_index);
                item.table = Some(table.clone());
                item.structured_area = Some(*area);
                item.first_column = first_column.clone();
                item.last_column = last_column.clone();
                item.is_external = true;
                out.push(item);
            }
            NodeKind::Name(name) | NodeKind::BangName(name) => {
                let node_type = node.type_name();
                let mut item =
                    ExtractedReference::base(node_type, node.range, ReferenceKind::Dynamic);
                item.name = Some(name.clone());
                out.push(item);
            }
            NodeKind::SheetName { sheet, name } => {
                let mut item =
                    ExtractedReference::base("sheetName", node.range, ReferenceKind::Dynamic);
                item.sheet = Some(sheet.clone());
                item.name = Some(name.clone());
                out.push(item);
            }
            NodeKind::ExternalName {
                workbook_index,
                name,
            } => {
                let mut item =
                    ExtractedReference::base("externalName", node.range, ReferenceKind::Dynamic);
                item.workbook_index = Some(*workbook_index);
                item.name = Some(name.clone());
                item.is_external = true;
                out.push(item);
            }
            NodeKind::ExternalSheetName {
                workbook_index,
                sheet,
                name,
            } => {
                let mut item = ExtractedReference::base(
                    "externalSheetName",
                    node.range,
                    ReferenceKind::Dynamic,
                );
                item.workbook_index = Some(*workbook_index);
                item.sheet = Some(sheet.clone());
                item.name = Some(name.clone());
                item.is_external = true;
                out.push(item);
            }
            NodeKind::Function {
                name, arguments, ..
            } => {
                let dynamic = dynamic_context || dynamic_function(name);
                for argument in arguments.iter().rev() {
                    stack.push((argument, dynamic));
                }
            }
            NodeKind::ExternalFunction {
                name, arguments, ..
            } => {
                let dynamic = dynamic_context || dynamic_function(name);
                for argument in arguments.iter().rev() {
                    stack.push((argument, dynamic));
                }
            }
            NodeKind::CellFunction { arguments, .. } => {
                for argument in arguments.iter().rev() {
                    stack.push((argument, dynamic_context));
                }
            }
            NodeKind::Binary { left, right, .. } => {
                stack.push((right, dynamic_context));
                stack.push((left, dynamic_context));
            }
            NodeKind::Unary { operand, .. } => {
                stack.push((operand, dynamic_context));
            }
            NodeKind::Value(_) | NodeKind::Array { .. } => {}
        }
    }

    out
}
