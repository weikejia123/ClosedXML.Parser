# Functional mapping matrix

Status values: **ported/verified**, **ported/quirks preserved**, **not a runtime feature**.

## 1. Lexer and tokens

| Upstream feature / source | Rust location | Verification | Status |
| --- | --- | --- | --- |
| `RolexA1Dfa.cs` generated DFA | `src/dfa/table_a1.rs`, `src/dfa/mod.rs` | `tests/lexer_tests.rs`; generated-table counts/hashes | ported/verified |
| `RolexR1C1Dfa.cs` generated DFA | `src/dfa/table_r1c1.rs`, `src/dfa/mod.rs` | `tests/lexer_tests.rs`, `tests/pratt_tests.rs` | ported/verified |
| `RolexLexer.GetTokensA1/R1C1` | `src/lexer.rs` (`tokenize_a1`, `tokenize_r1c1`) | token-id tests, dataset tests | ported/verified |
| `Token.cs` symbol ids and names | `src/token.rs` | parser error messages, lexer tests | ported/verified |
| `TokenType.cs` symbolic types | `src/token.rs` (parser ids), `src/pratt.rs` (Pratt enum) | lexer/parser tests | ported/verified |
| numbers, logical, errors, strings | `src/lexer.rs` DFA + `src/parser.rs` conversions | constants tests, lexer tests | ported/verified |
| A1 cell / span / row/column spans | DFA + `src/token_parser.rs` | reference tests, parser rule tests | ported/verified |
| R1C1 cell / row / column spans | DFA + `src/token_parser.rs` | reference tests | ported/verified |
| sheet names, escaped ticks, workbook index | `src/token_parser.rs` | `single-sheet`, `sheet-range` and reference tests | ported/verified |
| external workbook index `[n]` | `src/token_parser.rs`, AST external nodes | parser/converter tests | ported/verified |
| structured references | DFA + `src/token_parser.rs` + AST | structure-reference and converter tests | ported/verified |
| `#REF!` and non-ref error literals | DFA + parser | constants/error tests, datasets | ported/verified |
| array literal tokens `{ ; }` | parser | constant/array tests | ported/verified |
| whitespace/operator tokens | DFA + parser | lexer/operator and parser tests | ported/verified |
| Pratt lexer | `src/pratt.rs::Lexer` | `tests/pratt_tests.rs` | ported/verified |
| ANTLR lexer grammar as source of truth | copied in `data/upstream/antlr`; DFA generated from equivalent `.rl` | documentation, upstream sync | reference asset, not runtime |

## 2. Parser rules

| Upstream rule / behavior | Rust location | Verification | Status |
| --- | --- | --- | --- |
| `formula`, `expression` | `parser.rs` `parse`, `expression` | parser tests | ported/verified |
| comparison, concat, additive, multiplicative, power, percent | `parser.rs` hierarchy | precedence tests, converter tests | ported/verified |
| prefix plus/minus | `parser.rs` `prefix_atom_expression` | parser tests | ported/verified |
| constants and arrays | `parser.rs` `constant`, `constant_list_rows`, `array_constant` | constants tests | ported/verified |
| nested `( expression )` | `parser.rs` `atom_expression` | parser/converter tests | ported/verified |
| ref-expression backtracking `(A1) A1:B2` | `parser.rs` OPEN_BRACE + `RefExpression` replacement | parser tests/converter nested tests | ported/verified |
| ref implicit intersection `@` | `parser.rs` `ref_implicit_expression` | `@A1:A2:A3` tests | ported/verified |
| ref intersection (space) | `parser.rs` `ref_intersection_expression` | parser tests | ported/verified |
| ref range `:` | `parser.rs` `ref_range_expression` | parser tests | ported/verified |
| spill `#` | `parser.rs` `ref_spill_expression` | parser tests | ported/verified |
| function calls and argument lists | `parser.rs` `argument_list`, factory calls | argument/function tests | ported/verified |
| blank arguments | `parser.rs` BlankNode with zero-length range | argument tests | ported/verified |
| cell function list | `parser.rs` + `extract_cell_function` | function tests, converter tests | ported/verified |
| user-defined functions | `parser.rs` | parser/converter tests | ported/verified |
| sheet/external functions | `parser.rs`, factory | parser/converter tests | ported/verified |
| 3D references and aliasing workaround | parser `NAME COLON SINGLE_SHEET_PREFIX` and DFA sheet-range prefix | parser tests | ported/verified |
| name references | `parser.rs`, AST | parser tests | ported/verified |
| structure references / table names | `parser.rs`, AST | structure tests | ported/verified |
| bang references | parser `BANG_REFERENCE` | parser tests, visitor tests | ported/verified |
| `#REF!A1` weird forms | parser `REF_CONSTANT` path | parser/dataset tests | ported/quirks preserved |
| A1/R1C1 cell function interpretation | `extract_cell_function` always uses A1 semantics | converter tests | ported/quirks preserved |

