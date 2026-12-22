//! Recursive-descent formula parser.
//!
//! This is a direct port of `FormulaParser.cs`.  The grammar, operator
//! precedence, reference-expression backtracking and error messages are kept
//! semantically equivalent.  A configurable depth limit is added as a safety
//! boundary so hostile/deeply nested input cannot overflow the process stack.

use crate::ast::{BinaryOperation, SymbolRange, UnaryOperation};
use crate::error::{ErrorCode, ParseError};
use crate::factory::{AstFactory, AstFactoryImpl};
use crate::lexer::tokenize_parser_input;
use crate::reference::ReferenceArea;
use crate::token::{
    symbol_name, Token, A1_CELL, A1_SPAN_REFERENCE, BANG_REFERENCE, BOOK_PREFIX,
    CELL_FUNCTION_LIST, CLOSE_BRACE, CLOSE_CURLY, COLON, COMMA, CONCAT, DIV, EOF_SYMBOL_ID, EQUAL,
    GREATER_OR_EQUAL_THAN, GREATER_THAN, INTERSECT, INTRA_TABLE_REFERENCE, LESS_OR_EQUAL_THAN,
    LESS_THAN, LOGICAL_CONSTANT, MINUS, MULT, NAME, NONREF_ERRORS, NOT_EQUAL, NUMERICAL_CONSTANT,
    OPEN_BRACE, OPEN_CURLY, PERCENT, PLUS, POW, REF_CONSTANT, REF_FUNCTION_LIST, SEMICOLON,
    SHEET_RANGE_PREFIX, SINGLE_SHEET_PREFIX, SPACE, SPILL, STRING_CONSTANT,
    USER_DEFINED_FUNCTION_NAME,
};
use crate::token_parser::{
    extract_cell_function, extract_local_function_name, parse_book_prefix,
    parse_intra_table_reference, parse_reference, parse_sheet_range_prefix,
    parse_single_sheet_prefix, REF_ERROR,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseOptions {
    pub max_depth: usize,
    pub max_input_len: Option<usize>,
    pub max_tokens: Option<usize>,
    pub max_array_cells: Option<usize>,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            max_depth: 128,
            max_input_len: None,
            max_tokens: None,
            max_array_cells: None,
        }
    }
}

impl ParseOptions {
    /// A conservative **resource-safety** profile, not an Excel legality
    /// oracle. The byte/depth limits are chosen around Excel's practical
    /// formula and nesting ranges, but `excel_safe` does not decide whether a
    /// formula is semantically valid in Excel.
    pub fn excel_safe() -> Self {
        Self {
            max_depth: 64,
            max_input_len: Some(8192),
            max_tokens: Some(16384),
            max_array_cells: Some(8192),
        }
    }

    /// Explicit alias emphasizing that this is a resource policy.
    pub fn resource_safe() -> Self {
        Self::excel_safe()
    }
}

struct Expr<N> {
    node: N,
    is_ref: bool,
}

struct FormulaParser<'a, F: AstFactory> {
    input: &'a str,
    tokens: Vec<Token>,
    factory: &'a F,
    context: &'a F::Context,
    a1: bool,
    index: usize,
    current: Token,
    la: i32,
    depth: usize,
    options: ParseOptions,
}

impl<'a, F: AstFactory> FormulaParser<'a, F> {
    fn new(
        formula: &'a str,
        context: &'a F::Context,
        factory: &'a F,
        a1: bool,
        options: ParseOptions,
    ) -> Result<Self, ParseError> {
        if let Some(max) = options.max_input_len {
            if formula.len() > max {
                return Err(ParseError::with_code(
                    ErrorCode::InputTooLong,
                    format!(
                        "Formula length {} exceeds the configured maximum {}.",
                        formula.len(),
                        max
                    ),
                ));
            }
        }
        let tokens = tokenize_parser_input(formula, a1);
        if let Some(max) = options.max_tokens {
            if tokens.len() > max {
                return Err(ParseError::with_code(
                    ErrorCode::TokenLimitExceeded,
                    format!(
                        "Token count {} exceeds the configured maximum {}.",
                        tokens.len(),
                        max
                    ),
                ));
            }
        }
        let first = *tokens.first().ok_or_else(|| {
            ParseError::with_code(ErrorCode::EmptyFormula, "Token stream is empty.")
        })?;
        Ok(Self {
            input: formula,
            tokens,
            factory,
            context,
            a1,
            index: 0,
            current: first,
            la: first.symbol,
            depth: 0,
            options,
        })
    }

