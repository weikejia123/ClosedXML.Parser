//! A1 <-> R1C1 formula conversion and generic formula modification.

use crate::error::ParseError;
use crate::parser::{parse_a1, parse_r1c1, ParseOptions};
use crate::reference::{ReferenceArea, RowCol};
use crate::visitor::{ModContext, RefModHooks, RefModVisitor, TransformedSymbol};

struct ToR1C1Hooks {
    row: i32,
    col: i32,
}

impl RefModHooks for ToR1C1Hooks {
    fn modify_ref(&self, _ctx: &ModContext, reference: ReferenceArea) -> Option<ReferenceArea> {
        reference.to_r1c1(self.row, self.col).ok()
    }

    fn modify_cell_function(&self, _ctx: &ModContext, cell: RowCol) -> Option<RowCol> {
        cell.to_r1c1(self.row, self.col).ok()
    }
}

struct ToA1Hooks {
    row: i32,
    col: i32,
}

impl RefModHooks for ToA1Hooks {
    fn modify_ref(&self, _ctx: &ModContext, reference: ReferenceArea) -> Option<ReferenceArea> {
        reference.to_a1_or_error(self.row, self.col)
    }

    fn modify_cell_function(&self, _ctx: &ModContext, cell: RowCol) -> Option<RowCol> {
        cell.to_a1_or_error(self.row, self.col)
    }
}

pub struct FormulaConverter;

impl FormulaConverter {
    /// Convert an A1 formula to R1C1 using an anchor cell.
    pub fn to_r1c1(formula_a1: &str, row: i32, col: i32) -> Result<String, ParseError> {
        let ctx = ModContext::new(formula_a1, "", row, col, true)?;
        let factory = RefModVisitor::new(ToR1C1Hooks { row, col });
        let transformed: TransformedSymbol =
            parse_a1(formula_a1, &ctx, &factory, ParseOptions::default())?;
        if let Some(e) = factory.take_error() {
            return Err(e);
        }
        Ok(normalize(&transformed, formula_a1))
    }

    /// Convert an R1C1 formula to A1 using an anchor cell.
    pub fn to_a1(formula_r1c1: &str, row: i32, col: i32) -> Result<String, ParseError> {
        let ctx = ModContext::new(formula_r1c1, "", row, col, false)?;
        let factory = RefModVisitor::new(ToA1Hooks { row, col });
        let transformed: TransformedSymbol =
            parse_r1c1(formula_r1c1, &ctx, &factory, ParseOptions::default())?;
        if let Some(e) = factory.take_error() {
            return Err(e);
        }
        Ok(normalize(&transformed, formula_r1c1))
    }

    /// Modify an A1 formula using arbitrary hooks.
    pub fn modify_a1<H: RefModHooks>(
        formula_a1: &str,
        sheet: &str,
        row: i32,
        col: i32,
        hooks: H,
    ) -> Result<String, ParseError> {
        let ctx = ModContext::new(formula_a1, sheet, row, col, true)?;
        let factory = RefModVisitor::new(hooks);
        let transformed: TransformedSymbol =
            parse_a1(formula_a1, &ctx, &factory, ParseOptions::default())?;
        if let Some(e) = factory.take_error() {
            return Err(e);
        }
        Ok(normalize(&transformed, formula_a1))
    }

    /// Modify an R1C1 formula using arbitrary hooks.
    pub fn modify_r1c1<H: RefModHooks>(
        formula_r1c1: &str,
        sheet: &str,
        row: i32,
        col: i32,
        hooks: H,
    ) -> Result<String, ParseError> {
        let ctx = ModContext::new(formula_r1c1, sheet, row, col, false)?;
        let factory = RefModVisitor::new(hooks);
        let transformed: TransformedSymbol =
            parse_r1c1(formula_r1c1, &ctx, &factory, ParseOptions::default())?;
        if let Some(e) = factory.take_error() {
            return Err(e);
        }
        Ok(normalize(&transformed, formula_r1c1))
    }
}

fn normalize(transformed: &TransformedSymbol, original_formula: &str) -> String {
    let trimmed = original_formula.trim_end();
    let tail = &original_formula[trimmed.len()..];
    transformed.to_string(original_formula, tail)
}
