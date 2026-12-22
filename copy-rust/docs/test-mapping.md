# Upstream test mapping

Upstream test suite: 43 `.cs` files (17 test roots + 26 lexer/rule files).

Status: **migrated**, **equivalent**, **reference-only**, **not applicable**.

| Upstream test file | Rust test file / coverage | Status | Notes |
| --- | --- | --- | --- |
| `AstFactoryTests.cs` | `tests/parser_tests.rs` (`ast_ranges_match...`) | migrated | Range assertions for node types; all factory node kinds also exercised by parser tests |
| `AntlrCompatibilityTests.cs` | `tests/lexer_tests.rs`, `tests/dataset_tests.rs` | equivalent | ANTLR runtime is not a final dependency. The DFA is generated from the upstream ANTLR grammar and validated by token-id and dataset tests. Exact ANTLR-vs-Rolex token stream comparison requires .NET (optional adapter). |
| `AssertFormula.cs` | `tests/support.rs` | equivalent | Parse/error assertion helpers |
| `ConstantParsingTests.cs` | `tests/parser_tests.rs` constants | migrated | Numbers/errors parse |
| `DataSetHelper.cs` | `tools/convert_dataset.py`, fixtures | equivalent | CSV is converted to plain text fixtures |
| `DataSetTests.cs` | `tests/dataset_tests.rs` | migrated + documented quirk | Enron/Euses/Contributions; 18 upstream "known-fail" `#REF!A1` forms are accepted by the upstream RDS code and documented |
| `FormulaConverterToA1Tests.cs` | `tests/converter_tests.rs::to_a1_cases` | migrated | All non-skipped cases; upstream-skipped cell-function case is covered by the quirk note |
| `FormulaConverterToR1C1Tests.cs` | `tests/converter_tests.rs` | migrated | All non-skipped cases. Upstream `Skip="Parser fail"` cases (`[[#Headers],[#Data]]`, external table ref) are not asserted; parser behavior follows upstream. |
| `FunctionTests.cs` | `tests/parser_tests.rs` function calls | migrated | `TRUE(TRUE)` parsed as function |
| `Lexers/A1CellTokenTests.cs` | `tests/reference_tests.rs::parse_a1_cells` | migrated | |
| `Lexers/A1SpanReferenceTokenTests.cs` | `tests/reference_tests.rs::parse_a1_spans` | migrated | |
| `Lexers/CellFunctionListTokenTests.cs` | `tests/parser_tests.rs` cell function + `extract_cell_function` | migrated | |
| `Lexers/IntraTableReferenceTokenTests.cs` | `tests/parser_tests.rs` structure references | migrated | All listed variants covered |
| `Lexers/LexerTests.cs` | `tests/pratt_tests.rs` | migrated | Pratt lexer categories, tokens and failures |
| `Lexers/ParseletIdentTests.cs` | `tests/pratt_tests.rs::pratt_ident_parselet...` | migrated | Reference/name/logical/invalid cases |
| `Lexers/PrattParserPrecedenceTests.cs` | `tests/pratt_tests.rs::pratt_precedence` | migrated | |
| `Lexers/R1C1ReferenceTokenTests.cs` | `tests/reference_tests.rs::parse_r1c1_references`, `tests/lexer_tests.rs` | migrated | Token ids and extracted areas |
| `Lexers/ScalarValueTests.cs` | `tests/parser_tests.rs` constants | migrated | Text/logical/error/number |
| `Lexers/SheetRangePrefixTokenTests.cs` | `tests/reference_tests.rs` sheet parsing | migrated | Escapes/indices |
| `Lexers/SingleSheetPrefixTokenTests.cs` | `tests/reference_tests.rs` sheet parsing | migrated | Escapes/indices |
| `NameUtilsTests.cs` | `tests/reference_tests.rs::name_utils` | migrated | Quotation observations, validity |
| `ReferenceAreaTests.cs` | `tests/reference_tests.rs::reference_area_display...` | migrated | A1/R1C1 display and roundtrip |
| `ReferenceParserTests.cs` | `tests/reference_tests.rs::reference_parser_try_parse` | migrated | Local/sheet/name APIs |
| `ReferenceTests.cs` | `tests/reference_tests.rs::rowcol_display` | migrated | |
| `RefModVisitorTests.cs` | `tests/visitor_tests.rs` | migrated | Sheet rename, ref shift, LOG10 quirk |
| `FormulaParser.cs` resource boundaries | `tests/safety_tests.rs`, `tests/robustness_tests.rs` | new independent coverage | Token/input/array limits, deep AST JSON, JSON depth limit, malformed array display |
| AST JSON contract | `tests/contract_tests.rs` | new independent coverage | Schema-versioned round-trip for all node types, malformed payload rejection, UTF-8/UTF-16 positions |
| Reference extraction | `tests/reference_extraction_tests.rs` | new independent coverage | Static/contextual/dynamic classification; external/3D/structured/name cases |
| `RolexLexerR1C1.cs` | `tests/lexer_tests.rs::r1c1_*` | migrated | Case/relative/out-of-bounds/astral |
| `RowColTests.cs` | `tests/reference_tests.rs::to_a1_loops_out_of_bounds` | migrated | |
| `Rules/ArgumentListRuleTests.cs` | `tests/parser_tests.rs::argument_lists` | migrated | |
| `Rules/CellReferenceRuleTests.cs` | `tests/parser_tests.rs::cell_references` | migrated | |
| `Rules/ConstantRuleTests.cs` | `tests/parser_tests.rs::constants_and_arrays` | migrated | |
| `Rules/FormulaRuleTests.cs` | `tests/parser_tests.rs::formula_errors` | migrated | |
| `Rules/FunctionCallRuleTests.cs` | `tests/parser_tests.rs::function_calls` | migrated | |
| `Rules/NameReferenceRuleTests.cs` | `tests/parser_tests.rs::names` | migrated | |
| `Rules/PercentExpressionRuleTests.cs` | `tests/parser_tests.rs::expression_precedence` | migrated | |
| `Rules/PrefixAtomExpressionRuleTests.cs` | `tests/parser_tests.rs::expression_precedence` | migrated | |
| `Rules/RefAtomExpressionRuleTests.cs` | `tests/parser_tests.rs::ref_errors_and_bang` + cell tests | migrated | |
| `Rules/RefExpressionRuleTests.cs` | `tests/parser_tests.rs::expression_precedence` | migrated | |
| `Rules/RefFunctionCallRuleTests.cs` | `tests/parser_tests.rs::function_calls` | migrated | |
| `Rules/RefImplicitExpressionRuleTests.cs` | `tests/parser_tests.rs::expression_precedence` | migrated | |
| `Rules/RefIntersectionExpressionRuleTests.cs` | `tests/parser_tests.rs::expression_precedence` | migrated | |
| `Rules/RefRangeExpressionRuleTests.cs` | `tests/parser_tests.rs::expression_precedence` + `A5:B6C7:D8` coverage in lexer tests | migrated | |
| `Rules/StructureReferenceRuleTests.cs` | `tests/parser_tests.rs::structure_references` | migrated | |
| `Rules/*` error-message substrings | `tests/parser_tests.rs::formula_errors` | equivalent | Assertion substrings preserved |
| `Usings.cs` | `tests/support.rs` | equivalent | Shared imports/style |