    fn parse(&mut self) -> Result<F::Node, ParseError> {
        let last = *self.tokens.last().expect("token stream has EOF");
        if last.is_error() {
            return Err(ParseError::at_with_code(
                ErrorCode::LexicalError,
                format!(
                    "Unable to determine token for '{}' at index {}.",
                    self.input, last.start
                ),
                last.start,
            ));
        }

        if self.la == SPACE {
            self.consume();
        }

        let expr = self.expression(false)?;
        if self.la != EOF_SYMBOL_ID {
            let parsed_part = &self.input[..self.current.start];
            let rest = &self.input[self.current.start..];
            return Err(ParseError::at_with_code(
                ErrorCode::TrailingInput,
                format!(
                "The formula `{}` wasn't parsed correctly. The expression `{}` was parsed, but the rest `{}` wasn't.",
                self.input, parsed_part, rest
            ),
                self.current.start,
            ));
        }
        Ok(expr.node)
    }

    fn consume(&mut self) {
        self.index += 1;
        if self.index < self.tokens.len() {
            self.current = self.tokens[self.index];
        }
        // At the end of the stream, keep the EOF token; the parser never calls
        // consume past it.
        self.la = self.current.symbol;
    }

    fn ll(&self, lookahead: usize) -> i32 {
        let idx = self.index + lookahead;
        if idx < self.tokens.len() {
            self.tokens[idx].symbol
        } else {
            EOF_SYMBOL_ID
        }
    }

