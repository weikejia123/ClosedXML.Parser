//! Formula transformation visitors.
//!
//! `CopyVisitor` rebuilds a formula from parsed nodes.  `RefModVisitor` is the
//! hook-based equivalent of the upstream abstract class: users override sheet,
//! table, function and reference modification callbacks.  The built-in hooks in
//! `converter.rs` implement A1 <-> R1C1 conversion.

use std::cell::RefCell;

use crate::ast::{BinaryOperation, SymbolRange, UnaryOperation};
use crate::error::ParseError;
use crate::factory::AstFactory;
use crate::name_utils::{
    append_external_sheet_reference, append_sheet_reference, escape_ticks, should_quote,
};
use crate::reference::{ReferenceArea, RowCol, StructuredReferenceArea};

const REF_ERROR: &str = "#REF!";
const BANG_REF_ERROR: &str = "!#REF!";

/// A transformed symbol: either a slice of the original formula or new text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformedSymbol {
    pub range: SymbolRange,
    pub text: Option<String>,
}

impl TransformedSymbol {
    pub fn copy_original(range: SymbolRange) -> Self {
        Self { range, text: None }
    }

    pub fn to_text(range: SymbolRange, text: String) -> Self {
        Self {
            range,
            text: Some(text),
        }
    }

    pub fn length(&self, formula: &str) -> usize {
        match &self.text {
            Some(t) => t.len(),
            None => self
                .range
                .len()
                .min(formula.len().saturating_sub(self.range.start)),
        }
    }

    pub fn append_to(&self, formula: &str, out: &mut String) {
        match &self.text {
            Some(t) => out.push_str(t),
            None => out.push_str(&formula[self.range.start..self.range.end]),
        }
    }

    pub fn to_string(&self, formula: &str, append: &str) -> String {
        let mut out = String::new();
        self.append_to(formula, &mut out);
        out.push_str(append);
        out
    }
}

/// Context for formula modification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModContext {
    pub formula: String,
    pub sheet: String,
    pub row: i32,
    pub col: i32,
    pub is_a1: bool,
}

impl ModContext {
    pub fn new(
        formula: &str,
        sheet: &str,
        row: i32,
        col: i32,
        is_a1: bool,
    ) -> Result<Self, ParseError> {
        if formula.trim().is_empty() {
            return Err(ParseError::new("Formula is empty."));
        }
        if row < crate::reference::MIN_ROW || row > crate::reference::MAX_ROW {
            return Err(ParseError::new("Row is out of range."));
        }
        if col < crate::reference::MIN_COL || col > crate::reference::MAX_COL {
            return Err(ParseError::new("Column is out of range."));
        }
        Ok(Self {
            formula: formula.to_string(),
            sheet: sheet.to_string(),
            row,
            col,
            is_a1,
        })
    }
}

// ---------------------------------------------------------------------------
// Hook interface for RefModVisitor
// ---------------------------------------------------------------------------

pub trait RefModHooks {
    fn modify_sheet(&self, _ctx: &ModContext, sheet_name: &str) -> Option<String> {
        Some(sheet_name.to_string())
    }

    fn modify_table(&self, _ctx: &ModContext, table: &str) -> Option<String> {
        Some(table.to_string())
    }

    fn modify_function(&self, _ctx: &ModContext, function_name: &str) -> String {
        function_name.to_string()
    }

    fn modify_ref(&self, _ctx: &ModContext, reference: ReferenceArea) -> Option<ReferenceArea> {
        Some(reference)
    }

    fn modify_cell_function(&self, _ctx: &ModContext, cell: RowCol) -> Option<RowCol> {
        Some(cell)
    }
}

// ---------------------------------------------------------------------------
// CopyVisitor
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Clone, Copy)]
pub struct CopyVisitor;

impl AstFactory for CopyVisitor {
    type Scalar = TransformedSymbol;
    type Node = TransformedSymbol;
    type Context = ModContext;

