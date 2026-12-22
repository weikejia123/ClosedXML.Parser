mod support;

use std::collections::HashMap;

use closedxml_parser::reference::ReferenceArea;
use closedxml_parser::visitor::{ModContext, RefModHooks};
use closedxml_parser::FormulaConverter;

struct SheetRename {
    map: HashMap<String, Option<String>>,
}

impl RefModHooks for SheetRename {
    fn modify_sheet(&self, _ctx: &ModContext, sheet_name: &str) -> Option<String> {
        self.map
            .get(sheet_name)
            .cloned()
            .unwrap_or(Some(sheet_name.to_string()))
    }
}

fn rename(formula: &str, old: &str, new: Option<&str>) -> String {
    let mut map = HashMap::new();
    map.insert(old.to_string(), new.map(|s| s.to_string()));
    let visitor = SheetRename { map };
    FormulaConverter::modify_a1(formula, "Sheet", 1, 1, visitor).unwrap()
}

#[test]
fn modify_sheet_renames_references() {
    assert_eq!("New!B7:$D$10", rename("Old!B7:$D$10", "Old", Some("New")));
    assert_eq!(
        "'New sheet'!B7:$D$10",
        rename("Old!B7:$D$10", "Old", Some("New sheet"))
    );
    assert_eq!(
        "'New Mike''s sheet'!B7:$D$10",
        rename(
            "'Old Mike''s sheet'!B7:$D$10",
            "Old Mike's sheet",
            Some("New Mike's sheet")
        )
    );
}

#[test]
fn error_node_sheet_modification() {
    assert_eq!("#REF!#REF!", rename("Old!#REF!", "Old", None));
    assert_eq!("New!#REF!", rename("Old!#REF!", "Old", Some("New")));
}

#[test]
fn sheet_reference_modification() {
    assert_eq!("#REF!", rename("Old!B$5", "Old", None));
    assert_eq!("Shiny!B:D", rename("Old!B:D", "Old", Some("Shiny")));
}

#[test]
fn sheet_function_modification() {
    assert_eq!("#REF!", rename("Old!F(5)", "Old", None));
    assert_eq!("Shiny!F(7)", rename("Old!F(7)", "Old", Some("Shiny")));
}

#[test]
fn reference_3d_modification() {
    assert_eq!("#REF!", rename("Sheet1:Sheet5!A1", "Sheet1", None));
    assert_eq!(
        "'New sheet:Sheet5'!A1",
        rename("Sheet1:Sheet5!A1", "Sheet1", Some("New sheet"))
    );
    assert_eq!(
        "Sheet1:Sheet9!A1",
        rename("Sheet1:Sheet5!A1", "Sheet5", Some("Sheet9"))
    );
}

#[test]
fn sheet_name_modification() {
    assert_eq!("#REF!", rename("Sheet!Name", "Sheet", None));
    assert_eq!(
        "'New Sheet'!Name",
        rename("Sheet!Name", "Sheet", Some("New Sheet"))
    );
}

struct ShiftReference {
    map: HashMap<String, Option<String>>,
}

impl RefModHooks for ShiftReference {
    fn modify_ref(&self, _ctx: &ModContext, reference: ReferenceArea) -> Option<ReferenceArea> {
        match self.map.get(&reference.display_a1()) {
            Some(Some(replacement)) => {
                closedxml_parser::token_parser::ReferenceParser::parse_a1(replacement).ok()
            }
            Some(None) => None,
            None => Some(reference),
        }
    }

    fn modify_cell_function(
        &self,
        _ctx: &ModContext,
        cell: closedxml_parser::reference::RowCol,
    ) -> Option<closedxml_parser::reference::RowCol> {
        match self.map.get(&cell.display_a1()) {
            Some(Some(replacement)) => {
                closedxml_parser::token_parser::ReferenceParser::parse_a1(replacement)
                    .ok()
                    .map(|a| a.first)
            }
            Some(None) => None,
            None => Some(cell),
        }
    }
}

fn shift(formula: &str, reference: &str, replacement: Option<&str>) -> String {
    let mut map = HashMap::new();
    map.insert(reference.to_string(), replacement.map(|s| s.to_string()));
    let visitor = ShiftReference { map };
    FormulaConverter::modify_a1(formula, "Sheet", 1, 1, visitor).unwrap()
}

#[test]
fn bang_references_are_modified() {
    assert_eq!("5 + !$7:$9", shift("5 + !$B1", "$B1", Some("$7:$9")));
    assert_eq!("5 + !#REF!", shift("5 + !$B1", "$B1", None));
}

#[test]
fn log10_is_not_a_cell_function() {
    assert_eq!("LOG10(A1)", shift("LOG10(LOG10)", "LOG10", Some("A1")));
}
