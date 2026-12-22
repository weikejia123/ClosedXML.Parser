//! Parsers for individual token payloads and the public `ReferenceParser`.
//!
//! This is a direct port of `TokenParser.cs` and `ReferenceParser.cs`.  Token
//! payloads are small, so a `Vec<char>` is used for index-based parsing; this
//! also keeps Unicode code-point indexing straightforward.

use crate::error::{ErrorCode, ParseError};
use crate::lexer::tokenize_a1;
use crate::reference::{
    ReferenceArea, ReferenceAxisType, ReferenceStyle, RowCol, StructuredReferenceArea, MAX_COL,
    MAX_ROW, MIN_COL, MIN_ROW,
};
use crate::token::{
    symbol_name, Token, A1_CELL, A1_SPAN_REFERENCE, COLON, EOF_SYMBOL_ID, NAME, SINGLE_SHEET_PREFIX,
};

pub const REF_ERROR: &str = "#REF!";

fn parse_error(message: impl Into<String>) -> ParseError {
    ParseError::with_code(ErrorCode::InvalidReference, message)
}

fn chars(input: &str) -> Vec<char> {
    input.chars().collect()
}

fn at(c: &[char], i: usize) -> Result<char, ParseError> {
    c.get(i)
        .copied()
        .ok_or_else(|| parse_error("Bug in token parser: token ended unexpectedly."))
}

fn is_letter(ch: char) -> bool {
    ch.is_ascii_alphabetic()
}

fn is_digit(ch: char) -> bool {
    ch.is_ascii_digit()
}

// ---------------------------------------------------------------------------
// Sheet prefix payloads
// ---------------------------------------------------------------------------

/// Parse a `SINGLE_SHEET_PREFIX` token (e.g. `Sheet!`, `[3]Sheet!`,
/// `'Jane''s'!`).  Returns the workbook index (if any) and the unescaped sheet
/// name.
pub fn parse_single_sheet_prefix(input: &str) -> Result<(Option<i32>, String), ParseError> {
    let trimmed = input.trim_end();
    if trimmed.is_empty() {
        return Err(parse_error("Empty sheet prefix."));
    }
    let escaped = trimmed.starts_with('\'');
    let inner = if escaped {
        if trimmed.len() < 3 || !trimmed.ends_with("'!") {
            return Err(parse_error("Invalid escaped sheet prefix."));
        }
        &trimmed[1..trimmed.len() - 2]
    } else {
        if !trimmed.ends_with('!') {
            return Err(parse_error("Invalid sheet prefix."));
        }
        &trimmed[..trimmed.len() - 1]
    };

    let (index, rest) = extract_workbook_index(inner)?;
    let sheet = if escaped {
        get_escaped_sheet_name(rest)
    } else {
        rest.to_string()
    };
    Ok((index, sheet))
}

/// Parse a `SHEET_RANGE_PREFIX` token (e.g. `First:Last!`,
/// `[2]First:Last!`, `'Monty''s:Johnny''s'!`).
pub fn parse_sheet_range_prefix(input: &str) -> Result<(Option<i32>, String, String), ParseError> {
    if input.is_empty() {
        return Err(parse_error("Empty sheet range prefix."));
    }
    let escaped = input.starts_with('\'');
    let inner = if escaped {
        if input.len() < 3 || !input.ends_with("'!") {
            return Err(parse_error("Invalid escaped sheet range prefix."));
        }
        &input[1..input.len() - 2]
    } else {
        if !input.ends_with('!') {
            return Err(parse_error("Invalid sheet range prefix."));
        }
        &input[..input.len() - 1]
    };

    let (index, rest) = extract_workbook_index(inner)?;

    if escaped {
        let (first, rest2) = escaped_name_until(rest, ':')?;
        let second = get_escaped_sheet_name(rest2);
        Ok((index, first, second))
    } else {
        let colon = rest
            .find(':')
            .ok_or_else(|| parse_error("Sheet range prefix has no colon."))?;
        Ok((
            index,
            rest[..colon].to_string(),
            rest[colon + 1..].to_string(),
        ))
    }
}