## 3. AST model

| Upstream type | Rust equivalent | Verification | Status |
| --- | --- | --- | --- |
| `AstNode` + children | `AstNode` + `NodeKind` + `children()` | parser tests | ported/verified |
| ValueNode / ScalarValue | `NodeKind::Value`, `ScalarValue` | constants tests | ported/verified |
| ArrayNode | `NodeKind::Array` | constants/JSON tests | ported/verified |
| ReferenceNode / area | `NodeKind::Reference` | reference tests | ported/verified |
| SheetReferenceNode | `NodeKind::SheetReference` | parser tests | ported/verified |
| BangReferenceNode | `NodeKind::BangReference` | parser tests | ported/verified |
| Reference3DNode | `NodeKind::Reference3D` | parser tests | ported/verified |
| ExternalSheetReferenceNode | `NodeKind::ExternalSheetReference` | parser tests | ported/verified |
| ExternalReference3DNode | `NodeKind::ExternalReference3D` | parser tests | ported/verified |
| FunctionNode | `NodeKind::Function` | parser tests | ported/verified |
| ExternalFunctionNode | `NodeKind::ExternalFunction` | parser tests | ported/verified |
| CellFunctionNode | `NodeKind::CellFunction` | parser tests | ported/verified |
| StructureReferenceNode | `NodeKind::StructureReference` | structure tests | ported/verified |
| ExternalStructureReferenceNode | `NodeKind::ExternalStructureReference` | structure tests | ported/verified |
| NameNode / SheetNameNode / BangNameNode | `NodeKind::{Name,SheetName,BangName}` | parser tests | ported/verified |
| ExternalNameNode / ExternalSheetNameNode | `NodeKind::{ExternalName,ExternalSheetName}` | parser tests | ported/verified |
| BinaryNode / UnaryNode | `NodeKind::{Binary,Unary}` | parser tests | ported/verified |
| `GetDisplayString` | `AstNode::display` | parser/converter tests | ported/verified |
| `AstFactory` example | `AstFactoryImpl` | parser tests | ported/verified |
| JSON converter (Azure function) | `src/json.rs` contract | JSON tests, CLI tests | ported/verified |

## 4. References, names, conversion and visitors

