# closedxml-parser (Rust port)

A complete Rust port of the MIT-licensed
[ClosedXML.Parser](https://github.com/ClosedXML/ClosedXML.Parser) Excel formula
lexer/parser. It parses OOXML formula text into an abstract syntax tree,
supports both A1 and R1C1 reference notation, converts between them, and
provides a standalone CLI. The final product has **no .NET/C# runtime
dependency** and no third-party Rust runtime dependencies.

The port is maintained inside the upstream Fork repository under `copy-rust/`.
The original C# project is treated as a read-only reference asset.

## Status

* Baseline upstream commit: `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`
* Rust crate release: `1.0.1`; release tag: `v1.0.1` (the upstream C# release
  tag `1.0.0` is a separate tag and is not reused)
  Release notes: [`docs/release-1.0.1.md`](docs/release-1.0.1.md)
* Rust library, CLI, DFA tables, AST model, visitors and converters: implemented
* Upstream tests: migrated or equivalent coverage documented in
  [`docs/test-mapping.md`](docs/test-mapping.md)
* Enron/Euses/Contributions formula datasets: regression-tested
* 118 integration tests pass on macOS arm64 with Rust 1.98 (Linux verification
  is deferred to the target environment in this phase)
* Stable AST JSON contract (`1.0`), JSON Schema, deserialization and round-trip
  tests: implemented
* Generic reference extraction, UTF-8/UTF-16 position mapping and stable error
  codes: implemented
* Source and Linux x86_64 release packages: reproducible via `tools/package.sh`
* Independent quality review: [`docs/quality-review.md`](docs/quality-review.md)

See [`STATE.md`](STATE.md) for the current state and remaining work, and
[`docs/acceptance.md`](docs/acceptance.md) for the final acceptance checklist.

## Quick start

```bash
cd copy-rust
cargo build --release
cargo test
cargo bench --bench parse
```

Library:

```rust
use closedxml_parser::parser::parse_a1_default;

let ast = parse_a1_default("SUM(A1:B2, TRUE)").unwrap();
println!("{}", ast.display(closedxml_parser::ReferenceStyle::A1));
```

CLI:

```bash
# single formula, human-readable display
closedxml-formula parse 'SUM(A1:B2)'

# structured JSON AST
closedxml-formula parse 'Sheet!$A$1:$B$2' --json --pretty

# versioned document envelope
closedxml-formula parse 'SUM(A1)' --json --document

# reference extraction (static / contextual / dynamic)
closedxml-formula references 'Sheet1!A1 + INDIRECT(B2)' --json

# bounded resource profile
closedxml-formula parse 'SUM(A1:B2)' --safe

# batch JSONL (one JSON object per line; failures do not stop later formulas)
closedxml-formula parse --file formulas.txt --jsonl

# JSON array input (also accepts {"formulas": [...]} )
closedxml-formula parse --file formulas.json --json-input --json --pretty

# A1 -> R1C1 and R1C1 -> A1
closedxml-formula convert 'C5:Z14' --to r1c1 --row 2 --col 6
closedxml-formula convert 'R[-4]C' --to a1 --row 4 --col 1
```

The binary is `target/release/closedxml-formula`; it runs without Rust or
.NET installed once built.

## Public API

* `parser::parse_a1`, `parse_r1c1`, `parse_a1_default`, `parse_r1c1_default`
* `factory::AstFactory` — the upstream `IAstFactory` equivalent, plus
  `AstFactoryImpl` for the typed AST
* `ast::{AstNode, NodeKind, ScalarValue, SymbolRange, BinaryOperation, UnaryOperation}`
* `reference::{RowCol, ReferenceArea, ReferenceAxisType, ReferenceStyle, StructuredReferenceArea}`
* `token_parser::ReferenceParser` — parse A1/R1C1 areas, sheet references and names
* `visitor::{CopyVisitor, RefModVisitor, RefModHooks, ModContext, TransformedSymbol}`
* `converter::FormulaConverter` — A1/R1C1 conversion and formula modification
* `lexer::{tokenize_a1, tokenize_r1c1}` and `token::{Token, symbol ids}`
* `pratt` — the upstream Pratt parser and lexer, preserved as an alternative parser
* `json::{ast_to_json, ast_to_json_pretty, parse_json, encode_json}`
* `contract::{CONTRACT_VERSION, json_to_ast, ast_document_json, document_to_ast}`
* `position::PositionMapper` — UTF-8 byte ↔ UTF-16 code-unit and line/column mapping
* `references::{extract_references, ExtractedReference, ReferenceKind, ReferenceRole}`
* `error::ErrorCode` — stable machine-readable error codes
* `ParseOptions::{max_depth, max_input_len, max_tokens, max_array_cells}` and
  `ParseOptions::excel_safe()` / `resource_safe()` — resource policy, not an
  Excel legality oracle

The public API specification is in [`docs/api.md`](docs/api.md). The AST JSON
contract is documented in [`docs/ast-json-contract.md`](docs/ast-json-contract.md).

## Design notes

* The two Rolex DFA tables (A1 and R1C1) are converted automatically from the
  upstream generated C# tables by `tools/build_generated.py` into flat Rust
  arrays. The upstream tables include several empty-transition terminal states;
  the converter handles both `DfaTransitionEntry[] { ... }` and
  `DfaTransitionEntry[0]` entries.
* Two Excel sheet-name quotation bitmasks are generated from the upstream
  `ident-sheet-first.txt` / `ident-sheet-next.txt` observations and validated
  against the masks embedded in upstream `NameUtils.cs`.
* The recursive-descent parser mirrors `FormulaParser.cs`, including the
  `ref_expression` backtracking path for `(A1) A1:B2` and the A1/R1C1
  cell-function quirks.
* A configurable parse depth limit (default 128 internal calls) prevents stack
  overflow. Excel's own nesting limit is 64; this is comfortably above normal
  formulas.
* Input length, token count and array-cell limits are configurable; the CLI
  exposes `--safe` and individual `--max-*` flags. Limit failures are typed
  errors, not panics.
* `AstNode` has an iterative `Drop` implementation so very deep left-associative
  formula chains do not overflow the stack when the tree is released.
* AST JSON serialization/encoding, `JsonValue` drop, `AstNode::clone`,
  `AstNode::PartialEq` and JSON→AST deserialization are iterative; a
  40,001-character formula serializes and a 20,000-node clone/equality check
  run without stack overflow.
* `json_to_ast_with_limit` rejects overly deep programmatic AST JSON with
  `nesting_too_deep` instead of crashing.

## Limits and compatibility

See [`docs/known-issues.md`](docs/known-issues.md). Important points:

* Source ranges are UTF-8 byte offsets (Rust convention), not UTF-16 code units.
  Use `PositionMapper` when interoperating with UTF-16 consumers.
* Lone UTF-16 surrogates cannot exist in Rust `str`; the corresponding upstream
  lexer checks are unreachable and documented rather than emulated.
* The upstream dataset `known-fails` list contains `#REF!A1`-style formulas that
  the upstream recursive-descent parser actually accepts as `#REF!` error nodes.
  This port matches the implementation and documents the inconsistency.
* In R1C1 mode, `CELL_FUNCTION_LIST` payloads are parsed with A1 semantics by
  upstream `TokenParser.ExtractCellFunction`; the port preserves this quirk.

## License and provenance

The port is MIT licensed. Upstream copyright and license are preserved in
[`LICENSE`](LICENSE) and [`NOTICE`](NOTICE). Source/asset provenance and asset
hashes are in [`docs/upstream.md`](docs/upstream.md) and
`data/generated-manifest.json`.

## Repository layout

```text
copy-rust/
  Cargo.toml
  Cargo.lock
  src/
    lib.rs
    lexer.rs        Rolex DFA lexer
    parser.rs       recursive-descent parser
    token_parser.rs token payload parsers + ReferenceParser
    ast.rs          typed AST
    factory.rs      AstFactory trait and default factory
    reference.rs    RowCol / ReferenceArea
    name_utils.rs   sheet-name quoting masks
    visitor.rs      CopyVisitor / RefModVisitor
    converter.rs    A1 <-> R1C1 conversion
    json.rs         JSON encoder/decoder + AST contract
    pratt.rs        upstream Pratt lexer/parser
    dfa/            generated DFA tables
    bin/            CLI
  tests/            migrated and independent regression tests
  benches/          actual performance benchmark
  fixtures/         self-contained formula corpora
  tools/            upstream asset conversion and reference-comparison tools
  docs/             architecture, mapping, contracts, reports
  data/upstream/    upstream reference assets used for generation
```
