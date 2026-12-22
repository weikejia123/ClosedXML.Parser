mod support;

use closedxml_parser::reference::{ReferenceAxisType, ReferenceStyle};
use closedxml_parser::token_parser::{parse_reference, ReferenceParser};
use support::*;

#[test]
fn parse_a1_cells() {
    let r = parse_reference("$B$3", true).unwrap();
    assert_eq!(a1_axes(true, 3, true, 2), r.first);
    assert_eq!(r.first, r.second);

    let r = parse_reference("XFD1", true).unwrap();
    assert_eq!(a1_axes(false, 1, false, 16384), r.first);

    let r = parse_reference("$XFD$1048576", true).unwrap();
    assert_eq!(a1_axes(true, 1048576, true, 16384), r.first);
}

#[test]
fn parse_a1_spans() {
    let r = parse_reference("1:1", true).unwrap();
    assert_eq!(a1_row_endpoint(false, 1), r.first);
    assert_eq!(a1_row_endpoint(false, 1), r.second);

    let r = parse_reference("$5:10", true).unwrap();
    assert_eq!(a1_row_endpoint(true, 5), r.first);
    assert_eq!(a1_row_endpoint(false, 10), r.second);

    let r = parse_reference("A:A", true).unwrap();
    assert_eq!(a1_col_endpoint(false, 1), r.first);

    let r = parse_reference("$C:D", true).unwrap();
    assert_eq!(a1_col_endpoint(true, 3), r.first);
    assert_eq!(a1_col_endpoint(false, 4), r.second);
}

#[test]
fn parse_r1c1_references() {
    let r = parse_reference("C", false).unwrap();
    assert_eq!(
        rowcol(
            ReferenceAxisType::None,
            0,
            ReferenceAxisType::Relative,
            0,
            ReferenceStyle::R1C1
        ),
        r.first
    );

    let r = parse_reference("C[-14]", false).unwrap();
    assert_eq!(
        rowcol(
            ReferenceAxisType::None,
            0,
            ReferenceAxisType::Relative,
            -14,
            ReferenceStyle::R1C1
        ),
        r.first
    );

    let r = parse_reference("R[7]C2", false).unwrap();
    assert_eq!(
        rowcol(
            ReferenceAxisType::Relative,
            7,
            ReferenceAxisType::Absolute,
            2,
            ReferenceStyle::R1C1
        ),
        r.first
    );

    let r = parse_reference("R1C2:R3C4", false).unwrap();
    assert_eq!(
        rowcol(
            ReferenceAxisType::Absolute,
            1,
            ReferenceAxisType::Absolute,
            2,
            ReferenceStyle::R1C1
        ),
        r.first
    );
    assert_eq!(
        rowcol(
            ReferenceAxisType::Absolute,
            3,
            ReferenceAxisType::Absolute,
            4,
            ReferenceStyle::R1C1
        ),
        r.second
    );
}

#[test]
fn rowcol_display() {
    assert_eq!("A1", a1_relative(1, 1).display_a1());
    assert_eq!("$AB14", a1_axes(false, 14, true, 28).display_a1());
    assert_eq!("Z$4", a1_axes(true, 4, false, 26).display_a1());
    assert_eq!("$C$264", a1_axes(true, 264, true, 3).display_a1());

    assert_eq!("R[1]C[1]", r1c1_relative(1, 1).display_r1c1());
    assert_eq!("R[105]", r1c1_row_endpoint(false, 105).display_r1c1());
    assert_eq!("C[-7]", r1c1_col_endpoint(false, -7).display_r1c1());
    assert_eq!(
        "R1C1",
        rowcol(
            ReferenceAxisType::Absolute,
            1,
            ReferenceAxisType::Absolute,
            1,
            ReferenceStyle::R1C1
        )
        .display_r1c1()
    );
    assert_eq!("C8", r1c1_col_endpoint(true, 8).display_r1c1());
    assert_eq!("R1", r1c1_row_endpoint(true, 1).display_r1c1());
    assert_eq!(
        "C",
        rowcol(
            ReferenceAxisType::None,
            0,
            ReferenceAxisType::Relative,
            0,
            ReferenceStyle::R1C1
        )
        .display_r1c1()
    );
    assert_eq!(
        "R",
        rowcol(
            ReferenceAxisType::Relative,
            0,
            ReferenceAxisType::None,
            0,
            ReferenceStyle::R1C1
        )
        .display_r1c1()
    );
}

#[test]
fn reference_area_display_a1() {
    assert_eq!(
        "A1",
        area(a1_relative(1, 1), a1_relative(1, 1)).display_a1()
    );
    assert_eq!(
        "A1:C5",
        area(a1_relative(1, 1), a1_relative(5, 3)).display_a1()
    );
    assert_eq!(
        "6:6",
        area(a1_row_endpoint(false, 6), a1_row_endpoint(false, 6)).display_a1()
    );
    assert_eq!(
        "$65:$745",
        area(a1_row_endpoint(true, 65), a1_row_endpoint(true, 745)).display_a1()
    );
    assert_eq!(
        "79:$999",
        area(a1_row_endpoint(false, 79), a1_row_endpoint(true, 999)).display_a1()
    );
    assert_eq!(
        "E:E",
        area(a1_col_endpoint(false, 5), a1_col_endpoint(false, 5)).display_a1()
    );
    assert_eq!(
        "$AA:$BA",
        area(a1_col_endpoint(true, 27), a1_col_endpoint(true, 53)).display_a1()
    );
}