    fn logical_value(&self, _: &ModContext, range: SymbolRange, _: bool) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn number_value(&self, _: &ModContext, range: SymbolRange, _: f64) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn text_value(&self, _: &ModContext, range: SymbolRange, _: &str) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn error_value(&self, _: &ModContext, range: SymbolRange, _: &str) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }

    fn array_node(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        rows: i32,
        columns: i32,
        elements: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        if elements.is_empty() {
            return TransformedSymbol::to_text(range, "{}".to_string());
        }
        let formula = &ctx.formula;
        let mut out = String::new();
        append_start_fragment(&mut out, formula, range, &elements[0]);
        elements[0].append_to(formula, &mut out);
        let mut i = 1usize;
        for _ in 1..columns {
            append_middle_fragment(&mut out, formula, &elements[i - 1], &elements[i]);
            elements[i].append_to(formula, &mut out);
            i += 1;
        }
        for _ in 1..rows {
            append_middle_fragment(&mut out, formula, &elements[i - 1], &elements[i]);
            elements[i].append_to(formula, &mut out);
            i += 1;
            for _ in 1..columns {
                append_middle_fragment(&mut out, formula, &elements[i - 1], &elements[i]);
                elements[i].append_to(formula, &mut out);
                i += 1;
            }
        }
        append_end_fragment(&mut out, formula, range, elements[elements.len() - 1].range);
        TransformedSymbol::to_text(range, out)
    }

    fn blank_node(&self, _: &ModContext, range: SymbolRange) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn logical_node(&self, _: &ModContext, range: SymbolRange, _: bool) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn number_node(&self, _: &ModContext, range: SymbolRange, _: f64) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn text_node(&self, _: &ModContext, range: SymbolRange, _: &str) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }
    fn error_node(&self, _: &ModContext, range: SymbolRange, _: &str) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }

    fn reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let mut out = String::new();
        out.push_str(&reference.display(reference.style()));
        TransformedSymbol::to_text(range, out)
    }

    fn sheet_reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let mut out = String::new();
        append_sheet_reference(&mut out, Some(sheet));
        out.push_str(&reference.display(reference.style()));
        TransformedSymbol::to_text(range, out)
    }

    fn bang_reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let mut out = String::from("!");
        out.push_str(&reference.display(reference.style()));
        TransformedSymbol::to_text(range, out)
    }

    fn reference_3d(
        &self,
        _: &ModContext,
        range: SymbolRange,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let mut out = String::new();
        if should_quote(first_sheet) || should_quote(last_sheet) {
            out.push('\'');
            out.push_str(&escape_ticks(first_sheet));
            out.push(':');
            out.push_str(&escape_ticks(last_sheet));
            out.push('\'');
        } else {
            out.push_str(first_sheet);
            out.push(':');
            out.push_str(last_sheet);
        }
        out.push('!');
        out.push_str(&reference.display(reference.style()));
        TransformedSymbol::to_text(range, out)
    }

    fn external_sheet_reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let mut out = String::new();
        append_external_sheet_reference(&mut out, workbook_index, sheet);
        out.push_str(&reference.display(reference.style()));
        TransformedSymbol::to_text(range, out)
    }

    fn external_reference_3d(
        &self,
        _: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let mut out = String::new();
        if should_quote(first_sheet) || should_quote(last_sheet) {
            out.push('\'');
            out.push('[');
            out.push_str(&workbook_index.to_string());
            out.push(']');
            out.push_str(&escape_ticks(first_sheet));
            out.push(':');
            out.push_str(&escape_ticks(last_sheet));
            out.push('\'');
        } else {
            out.push('[');
            out.push_str(&workbook_index.to_string());
            out.push(']');
            out.push_str(first_sheet);
            out.push(':');
            out.push_str(last_sheet);
        }
        out.push('!');
        out.push_str(&reference.display(reference.style()));
        TransformedSymbol::to_text(range, out)
    }

    fn function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        function_name: &str,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        let mut out = String::new();
        out.push_str(function_name);
        append_arguments(&mut out, ctx, range, &arguments);
        TransformedSymbol::to_text(range, out)
    }

    fn sheet_function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        sheet_name: &str,
        function_name: &str,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        let mut out = String::new();
        append_sheet_reference(&mut out, Some(sheet_name));
        append_function(&mut out, ctx, range, function_name, &arguments);
        TransformedSymbol::to_text(range, out)
    }

    fn external_function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        sheet_name: Option<&str>,
        function_name: &str,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        let mut out = String::new();
        if let Some(sheet) = sheet_name {
            append_external_sheet_reference(&mut out, workbook_index, sheet);
        } else {
            out.push('[');
            out.push_str(&workbook_index.to_string());
            out.push(']');
            out.push('!');
        }
        append_function(&mut out, ctx, range, function_name, &arguments);
        TransformedSymbol::to_text(range, out)
    }

    fn cell_function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        cell: RowCol,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        let mut out = String::new();
        out.push_str(&cell.display(cell.style));
        append_arguments(&mut out, ctx, range, &arguments);
        TransformedSymbol::to_text(range, out)
    }

    fn structure_reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> TransformedSymbol {
        let text = get_intra_table_reference(area, first_column, last_column);
        TransformedSymbol::to_text(range, text)
    }

    fn table_structure_reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> TransformedSymbol {
        let mut text = table.to_string();
        text.push_str(&get_intra_table_reference(area, first_column, last_column));
        TransformedSymbol::to_text(range, text)
    }

    fn external_structure_reference(
        &self,
        _: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> TransformedSymbol {
        let mut text = format!("[{}]", workbook_index);
        text.push_str(table);
        text.push_str(&get_intra_table_reference(area, first_column, last_column));
        TransformedSymbol::to_text(range, text)
    }

    fn name(&self, _: &ModContext, range: SymbolRange, _: &str) -> TransformedSymbol {
        TransformedSymbol::copy_original(range)
    }

    fn sheet_name(
        &self,
        _: &ModContext,
        range: SymbolRange,
        sheet: &str,
        name: &str,
    ) -> TransformedSymbol {
        let mut out = String::new();
        append_sheet_reference(&mut out, Some(sheet));
        out.push_str(name);
        TransformedSymbol::to_text(range, out)
    }

    fn bang_name(&self, _: &ModContext, range: SymbolRange, name: &str) -> TransformedSymbol {
        let mut out = String::from("!");
        out.push_str(name);
        TransformedSymbol::to_text(range, out)
    }

    fn external_name(
        &self,
        _: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        name: &str,
    ) -> TransformedSymbol {
        let mut out = format!("[{}]!", workbook_index);
        out.push_str(name);
        TransformedSymbol::to_text(range, out)
    }

    fn external_sheet_name(
        &self,
        _: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        name: &str,
    ) -> TransformedSymbol {
        let mut out = String::new();
        append_external_sheet_reference(&mut out, workbook_index, sheet);
        out.push_str(name);
        TransformedSymbol::to_text(range, out)
    }

    fn binary_node(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        _operation: BinaryOperation,
        left_node: TransformedSymbol,
        right_node: TransformedSymbol,
    ) -> TransformedSymbol {
        let formula = &ctx.formula;
        let mut out = String::new();
        append_start_fragment(&mut out, formula, range, &left_node);
        left_node.append_to(formula, &mut out);
        append_middle_fragment(&mut out, formula, &left_node, &right_node);
        right_node.append_to(formula, &mut out);
        append_end_fragment(&mut out, formula, range, right_node.range);
        TransformedSymbol::to_text(range, out)
    }

    fn unary(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        _operation: UnaryOperation,
        node: TransformedSymbol,
    ) -> TransformedSymbol {
        let formula = &ctx.formula;
        let mut out = String::new();
        append_start_fragment(&mut out, formula, range, &node);
        node.append_to(formula, &mut out);
        append_end_fragment(&mut out, formula, range, node.range);
        TransformedSymbol::to_text(range, out)
    }

    fn nested(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        node: TransformedSymbol,
    ) -> TransformedSymbol {
        let formula = &ctx.formula;
        let mut out = String::new();
        append_start_fragment(&mut out, formula, range, &node);
        node.append_to(formula, &mut out);
        append_end_fragment(&mut out, formula, range, node.range);
        TransformedSymbol::to_text(range, out)
    }
}

