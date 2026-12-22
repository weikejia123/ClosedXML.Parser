# Public API specification

## Parsing

```rust
pub fn parse_a1<F: AstFactory>(
    formula: &str,
    context: &F::Context,
    factory: &F,
    options: ParseOptions,
) -> Result<F::Node, ParseError>;

pub fn parse_r1c1<F: AstFactory>(...);

pub fn parse_a1_default(formula: &str) -> Result<AstNode, ParseError>;
pub fn parse_r1c1_default(formula: &str) -> Result<AstNode, ParseError>;
```

`ParseOptions`:

```rust
pub struct ParseOptions {
    pub max_depth: usize,          // default 128 internal recursion entries
    pub max_input_len: Option<usize>, // default None (unlimited)
    pub max_tokens: Option<usize>,    // default None (unlimited)
    pub max_array_cells: Option<usize>, // default None (unlimited)
}
```

`ParseOptions::excel_safe()` (alias `resource_safe()`) sets 8192 bytes, 64
nesting entries, 16384 tokens and 8192 array cells. It is a **resource-safety
policy**, not an Excel legality oracle. Limit failures return typed `ParseError`
values with stable codes, not panics.

The factory trait is the upstream `IAstFactory` equivalent:

```rust
pub trait AstFactory {
    type Scalar;
    type Node;
    type Context;
    fn logical_value(...); fn number_value(...); fn text_value(...); fn error_value(...);
    fn array_node(...); fn blank_node(...); fn logical_node(...); fn number_node(...);
    fn text_node(...); fn error_node(...);
    fn reference(...); fn sheet_reference(...); fn bang_reference(...);
    fn reference_3d(...); fn external_sheet_reference(...); fn external_reference_3d(...);
    fn function(...); fn sheet_function(...); fn external_function(...);
    fn cell_function(...);
    fn structure_reference(...); fn table_structure_reference(...);
    fn external_structure_reference(...);
    fn name(...); fn sheet_name(...); fn bang_name(...); fn external_name(...);
    fn external_sheet_name(...);
    fn binary_node(...); fn unary(...); fn nested(...);
}
```

`AstFactoryImpl` implements the typed AST (`ScalarValue`, `AstNode`, `()`).

## Lexing

```rust
pub fn tokenize_a1(formula: &str) -> Vec<Token>;
pub fn tokenize_r1c1(formula: &str) -> Vec<Token>;
pub struct Token { pub symbol: i32, pub start: usize, pub len: usize }
```

Symbol ids match upstream ANTLR token ids; `-1` EOF, `-2` error.

## References

```rust
pub struct RowCol { ... }
RowCol::new(...) -> Result<RowCol, ReferenceError>
RowCol::cell(...), cell_axes(...), row_endpoint(...), column_endpoint(...)
RowCol::to_a1 / to_r1c1 / to_a1_or_error
RowCol::display_a1 / display_r1c1 / display(style)

pub struct ReferenceArea { first, second }
ReferenceArea::new(...) -> Result<...>
ReferenceArea::single(...)
display_a1 / display_r1c1 / display(style)
to_r1c1 / to_a1_or_error

pub struct StructuredReferenceArea(u8)
constants NONE/DATA/HEADERS/TOTALS/ALL/THIS_ROW
contains / union / display_string
```

## ReferenceParser

```rust
ReferenceParser::try_parse_a1(text) -> Option<ReferenceArea>
ReferenceParser::parse_a1(text) -> Result<ReferenceArea, ParseError>
ReferenceParser::try_parse_sheet_a1(text) -> Option<(String, ReferenceArea)>
ReferenceParser::try_parse_a1_unified(text) -> Option<(Option<String>, ReferenceArea)>
ReferenceParser::try_parse_name(text) -> Option<(Option<String>, String)>
ReferenceParser::try_parse_sheet_name(text) -> Option<(String, String)>
```

## Conversion and visitors

