# Independent quality review (phase 2)

Date: 2026-12-22 (Asia/Shanghai)
Scope: `copy-rust/` only. The sibling C# project remains read-only.

This review starts from the existing port evidence, not from its completion
claims. Commands were rerun and defects were reproduced before being changed.

## 1. Baseline and reproducibility

* Baseline upstream commit: `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`.
* Port commits before this phase: `ca1ef59` (port), `70b58d2`, `eba75de`
  (docs).
* `cargo test` and `cargo build --release` were rerun from the clean tree.
* The crate has no third-party dependencies; `Cargo.lock` is checked in.
* The DFA tables and name masks are generated assets checked into `src/`
  (`tools/build_generated.py`), with provenance in `docs/upstream.md`.

## 2. Claims re-verified

* Dataset tests still parse Enron/Euses/Contributions using the checked-in
  fixtures; `#REF!A1`-style upstream "known fails" are documented and tested as
  accepted by the C# implementation.
* AST JSON output is generated for all node types and round-trips through the
  new deserializer.
* The recursive-descent parser remains the production parser; the Pratt parser
  is an independent subset implementation and is explicitly tested as such.
* All 103万+ differential comparisons cannot be rerun without the C# adapter and
  original datasets in this session; the prior results remain recorded in
  `docs/diff-report.md`, but they are treated as evidence to preserve, not as a
  fresh independent check.

## 3. Defects found and fixed

### 3.1 Deep AST JSON output aborted the process (P0, reproduced)

**Reproduction**

```bash
python3 -c "print('1'+'+1'*20000)" > /tmp/deep_formula.txt
closedxml-formula parse --file /tmp/deep_formula.txt --json
```

Before the fix: exit 134, `fatal runtime error: stack overflow`.

**Root cause**

`ast_to_json` recursively converted child nodes, and `JsonValue` used recursive
derived drop glue. A valid flat formula creates a left-deep AST of roughly the
formula length; the parser's `max_depth` only limits recursive grammar, not
left-associative chains.

**Fix**

* `ast_to_json` is an iterative post-order conversion (`NodeFrame`/task stack).
* `encode_json` is an iterative frame-based encoder.
* `JsonValue` has an iterative `Drop` that drains children without re-entering
  itself.

**Verification**

`closedxml-formula parse --file /tmp/deep_formula.txt --json` now succeeds and
produces a multi-megabyte JSON document; the 5,000-node regression is in
`tests/safety_tests.rs`.

### 3.2 Pretty output was O(depth²) (P0, reproduced)

The same 40,001-character formula with `--json --pretty` previously tried to
write about 6.8 GB because indentation grew at every level.

**Fix**: pretty indentation is capped at 32 levels. Deep JSON remains bounded
and machine-readable; exact whitespace is not part of the contract.

### 3.3 Pratt parser accepted trailing garbage and had no recursion limit (P1)

`PrattParser::parse_formula` did not require EOF, so `A1)` could be accepted.
Deep parentheses could overflow the stack. `Lexer::peek` also consumed tokens
despite being named peek.

**Fix**: EOF is required; `with_max_depth` adds a configurable limit; `peek`
saves and restores lexer state. Tests assert trailing input and depth errors.

### 3.4 Empty/malformed array display could panic (P2)

`AstNode::display` indexed `elements[idx]` without checking the length. The
parser normally guarantees consistency, but public factories and deserialization
callers can construct inconsistent arrays.

**Fix**: display uses checked `get`; JSON deserialization rejects dimension
mismatch.

### 3.5 No stable machine-readable error codes (P1)

Errors carried only a human-readable message. Added `ErrorCode` with stable
snake_case codes, optional UTF-8 byte position, and propagation through
token/reference/contract parsing and the CLI JSON output.

### 3.6 Contract had no schema or deserializer (P1)

Added `docs/ast-json-schema.json` (Draft 2020-12), `CONTRACT_VERSION = "1.0"`,
`json_to_ast`, `ast_document_json`, and `document_to_ast` with validation and
round-trip tests. Empty argument lists serialize as `[]`, not `null`.

### 3.7 No UTF-16 position boundary (P1)

Added `PositionMapper` for byte ↔ UTF-16 and line/column conversion. The
contract continues to use one canonical range (UTF-8 bytes); the mapper makes
the representation difference explicit and testable.

### 3.8 No generic reference extraction API (P1)

Added `extract_references` with `Static` / `Contextual` / `Dynamic`
classification, sheet/workbook/table/name metadata, and external/3D flags.

### 3.9 CLI source was not tracked by Git (P1, discovered during packaging)

