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
| DFA generation from upstream tables | done and validated; reproducibility check added |
| Rolex lexer (A1/R1C1) | done |
| Recursive-descent parser | done |
| Typed AST + factory | done |
| References / NameUtils | done |
| CopyVisitor / RefModVisitor / converter | done |
| Pratt alternative parser | done; documented subset cross-check |
| JSON contract + self-contained JSON parser | done |
| Versioned AST contract + validated deserialization | done (phase 2/3) |
| AST Document schema + formula/mode/range validation | done (phase 3) |
| UTF-8/UTF-16 position mapping | done |
| Generic reference extraction (roles, 3D, cell functions) | done (phase 3) |
| Stable error codes | done |
| Resource safety limits + iterative serialization | done |
| AST `clone` / `PartialEq` iterative | done (phase 3) |
| JSON→AST deserialization iterative + depth limit | done (phase 3) |
| CLI (parse/batch/JSONL/JSON input/convert/references/document) | done; strict argument validation added |
| Migrated upstream tests | done (see docs/test-mapping.md) |
| Dataset regression tests | done |
| Robustness + safety/contract/reference tests | done (118 integration tests) |
| Benchmark | done (prior phase) |
| C# reference adapter | built and runnable (development only) |
| Semantic differential comparison | done: 0 differences on Enron/Euses/Contributions, R1C1, curated and conversion samples |
| Local macOS build/test | done: `cargo test`, `cargo build --release --offline`, 118 tests |
| Linux x86_64 build/package | verified in the prior release phase; deferred in this phase |
| Git commit/push | 1.0.1 code commit `a161318`; release docs commit pending; see section 8 |

## 3. Verified facts

* Baseline commit `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`; fork HEAD at start
  `3a3044a`.
* Upstream inventory: 117 C# files; parser 43, AST 26, tests 43.
* DFA tables: A1 364 states / 1273 transitions / 6782 ranges;
  R1C1 465 states / 1417 transitions / 6328 ranges.
  `python3 tools/build_generated.py --check` reproduces checked-in tables,
  quotation masks and manifest; `tools/check_assets.sh` verifies this.
* Dataset results:
  * Enron: 946320 formulas, 943069 ok, 3251 errors.
  * Euses: 89295 formulas, 89173 ok, 122 errors.
  * Contributions: 1 formula, ok.
  * 18 upstream "known-fails" `#REF!A1`-style formulas are accepted by both
    implementations and documented; they are not Rust regressions.
* Differential rerun in phase 3:
  * Enron 946,320: tokens 0 diff, parse 0 diff, semantic AST 0 diff.
  * Euses 89,295: tokens 0 diff, parse 0 diff, semantic AST 0 diff.
  * Contributions: tokens/parse/semantic 0 diff; conversions 0 diff.
  * R1C1 samples: tokens/parse/semantic 0 diff; conversions 0 diff.
  * Curated samples: tokens/parse/semantic 0 diff; conversions 0 diff.
  * Semantic mode compares node type/display, scalar values, array dimensions
    and elements, row/column axes/styles, sheet/workbook/3D fields, structured
    flags, cell coordinates and operators.
* Tests: 118 integration tests pass on macOS arm64. Linux verification is
  deferred to the real target environment for this phase.
* Deep-tree safety:
  * AST JSON conversion/encoding, `JsonValue` drop, `AstNode::clone` and
    `AstNode::PartialEq` are iterative.
  * 20,000-node clone/equality and 20,000-level `JsonValue` drop pass.
  * `json_to_ast` is iterative; default depth 512, with
    `json_to_ast_with_limit` returning `nesting_too_deep` for deeper input.
* AST contract: `CONTRACT_VERSION = "1.0"`, node schema
  `docs/ast-json-schema.json`, document schema `docs/ast-document-schema.json`,
  round-trip tests for all node types. `document_to_ast` requires
  `contractVersion`, `formula`, `mode`, `ast` and validates ranges against the
  formula and UTF-8 boundaries.
