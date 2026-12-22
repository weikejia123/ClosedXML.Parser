mod support;

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use closedxml_parser::ast::{NodeKind, ScalarValue};
use closedxml_parser::parser::parse_a1_default;

fn read_lines(relative: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read fixture: {}", e))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn bad_formulas(paths: &[&str]) -> HashSet<String> {
    let mut bad = HashSet::new();
    for path in paths {
        for line in read_lines(path) {
            bad.insert(line);
        }
    }
    bad
}

/// These upstream "known fails" are `#REF!` error literals followed by an A1
/// reference.  The upstream recursive-descent parser explicitly accepts them
/// (`RefAtomExpression` matches `REF_CONSTANT (a1_reference | REF_CONSTANT)?`)
/// and returns an error node; the upstream ANTLR grammar cannot parse them.
/// The upstream dataset test lists them as expected failures, which is
/// inconsistent with the upstream RDS implementation.  We document and test
/// this compatibility quirk instead of silently dropping the entries.
const UPSTREAM_INVALID_REF_ERROR_FORMS: &[&str] = &[
    "#REF!E2",
    "+#REF!B77",
    "+#REF!B72",
    "+#REF!B37",
    "+#REF!B32",
    "+#REF!B67",
    "(12/365)*#REF!I1",
    "+#REF!B42",
    "+#REF!I1",
    "0/#REF!I$1",
    "#REF!$T$5",
    "#REF!C2",
    "#REF!D4",
    "#REF!E3",
    "#REF!E4",
    "#REF!B2",
    "#REF!D3",
    "#REF!C4",
];

fn is_documented_ref_error_formula(formula: &str) -> bool {
    UPSTREAM_INVALID_REF_ERROR_FORMS.contains(&formula)
}

fn assert_dataset(formulas_path: &str, bad_paths: &[&str]) {
    let bad = bad_formulas(bad_paths);
    let formulas = read_lines(formulas_path);
    assert!(!formulas.is_empty(), "dataset {} is empty", formulas_path);

    for formula in &formulas {
        let result = parse_a1_default(formula);
        let listed_bad = bad.contains(formula);
        match result {
            Ok(node) => {
                if listed_bad && !is_documented_ref_error_formula(formula) {
                    panic!(
                        "formula '{}' is listed as a known failure but parsed successfully",
                        formula
                    );
                }
                if listed_bad {
                    assert!(
                        contains_ref_error(&node),
                        "expected a #REF! error leaf inside the AST for '{}'",
                        formula
                    );
                }
            }
            Err(err) => {
                assert!(
                    listed_bad,
                    "formula '{}' failed but is not in the known-fail list: {}",
                    formula, err
                );
            }
        }
    }
}

#[test]
fn enron_dataset_is_parseable_as_expected() {
    assert_dataset(
        "fixtures/formulas/enron-formulas.txt",
        &[
            "fixtures/formulas/enron-known-fails.txt",
            "fixtures/formulas/enron-invalid-external-cell-reference.txt",
        ],
    );
}

#[test]
fn euses_dataset_is_parseable_as_expected() {
    assert_dataset(
        "fixtures/formulas/euses-formulas.txt",
        &[
            "fixtures/formulas/euses-known-fails.txt",
            "fixtures/formulas/euses-invalid-external-cell-reference.txt",
        ],
    );
}

#[test]
fn contributions_dataset_is_parseable_as_expected() {
    assert_dataset("fixtures/formulas/contributions-formulas.txt", &[]);
}

fn contains_ref_error(node: &closedxml_parser::ast::AstNode) -> bool {
    if let NodeKind::Value(ScalarValue::Error(error)) = &node.kind {
        return error == "#REF!";
    }
    node.children()
        .iter()
        .any(|child| contains_ref_error(child))
}