The repository root `.gitignore` (inherited from the original C# project)
contains a bare `bin` pattern. As a result `copy-rust/src/bin/closedxml-formula.rs`
was ignored and absent from previous commits, even though the CLI binary built
from the working tree. This is a persistence/version-control defect, not a
runtime defect.

**Fix**: the CLI now lives at `copy-rust/src/cli.rs` (outside the ignored `bin`
directory), with `Cargo.toml` and `docs/mapping.md` updated. The original root
`.gitignore` was not modified. The new file is staged in the next commit.

## 4. Residual risks and open questions

| Risk | Severity | Status / mitigation |
| --- | --- | --- |
| `AstNode::clone` / `PartialEq` | Resolved | Both are now iterative; 20,000-node clone/equality regression test passes. |
| `json_to_ast` recursion | Resolved | Deserialization is now iterative with an explicit depth limit; deep programmatic input returns `nesting_too_deep`, not a stack overflow. |
| Upstream `#REF!A1` test inconsistency | Low | Preserved and documented; matches upstream implementation. |
| R1C1 cell-function payload uses A1 semantics | Low | Preserved upstream quirk; documented. |
| Structured-reference edge cases (`[[#Headers],[#Data]]`) fail | Low | Upstream parser limitation; documented, not "fixed" without evidence. |
| Number formatting differs at extremes | Low | AST JSON keeps numeric values; display strings are diagnostic. |
| Non-BMP quotation behavior | Low | Mirrors upstream heuristic; Excel behavior not fully proven. |
| Differential corpus coverage | Low-Medium | Enron/Euses token/parse/semantic reruns are 0-diff; modern Excel syntax beyond the original corpora still has limited coverage. |
| Pratt parser is a subset | Informational | Kept as an independent cross-check, not production default; limitations tested. |

No Rust-specific regression was found in the ordinary formula corpus. The
fixed defects are resource/contract defects around otherwise correct parsing.

## 5. Resource-safety matrix

* Input length / token count / array cells: configurable (`ParseOptions`).
* Recursive-descent nesting: default 128; error code `nesting_too_deep`.
* Pratt nesting: configurable, default 128.
* JSON nesting: default 512; explicit error, no stack overflow.
* Deep AST serialization/drop/encoding: iterative.
* Batch CLI: malformed formula is reported per line and later lines continue;
  deep JSON batch is covered by a regression test.

## 6. Dual-parser governance

* Recursive descent (`parser.rs`) is the production parser and the reference
  implementation for the CLI/converters.
* Pratt (`pratt.rs`) is an independent, upstream-derived subset parser retained
  for cross-checking; it is not the default and does not support
  functions/arrays/table references.
* Tests ensure agreement on the supported subset and document the boundary.

## 7. Product and packaging

* Linux x86_64 build/test verified in `rust:1.98-slim` Docker.
* macOS arm64 build/test verified locally.
* Source and target packages are produced by `tools/package.sh`; checksums are
  emitted with the packages.
* The library remains generic: no workbook management, TSIR semantics,
  dependency solver or calculation engine was added.

## 8. Phase-3 hardening (core capability review)

### 8.1 AST clone / equality

Confirmed the previous recursive implementations could overflow on deep
left-associative trees. Replaced both with iterative traversal and added a
20,000-node clone/equality regression test.

### 8.2 JSON-to-AST deserialization

Replaced recursive `json_to_ast` with an iterative post-order deserializer and
an explicit `max_depth` (`json_to_ast_with_limit`). It now rejects deeper
programmatic input with `nesting_too_deep` instead of exhausting the stack.

### 8.3 AST Document contract

`document_to_ast` now requires `contractVersion`, `formula`, `mode`, and `ast`;
it rejects empty formulas, unknown modes, ranges outside the formula, and ranges
not on UTF-8 character boundaries. Added `docs/ast-document-schema.json`.

### 8.4 Reference extraction

Added structured 3D first/last sheet fields, a `cell` field for cell-function
self references, `ReferenceRole` (`Direct`, `DynamicArgument`, `DynamicTarget`),
and `dynamic_parent` so `INDIRECT`/`OFFSET` argument references are not
conflated with the computed target.

### 8.5 CLI argument validation

Unknown options, missing option values, invalid `--mode`/`--to`, non-integer
limit/row/col values, and extra positional arguments now exit with status 2
instead of being silently ignored.

### 8.6 Generated asset reproducibility

`tools/build_generated.py --check` regenerates DFA tables and quotation masks,
formats them with `rustfmt`, and compares against checked-in assets without
writing. `tools/check_assets.sh` verifies the manifest and source hashes.
`excel_safe` is explicitly documented as a resource policy, not an Excel
legality oracle.