#[test]
fn reference_area_display_r1c1() {
    let a = area(
        rowcol(
            ReferenceAxisType::Absolute,
            7,
            ReferenceAxisType::Absolute,
            1,
            ReferenceStyle::R1C1,
        ),
        rowcol(
            ReferenceAxisType::Relative,
            0,
            ReferenceAxisType::None,
            0,
            ReferenceStyle::R1C1,
        ),
    );
    assert_eq!("R7C1:R", a.display_r1c1());

    let a = area(r1c1_row_endpoint(false, 6), r1c1_row_endpoint(false, 8));
    assert_eq!("R[6]:R[8]", a.display_r1c1());

    let a = area(r1c1_col_endpoint(false, 96), r1c1_col_endpoint(true, 663));
    assert_eq!("C[96]:C663", a.display_r1c1());
}

#[test]
fn to_a1_loops_out_of_bounds() {
    let cases = [
        ("RC", 1, 1, "A1"),
        ("RC[-5]", 1, 4, "XFC1"),
        ("RC[-4]", 1, 4, "XFD1"),
        ("RC[-3]", 1, 4, "A1"),
        ("RC[2]", 1, 16382, "XFD1"),
        ("RC[3]", 1, 16382, "A1"),
        ("RC[4]", 1, 16382, "B1"),
        ("R[-4]C", 4, 1, "A1048576"),
        ("R[-5]C", 4, 1, "A1048575"),
    ];
    for (r1c1, row, col, a1) in cases {
        let r = parse_reference(r1c1, false).unwrap().first;
        let expected = parse_reference(a1, true).unwrap().first;
        assert_eq!(expected, r.to_a1(row, col).unwrap(), "{}", r1c1);
    }
}

#[test]
fn reference_parser_try_parse() {
    assert!(ReferenceParser::try_parse_a1("$C$2").is_some());
    assert!(ReferenceParser::try_parse_a1("HELLO").is_none());
    assert!(ReferenceParser::try_parse_a1("10:$15").is_some());

    let (sheet, area) = ReferenceParser::try_parse_sheet_a1("Sheet!$C$2").unwrap();
    assert_eq!("Sheet", sheet);
    assert_eq!(a1_axes(true, 2, true, 3), area.first);

    let (sheet, area) = ReferenceParser::try_parse_sheet_a1("'Some Sheet'!C:D").unwrap();
    assert_eq!("Some Sheet", sheet);
    assert_eq!(a1_col_endpoint(false, 3), area.first);

    assert!(ReferenceParser::try_parse_sheet_a1("[1]Sheet!A1").is_none());
    assert!(ReferenceParser::try_parse_sheet_a1("A1").is_none());

    let (sheet, name) = ReferenceParser::try_parse_sheet_name("'Hello World'!Name").unwrap();
    assert_eq!("Hello World", sheet);
    assert_eq!("Name", name);

    let (sheet, name) = ReferenceParser::try_parse_name("Name").unwrap();
    assert!(sheet.is_none());
    assert_eq!("Name", name);
    assert!(ReferenceParser::try_parse_name("A1").is_none());

    let (sheet, area) = ReferenceParser::try_parse_a1_unified("Sheet!A1:B2").unwrap();
    assert_eq!(Some("Sheet".to_string()), sheet);
    assert_eq!(a1_relative(1, 1), area.first);
    assert_eq!(a1_relative(2, 2), area.second);
}

#[test]
fn name_utils() {
    use closedxml_parser::name_utils::{is_name_valid, is_sheet_name_valid, should_quote};
    let cases = [
        ("A", false),
        ("Z", false),
        ("\u{3773}", false),
        ("\u{33DD}", false),
        (" ", true),
        (".", true),
        ("^", true),
        ("!", true),
        ("+", true),
        ("0", true),
        ("\u{33DE}", true),
        ("\u{1F601}", true),
        ("AZ", false),
        ("A0", false),
        ("A.", false),
        ("A!", true),
        ("A+A", true),
        ("A\u{1F601}", true),
    ];
    for (name, quoted) in cases {
        assert_eq!(quoted, should_quote(name), "{}", name);
    }

    assert!(!is_sheet_name_valid(""));
    assert!(is_sheet_name_valid("name"));
    assert!(!is_sheet_name_valid("*"));
    assert!(!is_sheet_name_valid(":"));
    assert!(!is_sheet_name_valid(&"A".repeat(32)));
    assert!(is_name_valid("SomeName"));
    assert!(!is_name_valid("A1"));
}