    fn current_text(&self) -> &'a str {
        &self.input[self.current.start..self.current.start + self.current.len]
    }

    fn match_token(&mut self, expected: i32) -> Result<(), ParseError> {
        if self.la != expected {
            return Err(self.unexpected_expected(&[expected]));
        }
        self.consume();
        Ok(())
    }

    fn error(&self, message: impl AsRef<str>) -> ParseError {
        self.error_with_code(ErrorCode::UnexpectedToken, message)
    }

    fn error_with_code(&self, code: ErrorCode, message: impl AsRef<str>) -> ParseError {
        ParseError::at_with_code(
            code,
            format!(
                "Error at char {} of '{}': {}",
                self.current.start,
                self.input,
                message.as_ref()
            ),
            self.current.start,
        )
    }

    fn unexpected(&self) -> ParseError {
        self.error(format!("Unexpected token {}.", symbol_name(self.la)))
    }

    fn unexpected_expected(&self, expected: &[i32]) -> ParseError {
        let names = expected
            .iter()
            .map(|id| symbol_name(*id))
            .collect::<Vec<_>>()
            .join(",");
        self.error(format!(
            "Unexpected token {}, expected one of {}.",
            symbol_name(self.la),
            names
        ))
    }

    fn enter(&mut self) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > self.options.max_depth {
            self.depth -= 1;
            return Err(ParseError::at_with_code(
                ErrorCode::NestingTooDeep,
                format!(
                    "Maximum parse depth {} exceeded at char {} of '{}'.",
                    self.options.max_depth, self.current.start, self.input
                ),
                self.current.start,
            ));
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    // ---------------------------------------------------------------------
    // Expressions
    // ---------------------------------------------------------------------

    fn expression(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        self.enter()?;
        let result = self.expression_inner(skip_range_union);
        self.leave();
        result
    }

    fn expression_inner(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.concat_expression(skip_range_union)?;
        loop {
            let op = match self.la {
                GREATER_OR_EQUAL_THAN => BinaryOperation::GreaterOrEqualThan,
                LESS_OR_EQUAL_THAN => BinaryOperation::LessOrEqualThan,
                LESS_THAN => BinaryOperation::LessThan,
                GREATER_THAN => BinaryOperation::GreaterThan,
                NOT_EQUAL => BinaryOperation::NotEqual,
                EQUAL => BinaryOperation::Equal,
                _ => return Ok(expr),
            };
            self.consume();
            expr.is_ref = false;
            let right = self.concat_expression(skip_range_union)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self
                .factory
                .binary_node(self.context, range, op, expr.node, right.node);
            expr = Expr {
                node,
                is_ref: false,
            };
        }
    }

    fn concat_expression(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.additive_expression(skip_range_union)?;
        while self.la == CONCAT {
            self.consume();
            expr.is_ref = false;
            let right = self.additive_expression(skip_range_union)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self.factory.binary_node(
                self.context,
                range,
                BinaryOperation::Concat,
                expr.node,
                right.node,
            );
            expr = Expr {
                node,
                is_ref: false,
            };
        }
        Ok(expr)
    }

    fn additive_expression(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.multiplying_expression(skip_range_union)?;
        loop {
            let op = match self.la {
                PLUS => BinaryOperation::Addition,
                MINUS => BinaryOperation::Subtraction,
                _ => return Ok(expr),
            };
            self.consume();
            expr.is_ref = false;
            let right = self.multiplying_expression(skip_range_union)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self
                .factory
                .binary_node(self.context, range, op, expr.node, right.node);
            expr = Expr {
                node,
                is_ref: false,
            };
        }
    }

    fn multiplying_expression(
        &mut self,
        skip_range_union: bool,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.pow_expression(skip_range_union)?;
        loop {
            let op = match self.la {
                MULT => BinaryOperation::Multiplication,
                DIV => BinaryOperation::Division,
                _ => return Ok(expr),
            };
            self.consume();
            expr.is_ref = false;
            let right = self.pow_expression(skip_range_union)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self
                .factory
                .binary_node(self.context, range, op, expr.node, right.node);
            expr = Expr {
                node,
                is_ref: false,
            };
        }
    }

    fn pow_expression(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.percent_expression(skip_range_union)?;
        while self.la == POW {
            self.consume();
            expr.is_ref = false;
            let right = self.percent_expression(skip_range_union)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self.factory.binary_node(
                self.context,
                range,
                BinaryOperation::Power,
                expr.node,
                right.node,
            );
            expr = Expr {
                node,
                is_ref: false,
            };
        }
        Ok(expr)
    }

    fn percent_expression(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.prefix_atom_expression(skip_range_union)?;
        while self.la == PERCENT {
            self.consume();
            expr.is_ref = false;
            let range = SymbolRange::new(start, self.current.start);
            let node = self
                .factory
                .unary(self.context, range, UnaryOperation::Percent, expr.node);
            expr = Expr {
                node,
                is_ref: false,
            };
        }
        Ok(expr)
    }

    fn prefix_atom_expression(
        &mut self,
        skip_range_union: bool,
    ) -> Result<Expr<F::Node>, ParseError> {
        self.enter()?;
        let result = self.prefix_atom_expression_inner(skip_range_union);
        self.leave();
        result
    }

    fn prefix_atom_expression_inner(
        &mut self,
        skip_range_union: bool,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let op = match self.la {
            PLUS => UnaryOperation::Plus,
            MINUS => UnaryOperation::Minus,
            _ => return self.atom_expression(skip_range_union),
        };
        self.consume();
        let neutral = self.prefix_atom_expression(skip_range_union)?;
        let range = SymbolRange::new(start, self.current.start);
        let node = self.factory.unary(self.context, range, op, neutral.node);
        Ok(Expr {
            node,
            is_ref: false,
        })
    }

    fn atom_expression(&mut self, skip_range_union: bool) -> Result<Expr<F::Node>, ParseError> {
        match self.la {
            NONREF_ERRORS | LOGICAL_CONSTANT | NUMERICAL_CONSTANT | STRING_CONSTANT
            | OPEN_CURLY => {
                let node = self.constant()?;
                Ok(Expr {
                    node,
                    is_ref: false,
                })
            }
            OPEN_BRACE => {
                let start = self.current.start;
                self.consume();
                let inner = self.expression(false)?;
                self.match_token(CLOSE_BRACE)?;
                let nested = self.factory.nested(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    inner.node,
                );
                if inner.is_ref {
                    if skip_range_union {
                        return self.ref_implicit_expression(true, Some(nested));
                    }
                    return self.ref_expression(true, Some(nested));
                }
                Ok(Expr {
                    node: nested,
                    is_ref: false,
                })
            }
            CELL_FUNCTION_LIST => {
                let start = self.current.start;
                let cell = extract_cell_function(self.current_text())?;
                self.consume();
                let args = self.argument_list()?;
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.cell_function(self.context, range, cell, args);
                Ok(Expr {
                    node,
                    is_ref: false,
                })
            }
            USER_DEFINED_FUNCTION_NAME => {
                let node = self.local_function_call()?;
                Ok(Expr {
                    node,
                    is_ref: false,
                })
            }
            SINGLE_SHEET_PREFIX if self.ll(1) == USER_DEFINED_FUNCTION_NAME => {
                let start = self.current.start;
                let prefix_text = self.current_text();
                let (wb_index, sheet_name) = parse_single_sheet_prefix(prefix_text)?;
                self.consume();
                let function_name = extract_local_function_name(self.current_text()).to_string();
                self.consume();
                let args = self.argument_list()?;
                let range = SymbolRange::new(start, self.current.start);
                let node = if wb_index.is_none() {
                    self.factory.sheet_function(
                        self.context,
                        range,
                        &sheet_name,
                        &function_name,
                        args,
                    )
                } else {
                    self.factory.external_function(
                        self.context,
                        range,
                        wb_index.unwrap(),
                        Some(&sheet_name),
                        &function_name,
                        args,
                    )
                };
                Ok(Expr {
                    node,
                    is_ref: false,
                })
            }
            BOOK_PREFIX if self.ll(1) == USER_DEFINED_FUNCTION_NAME => {
                let start = self.current.start;
                let wb_index = parse_book_prefix(self.current_text())?;
                self.consume();
                let function_name = extract_local_function_name(self.current_text()).to_string();
                self.consume();
                let args = self.argument_list()?;
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.external_function(
                    self.context,
                    range,
                    wb_index,
                    None,
                    &function_name,
                    args,
                );
                Ok(Expr {
                    node,
                    is_ref: false,
                })
            }
            _ => {
                if skip_range_union {
                    self.ref_intersection_expression(false, None)
                } else {
                    self.ref_expression(false, None)
                }
            }
        }
    }

    // ---------------------------------------------------------------------
    // Reference expressions
    // ---------------------------------------------------------------------

    fn ref_expression(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.ref_implicit_expression(replace_first_atom, ref_atom)?;
        while self.la == COMMA {
            self.consume();
            let right = self.ref_implicit_expression(false, None)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self.factory.binary_node(
                self.context,
                range,
                BinaryOperation::Union,
                expr.node,
                right.node,
            );
            expr = Expr { node, is_ref: true };
        }
        Ok(expr)
    }

    fn ref_implicit_expression(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        self.enter()?;
        let result = self.ref_implicit_expression_inner(replace_first_atom, ref_atom);
        self.leave();
        result
    }

    fn ref_implicit_expression_inner(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        if self.la == INTERSECT {
            self.consume();
            let inner = self.ref_implicit_expression(replace_first_atom, ref_atom)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self.factory.unary(
                self.context,
                range,
                UnaryOperation::ImplicitIntersection,
                inner.node,
            );
            return Ok(Expr { node, is_ref: true });
        }
        self.ref_intersection_expression(replace_first_atom, ref_atom)
    }

    fn ref_intersection_expression(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.ref_range_expression(replace_first_atom, ref_atom)?;
        while self.la == SPACE {
            self.consume();
            let right = self.ref_range_expression(false, None)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self.factory.binary_node(
                self.context,
                range,
                BinaryOperation::Intersection,
                expr.node,
                right.node,
            );
            expr = Expr { node, is_ref: true };
        }
        Ok(expr)
    }

    fn ref_range_expression(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let mut expr = self.ref_spill_expression(replace_first_atom, ref_atom)?;
        while self.la == COLON {
            self.consume();
            let right = self.ref_spill_expression(false, None)?;
            let range = SymbolRange::new(start, self.current.start);
            let node = self.factory.binary_node(
                self.context,
                range,
                BinaryOperation::Range,
                expr.node,
                right.node,
            );
            expr = Expr { node, is_ref: true };
        }
        Ok(expr)
    }

    fn ref_spill_expression(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        let start = self.current.start;
        let atom = self.ref_atom_expression(replace_first_atom, ref_atom)?;
        if self.la == SPILL {
            self.consume();
            let range = SymbolRange::new(start, self.current.start);
            let node =
                self.factory
                    .unary(self.context, range, UnaryOperation::SpillRange, atom.node);
            return Ok(Expr { node, is_ref: true });
        }
        Ok(atom)
    }

    fn ref_atom_expression(
        &mut self,
        replace_first_atom: bool,
        ref_atom: Option<F::Node>,
    ) -> Result<Expr<F::Node>, ParseError> {
        if replace_first_atom {
            return Ok(Expr {
                node: ref_atom.expect("backtracked atom must be provided"),
                is_ref: true,
            });
        }

        match self.la {
            REF_CONSTANT => {
                let start = self.current.start;
                let error = self.current_text().to_uppercase();
                self.match_token(REF_CONSTANT)?;
                if self.la == REF_CONSTANT {
                    self.match_token(REF_CONSTANT)?;
                } else if self.la == A1_CELL {
                    self.match_token(A1_CELL)?;
                    if self.la == COLON && self.ll(1) == A1_CELL {
                        self.match_token(COLON)?;
                        self.match_token(A1_CELL)?;
                    }
                } else if self.la == A1_SPAN_REFERENCE {
                    self.match_token(A1_SPAN_REFERENCE)?;
                }
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.error_node(self.context, range, &error);
                Ok(Expr { node, is_ref: true })
            }
            OPEN_BRACE => {
                let start = self.current.start;
                self.consume();
                let inner = self.ref_expression(false, None)?;
                self.match_token(CLOSE_BRACE)?;
                let node = self.factory.nested(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    inner.node,
                );
                Ok(Expr { node, is_ref: true })
            }
            A1_CELL => {
                let start = self.current.start;
                let cell_text = self.current_text();
                let area = parse_reference(cell_text, self.a1)?;
                let mut area = area;
                self.consume();
                if self.la == COLON && self.ll(1) == A1_CELL {
                    self.consume();
                    let second = parse_reference(self.current_text(), self.a1)?;
                    self.consume();
                    area = ReferenceArea {
                        first: area.first,
                        second: second.first,
                    };
                }
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.reference(self.context, range, area);
                Ok(Expr { node, is_ref: true })
            }
            A1_SPAN_REFERENCE => {
                let start = self.current.start;
                let area = parse_reference(self.current_text(), self.a1)?;
                self.consume();
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.reference(self.context, range, area);
                Ok(Expr { node, is_ref: true })
            }
            BANG_REFERENCE => {
                let reference_text = &self.current_text()[1..];
                let start = self.current.start;
                if reference_text.eq_ignore_ascii_case(REF_ERROR) {
                    self.consume();
                    let node = self.factory.error_node(
                        self.context,
                        SymbolRange::new(start, self.current.start),
                        REF_ERROR,
                    );
                    return Ok(Expr { node, is_ref: true });
                }
                let area = parse_reference(reference_text, self.a1)?;
                self.consume();
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.bang_reference(self.context, range, area);
                Ok(Expr { node, is_ref: true })
            }
            SHEET_RANGE_PREFIX => {
                let start = self.current.start;
                let (wb_index, first_sheet, last_sheet) =
                    parse_sheet_range_prefix(self.current_text())?;
                self.consume();
                let area = self.a1_reference()?;
                if area.is_none() {
                    return Err(self.unexpected_expected(&[A1_CELL, A1_SPAN_REFERENCE]));
                }
                let range = SymbolRange::new(start, self.current.start);
                let node = match wb_index {
                    Some(wb) => self.factory.external_reference_3d(
                        self.context,
                        range,
                        wb,
                        &first_sheet,
                        &last_sheet,
                        area.unwrap(),
                    ),
                    None => self.factory.reference_3d(
                        self.context,
                        range,
                        &first_sheet,
                        &last_sheet,
                        area.unwrap(),
                    ),
                };
                Ok(Expr { node, is_ref: true })
            }
            REF_FUNCTION_LIST => {
                let node = self.local_function_call()?;
                Ok(Expr { node, is_ref: true })
            }
            NAME => {
                let start = self.current.start;
                let local_name = self.current_text().to_string();
                self.consume();
                if self.la == INTRA_TABLE_REFERENCE {
                    let (area, first_column, last_column) =
                        parse_intra_table_reference(self.current_text())?;
                    self.consume();
                    let range = SymbolRange::new(start, self.current.start);
                    let node = self.factory.table_structure_reference(
                        self.context,
                        range,
                        &local_name,
                        area,
                        first_column.as_deref(),
                        last_column.as_deref().or(first_column.as_deref()),
                    );
                    return Ok(Expr { node, is_ref: true });
                }

                if self.la == COLON && self.ll(1) == SINGLE_SHEET_PREFIX {
                    let first_sheet = local_name;
                    self.consume(); // COLON
                    let (wb_index, last_sheet_name) =
                        parse_single_sheet_prefix(self.current_text())?;
                    if wb_index.is_some() {
                        return Err(self.error("External workbook not expected."));
                    }
                    self.consume(); // SINGLE_SHEET_PREFIX
                    let area = self.a1_reference()?;
                    if area.is_none() {
                        return Err(self.unexpected_expected(&[A1_CELL, A1_SPAN_REFERENCE]));
                    }
                    let range = SymbolRange::new(start, self.current.start);
                    let node = self.factory.reference_3d(
                        self.context,
                        range,
                        &first_sheet,
                        &last_sheet_name,
                        area.unwrap(),
                    );
                    return Ok(Expr { node, is_ref: true });
                }

                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.name(self.context, range, &local_name);
                Ok(Expr { node, is_ref: true })
            }
            BOOK_PREFIX => {
                let start = self.current.start;
                let wb_index = parse_book_prefix(self.current_text())?;
                self.consume();
                let external_name = self.current_text().to_string();
                self.match_token(NAME)?;
                if self.la == INTRA_TABLE_REFERENCE {
                    let (area, first_column, last_column) =
                        parse_intra_table_reference(self.current_text())?;
                    self.consume();
                    let range = SymbolRange::new(start, self.current.start);
                    let node = self.factory.external_structure_reference(
                        self.context,
                        range,
                        wb_index,
                        &external_name,
                        area,
                        first_column.as_deref(),
                        last_column.as_deref().or(first_column.as_deref()),
                    );
                    return Ok(Expr { node, is_ref: true });
                }
                let range = SymbolRange::new(start, self.current.start);
                let node =
                    self.factory
                        .external_name(self.context, range, wb_index, &external_name);
                Ok(Expr { node, is_ref: true })
            }
            SINGLE_SHEET_PREFIX => {
                let start = self.current.start;
                let (wb_index, sheet_name) = parse_single_sheet_prefix(self.current_text())?;
                self.consume();
                let area = self.a1_reference()?;
                if let Some(area) = area {
                    let range = SymbolRange::new(start, self.current.start);
                    let node = match wb_index {
                        Some(wb) => self.factory.external_sheet_reference(
                            self.context,
                            range,
                            wb,
                            &sheet_name,
                            area,
                        ),
                        None => {
                            self.factory
                                .sheet_reference(self.context, range, &sheet_name, area)
                        }
                    };
                    return Ok(Expr { node, is_ref: true });
                }

                if self.la == REF_CONSTANT {
                    let error = self.current_text().to_string();
                    self.consume();
                    let node = self.factory.error_node(
                        self.context,
                        SymbolRange::new(start, self.current.start),
                        &error,
                    );
                    return Ok(Expr { node, is_ref: true });
                }

                let name = self.current_text().to_string();
                self.match_token(NAME)?;
                let range = SymbolRange::new(start, self.current.start);
                let node = match wb_index {
                    Some(wb) => self.factory.external_sheet_name(
                        self.context,
                        range,
                        wb,
                        &sheet_name,
                        &name,
                    ),
                    None => self
                        .factory
                        .sheet_name(self.context, range, &sheet_name, &name),
                };
                Ok(Expr { node, is_ref: true })
            }
            INTRA_TABLE_REFERENCE => {
                let start = self.current.start;
                let (area, first_column, last_column) =
                    parse_intra_table_reference(self.current_text())?;
                self.consume();
                let range = SymbolRange::new(start, self.current.start);
                let node = self.factory.structure_reference(
                    self.context,
                    range,
                    area,
                    first_column.as_deref(),
                    last_column.as_deref().or(first_column.as_deref()),
                );
                Ok(Expr { node, is_ref: true })
            }
            _ => Err(self.unexpected()),
        }
    }

    fn a1_reference(&mut self) -> Result<Option<ReferenceArea>, ParseError> {
        if self.la == A1_CELL {
            let area = parse_reference(self.current_text(), self.a1)?;
            self.consume();
            let mut area = area;
            if self.la == COLON && self.ll(1) == A1_CELL {
                self.consume();
                let second = parse_reference(self.current_text(), self.a1)?;
                area = ReferenceArea {
                    first: area.first,
                    second: second.first,
                };
                self.consume();
            }
            return Ok(Some(area));
        }
        if self.la == A1_SPAN_REFERENCE {
            let area = parse_reference(self.current_text(), self.a1)?;
            self.consume();
            return Ok(Some(area));
        }
        Ok(None)
    }

    // ---------------------------------------------------------------------
    // Constants and argument lists
    // ---------------------------------------------------------------------

    fn constant(&mut self) -> Result<F::Node, ParseError> {
        let start = self.current.start;
        match self.la {
            NONREF_ERRORS => self.error_node(),
            LOGICAL_CONSTANT => {
                let logical = matches!(self.current_text().chars().next(), Some('T' | 't'));
                self.consume();
                Ok(self.factory.logical_node(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    logical,
                ))
            }
            NUMERICAL_CONSTANT => {
                let number = parse_number(self.current_text())?;
                self.consume();
                Ok(self.factory.number_node(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    number,
                ))
            }
            STRING_CONSTANT => {
                let text = convert_text(self.current_text())?;
                self.consume();
                Ok(self.factory.text_node(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    &text,
                ))
            }
            OPEN_CURLY => {
                self.consume();
                let (elements, rows, columns) = self.constant_list_rows()?;
                self.match_token(CLOSE_CURLY)?;
                Ok(self.factory.array_node(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    rows,
                    columns,
                    elements,
                ))
            }
            _ => Err(self.unexpected()),
        }
    }

    fn constant_list_rows(&mut self) -> Result<(Vec<F::Scalar>, i32, i32), ParseError> {
        let mut elements: Vec<F::Scalar> = Vec::new();
        let row_size = self.constant_list_row(&mut elements)?;
        let mut height = 1;
        while self.la == SEMICOLON {
            self.consume();
            let next_size = self.constant_list_row(&mut elements)?;
            if next_size != row_size {
                return Err(self.error_with_code(
                    ErrorCode::InvalidArray,
                    "Rows of an array don't have same size.",
                ));
            }
            height += 1;
            if let Some(max) = self.options.max_array_cells {
                if height as usize * row_size as usize > max {
                    return Err(self.error_with_code(
                        ErrorCode::InvalidArray,
                        format!(
                            "Array cell count {} exceeds the configured maximum {}.",
                            height as usize * row_size as usize,
                            max
                        ),
                    ));
                }
            }
        }
        Ok((elements, height, row_size))
    }

    fn constant_list_row(&mut self, elements: &mut Vec<F::Scalar>) -> Result<i32, ParseError> {
        let before = elements.len();
        let value = self.array_constant()?;
        elements.push(value);
        while self.la == COMMA {
            self.consume();
            let value = self.array_constant()?;
            elements.push(value);
            if let Some(max) = self.options.max_array_cells {
                if elements.len() > max {
                    return Err(self.error_with_code(
                        ErrorCode::InvalidArray,
                        format!(
                            "Array cell count {} exceeds the configured maximum {}.",
                            elements.len(),
                            max
                        ),
                    ));
                }
            }
        }
        Ok((elements.len() - before) as i32)
    }

    fn array_constant(&mut self) -> Result<F::Scalar, ParseError> {
        let start = self.current.start;
        match self.la {
            REF_CONSTANT | NONREF_ERRORS => {
                let error = self.current_text().to_uppercase();
                self.consume();
                Ok(self.factory.error_value(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    &error,
                ))
            }
            LOGICAL_CONSTANT => {
                let logical = matches!(self.current_text().chars().next(), Some('T' | 't'));
                self.consume();
                Ok(self.factory.logical_value(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    logical,
                ))
            }
            MINUS => {
                self.consume();
                if self.la != NUMERICAL_CONSTANT {
                    return Err(self.unexpected_expected(&[NUMERICAL_CONSTANT]));
                }
                let value = -parse_number(self.current_text())?;
                self.consume();
                Ok(self.factory.number_value(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    value,
                ))
            }
            PLUS => {
                self.consume();
                if self.la != NUMERICAL_CONSTANT {
                    return Err(self.unexpected_expected(&[NUMERICAL_CONSTANT]));
                }
                let value = parse_number(self.current_text())?;
                self.consume();
                Ok(self.factory.number_value(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    value,
                ))
            }
            NUMERICAL_CONSTANT => {
                let value = parse_number(self.current_text())?;
                self.consume();
                Ok(self.factory.number_value(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    value,
                ))
            }
            STRING_CONSTANT => {
                let value = convert_text(self.current_text())?;
                self.consume();
                Ok(self.factory.text_value(
                    self.context,
                    SymbolRange::new(start, self.current.start),
                    &value,
                ))
            }
            _ => Err(self.unexpected()),
        }
    }

    fn argument_list(&mut self) -> Result<Vec<F::Node>, ParseError> {
        if self.la == CLOSE_BRACE {
            self.consume();
            return Ok(Vec::new());
        }

        let mut args = Vec::new();
        loop {
            if self.la == COMMA {
                let start = self.current.start;
                self.consume();
                args.push(
                    self.factory
                        .blank_node(self.context, SymbolRange::new(start, start)),
                );
            } else if self.la == CLOSE_BRACE {
                let start = self.current.start;
                self.consume();
                args.push(
                    self.factory
                        .blank_node(self.context, SymbolRange::new(start, start)),
                );
                return Ok(args);
            } else {
                let arg = self.expression(true)?;
                args.push(arg.node);
                if self.la == CLOSE_BRACE {
                    self.consume();
                    return Ok(args);
                }
                self.match_token(COMMA)?;
            }
        }
    }

    fn local_function_call(&mut self) -> Result<F::Node, ParseError> {
        let start = self.current.start;
        let function_name = extract_local_function_name(self.current_text()).to_string();
        self.consume();
        let args = self.argument_list()?;
        let range = SymbolRange::new(start, self.current.start);
        Ok(self
            .factory
            .function(self.context, range, &function_name, args))
    }

    fn error_node(&mut self) -> Result<F::Node, ParseError> {
        let start = self.current.start;
        let error = self.current_text().to_uppercase();
        self.consume();
        Ok(self.factory.error_node(
            self.context,
            SymbolRange::new(start, self.current.start),
            &error,
        ))
    }
}