* Reference extraction:
  * `ReferenceKind` = Static/Contextual/Dynamic.
  * `ReferenceRole` = Direct/DynamicArgument/DynamicTarget.
  * 3D refs expose `first_sheet`/`last_sheet`; cell functions expose `cell`;
  * `dynamic_parent` identifies `INDIRECT`/`OFFSET` argument context.
* `ParseOptions::excel_safe()` / `resource_safe()` is a resource-safety policy,
  not an Excel legality oracle.
* CLI invalid arguments exit 2 instead of being silently ignored.
* Release version: crate `1.0.1`; tag `v1.0.1`.
* Source package: `dist/closedxml-parser-1.0.1-src.tar.gz` (generated after the
  final commit).

## 4. Work plan / next steps

Priority order for the next session:

1. **Linux verification (deferred)**: run build/test/packaging in the real
   Linux x86_64 target environment when available. Windows is not required.
2. **Modern Excel corpus (P2)**: original corpora predate some modern syntax;
   add curated cases only if a concrete consumer requirement exists.
3. **Future differential reruns (P2)**: rerun the C# adapter after any parser
   semantic change or upstream baseline update.
4. **No new product scope**: no WASM/Python/C ABI, HTTP service, web UI,
   workbook/dependency solver or calculation engine.

## 5. Key files for continuation

* `README.md` — overview/quick start
* `docs/architecture.md` — module design
* `docs/mapping.md` — upstream → Rust feature matrix
* `docs/capability-completeness.md` — core capability checklist
* `docs/test-mapping.md` — test migration map
* `docs/test-report.md` — local test counts and dataset results
* `docs/ast-json-contract.md` — stable JSON contract
* `docs/ast-json-schema.json` — node schema
* `docs/ast-document-schema.json` — document schema
* `docs/quality-review.md` — independent review and residual risks
* `docs/known-issues.md` — quirks/limits
* `docs/upstream.md` — provenance/hashes/sync strategy
* `docs/build.md` — build/offline/package commands
* `docs/diff-report.md` — differential results
* `docs/release-1.0.1.md` — release notes
* `tools/build_generated.py` — DFA/mask generation; `--check` mode
* `tools/check_assets.sh` — reproducibility check
* `tools/convert_dataset.py` — fixture generation
* `tools/quality.sh` — fmt/test/release quality gate
* `tools/package_source.sh` — deterministic source package only
* `tools/csharp-reference/` — dev-only .NET reference adapter
* `examples/reference_dump.rs` — dev-only Rust dump for comparison
* `tests/` — migrated + independent tests
* `benches/parse.rs` — performance benchmark

## 6. Environment notes

* Rust 1.98.0, Cargo 1.98.0 (macOS arm64)
* Python 3.14 available
* `rustfmt` available for generated-asset formatting
* Docker `mcr.microsoft.com/dotnet/sdk:8.0` used for the development-only C#
  adapter.
* Docker `rust:1.98-slim` was used for Linux verification in the prior release
  phase; not rerun here.

## 7. Session continuation checklist

When resuming:

1. `cd copy-rust && cargo test --quiet`
2. `git status --short` and verify original C# tree is untouched.
3. `cargo fmt --check`, `tools/quality.sh`, `tools/check_assets.sh`.
4. Check `STATE.md` for pending items.
5. Read `docs/diff-report.md` and `docs/quality-review.md`.
6. Continue from the highest-priority unchecked item in section 4.

## 8. Version-control baseline

* Phase-2 code commits: `46ffca2`, `45eeb36`; documentation commits:
  `e043130`, `dbd9053`.
* Prior release commits: `ac816b2`, `f65cacc`.
* 1.0.1 code commit: `a161318`; release documentation commit is created after
  this line.
* Branch: `wkj-001-20261222-init`.
* Fork remote: `gitea`; push target for GitHub is `origin` (fork). Upstream is
  never pushed.
* Tags: `phase2-quality-baseline`, `v1.0.0`; `v1.0.1` points to the 1.0.1
  release documentation commit.