impl CopyVisitor {
    pub fn transform(&self, ctx: &ModContext, node: TransformedSymbol) -> String {
        node.to_string(&ctx.formula, "")
    }
}

fn append_start_fragment(
    out: &mut String,
    formula: &str,
    range: SymbolRange,
    nested: &TransformedSymbol,
) {
    if range.start < nested.range.start {
        out.push_str(&formula[range.start..nested.range.start]);
    }
}

fn append_middle_fragment(
    out: &mut String,
    formula: &str,
    before: &TransformedSymbol,
    after: &TransformedSymbol,
) {
    if before.range.end < after.range.start {
        out.push_str(&formula[before.range.end..after.range.start]);
    }
}

fn append_end_fragment(
    out: &mut String,
    formula: &str,
    range: SymbolRange,
    nested_end: SymbolRange,
) {
    if nested_end.end < range.end {
        out.push_str(&formula[nested_end.end..range.end]);
    }
}

fn append_function(
    out: &mut String,
    ctx: &ModContext,
    range: SymbolRange,
    function_name: &str,
    arguments: &[TransformedSymbol],
) {
    out.push_str(function_name);
    append_arguments(out, ctx, range, arguments);
}

fn append_arguments(
    out: &mut String,
    ctx: &ModContext,
    range: SymbolRange,
    arguments: &[TransformedSymbol],
) {
    let formula = &ctx.formula;
    if arguments.is_empty() {
        let brace_idx = get_start_brace_index(formula, range, range.end);
        match brace_idx {
            Some(idx) => out.push_str(&formula[idx..range.end]),
            None => out.push_str("()"),
        }
        return;
    }

    let first_start = arguments[0].range.start;
    let brace_idx = get_start_brace_index(formula, range, first_start);
    if let Some(idx) = brace_idx {
        out.push_str(&formula[idx..first_start]);
    }
    arguments[0].append_to(formula, out);
    for i in 1..arguments.len() {
        append_middle_fragment(out, formula, &arguments[i - 1], &arguments[i]);
        arguments[i].append_to(formula, out);
    }
    append_end_fragment(out, formula, range, arguments[arguments.len() - 1].range);
}

