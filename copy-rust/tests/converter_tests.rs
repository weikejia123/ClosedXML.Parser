mod support;

use closedxml_parser::FormulaConverter;

fn test_to_r1c1(cases: &[(&str, i32, i32, &str)]) {
    for (a1, row, col, r1c1) in cases {
        assert_eq!(
            *r1c1,
            FormulaConverter::to_r1c1(a1, *row, *col).unwrap(),
            "A1 {} at ({},{})",
            a1,
            row,
            col
        );
    }
}

fn test_to_a1(cases: &[(&str, i32, i32, &str)]) {
    for (r1c1, row, col, a1) in cases {
        assert_eq!(
            *a1,
            FormulaConverter::to_a1(r1c1, *row, *col).unwrap(),
            "R1C1 {} at ({},{})",
            r1c1,
            row,
            col
        );
    }
}

#[test]
fn constants_and_arrays_to_r1c1() {
    test_to_r1c1(&[
        ("true", 1, 1, "true"),
        ("FALSE", 1, 1, "FALSE"),
        ("1", 1, 1, "1"),
        ("\"Text\"", 1, 1, "\"Text\""),
        ("\"\"", 1, 1, "\"\""),
        ("#DIV/0!", 1, 1, "#DIV/0!"),
        (" { 1 }   ", 1, 1, " { 1 }   "),
        ("{1,2}", 1, 1, "{1,2}"),
        ("{1;2}", 1, 1, "{1;2}"),
        ("{ 1, 2;  3, 4 }", 1, 1, "{ 1, 2;  3, 4 }"),
        ("{TRUE}", 1, 1, "{TRUE}"),
        ("{ #DIV/0! } ", 1, 1, "{ #DIV/0! } "),
        ("{ \"\"}", 1, 1, "{ \"\"}"),
        ("{ \"Hello world\" }", 1, 1, "{ \"Hello world\" }"),
    ]);
}

#[test]
fn error_nodes_to_r1c1() {
    test_to_r1c1(&[
        ("SUM(#REF!$B$7)", 1, 1, "SUM(#REF!)"),
        ("SUM(Sheet!#REF!)", 1, 1, "SUM(Sheet!#REF!)"),
        ("SUM(#REF!#REF!)", 1, 1, "SUM(#REF!)"),
    ]);
}

#[test]
fn references_to_r1c1() {
    test_to_r1c1(&[
        ("B4", 4, 2, "RC"),
        ("B4", 5, 2, "R[-1]C"),
        ("B4", 4, 1, "RC[1]"),
        ("B4", 2, 1, "R[2]C[1]"),
        ("$B4", 4, 2, "RC2"),
        ("B$4", 4, 2, "R4C"),
        ("$B$4", 9, 7, "R4C2"),
        ("B4:B4", 2, 1, "R[2]C[1]"),
        ("B4:B$4", 2, 1, "R[2]C[1]:R4C[1]"),
        ("C5:Z14", 2, 6, "R[3]C[-3]:R[12]C[20]"),
    ]);
    test_to_r1c1(&[
        ("'Sheet name'!$D6", 4, 1, "'Sheet name'!R[2]C4"),
        ("January!$D2", 4, 1, "January!R[-2]C4"),
        ("'A''B'!$D2", 4, 1, "'A''B'!R[-2]C4"),
        ("January:December!$D6", 4, 1, "January:December!R[2]C4"),
        (
            "'Johnny''s:Denny''s'!$D6",
            4,
            1,
            "'Johnny''s:Denny''s'!R[2]C4",
        ),
        ("[74]Sheet5!$D6", 4, 1, "[74]Sheet5!R[2]C4"),
        (
            "'[6]Johnny''s house'!$D6",
            4,
            1,
            "'[6]Johnny''s house'!R[2]C4",
        ),
        ("[74]Sheet1:Sheet7!$D6", 4, 1, "[74]Sheet1:Sheet7!R[2]C4"),
        (
            "'[6]Johnny''s:Danny''s'!$D6",
            4,
            1,
            "'[6]Johnny''s:Danny''s'!R[2]C4",
        ),
    ]);
}

#[test]
fn functions_to_r1c1() {
    test_to_r1c1(&[
        ("RAND()", 4, 1, "RAND()"),
        ("RAND(   )  ", 4, 1, "RAND(   )  "),
        ("SIN( F8 ) ", 2, 3, "SIN( R[6]C[3] ) "),
        ("MOD(F8 ,  $A$1)", 2, 3, "MOD(R[6]C[3] ,  R1C1)"),
        ("IF(TRUE,,)", 2, 3, "IF(TRUE,,)"),
        (
            "Sheet1!UDF.SHEET.FUNC($F$1)",
            4,
            1,
            "Sheet1!UDF.SHEET.FUNC(R1C6)",
        ),
        (
            "'Johnny''s'!UDF.SHEET.FUNC($F$1)",
            4,
            1,
            "'Johnny''s'!UDF.SHEET.FUNC(R1C6)",
        ),
        (
            "Sheet1!UDF.SHEET.FUNC( $F$1  ) ",
            4,
            1,
            "Sheet1!UDF.SHEET.FUNC( R1C6  ) ",
        ),
        ("[4]!UDF.SHEET.FUNC($F$1)", 4, 1, "[4]!UDF.SHEET.FUNC(R1C6)"),
        (
            "[4]!UDF.SHEET.FUNC( $F$1  )",
            4,
            1,
            "[4]!UDF.SHEET.FUNC( R1C6  )",
        ),
        (
            "[4]Sheet1!UDF.SHEET.FUNC($F$1)",
            4,
            1,
            "[4]Sheet1!UDF.SHEET.FUNC(R1C6)",
        ),
        (
            "'[7]Johnny''s'!UDF.SHEET.FUNC($F$1)",
            4,
            1,
            "'[7]Johnny''s'!UDF.SHEET.FUNC(R1C6)",
        ),
        ("[2]Sheet1!F(  ) ", 4, 1, "[2]Sheet1!F(  ) "),
        (
            "[2]Sheet1!F(  $A$2,$F$1 ) ",
            4,
            1,
            "[2]Sheet1!F(  R2C1,R1C6 ) ",
        ),
        ("$A$5(TRUE,7)", 10, 15, "R5C1(TRUE,7)"),
        ("$A$5(TRUE ,  7)", 10, 15, "R5C1(TRUE ,  7)"),
    ]);
}