fn extract_workbook_index(input: &str) -> Result<(Option<i32>, &str), ParseError> {
    if !input.starts_with('[') {
        return Ok((None, input));
    }
    let c = chars(input);
    let mut i = 1usize;
    let mut number: i32 = 0;
    let mut any = false;
    while i < c.len() && c[i] != ']' {
        let digit = at(&c, i)?;
        if !is_digit(digit) {
            return Err(parse_error("Invalid workbook index."));
        }
        number = number
            .saturating_mul(10)
            .saturating_add(digit as i32 - '0' as i32);
        any = true;
        i += 1;
    }
    if !any || i >= c.len() {
        return Err(parse_error("Invalid workbook index."));
    }
    Ok((Some(number), &input[i + 1..]))
}

/// Unescape a doubled-tick sheet name and consume to the end.
fn get_escaped_sheet_name(input: &str) -> String {
    let c = chars(input);
    let mut out = String::new();
    let mut i = 0usize;
    while i < c.len() {
        if c[i] == '\'' {
            i += 1;
        }
        if i < c.len() {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Unescape a doubled-tick sheet name until `end_char`; return the name and the
/// remainder after the delimiter.
fn escaped_name_until(input: &str, end_char: char) -> Result<(String, &str), ParseError> {
    let c = chars(input);
    let mut out = String::new();
    let mut i = 0usize;
    loop {
        if i >= c.len() {
            return Err(parse_error("Unterminated sheet name in range prefix."));
        }
        if c[i] == '\'' {
            i += 1;
            if i >= c.len() {
                return Err(parse_error("Unterminated escaped sheet name."));
            }
        }
        let ch = c[i];
        i += 1;
        if ch == end_char {
            // Compute the byte remainder after the delimiter char.
            let byte_pos = input
                .char_indices()
                .nth(i)
                .map(|(p, _)| p)
                .unwrap_or(input.len());
            return Ok((out, &input[byte_pos..]));
        }
        out.push(ch);
    }
}

pub fn parse_book_prefix(input: &str) -> Result<i32, ParseError> {
    let (index, _) = extract_workbook_index(input)?;
    index.ok_or_else(|| parse_error("Book prefix has no workbook index."))
}

// ---------------------------------------------------------------------------
// Table reference payloads
// ---------------------------------------------------------------------------

/// Parse an `INTRA_TABLE_REFERENCE` token.
pub fn parse_intra_table_reference(
    input: &str,
) -> Result<(StructuredReferenceArea, Option<String>, Option<String>), ParseError> {
    let c = chars(input);
    if c.len() < 2 {
        return Err(parse_error("Invalid table reference."));
    }
    let mut i = 1usize;

    if at(&c, i)? == '#' {
        let area = get_area(&c, i)?;
        return Ok((area, None, None));
    }

    if at(&c, i)? != '[' && at(&c, i)? != ' ' {
        let area = StructuredReferenceArea::NONE;
        if at(&c, i)? == ']' {
            return Ok((area, None, None));
        }
        let (first, next) = get_structured_name(&c, i)?;
        i = next;
        let last = if i < c.len() && at(&c, i)? == ':' {
            let (last, next) = get_structured_name(&c, i + 1)?;
            i = next;
            Some(last)
        } else {
            None
        };
        let _ = i;
        return Ok((area, Some(first), last));
    }

    // SPACED_LBRACKET INNER_REFERENCE SPACED_RBRACKET
    i = skip_whitespaces(&c, i);
    let mut area = StructuredReferenceArea::NONE;

    if i + 1 < c.len() && c[i + 1] == '#' {
        i += 1;
        let item = get_area(&c, i)?;
        i += get_area_length(item) + 1;
        area = area.union(item);
        i = skip_comma(&c, i)?;
    }

    if i + 1 < c.len() && c[i + 1] == '#' {
        i += 1;
        let item = get_area(&c, i)?;
        i += get_area_length(item) + 1;
        area = area.union(item);
        i = skip_comma(&c, i)?;
    }

    let (first, next) = get_structured_name(&c, i)?;
    i = next;
    let last = if i < c.len() && c[i] == ':' {
        let (last, _) = get_structured_name(&c, i + 1)?;
        Some(last)
    } else {
        None
    };

    Ok((area, Some(first), last))
}

fn skip_whitespaces(c: &[char], mut i: usize) -> usize {
    while i < c.len() && matches!(c[i], ' ' | '\n' | '\r') {
        i += 1;
    }
    i
}

fn skip_comma(c: &[char], mut i: usize) -> Result<usize, ParseError> {
    i = skip_whitespaces(c, i);
    if i >= c.len() || c[i] != ',' {
        return Err(parse_error("Expected comma in structured reference."));
    }
    i = skip_whitespaces(c, i + 1);
    Ok(i)
}

fn get_structured_name(c: &[char], start: usize) -> Result<(String, usize), ParseError> {
    let mut out = String::new();
    let mut i = start + if at(c, start)? == '[' { 1 } else { 0 };
    while i < c.len() {
        let mut ch = c[i];
        if ch == ']' || ch == ':' {
            return Ok((out, i + if ch == ']' { 1 } else { 0 }));
        }
        if ch == '\'' {
            i += 1;
            ch = at(c, i)?;
        }
        out.push(ch);
        i += 1;
    }
    Ok((out, i))
}

fn get_area(c: &[char], i: usize) -> Result<StructuredReferenceArea, ParseError> {
    if i + 2 >= c.len() {
        return Err(parse_error("Invalid structured reference keyword."));
    }
    let ch = c[i + 1];
    let area = match ch.to_ascii_uppercase() {
        'A' => StructuredReferenceArea::ALL,
        'D' => StructuredReferenceArea::DATA,
        'H' => StructuredReferenceArea::HEADERS,
        'T' => match c[i + 2].to_ascii_uppercase() {
            'O' => StructuredReferenceArea::TOTALS,
            'H' => StructuredReferenceArea::THIS_ROW,
            _ => return Err(parse_error("Unsupported structured reference keyword.")),
        },
        _ => return Err(parse_error("Unsupported structured reference keyword.")),
    };
    Ok(area)
}

fn get_area_length(area: StructuredReferenceArea) -> usize {
    if area == StructuredReferenceArea::ALL {
        4
    } else if area == StructuredReferenceArea::DATA {
        5
    } else if area == StructuredReferenceArea::HEADERS {
        8
    } else if area == StructuredReferenceArea::THIS_ROW {
        9
    } else if area == StructuredReferenceArea::TOTALS {
        7
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Function names and cell functions
// ---------------------------------------------------------------------------

/// Extract the cell part of a `CELL_FUNCTION_LIST` token (e.g. `A1(`).
/// The upstream implementation always parses the payload with A1 semantics.
pub fn extract_cell_function(cell_function_token: &str) -> Result<RowCol, ParseError> {
    let c = chars(cell_function_token);
    let mut i = 0usize;
    read_a1_cell(&c, &mut i)
}

/// Extract a function name from a `USER_DEFINED_FUNCTION_NAME` /
/// `REF_FUNCTION_LIST` token.  The token ends with `(` (possibly followed by
/// whitespace).
pub fn extract_local_function_name(function_name_with_brace: &str) -> &str {
    match function_name_with_brace.rfind('(') {
        Some(idx) => &function_name_with_brace[..idx],
        None => function_name_with_brace,
    }
}

// ---------------------------------------------------------------------------
// Reference payloads
// ---------------------------------------------------------------------------

pub fn parse_reference(input: &str, is_a1: bool) -> Result<ReferenceArea, ParseError> {
    if is_a1 {
        parse_a1_reference(input)
    } else {
        parse_r1c1_reference(input)
    }
}

fn parse_r1c1_reference(input: &str) -> Result<ReferenceArea, ParseError> {
    let c = chars(input);
    let mut i = 0usize;
    let first = parse_r1c1_endpoint(&c, &mut i)?;
    if i == c.len() {
        return Ok(ReferenceArea::single(first));
    }
    if i >= c.len() || c[i] != ':' {
        return Err(parse_error(
            "Bug in token parser: unexpected R1C1 reference.",
        ));
    }
    i += 1;
    let second = parse_r1c1_endpoint(&c, &mut i)?;
    Ok(ReferenceArea { first, second })
}

fn parse_r1c1_endpoint(c: &[char], i: &mut usize) -> Result<RowCol, ParseError> {
    let ch = at(c, *i)?;
    if ch == 'C' || ch == 'c' {
        let (ty, value) = read_r1c1_axis(c, i)?;
        return Ok(RowCol::new(
            ReferenceAxisType::None,
            0,
            ty,
            value,
            ReferenceStyle::R1C1,
        )?);
    }
    if ch != 'R' && ch != 'r' {
        return Err(parse_error(
            "Bug in token parser: unexpected R1C1 reference.",
        ));
    }
    let (row_ty, row) = read_r1c1_axis(c, i)?;
    if *i == c.len() || (c[*i] != 'C' && c[*i] != 'c') {
        return Ok(RowCol::new(
            row_ty,
            row,
            ReferenceAxisType::None,
            0,
            ReferenceStyle::R1C1,
        )?);
    }
    let (col_ty, col) = read_r1c1_axis(c, i)?;
    Ok(RowCol::new(row_ty, row, col_ty, col, ReferenceStyle::R1C1)?)
}

fn read_r1c1_axis(c: &[char], i: &mut usize) -> Result<(ReferenceAxisType, i32), ParseError> {
    let mut pos = *i + 1;
    if pos == c.len() {
        *i = pos;
        return Ok((ReferenceAxisType::Relative, 0));
    }
    if c[pos] == '[' {
        pos += 1;
        let negative = pos < c.len() && c[pos] == '-';
        if negative {
            pos += 1;
        }
        let mut value = 0i32;
        while pos < c.len() && is_digit(c[pos]) {
            value = value
                .saturating_mul(10)
                .saturating_add(c[pos] as i32 - '0' as i32);
            pos += 1;
        }
        if pos >= c.len() || c[pos] != ']' {
            return Err(parse_error("Invalid relative R1C1 reference."));
        }
        pos += 1;
        *i = pos;
        return Ok((
            ReferenceAxisType::Relative,
            if negative { -value } else { value },
        ));
    }

    let mut absolute = 0i32;
    while pos < c.len() && is_digit(c[pos]) {
        absolute = absolute
            .saturating_mul(10)
            .saturating_add(c[pos] as i32 - '0' as i32);
        pos += 1;
    }
    *i = pos;
    if absolute == 0 {
        return Ok((ReferenceAxisType::Relative, 0));
    }
    Ok((ReferenceAxisType::Absolute, absolute))
}

fn parse_a1_reference(input: &str) -> Result<ReferenceArea, ParseError> {
    let c = chars(input);
    if c.is_empty() {
        return Err(parse_error("Empty A1 reference."));
    }
    let mut i = 0usize;

    let abs1 = at(&c, i)? == '$';
    if abs1 {
        i += 1;
    }
    if i >= c.len() {
        return Err(parse_error("Invalid A1 reference."));
    }

    if !is_letter(at(&c, i)?) {
        // A1_ROW ':' A1_ROW
        let row1 = read_row(&c, &mut i)?;
        if i >= c.len() || c[i] != ':' {
            return Err(parse_error("Invalid A1 row span."));
        }
        i += 1;
        let abs_row2 = i < c.len() && c[i] == '$';
        if abs_row2 {
            i += 1;
        }
        let row2 = read_row(&c, &mut i)?;
        let first = RowCol::new(
            if abs1 {
                ReferenceAxisType::Absolute
            } else {
                ReferenceAxisType::Relative
            },
            row1,
            ReferenceAxisType::None,
            0,
            ReferenceStyle::A1,
        )?;
        let second = RowCol::new(
            if abs_row2 {
                ReferenceAxisType::Absolute
            } else {
                ReferenceAxisType::Relative
            },
            row2,
            ReferenceAxisType::None,
            0,
            ReferenceStyle::A1,
        )?;
        return Ok(ReferenceArea { first, second });
    }

    let col = read_column(&c, &mut i)?;
    if i < c.len() && c[i] == ':' {
        // A1_COLUMN ':' A1_COLUMN
        i += 1;
        let abs_col2 = i < c.len() && c[i] == '$';
        if abs_col2 {
            i += 1;
        }
        let col2 = read_column(&c, &mut i)?;
        let first = RowCol::new(
            ReferenceAxisType::None,
            0,
            if abs1 {
                ReferenceAxisType::Absolute
            } else {
                ReferenceAxisType::Relative
            },
            col,
            ReferenceStyle::A1,
        )?;
        let second = RowCol::new(
            ReferenceAxisType::None,
            0,
            if abs_col2 {
                ReferenceAxisType::Absolute
            } else {
                ReferenceAxisType::Relative
            },
            col2,
            ReferenceStyle::A1,
        )?;
        return Ok(ReferenceArea { first, second });
    }

    let second_abs = i < c.len() && c[i] == '$';
    if second_abs {
        i += 1;
    }
    let row = read_row(&c, &mut i)?;
    let cell = RowCol::new(
        if second_abs {
            ReferenceAxisType::Absolute
        } else {
            ReferenceAxisType::Relative
        },
        row,
        if abs1 {
            ReferenceAxisType::Absolute
        } else {
            ReferenceAxisType::Relative
        },
        col,
        ReferenceStyle::A1,
    )?;

    if i == c.len() {
        return Ok(ReferenceArea::single(cell));
    }
    if c[i] != ':' {
        return Err(parse_error("Invalid A1 cell reference."));
    }
    i += 1;
    let second = read_a1_cell(&c, &mut i)?;
    Ok(ReferenceArea {
        first: cell,
        second,
    })
}

fn read_a1_cell(c: &[char], i: &mut usize) -> Result<RowCol, ParseError> {
    let col_abs = *i < c.len() && c[*i] == '$';
    if col_abs {
        *i += 1;
    }
    let col = read_column(c, i)?;
    let row_abs = *i < c.len() && c[*i] == '$';
    if row_abs {
        *i += 1;
    }
    let row = read_row(c, i)?;
    Ok(RowCol::new(
        if row_abs {
            ReferenceAxisType::Absolute
        } else {
            ReferenceAxisType::Relative
        },
        row,
        if col_abs {
            ReferenceAxisType::Absolute
        } else {
            ReferenceAxisType::Relative
        },
        col,
        ReferenceStyle::A1,
    )?)
}

fn read_column(c: &[char], i: &mut usize) -> Result<i32, ParseError> {
    let mut column = 0i32;
    let mut pos = *i;
    if pos >= c.len() || !is_letter(c[pos]) {
        return Err(parse_error("Expected a column letter."));
    }
    while pos < c.len() && is_letter(c[pos]) {
        let ch = c[pos].to_ascii_uppercase();
        let letter = ch as i32 - 'A' as i32 + 1;
        column = column.saturating_mul(26).saturating_add(letter);
        pos += 1;
    }
    *i = pos;
    Ok(column)
}

fn read_row(c: &[char], i: &mut usize) -> Result<i32, ParseError> {
    let mut row = 0i32;
    let mut pos = *i;
    if pos >= c.len() || !is_digit(c[pos]) {
        return Err(parse_error("Expected a row number."));
    }
    while pos < c.len() && is_digit(c[pos]) {
        row = row
            .saturating_mul(10)
            .saturating_add(c[pos] as i32 - '0' as i32);
        pos += 1;
    }
    *i = pos;
    Ok(row)
}

// ---------------------------------------------------------------------------
// Public reference parser
// ---------------------------------------------------------------------------

pub struct ReferenceParser;

impl ReferenceParser {
    pub fn try_parse_a1(text: &str) -> Option<ReferenceArea> {
        let tokens = tokenize_a1(text);
        if !is_a1_reference(&tokens) {
            return None;
        }
        parse_reference(text, true).ok()
    }

    pub fn parse_a1(text: &str) -> Result<ReferenceArea, ParseError> {
        Self::try_parse_a1(text).ok_or_else(|| parse_error(format!("Unable to parse '{}'.", text)))
    }

    pub fn try_parse_sheet_a1(text: &str) -> Option<(String, ReferenceArea)> {
        let tokens = tokenize_a1(text);
        if tokens.is_empty() || tokens[0].symbol != SINGLE_SHEET_PREFIX {
            return None;
        }
        let prefix_text = &text[tokens[0].start..tokens[0].start + tokens[0].len];
        let (workbook_index, sheet_name) = parse_single_sheet_prefix(prefix_text).ok()?;
        if workbook_index.is_some() {
            return None;
        }
        if !is_a1_reference(&tokens[1..]) {
            return None;
        }
        let area_text = &text[tokens[0].len..];
        let area = parse_reference(area_text, true).ok()?;
        Some((sheet_name, area))
    }

    pub fn try_parse_a1_unified(text: &str) -> Option<(Option<String>, ReferenceArea)> {
        if let Some(area) = Self::try_parse_a1(text) {
            return Some((None, area));
        }
        Self::try_parse_sheet_a1(text).map(|(sheet, area)| (Some(sheet), area))
    }

    pub fn try_parse_name(text: &str) -> Option<(Option<String>, String)> {
        let tokens = tokenize_a1(text);
        if tokens.len() == 2 && tokens[0].symbol == NAME && tokens[1].symbol == EOF_SYMBOL_ID {
            return Some((None, text.to_string()));
        }
        Self::try_parse_sheet_name(text).map(|(sheet, name)| (Some(sheet), name))
    }

    pub fn try_parse_sheet_name(text: &str) -> Option<(String, String)> {
        let tokens = tokenize_a1(text);
        if tokens.len() != 3
            || tokens[0].symbol != SINGLE_SHEET_PREFIX
            || tokens[1].symbol != NAME
            || tokens[2].symbol != EOF_SYMBOL_ID
        {
            return None;
        }
        let prefix_text = &text[tokens[0].start..tokens[0].start + tokens[0].len];
        let (workbook_index, sheet_name) = parse_single_sheet_prefix(prefix_text).ok()?;
        if workbook_index.is_some() {
            return None;
        }
        let name_text = &text[tokens[1].start..tokens[1].start + tokens[1].len];
        Some((sheet_name, name_text.to_string()))
    }
}

fn is_a1_reference(tokens: &[Token]) -> bool {
    match tokens.len() {
        2 => {
            (tokens[0].symbol == A1_CELL || tokens[0].symbol == A1_SPAN_REFERENCE)
                && tokens[1].symbol == EOF_SYMBOL_ID
        }
        4 => {
            tokens[0].symbol == A1_CELL
                && tokens[1].symbol == COLON
                && tokens[2].symbol == A1_CELL
                && tokens[3].symbol == EOF_SYMBOL_ID
        }
        _ => false,
    }
}

/// Reference cell bounds, exposed for tests/CLI validation.
pub const BOUNDS: (i32, i32, i32, i32) = (MIN_ROW, MAX_ROW, MIN_COL, MAX_COL);

/// Symbol name helper for diagnostics.
pub fn token_name(symbol: i32) -> &'static str {
    symbol_name(symbol)
}