fn get_start_brace_index(formula: &str, range: SymbolRange, node_start: usize) -> Option<usize> {
    if node_start == 0 || node_start > formula.len() {
        return None;
    }
    let mut idx = node_start - 1;
    loop {
        if idx <= range.start {
            return None;
        }
        if formula.as_bytes()[idx] == b'(' {
            return Some(idx);
        }
        idx -= 1;
    }
}

fn get_intra_table_reference(
    area: StructuredReferenceArea,
    first_column: Option<&str>,
    last_column: Option<&str>,
) -> String {
    let first = first_column;
    let last = last_column;
    if first.is_none() || last.is_none() {
        if area == StructuredReferenceArea::NONE {
            return "[]".to_string();
        }
        if area == StructuredReferenceArea::HEADERS.union(StructuredReferenceArea::DATA) {
            return "[[#Headers],[#Data]]".to_string();
        }
        if area == StructuredReferenceArea::DATA.union(StructuredReferenceArea::TOTALS) {
            return "[[#Data],[#Totals]]".to_string();
        }
        return keyword(area);
    }

    let first = first.unwrap();
    let last = last.unwrap();
    if first == last {
        if area == StructuredReferenceArea::NONE {
            return format!("[{}]", first);
        }
        let keyword_list = keyword_list(area);
        return format!("[{},[{}]]", keyword_list, first);
    }

    let keyword_list = keyword_list(area);
    let mut out = String::from("[");
    if !keyword_list.is_empty() {
        out.push_str(&keyword_list);
        out.push(',');
    }
    out.push('[');
    out.push_str(first);
    out.push(']');
    out.push(':');
    out.push('[');
    out.push_str(last);
    out.push_str("]]");
    out
}

fn keyword_list(area: StructuredReferenceArea) -> String {
    if area == StructuredReferenceArea::HEADERS.union(StructuredReferenceArea::DATA) {
        "[#Headers],[#Data]".to_string()
    } else if area == StructuredReferenceArea::DATA.union(StructuredReferenceArea::TOTALS) {
        "[#Data],[#Totals]".to_string()
    } else {
        keyword(area)
    }
}

fn keyword(area: StructuredReferenceArea) -> String {
    match area {
        StructuredReferenceArea::NONE => String::new(),
        StructuredReferenceArea::HEADERS => "[#Headers]".to_string(),
        StructuredReferenceArea::DATA => "[#Data]".to_string(),
        StructuredReferenceArea::TOTALS => "[#Totals]".to_string(),
        StructuredReferenceArea::ALL => "[#All]".to_string(),
        StructuredReferenceArea::THIS_ROW => "[#This Row]".to_string(),
        _ => format!("unsupported structured area {}", area.0),
    }
}

// ---------------------------------------------------------------------------
// RefModVisitor
// ---------------------------------------------------------------------------

pub struct RefModVisitor<H: RefModHooks> {
    hooks: H,
    copy: CopyVisitor,
    error: RefCell<Option<ParseError>>,
}

impl<H: RefModHooks> RefModVisitor<H> {
    pub fn new(hooks: H) -> Self {
        Self {
            hooks,
            copy: CopyVisitor,
            error: RefCell::new(None),
        }
    }

    pub fn hooks(&self) -> &H {
        &self.hooks
    }

    /// Take a deferred transformation error (e.g. upstream would have thrown
    /// for an empty sheet name).  Converters check this after parsing.
    pub fn take_error(&self) -> Option<ParseError> {
        self.error.borrow_mut().take()
    }

    fn record_error(&self, message: impl Into<String>) {
        if self.error.borrow().is_none() {
            *self.error.borrow_mut() = Some(ParseError::new(message));
        }
    }

