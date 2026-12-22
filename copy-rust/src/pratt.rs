//! Pratt-style alternative parser, ported from the upstream `Pratt` folder.
//!
//! The main production parser is the recursive-descent parser in `parser.rs`.
//! This module preserves the upstream Pratt implementation and its tests; it
//! handles a subset of formulas (no arrays/functions/table references), as in
//! the upstream code.

use crate::ast::{BinaryOperation, SymbolRange};
use crate::error::ParseError;
use crate::factory::AstFactory;
use crate::name_utils::{is_name_valid, is_sheet_name_valid, should_quote};
use crate::reference::{
    ReferenceArea, ReferenceAxisType, ReferenceStyle, RowCol, MAX_COL, MAX_ROW, MIN_COL, MIN_ROW,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenType {
    Ident,
    Number,
    Text,
    Error,
    QIdent,
    SquareIdent,
    Bang,
    Comma,
    Semicolon,
    Pow,
    Mul,
    Div,
    Plus,
    Minus,
    Concat,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Percent,
    Range,
    Spill,
    Intersection,
    LeftParen,
    RightParen,
    LeftCurly,
    RightCurly,
    Whitespace,
    Eof,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrattToken {
    pub ty: TokenType,
    pub range: SymbolRange,
}

pub struct Lexer<'a> {
    input: &'a str,
    i: usize, // byte index of the next code point
    c: Option<char>,
    start: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            i: 0,
            c: None,
            start: 0,
        }
    }

    pub fn reset(&mut self, input: &'a str) {
        self.input = input;
        self.i = 0;
        self.c = None;
        self.start = 0;
    }

    pub fn consume(&mut self) -> Result<PrattToken, ParseError> {
        self.next()
    }

    pub fn peek(&mut self, distance: usize) -> Result<PrattToken, ParseError> {
        // Non-destructive lookahead: save the lexer state, consume `distance+1`
        // tokens, then restore.  The earlier implementation consumed input.
        let saved_i = self.i;
        let saved_c = self.c;
        let saved_start = self.start;
        let mut token = self.next()?;
        for _ in 0..distance {
            token = self.next()?;
        }
        self.i = saved_i;
        self.c = saved_c;
        self.start = saved_start;
        Ok(token)
    }

    fn advance(&mut self) -> Option<char> {
        if self.i >= self.input.len() {
            self.c = None;
            return None;
        }
        let ch = self.input[self.i..].chars().next().unwrap();
        self.i += ch.len_utf8();
        self.c = Some(ch);
        Some(ch)
    }

    fn next(&mut self) -> Result<PrattToken, ParseError> {
        if self.c.is_none() && self.i == 0 {
            self.advance();
        }
        match self.c {
            None => Ok(PrattToken {
                ty: TokenType::Eof,
                range: SymbolRange::new(self.input.len(), self.input.len()),
            }),
            Some(_) => {
                self.start = self.i - self.current_char_len();
                self.next_token()
            }
        }
    }

    fn current_char_len(&self) -> usize {
        self.c.map(|c| c.len_utf8()).unwrap_or(0)
    }

    fn next_token(&mut self) -> Result<PrattToken, ParseError> {
        let c = self.c.unwrap();

        if c.is_ascii_digit() {
            self.digit_sequence()?;
            if self.c == Some('.') {
                self.advance();
                self.digit_sequence()?;
            }
            self.exponent_part()?;
            return Ok(self.token(TokenType::Number));
        }
        if c == '.' {
            self.advance();
            self.digit_sequence()?;
            self.exponent_part()?;
            return Ok(self.token(TokenType::Number));
        }
        if c == '"' {
            self.advance();
            while self.c.is_some() {
                if self.c == Some('"') {
                    self.advance();
                    if self.c != Some('"') {
                        return Ok(self.token(TokenType::Text));
                    }
                }
                let ch = self.c.unwrap();
                if !is_xml10_char(ch) {
                    return Err(ParseError::new(format!(
                        "Invalid text character (codepoint {:x}).",
                        ch as u32
                    )));
                }
                self.advance();
            }
            return Err(self.unterminated_literal('"'));
        }
        if c == '\'' {
            while self.c.is_some() {
                self.advance();
                if self.c == Some('\'') {
                    self.advance();
                    if self.c != Some('\'') {
                        return Ok(self.token(TokenType::QIdent));
                    }
                }
            }
            return Err(self.unterminated_literal('\''));
        }
        if is_ident_start(c) {
            self.advance();
            while self.c.is_some() && is_ident_next(self.c.unwrap()) {
                self.advance();
            }
            return Ok(self.token(TokenType::Ident));
        }

        let simple = match c {
            '+' => Some(TokenType::Plus),
            '-' => Some(TokenType::Minus),
            '*' => Some(TokenType::Mul),
            '/' => Some(TokenType::Div),
            '^' => Some(TokenType::Pow),
            '%' => Some(TokenType::Percent),
            '&' => Some(TokenType::Concat),
            '!' => Some(TokenType::Bang),
            '(' => Some(TokenType::LeftParen),
            ')' => Some(TokenType::RightParen),
            '{' => Some(TokenType::LeftCurly),
            '}' => Some(TokenType::RightCurly),
            ',' => Some(TokenType::Comma),
            ';' => Some(TokenType::Semicolon),
            ':' => Some(TokenType::Range),
            '@' => Some(TokenType::Intersection),
            '=' => Some(TokenType::Equal),
            _ => None,
        };
        if let Some(ty) = simple {
            self.advance();
            return Ok(self.token(ty));
        }

        if c == '<' {
            self.advance();
            if self.c == Some('>') {
                self.advance();
                return Ok(self.token(TokenType::NotEqual));
            }
            if self.c == Some('=') {
                self.advance();
                return Ok(self.token(TokenType::LessEqual));
            }
            return Ok(self.token(TokenType::Less));
        }
        if c == '>' {
            self.advance();
            if self.c == Some('=') {
                self.advance();
                return Ok(self.token(TokenType::GreaterEqual));
            }
            return Ok(self.token(TokenType::Greater));
        }
        if is_whitespace(c) {
            loop {
                self.advance();
                match self.c {
                    Some(ch) if is_whitespace(ch) => continue,
                    _ => break,
                }
            }
            return Ok(self.token(TokenType::Whitespace));
        }
        if c == '#' {
            self.advance();
            let ch = self.c;
            match ch {
                Some('D' | 'd') => return self.error("#DIV/0!", 2),
                Some('R' | 'r') => return self.error("#REF!", 2),
                Some('V' | 'v') => return self.error("#VALUE!", 2),
                Some('G' | 'g') => return self.error("#GETTING_DATA", 2),
                Some('N' | 'n') => {
                    self.advance();
                    let c2 = self.c;
                    if c2 == Some('/') {
                        return self.error("#N/A", 3);
                    }
                    if c2 == Some('A') {
                        return self.error("#NAME?", 3);
                    }
                    self.advance();
                    let c3 = self.c;
                    if c2 == Some('U') && c3 == Some('L') {
                        return self.error("#NULL!", 4);
                    }
                    if c2 == Some('U') && c3 == Some('M') {
                        return self.error("#NUM!", 4);
                    }
                    return Err(ParseError::new(format!(
                        "Token Error was parsed from position {}, but was only partially matched.",
                        self.start
                    )));
                }
                _ => return Ok(self.token(TokenType::Spill)),
            }
        }
        if c == '[' {
            let mut level = 0i32;
            loop {
                match self.c {
                    Some('[') => level += 1,
                    Some(']') => level -= 1,
                    Some('\'') => {
                        self.advance();
                    }
                    _ => {}
                }
                if self.c.is_none() {
                    return Err(ParseError::new(format!(
                        "Unable to find closing square bracket for token from position {}.",
                        self.start
                    )));
                }
                if level > 2 {
                    return Err(ParseError::new(format!(
                        "There can be at most two nested square brackets in a token from position {}.",
                        self.start
                    )));
                }
                self.advance();
                if level <= 0 {
                    break;
                }
            }
            return Ok(self.token(TokenType::SquareIdent));
        }

        Err(ParseError::new(format!(
            "Unable to determine a token at position {}.",
            self.start
        )))
    }

    fn token(&self, ty: TokenType) -> PrattToken {
        // C# `_i` is the index of the current character, so a token ends
        // immediately before the character currently under the cursor.
        PrattToken {
            ty,
            range: SymbolRange::new(self.start, self.i - self.current_char_len()),
        }
    }

    fn unterminated_literal(&self, delimiter: char) -> ParseError {
        ParseError::new(format!(
            "An unterminated literal (delimiter {}) found at position {}.",
            delimiter, self.start
        ))
    }

    fn digit_sequence(&mut self) -> Result<(), ParseError> {
        if !matches!(self.c, Some(c) if c.is_ascii_digit()) {
            return Err(ParseError::new(format!(
                "Token Number was parsed from position {}, but was only partially matched.",
                self.start
            )));
        }
        while let Some(c) = self.c {
            if !c.is_ascii_digit() {
                break;
            }
            self.advance();
        }
        Ok(())
    }

    fn exponent_part(&mut self) -> Result<(), ParseError> {
        if matches!(self.c, Some('e' | 'E')) {
            self.advance();
            if matches!(self.c, Some('+' | '-')) {
                self.advance();
            }
            self.digit_sequence()?;
        }
        Ok(())
    }

    fn error(&mut self, expected: &str, start_offset: usize) -> Result<PrattToken, ParseError> {
        let chars: Vec<char> = expected.chars().collect();
        for expected_char in chars[start_offset..].iter() {
            self.advance();
            let actual = self
                .c
                .map(|c| {
                    if c.is_ascii_lowercase() {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    }
                })
                .unwrap_or('\0');
            if actual != *expected_char {
                return Err(ParseError::new(format!(
                    "Token Error was parsed from position {}, but was only partially matched.",
                    self.start
                )));
            }
        }
        self.advance();
        Ok(self.token(TokenType::Error))
    }
}

fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\r' | '\n' | '\t')
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic()
        || c == '$'
        || matches!(c, '_' | '\\' | '?')
        || (!c.is_ascii() && is_letter_or_mark(c))
}

fn is_ident_next(c: char) -> bool {
    if !c.is_ascii() {
        return is_ident_start(c);
    }
    if matches!(
        c,
        '!' | ','
            | ';'
            | '^'
            | '*'
            | '/'
            | '+'
            | '-'
            | '&'
            | '='
            | '<'
            | '>'
            | '%'
            | ':'
            | '#'
            | '@'
            | '('
            | ')'
            | '{'
            | '}'
            | ' '
    ) {
        return false;
    }
    is_ident_start(c) || c.is_ascii_digit() || c == '.'
}

fn is_letter_or_mark(c: char) -> bool {
    if c.is_alphabetic() {
        return true;
    }
    let cp = c as u32;
    // Combining marks in common scripts (Hebrew, Arabic, Latin, etc.).
    matches!(
        cp,
        0x0300..=0x036F
            | 0x0591..=0x05BD
            | 0x05BF
            | 0x05C1..=0x05C2
            | 0x05C4..=0x05C5
            | 0x05C7
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x0670
            | 0x06D6..=0x06DC
            | 0x06DF..=0x06E4
            | 0x06E7..=0x06E8
            | 0x06EA..=0x06ED
            | 0x0711
            | 0x0730..=0x074A
            | 0x07A6..=0x07B0
            | 0x07EB..=0x07F3
            | 0x0816..=0x0819
            | 0x081B..=0x0823
            | 0x0825..=0x0827
            | 0x0829..=0x082D
            | 0x0859..=0x085B
            | 0x08D4..=0x08E1
            | 0x08E3..=0x0902
            | 0x093A
            | 0x093C
            | 0x0941..=0x0948
            | 0x094D
            | 0x0951..=0x0957
            | 0x0962..=0x0963
    )
}

