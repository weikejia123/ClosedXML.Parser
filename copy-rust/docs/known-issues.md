# Known issues, quirks and compatibility notes

These are documented rather than hidden. None is a Rust-specific regression;
each is either an upstream behaviour preserved deliberately or a Rust language
representation difference.

## 1. Upstream dataset "known-fails" inconsistency

The upstream dataset test lists certain formulas as expected parse failures,
including forms such as:

```
+#REF!B32
#REF!$T$5
0/#REF!I$1
(12/365)*#REF!I1
```

The upstream recursive-descent parser explicitly accepts `#REF!` followed by an
A1 reference (`RefAtomExpression`: `REF_CONSTANT (a1_reference | REF_CONSTANT)?`)
and produces a `#REF!` error node. The upstream test expectation therefore
conflicts with the implementation. This port matches the implementation,
documents the 18 affected unique formulas in `tests/dataset_tests.rs`, and does
not silently change semantics.

## 2. R1C1 cell-function quirk

Upstream `TokenParser.ExtractCellFunction` always calls `ReadA1Cell`. In R1C1
mode a token such as `R1C1(...)` is lexed as `CELL_FUNCTION_LIST`, but its
payload is interpreted with A1 semantics. This port preserves that quirk. It is
unlikely to matter for real OOXML formulas, but it is a semantic difference from
an intuitive R1C1 reading. The upstream converter test marks the analogous
`R7C3(TRUE)` case as `Skip = "Parser bug"`.

## 3. Structured reference edge cases

Upstream parser limitations are preserved:

* `[[#Headers],[#Data]]` without a column fails ("Expected comma in structured
  reference"). Upstream tests mark converter cases using this form as
  `Skip = "Parser fail"`.
* `[1]Table1[Column]` without `!` is not a valid external table reference; the
  AST JSON output for internal table references may repeat the same column as
  first/last because the parser applies `lastColumn ?? firstColumn`.

## 4. UTF-8 byte offsets vs UTF-16 code units

`SymbolRange` and token positions are UTF-8 byte offsets. Upstream C# uses UTF-16
code-unit offsets. For ASCII formulas the numbers are identical; for astral
characters they differ. This is a representation difference, not a semantic one.
Consumers of the JSON `range` should treat it as byte offsets.

## 5. Lone surrogates

Rust `str` is valid UTF-8 and cannot contain lone UTF-16 surrogates. Upstream
lexer checks for unpaired surrogates are unreachable in this port. Invalid
UTF-16 input must be handled by the caller before converting to UTF-8.

## 6. Depth and size limits

Upstream has no explicit recursion limit. This port adds:

* default `ParseOptions.max_depth = 128` internal recursion entries,
* optional `max_input_len` (unlimited by default),
* iterative `AstNode::drop` for deep left-associative trees.

The depth limit is above Excel's own 64-level nesting limit. It prevents test
threads/process stacks from overflowing on hostile input. Very large formulas
still allocate a large AST; the CLI/library does not impose a formula-count cap.

## 7. Number formatting in display strings

`AstNode::display` uses Rust's shortest `f64` representation. For ordinary
values (`1`, `1.5`, `0.25`) it matches C# `double.ToString()` in the tested
cases. Extreme values may use different exponent formatting. The AST JSON keeps
the numeric value, so semantic consumers should use JSON rather than display
strings.

## 8. Quotation masks and astral characters

`NameUtils.ShouldQuote` matches the upstream BMP bitmask and the upstream
heuristic "astral characters always require quotes". The exact Excel behaviour
for non-BMP characters is not fully known; this mirrors upstream.

`should_quote("")` returns `true` rather than throwing, because the parser never
passes an empty sheet name. `is_sheet_name_valid("")` still returns `false`.

## 9. AST equality

`AstNode::PartialEq` compares semantic kinds only, not source ranges. This
mirrors upstream AST records, which contain no ranges. Tests relying on ranges
assert them separately.

## 10. Display strings are not full trees

Like upstream `AstNode.GetDisplayString`, a binary node's display is only its
operator (`+`, `union`, etc.), not a parenthesised tree. Use the AST JSON
contract for structured consumption.

## 11. Upstream support projects are not runtime features

The ANTLR project, Azure Functions endpoint, and browser visualizer are not part
of the final Rust library. Grammar/token files are retained as provenance; the
standalone CLI and JSON contract replace the function endpoint's public
capability.

## 12. Empty sheet name in transformation

For `!#REF!`, upstream `RefModVisitor.ErrorNode` calls `NameUtils.EscapeName` with
an empty sheet name, which throws `ArgumentException("Sheet name is empty.")`.
This port records a deferred `ParseError("Sheet name is empty.")` in
`RefModVisitor` and the converter returns `Err`, rather than panicking. The
failure status matches upstream; the message is Rust-native. If a user calls the
factory directly, they can inspect `take_error()` after parsing.

## 13. AST JSON deserialization

The upstream Azure `AstNodeConverter.ReadJson` explicitly throws
`NotSupportedException`. This port therefore provides a stable AST -> JSON
serialization contract but no AST JSON -> AST deserialization. The CLI parses
formulas, not AST JSON. The upstream Azure format (`type`, `content`,
`children`) is not the same as this contract; it is a public JSON capability
equivalent, not a byte-for-byte copy.

**Update (phase 2):** this port now provides its own validated
`json_to_ast` / `document_to_ast` for the stable contract. It is not an
imitation of the upstream Azure converter; it validates dimensions, ranges,
axes, node types and required fields and returns `ErrorCode::JsonError`.

## 14. Deep AST utility limits

Serialization, encoding, and `AstNode`/`JsonValue` release are iterative and
verified on a 40,001-character flat formula. `AstNode::clone` and
`AstNode::PartialEq` are now iterative; a 20,000-node clone/equality regression
test passes. The AST JSON deserializer is also iterative and enforces an
explicit depth limit (`json_to_ast_with_limit`, default 512), so programmatic
deep input returns `nesting_too_deep` rather than overflowing the stack.

`parse_json` bounds JSON nesting at 512 by default; documents with deeper ASTs
must use an explicitly raised limit or an iterative consumer.

## 15. Resource limits are opt-in

The library defaults remain permissive (`max_input_len: None`,
`max_tokens: None`, `max_array_cells: None`, `max_depth: 128`) to preserve
existing formula compatibility. Services consuming untrusted input should use
`ParseOptions::excel_safe()` or explicit limits. The CLI exposes `--safe` and
`--max-*` flags.

`excel_safe` is a **resource-safety policy**, not a complete Excel legality
rule. It bounds input length, nesting, token count and array cells; it does not
decide whether a formula is semantically valid in Excel.

## 16. Git ignore inheritance

The repository root `.gitignore` contains a bare `bin` rule inherited from the
original C# project. The CLI source was therefore moved from `src/bin/` to
`src/cli.rs` so it is tracked. The root `.gitignore` was not modified.

## 17. Reference extraction scope

`extract_references` reports literal syntax occurrences. It classifies defined
names and `INDIRECT`/`OFFSET` arguments as dynamic, but it does not resolve names,
resolve workbook indices, or evaluate table/`#This Row` semantics. That is
intentional: the project remains a parser, not a workbook/dependency engine.

New fields distinguish 3D `first_sheet`/`last_sheet`, cell-function `cell`,
`role` (`Direct`, `DynamicArgument`, `DynamicTarget`) and `dynamic_parent`.
