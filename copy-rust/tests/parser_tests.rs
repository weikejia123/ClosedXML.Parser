mod support;

use closedxml_parser::ast::{BinaryOperation, ScalarValue, UnaryOperation};
use closedxml_parser::factory::AstFactoryImpl;
use closedxml_parser::parser::{parse_a1, ParseOptions};
use closedxml_parser::reference::StructuredReferenceArea;
use support::*;

#[test]
fn constants_and_arrays() {
    assert_parses("TRUE", logical(true));
    assert_parses("false", logical(false));
    assert_parses("1.5e2", number(150.0));
    assert_parses("25.0e-2", number(0.25));
    assert_parses("\"Tom \"\"Ben\"\"\"", text("Tom \"Ben\""));
    assert_parses("#n/a", error("#N/A"));
    assert_parses(
        "{ 1.5 , true , \"Test\" , #n/a }",
        node(closedxml_parser::ast::NodeKind::Array {
            rows: 1,
            columns: 4,
            elements: vec![
                ScalarValue::Number(1.5),
                ScalarValue::Logical(true),
                ScalarValue::Text("Test".to_string()),
                ScalarValue::Error("#N/A".to_string()),
            ],
        }),
    );
    assert_parses(
        "{+3}",
        node(closedxml_parser::ast::NodeKind::Array {
            rows: 1,
            columns: 1,
            elements: vec![ScalarValue::Number(3.0)],
        }),
    );

    assert_error_contains("{1,,}", "Unexpected token COMMA.");
    assert_error_contains("{}", "Unexpected token CLOSE_CURLY.");
    assert_error_contains("{1,2;3,4;5;6,7}", "Rows of an array don't have same size.");
}

#[test]
fn cell_references() {
    assert_parses("Z5", reference(single_area(a1_relative(5, 26))));
    assert_parses(
        "A1:A1",
        reference(area(a1_relative(1, 1), a1_relative(1, 1))),
    );
    assert_parses(
        "Z1:AB25",
        reference(area(a1_relative(1, 26), a1_relative(25, 28))),
    );
    assert_parses(
        "[2]First:Second!B3:D5",
        external_reference_3d(
            2,
            "First",
            "Second",
            area(a1_relative(3, 2), a1_relative(5, 4)),
        ),
    );
    assert_parses(
        "[2]First!B3:D5",
        external_sheet_reference(2, "First", area(a1_relative(3, 2), a1_relative(5, 4))),
    );
    assert_parses("Sheet5!#REF!", error("#REF!"));
}

#[test]
fn function_calls() {
    assert_parses("SIN(5)", function("SIN", vec![number(5.0)]));
    assert_parses("SIN(  5  )", function("SIN", vec![number(5.0)]));
    assert_parses(
        "Sheet!Func(5)",
        sheet_function("Sheet", "Func", vec![number(5.0)]),
    );
    assert_parses(
        "[2]!Func(5)",
        external_function(2, None, "Func", vec![number(5.0)]),
    );
    assert_parses(
        "B$3(5)",
        cell_function(a1_axes(true, 3, false, 2), vec![number(5.0)]),
    );
    assert_parses("IF(TRUE)", function("IF", vec![logical(true)]));
}

#[test]
fn names() {
    assert_parses("SomeName", name("SomeName"));
    assert_parses("Sheet!SomeName", sheet_name("Sheet", "SomeName"));
    assert_parses("[2]!SomeName", external_name(2, "SomeName"));
    assert_parses(
        "[14]Sheet!SomeName",
        external_sheet_name(14, "Sheet", "SomeName"),
    );
    assert_parses(
        "Sheet1:Sheet3!A1",
        reference_3d("Sheet1", "Sheet3", single_area(a1_relative(1, 1))),
    );
}

#[test]
fn ref_errors_and_bang() {
    for f in [
        "#REF!",
        "#REF!A1",
        "#REF!$B$7",
        "#REF!A1:B5",
        "#REF!7:15",
        "#REF!B:AG",
        "Sheet!#REF!",
        "#REF!#REF!",
        "((#REF!))",
        "!#REF!",
    ] {
        assert_parses(f, error("#REF!"));
    }
    assert_parses(
        "!$A7:$D$9",
        bang_reference(area(a1_axes(false, 7, true, 1), a1_axes(true, 9, true, 4))),
    );
}

#[test]
fn expression_precedence() {
    assert_parses(
        "A1 A2,A3 A4",
        binary(
            BinaryOperation::Union,
            binary(
                BinaryOperation::Intersection,
                reference(single_area(a1_relative(1, 1))),
                reference(single_area(a1_relative(2, 1))),
            ),
            binary(
                BinaryOperation::Intersection,
                reference(single_area(a1_relative(3, 1))),
                reference(single_area(a1_relative(4, 1))),
            ),
        ),
    );
    assert_parses(
        "@A1:A2:A3",
        unary(
            UnaryOperation::ImplicitIntersection,
            binary(
                BinaryOperation::Range,
                reference(area(a1_relative(1, 1), a1_relative(2, 1))),
                reference(single_area(a1_relative(3, 1))),
            ),
        ),
    );
    assert_parses(
        "A5:Name#",
        binary(
            BinaryOperation::Range,
            reference(single_area(a1_relative(5, 1))),
            unary(UnaryOperation::SpillRange, name("Name")),
        ),
    );
    assert_parses(
        "1234%%",
        unary(
            UnaryOperation::Percent,
            unary(UnaryOperation::Percent, number(1234.0)),
        ),
    );
    assert_parses(
        "++1",
        unary(
            UnaryOperation::Plus,
            unary(UnaryOperation::Plus, number(1.0)),
        ),
    );
    assert_parses(
        "1+2*3+4/5*6^7-8",
        binary(
            BinaryOperation::Subtraction,
            binary(
                BinaryOperation::Addition,
                binary(
                    BinaryOperation::Addition,
                    number(1.0),
                    binary(BinaryOperation::Multiplication, number(2.0), number(3.0)),
                ),
                binary(
                    BinaryOperation::Multiplication,
                    binary(BinaryOperation::Division, number(4.0), number(5.0)),
                    binary(BinaryOperation::Power, number(6.0), number(7.0)),
                ),
            ),
            number(8.0),
        ),
    );
}