fn is_xml10_char(c: char) -> bool {
    let cp = c as u32;
    cp == 0x09
        || cp == 0x0A
        || cp == 0x0D
        || (0x20..=0xD7FF).contains(&cp)
        || (0xE000..=0xFFFD).contains(&cp)
        || (0x10000..=0x10FFFF).contains(&cp)
}

// ---------------------------------------------------------------------------
// Pratt parser
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Node<N> {
    value: N,
    range: SymbolRange,
}

impl<N> Node<N> {
    fn new(value: N, range: SymbolRange) -> Self {
        Self { value, range }
    }

    fn extend_left(self, token: PrattToken) -> Self {
        Node {
            value: self.value,
            range: SymbolRange::new(token.range.start, self.range.end),
        }
    }

    fn extend_right(self, token: PrattToken) -> Self {
        Node {
            value: self.value,
            range: SymbolRange::new(self.range.start, token.range.end),
        }
    }
}

pub struct PrattParser<'a, F: AstFactory> {
    lexer: Lexer<'a>,
    factory: &'a F,
    input: &'a str,
    max_depth: usize,
    depth: usize,
}

impl<'a, F: AstFactory> PrattParser<'a, F> {
    pub fn new(formula: &'a str, factory: &'a F) -> Self {
        Self {
            lexer: Lexer::new(formula),
            factory,
            input: formula,
            max_depth: 128,
            depth: 0,
        }
    }

