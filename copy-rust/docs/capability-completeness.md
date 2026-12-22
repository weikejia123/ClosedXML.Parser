# C# → Rust core capability completeness

Date: 2026-12-22 (Asia/Shanghai)
Baseline: upstream `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`

This checklist focuses on the **runtime formula parser library**. Auxiliary
projects (ANTLR runtime, Azure Functions endpoint, web visualizer, .NET build
and signing) are classified separately as non-runtime assets.

## 1. Core runtime coverage

| C# capability | Rust location | Verification | Status |
| --- | --- | --- | --- |
| Rolex A1/R1C1 DFA and lexer | `src/dfa/*`, `src/lexer.rs` | lexer/dataset tests; generated asset `--check` | complete |
| Token ids, token payloads and error symbols | `src/token.rs`, `src/token_parser.rs` | lexer/reference/parser tests | complete |
| Recursive-descent formula parser | `src/parser.rs` | parser/precedence/ref/function/structure tests | complete |
| Constants, arrays, blank arguments | `src/parser.rs` | parser/JSON tests | complete |
| A1/R1C1 references, spans, 3D and external refs | `src/parser.rs`, `src/reference.rs` | parser/reference tests | complete |
| Structured/table references | `src/token_parser.rs`, `src/parser.rs` | structure/converter tests | complete |
| Names, sheet names, bang names, external names | `src/parser.rs`, AST | parser tests | complete |
| Complete AST node set | `src/ast.rs` | parser/contract tests | complete |
| AST display strings and structural equality | `src/ast.rs` | parser/converter tests; iterative equality test | complete |
| Typed AST factory (`IAstFactory` equivalent) | `src/factory.rs` | parser tests | complete |
| RowCol / ReferenceArea semantics, display, conversion | `src/reference.rs` | reference tests | complete |
| ReferenceParser APIs | `src/token_parser.rs` | reference tests | complete |
| NameUtils quotation/validity/escaping | `src/name_utils.rs`, `src/name_quotes.rs` | reference/converter tests; generated mask check | complete |
| CopyVisitor / RefModVisitor / hooks / TransformedSymbol | `src/visitor.rs` | visitor/converter tests | complete |
| A1↔R1C1 conversion and generic modification | `src/converter.rs` | converter tests | complete |
| Pratt alternative parser | `src/pratt.rs` | pratt tests; documented subset | complete as independent subset |
| JSON AST capability | `src/json.rs`, `src/contract.rs` | JSON/contract/CLI tests | complete as a new stable contract |
| CLI parse/batch/convert | `src/cli.rs` | CLI tests | complete |

## 2. AST field coverage

All upstream AST records are represented:

* `ValueNode`, `ArrayNode`, `ReferenceNode`, `SheetReferenceNode`,
  `BangReferenceNode`, `Reference3DNode`, `ExternalSheetReferenceNode`,
  `ExternalReference3DNode`, `FunctionNode`, `ExternalFunctionNode`,
  `CellFunctionNode`, `StructureReferenceNode`,
  `ExternalStructureReferenceNode`, `NameNode`, `SheetNameNode`,
  `BangNameNode`, `ExternalNameNode`, `ExternalSheetNameNode`,
  `BinaryNode`, `UnaryNode`.
* Fields: sheet/name, workbook index, first/last sheet, reference area,
  structured area flags, first/last column, cell (`RowCol`), scalar values,
  array dimensions/elements, binary/unary operators.

The JSON contract and its deserializer preserve these fields; ranges are
additional diagnostic metadata not present in the C# records.

## 3. Public API shape differences (intentional)

| C# | Rust | Reason |
| --- | --- | --- |
| Exceptions for parse/reference errors | `Result<T, ParseError>` | idiomatic Rust; no process-level exception escape |
| Generic class interfaces (`IAstFactory<...>`) | trait with associated types | Rust generics |
| Records/classes for AST | enum `NodeKind` + struct `AstNode` | Rust representation; same semantic fields |
| UTF-16 indexes | UTF-8 byte offsets | Rust `str` indexing; `PositionMapper` converts |
| `double.ToString()` display quirks | Rust shortest formatting, with special exponent formatting | display is diagnostic; JSON keeps numeric values |
| Azure JSON (`type/content/children`) | versioned stable AST contract | deliberate new public contract, not byte copy |

## 4. Behaviour differences and handling

| Difference | Handling |
| --- | --- |
| Upstream `#REF!A1`-style "known-fails" | Preserved: upstream RDS accepts them; documented and tested, not treated as Rust defect. |
| R1C1 cell-function payload uses A1 semantics | Preserved upstream quirk; documented. |
| Structured references without a column (`[[#Headers],[#Data]]`) fail | Preserved upstream limitation; not asserted as valid. |
| Empty sheet name in `!#REF!` transformation | Rust returns a deferred `ParseError` instead of throwing; same failure status. |
| Lone UTF-16 surrogates | Rust `str` cannot contain them; caller must supply valid UTF-8. |
| No AST range metadata in C# | Rust adds `SymbolRange`; equality ignores ranges. |
| `should_quote("")` | Returns `true` rather than throwing; parser never passes empty sheet names. |

## 5. Explicitly not runtime features

* Generated ANTLR C# lexer/parser: reference/verification only.
* Azure Functions endpoint: replaced by CLI + JSON contract; not an Azure service.
* Web visualizer: out of scope for the library.
* `.sln`, `.csproj`, `.snk`, VS config: build/signing tooling, not applicable.

## 6. Verification status

* 102 integration tests pass locally on macOS arm64.
* Semantic AST differential (new `--semantic` mode) compares node type, display
  strings, scalar values, array dimensions/elements, reference coordinates,
  sheet/workbook/3D fields, structured flags, cell functions, and operators.
* Enron/Euses semantic results are recorded in `docs/diff-report.md`.
* Earlier token/status/display differential evidence is preserved; the new
  semantic comparison is the stronger check for field-level parity.