```rust
FormulaConverter::to_r1c1(formula, row, col) -> Result<String, ParseError>
FormulaConverter::to_a1(formula, row, col) -> Result<String, ParseError>
FormulaConverter::modify_a1(formula, sheet, row, col, hooks) -> Result<String, ParseError>
FormulaConverter::modify_r1c1(formula, sheet, row, col, hooks) -> Result<String, ParseError>

pub trait RefModHooks {
    fn modify_sheet(...) -> Option<String>;
    fn modify_table(...) -> Option<String>;
    fn modify_function(...) -> String;
    fn modify_ref(...) -> Option<ReferenceArea>;
    fn modify_cell_function(...) -> Option<RowCol>;
}

RefModVisitor::new(hooks)
RefModVisitor::take_error() -> Option<ParseError>
```

`None` means upstream `null` → `#REF!`. Empty sheet names are deferred errors
matching upstream's `ArgumentException` failure status.

## JSON

```rust
ast_to_json(node) -> JsonValue
ast_to_json_pretty(node) -> String
parse_json(text) -> Result<JsonValue, String>
parse_json_with_limit(text, max_depth) -> Result<JsonValue, String>
encode_json(value, pretty) -> String
```

Contract: `docs/ast-json-contract.md`; node schema: `docs/ast-json-schema.json`;
document schema: `docs/ast-document-schema.json`.

```rust
CONTRACT_VERSION: &str = "1.0"
json_to_ast(value) -> Result<AstNode, ParseError>
json_to_ast_with_limit(value, max_depth) -> Result<AstNode, ParseError>
ast_document_json(node, formula, style) -> JsonValue
document_to_ast(document) -> Result<AstNode, ParseError>
```

Deserialization validates the payload and rejects malformed node types,
dimensions, ranges and fields. It is iterative and enforces a depth limit.
`document_to_ast` requires `contractVersion`, `formula`, `mode` and `ast`, and
validates every AST range against the formula and UTF-8 character boundaries.
Round-trip tests cover all node types.

## Positions and references

```rust
PositionMapper::new(formula)
PositionMapper::to_utf16(byte) -> Option<usize>
PositionMapper::to_byte(utf16) -> Option<usize>
PositionMapper::position(byte) -> Option<SourcePosition>
PositionMapper::range_to_utf16(start, end) -> Option<(usize, usize)>

extract_references(&AstNode) -> Vec<ExtractedReference>
```

`SourcePosition` carries byte, UTF-16, 1-based line, UTF-16 column and byte
column. `ExtractedReference` classifies occurrences as `Static`, `Contextual`
or `Dynamic`, assigns a `ReferenceRole` (`Direct`, `DynamicArgument`,
`DynamicTarget`), and reports sheet/firstSheet/lastSheet/workbook/table/name/
cell metadata plus `dynamicParent` for `INDIRECT`/`OFFSET` arguments.

`AstNode::clone` and `AstNode::PartialEq` are iterative; deep-tree clone/equality
no longer rely on recursion.

## Errors

```rust
pub enum ErrorCode { ParseError, EmptyFormula, InputTooLong, ... }
ParseError::code() -> ErrorCode
ParseError::message() -> &str
ParseError::position() -> Option<usize>  // UTF-8 byte offset
```

Messages remain diagnostic; codes are stable. CLI JSON error objects emit
`code`, `position`, and `error`.

## CLI

```text
closedxml-formula parse <formula> [--mode a1|r1c1] [--json] [--pretty]
closedxml-formula parse --formula <formula> ...
closedxml-formula parse --file <path> [--json|--jsonl]
closedxml-formula parse --file <path> --json-input [--json]
closedxml-formula parse ... --document
closedxml-formula parse ... --safe | --max-depth N | --max-input-len N \
                               --max-tokens N | --max-array-cells N
closedxml-formula references <formula> [--mode a1|r1c1] [--json]
closedxml-formula convert <formula> --to a1|r1c1 --row N --col N [--json]
closedxml-formula --version
```

Structured results go to stdout; diagnostics go to stderr. In JSONL batch mode,
a parse failure is reported as a JSON object and later formulas continue.

Invalid CLI arguments (unknown option, missing value, invalid `--mode`/`--to`,
non-integer limit/row/col, extra positional argument) are rejected with exit
status 2 rather than silently ignored.