| Upstream feature | Rust location | Verification | Status |
| --- | --- | --- | --- |
| `RowCol` semantics, display, ToA1/ToR1C1 | `reference.rs` | reference tests | ported/verified |
| `ReferenceArea` display/conversion | `reference.rs` | reference tests | ported/verified |
| `StructuredReferenceArea` flags/display | `reference.rs` | structure tests | ported/verified |
| `ReferenceParser` A1/sheet/name APIs | `token_parser.rs` | reference tests | ported/verified |
| `NameUtils.ShouldQuote` / sheet validity | `name_utils.rs` + generated masks | name tests | ported/verified |
| `NameUtils.EscapeName` | `name_utils.rs` | converter/visitor tests | ported/verified |
| `CopyVisitor` formula rebuild | `visitor.rs` | converter/visitor tests | ported/verified |
| `RefModVisitor` sheet/table/function/ref hooks | `visitor.rs` | visitor tests | ported/verified |
| `TransformedSymbol` | `visitor.rs` | converter/visitor tests | ported/verified |
| `ModContext` | `visitor.rs` | converter/visitor tests | ported/verified |
| A1 -> R1C1 | `converter.rs` | converter tests | ported/verified |
| R1C1 -> A1 | `converter.rs` | converter tests | ported/verified |
| `ModifyA1` generic transformation | `converter.rs` | visitor tests | ported/verified |
| Pratt precedence parser | `pratt.rs` | pratt tests | ported/verified |

## 5. Supporting projects

| Upstream project | Purpose | Rust handling | Status |
| --- | --- | --- | --- |
| `ClosedXML.ANTLR` (generated lexer/parser + Program) | ANTLR compatibility reference and grammar generator | grammar/token files copied; no ANTLR runtime in final product | reference asset, not runtime |
| `ClosedXML.Parser.Ast` | Example typed AST factory | ported as `AstFactoryImpl` and `AstNode` | ported/verified |
| `ClosedXML.Parser.Function` (Azure Functions API) | JSON AST endpoint | replaced by standalone CLI and JSON contract; no Azure/.NET runtime | equivalent public capability, not copied verbatim |
| `ClosedXML.Parser.Web` (visualizer) | Browser display of AST | out of scope for a library/CLI; AST display strings retained | not a runtime feature |
| `.github`, `.sln`, `.snk`, VS config | build/signing tooling | not applicable to Rust crate | not a runtime feature |
| `work.txt`, `debug-input.txt` | scratch/debug inputs | not a runtime feature | not a runtime feature |

## 6. Build/deployment

| Requirement | Rust implementation | Verification |
| --- | --- | --- |
| Library | `src/lib.rs` with public modules | `cargo build`, tests |
| CLI | `src/cli.rs` | CLI tests, actual run |
| Build scripts | standard Cargo commands; `tools/build.sh` | run from `copy-rust/` |
| Offline build | no external crates; `Cargo.lock` present | `cargo build --offline` verified in standalone copy |
| JSON AST contract | `docs/ast-json-contract.md`, `src/json.rs` | JSON tests |
| Versioned AST document + deserialization | `src/contract.rs`, `docs/ast-json-schema.json` | contract round-trip tests |
| UTF-8/UTF-16 position mapping | `src/position.rs` | contract position tests |
| Generic reference extraction | `src/references.rs` | reference extraction tests |
| Stable error codes | `src/error.rs` | safety/CLI tests |
| Resource limits | `ParseOptions` + CLI `--safe`/`--max-*` | safety tests |
| AST clone/equality iterative | `src/ast.rs` | 20,000-node safety test |
| AST JSON deserialization iterative | `src/contract.rs` | contract tests + deep limit test |
| AST Document schema/validation | `src/contract.rs`, `docs/ast-document-schema.json` | contract tests |
| Reference roles/3D/cell fields | `src/references.rs`, `src/cli.rs` | reference extraction tests |
| CLI strict argument validation | `src/cli.rs` | CLI invalid-argument tests |
| Generated asset reproducibility | `tools/build_generated.py --check`, `tools/check_assets.sh` | asset check run |
| Semantic C#↔Rust differential | `tools/csharp-reference/Program.cs`, `examples/reference_dump.rs` | Enron/Euses/curated/R1C1 0-diff |
| Linux x86_64 delivery | `tools/verify_linux.sh`, `tools/package.sh`, `dist/` artifacts | Docker build/test/run, ELF verification, SHA-256 |
| Independent repository copy | no parent-relative build references in source | copy-to-temp build/test verified |