fn parse_number(text: &str) -> Result<f64, ParseError> {
    text.parse::<f64>().map_err(|_| {
        ParseError::with_code(
            ErrorCode::InvalidNumber,
            format!("Unable to parse number '{}'.", text),
        )
    })
}

fn convert_text(token: &str) -> Result<String, ParseError> {
    if token.len() < 2 || !token.starts_with('"') || !token.ends_with('"') {
        return Err(ParseError::with_code(
            ErrorCode::LexicalError,
            format!("Invalid text token '{}'.", token),
        ));
    }
    let inner = &token[1..token.len() - 1];
    if !inner.contains('"') {
        return Ok(inner.to_string());
    }
    let mut out = String::with_capacity(inner.len());
    let mut rest = inner;
    while let Some(idx) = rest.find('"') {
        out.push_str(&rest[..idx + 1]);
        rest = &rest[idx + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

pub fn parse_a1<F: AstFactory>(
    formula: &str,
    context: &F::Context,
    factory: &F,
    options: ParseOptions,
) -> Result<F::Node, ParseError> {
    let mut parser = FormulaParser::new(formula, context, factory, true, options)?;
    parser.parse()
}

pub fn parse_r1c1<F: AstFactory>(
    formula: &str,
    context: &F::Context,
    factory: &F,
    options: ParseOptions,
) -> Result<F::Node, ParseError> {
    let mut parser = FormulaParser::new(formula, context, factory, false, options)?;
    parser.parse()
}

pub fn parse_a1_default(formula: &str) -> Result<crate::ast::AstNode, ParseError> {
    parse_a1(formula, &(), &AstFactoryImpl, ParseOptions::default())
}

pub fn parse_r1c1_default(formula: &str) -> Result<crate::ast::AstNode, ParseError> {
    parse_r1c1(formula, &(), &AstFactoryImpl, ParseOptions::default())
}

/// Convenience wrapper with A1 mode and default options.
pub fn parse_a1_with_options<F: AstFactory>(
    formula: &str,
    context: &F::Context,
    factory: &F,
    options: ParseOptions,
) -> Result<F::Node, ParseError> {
    parse_a1(formula, context, factory, options)
}

pub fn parse_r1c1_with_options<F: AstFactory>(
    formula: &str,
    context: &F::Context,
    factory: &F,
    options: ParseOptions,
) -> Result<F::Node, ParseError> {
    parse_r1c1(formula, context, factory, options)
}