    fn empty_sheet_error(&self) {
        self.record_error("Sheet name is empty.");
    }
}

impl<H: RefModHooks> AstFactory for RefModVisitor<H> {
    type Scalar = TransformedSymbol;
    type Node = TransformedSymbol;
    type Context = ModContext;

    fn logical_value(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        value: bool,
    ) -> TransformedSymbol {
        self.copy.logical_value(ctx, range, value)
    }
    fn number_value(&self, ctx: &ModContext, range: SymbolRange, value: f64) -> TransformedSymbol {
        self.copy.number_value(ctx, range, value)
    }
    fn text_value(&self, ctx: &ModContext, range: SymbolRange, text: &str) -> TransformedSymbol {
        self.copy.text_value(ctx, range, text)
    }
    fn error_value(&self, ctx: &ModContext, range: SymbolRange, error: &str) -> TransformedSymbol {
        self.copy.error_value(ctx, range, error)
    }

    fn array_node(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        rows: i32,
        columns: i32,
        elements: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        self.copy.array_node(ctx, range, rows, columns, elements)
    }

    fn blank_node(&self, ctx: &ModContext, range: SymbolRange) -> TransformedSymbol {
        self.copy.blank_node(ctx, range)
    }
    fn logical_node(&self, ctx: &ModContext, range: SymbolRange, value: bool) -> TransformedSymbol {
        self.copy.logical_node(ctx, range, value)
    }
    fn number_node(&self, ctx: &ModContext, range: SymbolRange, value: f64) -> TransformedSymbol {
        self.copy.number_node(ctx, range, value)
    }
    fn text_node(&self, ctx: &ModContext, range: SymbolRange, text: &str) -> TransformedSymbol {
        self.copy.text_node(ctx, range, text)
    }

    fn error_node(&self, ctx: &ModContext, range: SymbolRange, error: &str) -> TransformedSymbol {
        if range.len() == error.len() {
            return TransformedSymbol::copy_original(range);
        }
        let formula = &ctx.formula;
        let symbol = &formula[range.start..range.end];
        if symbol.len() >= REF_ERROR.len()
            && symbol[..REF_ERROR.len()].eq_ignore_ascii_case(REF_ERROR)
        {
            return TransformedSymbol::to_text(range, REF_ERROR.to_string());
        }
        let sheet_len = symbol.len().saturating_sub(REF_ERROR.len() + 1);
        let sheet = &symbol[..sheet_len];
        let modified = self.hooks.modify_sheet(ctx, sheet);
        if modified.as_deref() == Some("") {
            self.empty_sheet_error();
            return TransformedSymbol::to_text(range, REF_ERROR.to_string());
        }
        let mut out = String::new();
        append_sheet_reference(&mut out, modified.as_deref());
        out.push_str(&symbol[symbol.len() - REF_ERROR.len()..]);
        TransformedSymbol::to_text(range, out)
    }