## Upstream tests not runnable in this environment

* ANTLR-generated C# lexer/parser execution, `AntlrCompatibilityTests` exact token
  streams: requires .NET + ANTLR runtime. The optional adapter in
  `tools/csharp-reference/` documents how to run it in a .NET environment.
* `NameUtilsTests.Generate_sheet_quotation_data` (skipped upstream): converted
  to a deterministic generator (`tools/build_generated.py`) and mask validation.
* Azure Functions (`ClosedXML.Parser.Function`) and web visualizer: not runtime
  features of the parser library; replaced by CLI/JSON contract.

## Independent corpus

The migrated datasets are external corpora. Additional independent tests:

* `tests/parser_tests.rs` — grammar/precedence/AST structures
* `tests/converter_tests.rs` — explicit expected formula strings
* `tests/visitor_tests.rs` — explicit expected rewritten formulas
* `tests/json_tests.rs` — JSON contract
* `tests/robustness_tests.rs` — depth, length, random inputs, Unicode
* `tests/safety_tests.rs` — resource limits, deep serialization, JSON fuzz
* `tests/contract_tests.rs` — AST JSON round-trip, schema version, positions
* `tests/reference_extraction_tests.rs` — generic reference classification
* `tests/cli_tests.rs` — CLI JSON/JSONL/convert/references/document behavior
* `tests/pratt_tests.rs` — alternative parser parity

## Current totals

118 integration tests pass on macOS arm64. The counts by file are recorded in
`docs/test-report.md`; Linux verification is deferred to the target environment
for this phase.

Expected values in these tests come from upstream test data or manually
constructed grammar expectations, not from the Rust parser itself.
