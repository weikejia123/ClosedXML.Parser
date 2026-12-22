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
| CLI (single/batch/JSONL/JSON input/convert) | done |
| Migrated upstream tests | done (see docs/test-mapping.md) |
| Dataset regression tests | done |
| Robustness tests | done |
| Benchmark | done |
| C# reference adapter | built and runnable (development only) |
| Differential comparison report | done: zero differences on Enron/Euses/Contributions, R1C1 samples, conversion samples |
| Standalone copy build verification | done offline from a clean copy; 76 tests pass |
| Git commit/push | pending |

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
* Tests: all 76 Rust integration tests pass (see `cargo test`).
* C# differential: token streams and normalized AST trees match for all Enron/Euses/Contributions formulas; conversion samples match.

## 4. Work plan / next steps

Priority order for the next session:

1. **Differential comparison (P0)**: DONE — 0 differences for Enron 946,320 formulas (tokens + normalized AST), Euses 89,295, contributions, R1C1 samples, and conversion samples (see docs/diff-report.md).
2. **Standalone copy verification (P0)**: DONE — clean copy builds offline and all 77 tests pass (see docs/build-verification.md).
3. **Git hygiene and commit (P0)**:
   * `git status` / diff review: ensure no original C# files changed.
   * Commit `copy-rust/` only (plus root README-WAKE if appropriate; do not
     modify original project).
   * Push to the fork remote only when credentials/policy allow; verify.
4. **Post-comparison fixes (P1)**: address any real semantic differences found;
   do not relax assertions.
5. **Final completeness audit (P1)**: re-check upstream API/test mapping,
   document remaining non-runtime assets and known upstream defects.
6. **Performance/report refresh (P2)**: rerun benchmark after any parser changes.

## 5. Key files for continuation

* `README.md` — overview/quick start
* `docs/architecture.md` — module design
* `docs/mapping.md` — upstream → Rust feature matrix
* `docs/test-mapping.md` — test migration map
* `docs/ast-json-contract.md` — stable JSON contract
* `docs/known-issues.md` — quirks/limits
* `docs/upstream.md` — provenance/hashes/sync strategy
* `docs/build.md` — build/deploy/offline
* `docs/diff-report.md` — (to be completed) reference comparison
* `tools/build_generated.py` — DFA/mask generation
* `tools/convert_dataset.py` — fixture generation
* `tools/csharp-reference/` — dev-only .NET reference adapter
* `examples/reference_dump.rs` — dev-only Rust dump for comparison
* `tests/` — migrated + independent tests
* `benches/parse.rs` — performance benchmark

## 6. Environment notes

* Rust 1.98.0, Cargo 1.98.0 (macOS arm64)
* Python 3.14 available
* `dotnet` is not installed natively; Docker `mcr.microsoft.com/dotnet/sdk:8.0`
  is available and was used to build/run the C# adapter.
* Docker can mount the repo at `/work`.

## 7. Session continuation checklist

When resuming:

1. `cd copy-rust && cargo test --quiet`
2. `git status --short` and verify original C# tree is untouched.
3. Check `STATE.md` for pending items.
4. Read `docs/diff-report.md` (if present) for unresolved differences.
5. Continue from the highest-priority unchecked item in section 4.
