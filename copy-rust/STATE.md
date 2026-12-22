# Project state and continuation guide

Last updated: 2026-12-22 (Asia/Shanghai)

## 1. Objective

Complete, semantically equivalent Rust port of ClosedXML.Parser (MIT) in
`copy-rust/`, independent of .NET/C#, with library + CLI + JSON contract + tests
+ docs + upstream tracking. The original C# project is read-only.

## 2. Current status (high level)

| Area | Status |
| --- | --- |
| Upstream audit | done |
| Rust project skeleton | done |
| DFA generation from upstream tables | done and validated |
| Rolex lexer (A1/R1C1) | done |
| Recursive-descent parser | done |
| Typed AST + factory | done |
| References / NameUtils | done |
| CopyVisitor / RefModVisitor / converter | done |
| Pratt alternative parser | done |
| JSON contract + self-contained JSON parser | done |
| Versioned AST contract + validated deserialization | done (phase 2) |
| UTF-8/UTF-16 position mapping | done (phase 2) |
| Generic reference extraction | done (phase 2) |
| Stable error codes | done (phase 2) |
| Resource safety limits + iterative serialization | done (phase 2) |
| CLI (single/batch/JSONL/JSON input/convert/references/document) | done |
| Migrated upstream tests | done (see docs/test-mapping.md) |
| Dataset regression tests | done |
| Robustness + safety/contract/reference tests | done (102 integration tests) |
| Benchmark | done |
| C# reference adapter | built and runnable (development only) |
| Differential comparison report | done: zero differences on Enron/Euses/Contributions, R1C1 samples, conversion samples |
| Standalone copy build verification | done offline from a clean copy; 102 tests pass |
| Linux x86_64 build/test/package | done via Docker `rust:1.98-slim`, `--platform linux/amd64`; ELF verified |
| Git commit/push | 1.0.0 release commit `ac816b2`; tag `v1.0.0`; pushed to `gitea/wkj-001-20261222-init` |

## 3. Verified facts so far

* Baseline commit `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`; fork HEAD at start
  `3a3044a`.
* Upstream: 117 C# files; parser 43, AST 26, tests 43 (as re-verified).
* DFA tables: A1 364 states / 1273 transitions / 6782 ranges;
  R1C1 465 states / 1417 transitions / 6328 ranges.
  The first conversion attempt missed 7 empty-transition terminal states; this
  was fixed and is documented.
* Dataset results with Rust parser:
  * Enron: 946320 formulas, 943069 ok, 3251 errors.
  * Euses: 89295 formulas, 89173 ok, 122 errors.
  * Contributions: 1 formula, ok.
  * 18 unique upstream "known-fails" `#REF!A1`-style formulas are accepted by
    the upstream C# parser too (confirmed via the C# adapter). Documented in
    `docs/known-issues.md`.
* Benchmark (release, macOS arm64, latest run):
  * Enron: ~707.8 ms, 0.748 us/formula
  * Euses: ~72.9 ms, 0.816 us/formula
  * conversion: ~3.961 us/conversion
  * long 40001-char formula: 1.946 ms
* Tests: 102 integration tests pass on macOS arm64 and Linux x86_64.
* Deep serialization defect fixed: a 40,001-character flat formula previously
  aborted the CLI (exit 134, stack overflow) in `--json`; now it emits a
  multi-megabyte JSON document. AST JSON conversion, encoding and `JsonValue`
  drop are iterative; pretty indentation is capped at 32 levels.
* `ParseOptions` now supports `max_tokens` and `max_array_cells`;
  `excel_safe()` sets 8192 bytes / 64 depth / 16384 tokens / 8192 array cells.
* AST contract: `CONTRACT_VERSION = "1.0"`, schema in
  `docs/ast-json-schema.json`, `json_to_ast`/`document_to_ast` validation,
  round-trip tests for all node types. Empty argument lists are `[]`.
* Reference extraction classifies `Static` / `Contextual` / `Dynamic` and
  exposes sheet/workbook/table/name flags.
* `PositionMapper` converts UTF-8 byte offsets to UTF-16 and line/column.
* Pratt parser fixed: EOF required, depth limit added, `Lexer::peek` restored
  state; retained as an independent subset cross-check, not production default.