    pub fn with_max_depth(formula: &'a str, factory: &'a F, max_depth: usize) -> Self {
        Self {
            lexer: Lexer::new(formula),
            factory,
            input: formula,
            max_depth,
            depth: 0,
        }
    }

    pub fn parse_formula(&mut self, ctx: &F::Context) -> Result<F::Node, ParseError> {
        self.lexer.reset(self.input);
        let node = self.parse_expression(ctx, 0)?;
        let trailing = self.lexer.consume()?;
        if trailing.ty != TokenType::Eof {
            return Err(ParseError::with_code(
                crate::error::ErrorCode::TrailingInput,
                format!(
                    "The formula `{}` wasn't parsed correctly; trailing token {:?} at byte {}.",
                    self.input, trailing.ty, trailing.range.start
                ),
            ));
        }
        Ok(node.value)
    }

    fn parse_expression(
        &mut self,
        ctx: &F::Context,
        min_bp: i32,
    ) -> Result<Node<F::Node>, ParseError> {
        self.depth += 1;
        if self.depth > self.max_depth {
            self.depth -= 1;
            return Err(ParseError::with_code(
                crate::error::ErrorCode::NestingTooDeep,
                format!("Maximum Pratt parse depth {} exceeded.", self.max_depth),
            ));
        }
        let result = self.parse_expression_inner(ctx, min_bp);
        self.depth -= 1;
        result
    }

    fn parse_expression_inner(
        &mut self,
        ctx: &F::Context,
        min_bp: i32,
    ) -> Result<Node<F::Node>, ParseError> {
        let mut node = self.prefix(ctx)?;
        loop {
            let next = self.peek_token()?;
            if next.ty == TokenType::Eof {
                break;
            }
            let bp = match next.ty {
                TokenType::Plus | TokenType::Minus => 3,
                TokenType::Mul | TokenType::Div => 4,
                TokenType::Pow => 5,
                _ => break,
            };
            if bp <= min_bp {
                break;
            }
            let op = self.lexer.consume()?;
            let op_kind = match op.ty {
                TokenType::Plus => BinaryOperation::Addition,
                TokenType::Minus => BinaryOperation::Subtraction,
                TokenType::Mul => BinaryOperation::Multiplication,
                TokenType::Div => BinaryOperation::Division,
                TokenType::Pow => BinaryOperation::Power,
                _ => {
                    return Err(ParseError::new("Unexpected operator token."));
                }
            };
            let right = self.parse_expression(ctx, bp)?;
            let range = SymbolRange::new(node.range.start, right.range.end);
            let value = self
                .factory
                .binary_node(ctx, range, op_kind, node.value, right.value);
            node = Node::new(value, range);
        }
        Ok(node)
    }

    fn peek_token(&mut self) -> Result<PrattToken, ParseError> {
        // The lexer is single-pass; peek is implemented by consuming and
        // remembering the token in the parser state would be cleaner, but the
        // upstream Pratt parser uses a queue.  We approximate by tokenizing a
        // clone of the lexer state.
        let saved_i = self.lexer.i;
        let saved_c = self.lexer.c;
        let saved_start = self.lexer.start;
        let token = self.lexer.consume()?;
        self.lexer.i = saved_i;
        self.lexer.c = saved_c;
        self.lexer.start = saved_start;
        Ok(token)
    }

    fn prefix(&mut self, ctx: &F::Context) -> Result<Node<F::Node>, ParseError> {
        let token = self.lexer.consume()?;
        match token.ty {
            TokenType::Number => {
                let text = &self.input[token.range.start..token.range.end];
                let number: f64 = text
                    .parse()
                    .map_err(|_| ParseError::new(format!("Invalid number '{}'.", text)))?;
                let value = self.factory.number_node(ctx, token.range, number);
                Ok(Node::new(value, token.range))
            }
            TokenType::LeftParen => {
                let node = self.parse_expression(ctx, 0)?;
                let right = self.lexer.consume()?;
                if right.ty != TokenType::RightParen {
                    return Err(ParseError::new("Expected ')'."));
                }
                Ok(node.extend_left(token).extend_right(right))
            }
            TokenType::Ident => self.ident(ctx, token),
            _ => Err(ParseError::new(format!(
                "No parselet found for {:?}.",
                token.ty
            ))),
        }
    }

