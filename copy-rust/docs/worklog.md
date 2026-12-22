# Work log (chronological, for session continuation)

## 2026-12-22 — initial audit and port

1. Audited the Fork repository:
   * HEAD `3a3044a`; baseline `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`.
   * 117 C# files: parser 22, AST 26, Pratt 15, Rolex 6, tests 43, ANTLR 3,
     Azure Functions 2 (see `docs/inventory.md`).
   * Original project untouched (`git status` showed only `copy-rust/`).
2. Created `copy-rust/` and copied upstream reference assets into
   `data/upstream/`.
3. Built `tools/build_generated.py`:
   * Converted both Rolex DFA tables to flat Rust arrays.
   * First run missed 7 `DfaTransitionEntry[0]` empty-terminal states, which
     shifted state indices and broke `A1`/`R1C1` tokenization. Fixed the parser
     and regenerated: A1 364 states, R1C1 465 states.
   * Generated sheet-name quotation masks from `ident-sheet-*.txt` and verified
     them bit-for-bit against upstream `NameUtils.cs`.
4. Implemented library modules: lexer, parser, AST, factory, references,
   NameUtils, visitors, converter, JSON, Pratt, CLI.
5. Implemented tests:
   * migrated upstream lexer/reference/parser/converter/visitor/dataset tests,
   * added JSON, CLI, robustness, Pratt, converter tests.
6. Fixed issues found during testing:
   * Pratt token end positions and digit-sequence semantics.
   * Structured-reference last-column fallback (`lastColumn ?? firstColumn`).
   * Blank display (`""`, matching upstream) and .NET-style small/large number
     display formatting (`1E-06`, `1E+17`).
   * Iterative `AstNode::drop` for deep formula chains.
   * Parse depth default reduced to 128 to avoid test-thread stack overflow.
   * Fragment-slice guards in `CopyVisitor` for backtracked reference ranges.
   * Deferred `RefModVisitor` error for empty sheet names (`!#REF!`), matching
     upstream's failure status.
7. Built a development-only C# reference adapter in Docker
   (`mcr.microsoft.com/dotnet/sdk:8.0`) and a Rust dump example.
8. Differential comparison:
   * Enron 946,320 formulas: tokens and normalized AST 0 differences.
   * Euses 89,295 formulas: tokens and normalized AST 0 differences.
   * Contributions, curated edge cases, R1C1 samples, conversion samples: 0
     differences.
   * Confirmed upstream `#REF!A1` known-fail inconsistency via the C# adapter.
9. Benchmark: Enron ~0.748 µs/formula, Euses ~0.816 µs/formula; conversion
   ~3.96 µs.
10. Standalone copy build from clean source without `target/`: `cargo build
    --release --offline` and `cargo test --offline` pass (77 tests); CLI runs.
11. Documentation: README, architecture, mapping, test mapping, AST JSON
    contract, known issues, build, performance, diff report, inventory, test
    report, STATE, AGENTS.

## Final persistence (same day)

* Commits: `ca1ef59` (complete Rust port) then `70b58d2` (API spec + symbol
  name parity).
* Both pushed to `gitea` branch `wkj-001-20261222-init`; working tree clean.
* Final clean standalone copy (`/tmp/closedxml-parser-standalone`) built offline
  and passed all 77 tests; CLI smoke tests passed.

## Pending / next session

* Re-run final full audit against `docs/mapping.md` and `docs/test-mapping.md`.
* If upstream is updated, refresh `data/upstream/`, rerun generators and
  differential comparison.
* Keep `STATE.md` and this log updated after every change.

## 2026-12-22 — phase 2: independent review and productization

1. Re-ran baseline build/test and confirmed the prior port state. Confirmed the
   original C# tree is untouched.
2. Reproduced a P0 resource defect: a 40,001-character flat formula parsed, but
   `closedxml-formula parse --file ... --json` aborted with exit 134 (stack
   overflow) during AST JSON serialization.
3. Fixed core resource safety:
   * iterative AST -> JSON conversion (`NodeFrame` task stack),
   * iterative JSON encoder and iterative `JsonValue` drop,
   * bounded pretty indentation (32 levels) to avoid O(depth²) output.
   * verified the 40,001-character formula now emits multi-megabyte JSON;
   * regression tests at 5,000 nodes plus 20,000-level `JsonValue` drop.
4. Fixed Pratt parser governance:
   * required EOF (reject trailing input),
   * added configurable depth limit,
   * made `Lexer::peek` non-destructive.
   * documented Pratt as a subset cross-check, not the production default.
5. Added data-contract assets:
   * `docs/ast-json-schema.json` (Draft 2020-12),
   * `CONTRACT_VERSION = "1.0"`,
   * `json_to_ast`, `ast_document_json`, `document_to_ast`,
   * validation for dimensions/ranges/axes/types,
   * round-trip tests for all node types.
6. Added stable error codes (`ErrorCode`) and CLI error objects with `code`,
   `position`, `error`; introduced resource limit errors.
7. Added generic reference extraction (`Static/Contextual/Dynamic`) and CLI
   `references` command.
8. Added `PositionMapper` for UTF-8 byte ↔ UTF-16 and line/column mapping.
9. Added resource limits: `max_tokens`, `max_array_cells`,
   `ParseOptions::excel_safe()`, CLI `--safe`/`--max-*`.
10. Discovered and fixed a version-control defect: the root `.gitignore` bare
    `bin` rule ignored the CLI source. Moved it to `src/cli.rs` (without modifying
    the original root `.gitignore`).
11. Verified Linux x86_64 with Docker `rust:1.98-slim` under
    `--platform linux/amd64`: full build, 102 tests, CLI smoke, packaged ELF.
12. Built deterministic source and Linux runtime packages in `dist/` with
    SHA-256 checksums; `dist/` is not committed.
13. Expanded tests to 102 integration tests; all pass on macOS arm64 and
    Linux x86_64.