* CLI source moved from ignored `src/bin/` to tracked `src/cli.rs`.
* Release version: crate `1.0.0`; tag `v1.0.0`.
* Packages: `dist/closedxml-parser-1.0.0-src.tar.gz`,
  `dist/closedxml-parser-1.0.0-linux-x86_64.tar.gz`, `dist/SHA256SUMS`.
* C# differential: token streams and normalized AST trees match for all Enron/Euses/Contributions formulas; conversion samples match.

## 4. Work plan / next steps

Priority order for the next session:

1. **Differential comparison (P0)**: DONE — 0 differences for Enron 946,320 formulas (tokens + normalized AST), Euses 89,295, contributions, R1C1 samples, and conversion samples (see docs/diff-report.md).
2. **Standalone copy verification (P0)**: DONE — clean copy builds offline and all 77 tests pass (see docs/build-verification.md).
3. **Git hygiene and commit (P0)**: DONE — commits `ca1ef59` and `70b58d2`; only `copy-rust/` changed; pushed to `gitea/wkj-001-20261222-init`.
4. **Residual deep-tree utilities (P1)**: `AstNode::clone` and
   `AstNode::PartialEq` remain recursive; either document/adopt iterative
   implementations or keep deep-tree consumers on JSON/visitor paths.
5. **Differential evidence refresh (P2)**: the prior 1.03M-formula comparison is
   preserved but was not rerun in phase 2 (requires C# adapter/datasets). Re-run
   when the adapter environment is available.
6. **Modern Excel corpus (P2)**: original corpora predate some modern syntax;
   add curated cases for dynamic arrays/spill, LET/LAMBDA, and newer functions.
7. **Optional platform verification (P2)**: Windows MSVC build if a Windows
   toolchain is available; macOS arm64 and Linux x86_64 are verified.

## 5. Key files for continuation

* `README.md` — overview/quick start
* `docs/architecture.md` — module design
* `docs/mapping.md` — upstream → Rust feature matrix
* `docs/test-mapping.md` — test migration map
* `docs/ast-json-contract.md` — stable JSON contract
* `docs/ast-json-schema.json` — formal JSON Schema
* `docs/quality-review.md` — independent quality review and residual risks
* `docs/known-issues.md` — quirks/limits
* `docs/upstream.md` — provenance/hashes/sync strategy
* `docs/build.md` — build/deploy/offline
* `docs/diff-report.md` — reference comparison (prior 1.03M-formula evidence)
* `tools/build_generated.py` — DFA/mask generation
* `tools/convert_dataset.py` — fixture generation
* `tools/quality.sh` — fmt/test/release quality gate
* `tools/verify_linux.sh` — Docker Linux x86_64 build/test/smoke
* `tools/package.sh` — deterministic source + Linux runtime packages
* `tools/csharp-reference/` — dev-only .NET reference adapter
* `examples/reference_dump.rs` — dev-only Rust dump for comparison
* `tests/` — migrated + independent tests
* `benches/parse.rs` — performance benchmark

## 6. Environment notes

* Rust 1.98.0, Cargo 1.98.0 (macOS arm64)
* Docker 29.8.2; `rust:1.98-slim` used with `--platform linux/amd64` for
  Linux x86_64 verification.
* Python 3.14 available
* `dotnet` is not installed natively; Docker `mcr.microsoft.com/dotnet/sdk:8.0`
  is available and was used to build/run the C# adapter.
* Docker can mount the repo at `/work`.

## 7. Session continuation checklist

When resuming:

1. `cd copy-rust && cargo test --quiet`
2. `git status --short` and verify original C# tree is untouched.
3. `cargo fmt --check` and `tools/quality.sh`.
4. Check `STATE.md` for pending items.
5. Read `docs/diff-report.md` for preserved differential evidence and
   `docs/quality-review.md` for residual risks.
6. Continue from the highest-priority unchecked item in section 4.

## 8. Version-control baseline

* Phase-2 code commits: `46ffca2`, `45eeb36`; documentation commits:
  `e043130`, `dbd9053`.
* Previous phase commits: `ca1ef59`, `70b58d2`, `c53b72e`, `eba75de`.
* Branch: `wkj-001-20261222-init`.
* Fork remote: `gitea` (authorized); upstream is never pushed.
* Tags: `phase2-quality-baseline` (phase-2 baseline), `v1.0.0` (Rust 1.0.0
  release). The upstream C# tag `1.0.0` is separate and is not reused.