#[test]
fn argument_lists() {
    assert_parses("FUN()", function("FUN", vec![]));
    assert_parses("FUN(,)", function("FUN", vec![blank(), blank()]));
    assert_parses(
        "FUN(  ,  , )",
        function("FUN", vec![blank(), blank(), blank()]),
    );
    assert_parses(
        "FUN(  TRUE ,  , 1.0 )",
        function("FUN", vec![logical(true), blank(), number(1.0)]),
    );
    assert_parses(
        "FUN(1,(A1,two),3)",
        function(
            "FUN",
            vec![
                number(1.0),
                binary(
                    BinaryOperation::Union,
                    reference(single_area(a1_relative(1, 1))),
                    name("two"),
                ),
                number(3.0),
            ],
        ),
    );
}

#[test]
fn structure_references() {
    assert_parses(
        "[Column]",
        structure(
            None,
            StructuredReferenceArea::NONE,
            Some("Column"),
            Some("Column"),
        ),
    );
    assert_parses(
        "[#Totals]",
        structure(None, StructuredReferenceArea::TOTALS, None, None),
    );
    assert_parses(
        "[]",
        structure(None, StructuredReferenceArea::NONE, None, None),
    );
    assert_parses(
        "[[#Data],[First Column]:[Last Column]]",
        structure(
            None,
            StructuredReferenceArea::DATA,
            Some("First Column"),
            Some("Last Column"),
        ),
    );
    assert_parses(
        "SomeTable[Column]",
        structure(
            Some("SomeTable"),
            StructuredReferenceArea::NONE,
            Some("Column"),
            Some("Column"),
        ),
    );
    assert_parses(
        "[4]!SomeTable[Column]",
        external_structure(
            4,
            "SomeTable",
            StructuredReferenceArea::NONE,
            Some("Column"),
            Some("Column"),
        ),
    );
}

#[test]
fn formula_errors() {
    assert_error_contains("A1)", "The formula `A1)` wasn't parsed correctly. The expression `A1` was parsed, but the rest `)` wasn't.");
    assert_error_contains(
        "(1),#REF!",
        "The formula `(1),#REF!` wasn't parsed correctly.",
    );
    assert_error_contains(
        "FUNC(),#REF!",
        "The formula `FUNC(),#REF!` wasn't parsed correctly.",
    );
}

#[test]
fn ast_ranges_match_upstream_visitor_expectations() {
    use closedxml_parser::ast::SymbolRange;
    let f = AstFactoryImpl;
    let cases = [
        ("SUM( {1,2,3})", 5, 12),
        ("A1", 0, 2),
        ("A1 ", 0, 2),
        (" A1 ", 1, 3),
        (" $B7:D$18 ", 1, 9),
        ("  1:7", 2, 5),
    ];
    let n = parse_a1("SUM( {1,2,3})", &(), &f, ParseOptions::default()).unwrap();
    let array = find_array_range(&n).unwrap();
    assert_eq!(SymbolRange::new(5, 12), array);
    for (formula, start, end) in cases {
        if formula.starts_with("SUM") {
            continue;
        }
        let n = parse_a1(formula, &(), &f, ParseOptions::default()).unwrap();
        assert_eq!(SymbolRange::new(start, end), n.range, "{}", formula);
    }

    // Binary operator ranges are the accumulated expression range.
    let n = parse_a1("1+2+3+4", &(), &f, ParseOptions::default()).unwrap();
    let mut ranges = Vec::new();
    collect_binary_ranges(&n, &mut ranges);
    assert_eq!(
        vec![
            SymbolRange::new(0, 3),
            SymbolRange::new(0, 5),
            SymbolRange::new(0, 7)
        ],
        ranges
    );
}

fn collect_binary_ranges(
    node: &closedxml_parser::ast::AstNode,
    out: &mut Vec<closedxml_parser::ast::SymbolRange>,
) {
    if let closedxml_parser::ast::NodeKind::Binary { left, right, .. } = &node.kind {
        collect_binary_ranges(left, out);
        out.push(node.range);
        collect_binary_ranges(right, out);
    }
}

fn find_array_range(
    node: &closedxml_parser::ast::AstNode,
) -> Option<closedxml_parser::ast::SymbolRange> {
    if let closedxml_parser::ast::NodeKind::Array { .. } = &node.kind {
        return Some(node.range);
    }
    for child in node.children() {
        if let Some(r) = find_array_range(child) {
            return Some(r);
        }
    }
    None
}