    fn reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        match self.hooks.modify_ref(ctx, reference) {
            Some(r) => self.copy.reference(ctx, range, r),
            None => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn sheet_reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let modified_sheet = self.hooks.modify_sheet(ctx, sheet);
        let modified_ref = self.hooks.modify_ref(ctx, reference);
        if modified_sheet.as_deref() == Some("") {
            self.empty_sheet_error();
            return TransformedSymbol::to_text(range, REF_ERROR.to_string());
        }
        match (modified_sheet, modified_ref) {
            (Some(s), Some(r)) => self.copy.sheet_reference(ctx, range, &s, r),
            _ => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn bang_reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        match self.hooks.modify_ref(ctx, reference) {
            Some(r) => self.copy.bang_reference(ctx, range, r),
            None => TransformedSymbol::to_text(range, BANG_REF_ERROR.to_string()),
        }
    }

    fn reference_3d(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let first = self.hooks.modify_sheet(ctx, first_sheet);
        let last = self.hooks.modify_sheet(ctx, last_sheet);
        let r = self.hooks.modify_ref(ctx, reference);
        if first.as_deref() == Some("") || last.as_deref() == Some("") {
            self.empty_sheet_error();
            return TransformedSymbol::to_text(range, REF_ERROR.to_string());
        }
        match (first, last, r) {
            (Some(f), Some(l), Some(r)) => self.copy.reference_3d(ctx, range, &f, &l, r),
            _ => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn external_sheet_reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        match self.hooks.modify_ref(ctx, reference) {
            Some(r) => self
                .copy
                .external_sheet_reference(ctx, range, workbook_index, sheet, r),
            None => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn external_reference_3d(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        first_sheet: &str,
        last_sheet: &str,
        reference: ReferenceArea,
    ) -> TransformedSymbol {
        let first = self.hooks.modify_sheet(ctx, first_sheet);
        let last = self.hooks.modify_sheet(ctx, last_sheet);
        let r = self.hooks.modify_ref(ctx, reference);
        match (first, last, r) {
            (Some(f), Some(l), Some(r)) => {
                self.copy
                    .external_reference_3d(ctx, range, workbook_index, &f, &l, r)
            }
            _ => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        function_name: &str,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        let modified = self.hooks.modify_function(ctx, function_name);
        self.copy.function(ctx, range, &modified, arguments)
    }

    fn sheet_function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        sheet_name: &str,
        function_name: &str,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        match self.hooks.modify_sheet(ctx, sheet_name) {
            Some(s) => self
                .copy
                .sheet_function(ctx, range, &s, function_name, arguments),
            None => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn external_function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        sheet_name: Option<&str>,
        function_name: &str,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        self.copy.external_function(
            ctx,
            range,
            workbook_index,
            sheet_name,
            function_name,
            arguments,
        )
    }

    fn cell_function(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        cell: RowCol,
        arguments: Vec<TransformedSymbol>,
    ) -> TransformedSymbol {
        let formula = &ctx.formula;
        let open = formula[range.start..].find('(').map(|i| range.start + i);
        let function_name = match open {
            Some(idx) => &formula[range.start..idx],
            None => &formula[range.start..range.end],
        };
        if function_name.eq_ignore_ascii_case("LOG10") {
            let modified = self.hooks.modify_function(ctx, function_name);
            return self.copy.function(ctx, range, &modified, arguments);
        }
        match self.hooks.modify_cell_function(ctx, cell) {
            Some(c) => self.copy.cell_function(ctx, range, c, arguments),
            None => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn structure_reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> TransformedSymbol {
        self.copy
            .structure_reference(ctx, range, area, first_column, last_column)
    }

    fn table_structure_reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> TransformedSymbol {
        match self.hooks.modify_table(ctx, table) {
            Some(t) => {
                self.copy
                    .table_structure_reference(ctx, range, &t, area, first_column, last_column)
            }
            None => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn external_structure_reference(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        table: &str,
        area: StructuredReferenceArea,
        first_column: Option<&str>,
        last_column: Option<&str>,
    ) -> TransformedSymbol {
        self.copy.external_structure_reference(
            ctx,
            range,
            workbook_index,
            table,
            area,
            first_column,
            last_column,
        )
    }

    fn name(&self, ctx: &ModContext, range: SymbolRange, name: &str) -> TransformedSymbol {
        self.copy.name(ctx, range, name)
    }

    fn sheet_name(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        sheet: &str,
        name: &str,
    ) -> TransformedSymbol {
        match self.hooks.modify_sheet(ctx, sheet) {
            Some(s) if s.is_empty() => {
                self.empty_sheet_error();
                TransformedSymbol::to_text(range, REF_ERROR.to_string())
            }
            Some(s) => self.copy.sheet_name(ctx, range, &s, name),
            None => TransformedSymbol::to_text(range, REF_ERROR.to_string()),
        }
    }

    fn bang_name(&self, ctx: &ModContext, range: SymbolRange, name: &str) -> TransformedSymbol {
        self.copy.bang_name(ctx, range, name)
    }

    fn external_name(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        name: &str,
    ) -> TransformedSymbol {
        self.copy.external_name(ctx, range, workbook_index, name)
    }

    fn external_sheet_name(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        workbook_index: i32,
        sheet: &str,
        name: &str,
    ) -> TransformedSymbol {
        self.copy
            .external_sheet_name(ctx, range, workbook_index, sheet, name)
    }

    fn binary_node(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        operation: BinaryOperation,
        left_node: TransformedSymbol,
        right_node: TransformedSymbol,
    ) -> TransformedSymbol {
        self.copy
            .binary_node(ctx, range, operation, left_node, right_node)
    }

    fn unary(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        operation: UnaryOperation,
        node: TransformedSymbol,
    ) -> TransformedSymbol {
        self.copy.unary(ctx, range, operation, node)
    }

    fn nested(
        &self,
        ctx: &ModContext,
        range: SymbolRange,
        node: TransformedSymbol,
    ) -> TransformedSymbol {
        self.copy.nested(ctx, range, node)
    }
}
