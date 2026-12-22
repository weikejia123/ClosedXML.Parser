mod support;

use closedxml_parser::ast::AstNode;
use closedxml_parser::error::ParseError;
use closedxml_parser::pratt::{parse_formula_a1_default, Lexer, TokenType};

fn consume(input: &str) -> Result<(TokenType, String), ParseError> {
    let mut lexer = Lexer::new(input);
    let token = lexer.consume()?;
    Ok((
        token.ty,
        input[token.range.start..token.range.end].to_string(),
    ))
}

fn assert_token(input: &str, ty: TokenType) {
    let (actual, text) = consume(input).unwrap();
    assert_eq!(ty, actual, "input {}", input);
    assert_eq!(input, text, "input {}", input);
}

fn assert_fail(input: &str, needle: &str) {
    let err = consume(input).expect_err(&format!("expected failure for {}", input));
    assert!(
        err.message().contains(needle),
        "{} -> {}",
        input,
        err.message()
    );
}

#[test]
fn number_tokens() {
    for input in [
        "0",
        "1",
        "90",
        "00050",
        "0.0",
        "1.2",
        "0010.0020",
        "999.99",
        ".0",
        ".1",
        ".0001",
        ".987",
        "0e0",
        "0E0",
        "1e2",
        "1E2",
        "987e12",
        "0.0e4",
        "12.724e13",
        "12.3E2",
        ".0e0",
        ".1e2",
        ".987e54",
        "1e+7",
        "74e-32",
        "15E-0",
        "0e+0",
        "01e+7",
        "0.0e+0",
        "1.2e+3",
        "01.2e+3",
        "1.2E+3",
        "12.34e+56",
        ".0e+0",
        ".1e+2",
        ".12E+34",
        ".012e+034",
    ] {
        assert_token(input, TokenType::Number);
    }
    assert_fail("0e+", "Number");
    assert_fail(".0e+", "Number");
}

#[test]
fn text_tokens() {
    for input in [
        "\"\"",
        "\"Some text\"",
        "\"Some \"\" text\"",
        "\"\u{1F98A}\"",
    ] {
        assert_token(input, TokenType::Text);
    }
    for input in ["\"", "\"text", "\"text\"\"", "\"Some \"\" text"] {
        assert_fail(input, "unterminated literal");
    }
    assert_fail("\"\u{0015}\"", "Invalid text character");
}

#[test]
fn error_tokens() {
    for input in [
        "#DIV/0!",
        "#GETTING_DATA",
        "#N/A",
        "#NAME?",
        "#NULL!",
        "#NUM!",
        "#REF!",
        "#VALUE!",
    ] {
        assert_token(input, TokenType::Error);
    }
    assert_token("#ref!", TokenType::Error);
}

#[test]
fn qident_tokens() {
    for input in [
        "''",
        "'[1]Something'",
        "'Jane''s'",
        "'New York'",
        "'January 1st:December 31st'",
        "'[7]Year 20:Year 25'",
        "'[Book.xlsx]Year 20:Year 25'",
        "'[End*Near.xlsx]Final'",
        "''''''",
    ] {
        assert_token(input, TokenType::QIdent);
    }
    for input in ["'", "'Jane''s", "'''''"] {
        assert_fail(input, "unterminated literal");
    }
}

#[test]
fn ident_tokens() {
    for input in [
        "ABC",
        "A1",
        "$A$1",
        "AEF$A$1",
        "name",
        "TRUE",
        "FALSE",
        "true",
        "false",
        "?name",
        "\\name",
        "_name",
        "name?",
        "name\\",
        "name_",
        "some.name",
        "_xlfn.ACOT",
        "\u{05D0}\u{05D1}\u{05E0}",
        "\u{05E9}\u{05B0}\u{05DC}\u{05D5}\u{05DD}",
    ] {
        assert_token(input, TokenType::Ident);
    }
}

#[test]
fn square_ident_tokens() {
    for input in [
        "[1]",
        "[]",
        "['[]",
        "[Book1.xlsx]",
        "[#Data]",
        "[[#Data]]",
        "[[#Data],[#Headers]]",
        "['#]",
        "[985]",
        "[Jan:Dec]",
        "['['['[]",
        "[']']']]",
    ] {
        assert_token(input, TokenType::SquareIdent);
    }
    assert_fail("[Ja[[a]]]", "at most two nested square brackets");
    for input in ["[", "[text", "[[", "[a[b", "[Start[]and end"] {
        assert_fail(input, "Unable to find closing square bracket");
    }
}

#[test]
fn operator_tokens() {
    let cases = [
        ('!', TokenType::Bang),
        (':', TokenType::Range),
        (',', TokenType::Comma),
        (';', TokenType::Semicolon),
        ('^', TokenType::Pow),
        ('*', TokenType::Mul),
        ('/', TokenType::Div),
        ('+', TokenType::Plus),
        ('-', TokenType::Minus),
        ('&', TokenType::Concat),
        ('%', TokenType::Percent),
        ('#', TokenType::Spill),
        ('@', TokenType::Intersection),
        ('(', TokenType::LeftParen),
        (')', TokenType::RightParen),
        ('{', TokenType::LeftCurly),
        ('}', TokenType::RightCurly),
        ('=', TokenType::Equal),
    ];
    for (text, ty) in cases {
        assert_token(&text.to_string(), ty);
    }
    assert_token("<>", TokenType::NotEqual);
    assert_token("<", TokenType::Less);
    assert_token("<=", TokenType::LessEqual);
    assert_token(">", TokenType::Greater);
    assert_token(">=", TokenType::GreaterEqual);
    assert_token(" ", TokenType::Whitespace);
    assert_token("\t", TokenType::Whitespace);
    assert_token("\n", TokenType::Whitespace);
    assert_token("\r", TokenType::Whitespace);
    assert_token("\t \r\n", TokenType::Whitespace);
}