#[test]
fn structure_references_to_r1c1() {
    test_to_r1c1(&[
        ("[]", 10, 15, "[]"),
        ("[#Headers]", 10, 15, "[#Headers]"),
        ("[#Data]", 10, 15, "[#Data]"),
        ("[#Totals]", 10, 15, "[#Totals]"),
        ("[#All]", 10, 15, "[#All]"),
        ("[#This Row]", 10, 15, "[#This Row]"),
        ("[Column]", 10, 15, "[Column]"),
        ("[Space column]", 10, 15, "[Space column]"),
        ("[[#Data],[Column]]", 10, 15, "[[#Data],[Column]]"),
        (
            "[[#Data],[Space column]]",
            10,
            15,
            "[[#Data],[Space column]]",
        ),
        (
            "[[#Headers],[#Data],[Column]]",
            10,
            15,
            "[[#Headers],[#Data],[Column]]",
        ),
        (
            "[[#Data],[#Totals],[Space column]]",
            10,
            15,
            "[[#Data],[#Totals],[Space column]]",
        ),
        (
            "[[#All],[Column 1]:[Column 2]]",
            10,
            15,
            "[[#All],[Column 1]:[Column 2]]",
        ),
        (
            "[[#Data],[#Totals],[Column 1]:[Column 2]]",
            10,
            15,
            "[[#Data],[#Totals],[Column 1]:[Column 2]]",
        ),
        (
            "Table1[[#Data],[#Totals],[Column 1]:[Column 2]]",
            10,
            15,
            "Table1[[#Data],[#Totals],[Column 1]:[Column 2]]",
        ),
    ]);
}

#[test]
fn names_and_unary_to_r1c1() {
    test_to_r1c1(&[
        (" some_name + other_name", 1, 1, "some_name + other_name"),
        ("(A1),A2", 1, 1, "(RC),R[1]C"),
        ("Sheet1!defined_name", 1, 1, "Sheet1!defined_name"),
        (
            "'Sheet name'!defined_name",
            1,
            1,
            "'Sheet name'!defined_name",
        ),
        ("[4]!defined_name", 1, 1, "[4]!defined_name"),
        ("[0]Sheet5!name", 1, 1, "[0]Sheet5!name"),
        ("'[4]Happy sheet'!data", 1, 1, "'[4]Happy sheet'!data"),
        ("+B3", 1, 1, "+R[2]C[1]"),
        ("-8", 1, 1, "-8"),
        (" - 8 ", 1, 1, " - 8 "),
        ("100 %", 1, 1, "100 %"),
        ("@D8", 2, 5, "@R[6]C[-1]"),
        ("D8#", 2, 5, "R[6]C[-1]#"),
        ("5+1", 1, 1, "5+1"),
        ("5 +  1 ", 1, 1, "5 +  1 "),
        ("B3 +  $D$8 ", 1, 1, "R[2]C[1] +  R8C4 "),
        ("B3 /  $D$8 ", 1, 1, "R[2]C[1] /  R8C4 "),
        (" ( 1 + 2 ) / 4", 1, 1, " ( 1 + 2 ) / 4"),
        ("(1+((3 + A4)))", 1, 1, "(1+((3 + R[3]C)))"),
    ]);
}

#[test]
fn empty_sheet_error_is_reported() {
    assert!(FormulaConverter::to_r1c1("!#REF!", 1, 1).is_err());
    assert!(FormulaConverter::to_a1("!#REF!", 1, 1).is_err());
}

#[test]
fn to_a1_cases() {
    test_to_a1(&[
        ("RC", 4, 1, "A4"),
        ("R7C", 4, 2, "B$7"),
        ("R[2]C", 4, 2, "B6"),
        ("RC5", 4, 2, "$E4"),
        ("RC[3]", 4, 2, "E4"),
        ("R[2]C[1]:R[3]C[4]", 4, 3, "D6:G7"),
        ("C[-2]:C[1]", 4, 3, "A:D"),
        ("R[-2]:R[6]", 4, 3, "2:10"),
        ("Sheet4!R[2]C", 4, 2, "Sheet4!B6"),
        ("R[-4]C", 4, 1, "#REF!"),
        ("R[1048575]C", 2, 1, "#REF!"),
        ("RC[-4]", 1, 4, "#REF!"),
        ("RC[5]", 1, 16380, "#REF!"),
        ("C2:C4", 1, 1, "$B:$D"),
        ("C[-2]:C4", 1, 4, "B:$D"),
        ("C2:C[3]", 1, 4, "$B:G"),
        ("C[2]:C[3]", 1, 4, "F:G"),
        ("R2:R4", 1, 1, "$2:$4"),
        ("R[-2]:R4", 4, 1, "2:$4"),
        ("R2:R[3]", 4, 1, "$2:7"),
        ("R[2]:R[3]", 4, 1, "6:7"),
    ]);
}