    fn ident(&mut self, ctx: &F::Context, token: PrattToken) -> Result<Node<F::Node>, ParseError> {
        let text = &self.input[token.range.start..token.range.end];

        // A1 area / cell / colspan / rowspan
        if let Some((area, range)) = self.try_reference_a1(token)? {
            let value = self.factory.reference(ctx, range, area);
            return Ok(Node::new(value, range));
        }

        // sheet!A1 / sheet!name
        if let Some(sheet_name) = self.try_unquoted_sheet(text) {
            let next = self.peek_token()?;
            if next.ty == TokenType::Bang {
                let bang = self.lexer.consume()?;
                let sheet_range = SymbolRange::new(token.range.start, bang.range.end);
                let after = self.lexer.consume()?;
                let after_text = &self.input[after.range.start..after.range.end];
                if let Some((area, area_range)) = self.try_reference_a1(after)? {
                    let range = SymbolRange::new(sheet_range.start, area_range.end);
                    let value = self.factory.sheet_reference(ctx, range, &sheet_name, area);
                    return Ok(Node::new(value, range));
                }
                if let Some(name) = self.try_name(after_text) {
                    let range = SymbolRange::new(sheet_range.start, after.range.end);
                    let value = self.factory.sheet_name(ctx, range, &sheet_name, &name);
                    return Ok(Node::new(value, range));
                }
                return Err(ParseError::new(format!(
                    "Unable to parse value starting from position {}.",
                    token.range.start
                )));
            }
        }

        if text.eq_ignore_ascii_case("TRUE") {
            let value = self.factory.logical_node(ctx, token.range, true);
            return Ok(Node::new(value, token.range));
        }
        if text.eq_ignore_ascii_case("FALSE") {
            let value = self.factory.logical_node(ctx, token.range, false);
            return Ok(Node::new(value, token.range));
        }

        // 3D reference
        if let Some(start_sheet) = self.try_unquoted_sheet(text) {
            let next = self.peek_token()?;
            if next.ty == TokenType::Range {
                // consume range
                self.lexer.consume()?;
                let end_token = self.lexer.consume()?;
                let end_text = &self.input[end_token.range.start..end_token.range.end];
                if end_token.ty == TokenType::Ident && self.try_unquoted_sheet(end_text).is_some() {
                    let next2 = self.peek_token()?;
                    if next2.ty == TokenType::Bang {
                        self.lexer.consume()?;
                        let ref_token = self.lexer.consume()?;
                        if let Some((area, area_range)) = self.try_reference_a1(ref_token)? {
                            let end_sheet = self.try_unquoted_sheet(end_text).unwrap();
                            let range = SymbolRange::new(token.range.start, area_range.end);
                            let value = self.factory.reference_3d(
                                ctx,
                                range,
                                &start_sheet,
                                &end_sheet,
                                area,
                            );
                            return Ok(Node::new(value, range));
                        }
                    }
                }
                return Err(ParseError::new(format!(
                    "Unable to parse value starting from position {}.",
                    token.range.start
                )));
            }
        }

        if let Some(name) = self.try_name(text) {
            let value = self.factory.name(ctx, token.range, &name);
            return Ok(Node::new(value, token.range));
        }

        Err(ParseError::new(format!(
            "Unable to parse value starting from position {}.",
            token.range.start
        )))
    }

    fn try_reference_a1(
        &mut self,
        token: PrattToken,
    ) -> Result<Option<(ReferenceArea, SymbolRange)>, ParseError> {
        if token.ty != TokenType::Ident && token.ty != TokenType::Number {
            return Ok(None);
        }
        let text = &self.input[token.range.start..token.range.end];

        // cell / area
        if token.ty == TokenType::Ident {
            if let Some(cell1) = try_get_cell_a1(text) {
                let next = self.peek_token()?;
                if next.ty == TokenType::Range {
                    let range_token = self.lexer.consume()?;
                    let second = self.lexer.consume()?;
                    if second.ty == TokenType::Ident {
                        let second_text = &self.input[second.range.start..second.range.end];
                        if let Some(cell2) = try_get_cell_a1(second_text) {
                            let area = ReferenceArea {
                                first: cell1,
                                second: cell2,
                            };
                            let range = SymbolRange::new(token.range.start, second.range.end);
                            let _ = range_token;
                            return Ok(Some((area, range)));
                        }
                    }
                    return Ok(None);
                }
                let area = ReferenceArea::single(cell1);
                return Ok(Some((area, token.range)));
            }

            if let Some(col1) = try_get_col_a1(text) {
                let next = self.peek_token()?;
                if next.ty == TokenType::Range {
                    self.lexer.consume()?;
                    let second = self.lexer.consume()?;
                    if second.ty == TokenType::Ident {
                        let second_text = &self.input[second.range.start..second.range.end];
                        if let Some(col2) = try_get_col_a1(second_text) {
                            let area = ReferenceArea {
                                first: col1,
                                second: col2,
                            };
                            let range = SymbolRange::new(token.range.start, second.range.end);
                            return Ok(Some((area, range)));
                        }
                    }
                }
            }
        }

        if let Some(row1) = try_get_row_a1(text) {
            let next = self.peek_token()?;
            if next.ty == TokenType::Range {
                self.lexer.consume()?;
                let second = self.lexer.consume()?;
                if second.ty == TokenType::Number || second.ty == TokenType::Ident {
                    let second_text = &self.input[second.range.start..second.range.end];
                    if let Some(row2) = try_get_row_a1(second_text) {
                        let area = ReferenceArea {
                            first: row1,
                            second: row2,
                        };
                        let range = SymbolRange::new(token.range.start, second.range.end);
                        return Ok(Some((area, range)));
                    }
                }
            }
        }
        Ok(None)
    }

