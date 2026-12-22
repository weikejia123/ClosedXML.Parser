# Final acceptance checklist

Evidence references are relative to `copy-rust/`.

| Criterion | Evidence | Status |
| --- | --- | --- |
| 1. Upstream formal functions are semantically ported, or proven non-runtime | `docs/mapping.md`, `docs/inventory.md`; ANTLR/Azure/web/solution assets classified as reference or non-runtime | satisfied |
| 2. Traceable source mapping and verification | `docs/mapping.md` (source → Rust location → tests), `docs/upstream.md` hashes | satisfied |
| 3. Upstream tests migrated or equivalent | `docs/test-mapping.md`; 43 C# test files mapped; 77 Rust tests | satisfied |
| 4. Independent formula corpus passes | `tests/parser_tests.rs`, `tests/converter_tests.rs`, `tests/json_tests.rs`, `tests/robustness_tests.rs`, `fixtures/curated_samples.txt` | satisfied |
| 5. No unexplained semantic differences vs upstream | `docs/diff-report.md`: 0 differences on 946,320 Enron formulas, 89,295 Euses formulas, curated/R1C1/conversion samples; documented upstream quirks in `docs/known-issues.md` | satisfied |
| 6. Library and CLI build/run | `cargo build --release`; CLI tests; standalone build verification | satisfied |
| 7. No .NET runtime dependency | `Cargo.toml` has no dependencies; final build/test/CLI offline | satisfied |
| 8. Data interface, usage and build docs complete | `docs/api.md`, `docs/ast-json-contract.md`, `README.md`, `docs/build.md` | satisfied |
| 9. No undisclosed omission/defect/failure | `docs/known-issues.md` (upstream `#REF!A1` known-fail inconsistency, R1C1 cell-function quirk, structured-reference edge cases, empty-sheet transformation, UTF-16 vs UTF-8 offsets, no AST deserialization) | satisfied |
| 10. Maintainable and upstream-sync capable | `tools/build_generated.py`, `tools/audit_upstream.py`, `tools/convert_dataset.py`, `docs/upstream.md` sync procedure | satisfied |
| 11. Original C# project untouched | `git status` clean; commits contain only `copy-rust/`; original sources read-only | satisfied |
| 12. Standalone copy builds/tests/runs | `docs/build-verification.md`: clean copy without `target/`, `cargo build --offline`, `cargo test --offline` (77 tests), CLI smoke test | satisfied |

## Upstream defects / compatibility notes

These are registered independently, not hidden:

* Upstream `known-fails` includes `#REF!A1`-style formulas that upstream RDS
  accepts; confirmed by the C# reference adapter.
* Upstream R1C1 cell-function payload parsing uses A1 semantics.
* Structured-reference forms without a column (e.g. `[[#Headers],[#Data]]`)
  fail in upstream and are not asserted as working.
* Upstream throws on empty sheet names in `!#REF!` transformation; this port
  returns a `ParseError` with matching failure status.

## Repository state

* Commits: `ca1ef59`, `70b58d2`, `c53b72e`
* Branch: `wkj-001-20261222-init`
* Pushed to: `gitea` (fork), never upstream
* `copy-rust/` is self-contained; the original C# tree is unmodified.