#[test]
fn ident_stops_at_operators() {
    let ops = [
        ('!', TokenType::Bang),
        (',', TokenType::Comma),
        (';', TokenType::Semicolon),
        ('^', TokenType::Pow),
        ('*', TokenType::Mul),
        ('/', TokenType::Div),
        ('+', TokenType::Plus),
        ('-', TokenType::Minus),
        ('&', TokenType::Concat),
        ('=', TokenType::Equal),
        ('%', TokenType::Percent),
        (':', TokenType::Range),
        ('#', TokenType::Spill),
        ('@', TokenType::Intersection),
        ('(', TokenType::LeftParen),
        (')', TokenType::RightParen),
        ('{', TokenType::LeftCurly),
        ('}', TokenType::RightCurly),
        (' ', TokenType::Whitespace),
    ];
    for (op, ty) in ops {
        let input = format!("name{}", op);
        let mut lexer = Lexer::new(&input);
        let t1 = lexer.consume().unwrap();
        assert_eq!(TokenType::Ident, t1.ty);
        assert_eq!("name", &input[t1.range.start..t1.range.end]);
        let t2 = lexer.consume().unwrap();
        assert_eq!(ty, t2.ty);
        assert_eq!(op.to_string(), &input[t2.range.start..t2.range.end]);
    }
}

#[test]
fn pratt_precedence() {
    let cases = [
        ("1+2+3+4", "(((1+2)+3)+4)"),
        ("1-2-3-4", "(((1-2)-3)-4)"),
        ("1-2+3-4+5", "((((1-2)+3)-4)+5)"),
        ("1*2*3*4", "(((1*2)*3)*4)"),
        ("1/2/3/4", "(((1/2)/3)/4)"),
        ("1*2/3*4/5", "((((1*2)/3)*4)/5)"),
        ("2^3^4^5", "(((2^3)^4)^5)"),
        ("1+(2+3+4)+((5+6)+7)", "((1+((2+3)+4))+((5+6)+7))"),
        ("1-(2-3-4)-((5-6)-7)", "((1-((2-3)-4))-((5-6)-7))"),
        ("2^(3^4)^5", "((2^(3^4))^5)"),
        ("1+2*3+4/5*6^7-8", "(((1+(2*3))+((4/5)*(6^7)))-8)"),
    ];
    for (formula, normalized) in cases {
        let node = parse_formula_a1_default(formula).unwrap();
        assert_eq!(normalized, normalized_form(&node), "{}", formula);
    }
}

fn normalized_form(node: &AstNode) -> String {
    match &node.kind {
        closedxml_parser::ast::NodeKind::Value(v) => v.display(),
        closedxml_parser::ast::NodeKind::Binary {
            operation,
            left,
            right,
        } => format!(
            "({}{}{})",
            normalized_form(left),
            operation.symbol(),
            normalized_form(right)
        ),
        _ => panic!("unexpected node {:?}", node),
    }
}

#[test]
fn pratt_ident_parselet_recognizes_references() {
    let cases = [
        ("A1:B1", "reference"),
        ("$A$1:$B$1", "reference"),
        ("A1", "reference"),
        ("A$1", "reference"),
        ("$A1", "reference"),
        ("$A$1", "reference"),
        ("XFD1048576", "reference"),
        ("A:B", "reference"),
        ("$GE:$XFD", "reference"),
        ("$1:8", "reference"),
        ("$72:$85", "reference"),
        ("Sheet!A1:B2", "sheetReference"),
        ("Sheet!$Z$84:$BG$99", "sheetReference"),
        ("Sheet!A1", "sheetReference"),
        ("Sheet!$Z$84", "sheetReference"),
        ("Sheet!$4:81", "sheetReference"),
        ("Sheet!$1:$5", "sheetReference"),
        ("Sheet!name", "sheetName"),
        ("Sheet!_name", "sheetName"),
        ("Sheet!1:2", "sheetReference"),
        ("Sheet!1:$2", "sheetReference"),
        ("_name", "name"),
        ("name", "name"),
        ("sheet1:sheet2!A1:B2", "reference3D"),
        ("sheet1:sheet2!$A$1:$B$2", "reference3D"),
        ("sheet1:sheet2!A1", "reference3D"),
        ("sheet1:sheet2!$A$1", "reference3D"),
        ("sheet1:sheet2!A:C", "reference3D"),
        ("sheet1:sheet2!$A:$C", "reference3D"),
        ("sheet1:sheet2!1:2", "reference3D"),
        ("sheet1:sheet2!$1:$2", "reference3D"),
    ];
    for (formula, expected_type) in cases {
        let node = parse_formula_a1_default(formula).unwrap();
        assert_eq!(expected_type, node.type_name(), "{}", formula);
        assert_eq!(
            formula,
            node.display(closedxml_parser::reference::ReferenceStyle::A1),
            "{}",
            formula
        );
    }
}

#[test]
fn pratt_invalid_references() {
    for formula in [
        "sheet!$",
        "sheet!",
        "$",
        "A01",
        "A0",
        "A1048577",
        "XFE1",
        "sheet1:sheet2!",
        "sheet1:sheet2!A",
        "sheet1:sheet2!name",
    ] {
        assert!(parse_formula_a1_default(formula).is_err(), "{}", formula);
    }
}
