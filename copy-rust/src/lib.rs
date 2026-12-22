//! `closedxml-parser` is a Rust port of the MIT-licensed
//! [ClosedXML.Parser](https://github.com/ClosedXML/ClosedXML.Parser) project.
//!
//! It provides:
//! * a Rolex-style DFA lexer for Excel formulas (A1 and R1C1 notation),
//! * a recursive-descent parser that builds an abstract syntax tree,
//! * reference models (`RowCol`, `ReferenceArea`, `StructuredReferenceArea`),
//! * A1/R1C1 formula conversion and reference modification visitors,
//! * a stable, language-independent AST JSON contract,
//! * a standalone CLI.
//!
//! The crate has no third-party runtime dependencies.  The two large DFA
//! tables and the Excel sheet-name quotation masks are generated from the
//! upstream assets by `tools/build_generated.py` and checked into `src/`.

pub mod ast;
pub mod contract;
pub mod converter;
pub mod dfa;
pub mod error;
pub mod factory;
pub mod json;
pub mod lexer;
mod name_quotes;
pub mod name_utils;
pub mod parser;
pub mod position;
pub mod pratt;
pub mod reference;
pub mod references;
pub mod token;
pub mod token_parser;
pub mod visitor;

pub use ast::{AstNode, BinaryOperation, NodeKind, ScalarValue, SymbolRange, UnaryOperation};
pub use contract::{
    ast_document_json, document_to_ast, json_to_ast, json_to_ast_with_limit, CONTRACT_VERSION,
};
pub use converter::FormulaConverter;
pub use error::{ErrorCode, ParseError, ReferenceError};
pub use factory::{AstFactory, AstFactoryImpl};
pub use json::{ast_to_json, ast_to_json_pretty, parse_json, parse_json_with_limit};
pub use lexer::{tokenize_a1, tokenize_r1c1};
pub use parser::{
    parse_a1, parse_a1_with_options, parse_r1c1, parse_r1c1_with_options, ParseOptions,
};
pub use position::{PositionMapper, SourcePosition};
pub use reference::{
    ReferenceArea, ReferenceAxisType, ReferenceStyle, RowCol, StructuredReferenceArea,
};
pub use references::{extract_references, ExtractedReference, ReferenceKind, ReferenceRole};
pub use token_parser::ReferenceParser;
pub use visitor::{CopyVisitor, ModContext, RefModHooks, RefModVisitor, TransformedSymbol};

/// Version string of this port, also printed by the CLI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