    fn try_unquoted_sheet(&self, text: &str) -> Option<String> {
        if is_sheet_name_valid(text) && !should_quote(text) {
            Some(text.to_string())
        } else {
            None
        }
    }

    fn try_name(&self, text: &str) -> Option<String> {
        if is_name_valid(text) {
            Some(text.to_string())
        } else {
            None
        }
    }
}

fn try_get_cell_a1(text: &str) -> Option<RowCol> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() < 2 || chars.len() > 11 {
        return None;
    }
    let mut i = 0usize;
    let abs_col = chars[i] == '$';
    if abs_col {
        i += 1;
    }
    let mut col = 0i32;
    while i < chars.len() && chars[i].is_ascii_alphabetic() {
        col = col * 26 + (chars[i].to_ascii_uppercase() as i32 - 'A' as i32 + 1);
        i += 1;
    }
    if col < MIN_COL || col > MAX_COL || i >= chars.len() {
        return None;
    }
    let abs_row = chars[i] == '$';
    if abs_row {
        i += 1;
        if i >= chars.len() {
            return None;
        }
    }
    if chars[i] == '0' {
        return None;
    }
    let mut row = 0i32;
    while i < chars.len() && chars[i].is_ascii_digit() {
        row = row * 10 + (chars[i] as i32 - '0' as i32);
        i += 1;
    }
    if row < MIN_ROW || row > MAX_ROW || i != chars.len() {
        return None;
    }
    Some(RowCol::cell_axes(
        abs_row,
        row,
        abs_col,
        col,
        ReferenceStyle::A1,
    ))
}

fn try_get_col_a1(text: &str) -> Option<RowCol> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || chars.len() > 4 {
        return None;
    }
    let mut i = 0usize;
    let abs_col = chars[i] == '$';
    if abs_col {
        i += 1;
    }
    let mut col = 0i32;
    while i < chars.len() && chars[i].is_ascii_alphabetic() {
        col = col * 26 + (chars[i].to_ascii_uppercase() as i32 - 'A' as i32 + 1);
        i += 1;
    }
    if col < MIN_COL || col > MAX_COL || i != chars.len() {
        return None;
    }
    Some(RowCol::column_endpoint(abs_col, col, ReferenceStyle::A1))
}

fn try_get_row_a1(text: &str) -> Option<RowCol> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() || chars.len() > 8 {
        return None;
    }
    let mut i = 0usize;
    let abs_row = chars[i] == '$';
    if abs_row {
        i += 1;
        if i >= chars.len() {
            return None;
        }
    }
    if chars[i] == '0' {
        return None;
    }
    let mut row = 0i32;
    while i < chars.len() && chars[i].is_ascii_digit() {
        row = row * 10 + (chars[i] as i32 - '0' as i32);
        i += 1;
    }
    if row < MIN_ROW || row > MAX_ROW || i != chars.len() {
        return None;
    }
    Some(RowCol::row_endpoint(abs_row, row, ReferenceStyle::A1))
}

pub fn parse_formula_a1_default(formula: &str) -> Result<crate::ast::AstNode, ParseError> {
    use crate::factory::AstFactoryImpl;
    let factory = AstFactoryImpl;
    let mut parser = PrattParser::new(formula, &factory);
    parser.parse_formula(&())
}

// Keep imports used by tests and downstream users.
pub const _AXIS_NONE: ReferenceAxisType = ReferenceAxisType::None;
pub const _STYLE_A1: ReferenceStyle = ReferenceStyle::A1;
