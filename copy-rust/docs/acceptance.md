# Final acceptance checklist

Evidence references are relative to `copy-rust/`.

| Criterion | Evidence | Status |
| --- | --- | --- |
| 1. Upstream formal functions are semantically ported, or proven non-runtime | `docs/mapping.md`, `docs/inventory.md`; ANTLR/Azure/web/solution assets classified as reference or non-runtime | satisfied |
| 2. Traceable source mapping and verification | `docs/mapping.md` (source → Rust location → tests), `docs/upstream.md` hashes | satisfied |
| 3. Upstream tests migrated or equivalent | `docs/test-mapping.md`; 43 C# test files mapped; 102 Rust integration tests | satisfied |
| 4. Independent formula corpus passes | `tests/parser_tests.rs`, `tests/converter_tests.rs`, `tests/json_tests.rs`, `tests/robustness_tests.rs`, `tests/safety_tests.rs`, `tests/contract_tests.rs`, `tests/reference_extraction_tests.rs`, `fixtures/curated_samples.txt` | satisfied |
| 5. No unexplained semantic differences vs upstream | `docs/diff-report.md`: 0 differences on 946,320 Enron formulas, 89,295 Euses formulas, curated/R1C1/conversion samples; documented upstream quirks in `docs/known-issues.md` | satisfied |
| 6. Library and CLI build/run | `cargo build --release`; CLI tests; Linux x86_64 Docker build/test/run; packaged ELF smoke test | satisfied |
| 7. No .NET runtime dependency | `Cargo.toml` has no dependencies; final build/test/CLI offline | satisfied |
| 8. Data interface, usage and build docs complete | `docs/api.md`, `docs/ast-json-contract.md`, `docs/ast-json-schema.json`, `README.md`, `docs/build.md` | satisfied |
| 9. No undisclosed omission/defect/failure | `docs/quality-review.md`, `docs/known-issues.md` (deep serialization fixed; residual clone/equality recursion, upstream quirks, opt-in limits documented) | satisfied |
| 10. Maintainable and upstream-sync capable | `tools/build_generated.py`, `tools/audit_upstream.py`, `tools/convert_dataset.py`, `docs/upstream.md` sync procedure | satisfied |
| 11. Original C# project untouched | `git status` clean; commits contain only `copy-rust/`; original sources read-only | satisfied |
| 12. Standalone copy builds/tests/runs | `docs/build-verification.md`: deterministic source package, clean extraction without `target/`, `cargo build --offline`, `cargo test --offline` (102 tests), CLI smoke test | satisfied |
| 13. AST contract versioned and round-trips | `docs/ast-json-schema.json`, `CONTRACT_VERSION`, `json_to_ast`, `ast_document_json`, contract tests | satisfied |
| 14. Resource safety boundaries | `ParseOptions` limits, `excel_safe`, iterative serialization/drop, safety tests, CLI batch regression | satisfied |
| 15. Generic reference extraction and position mapping | `src/references.rs`, `src/position.rs`, CLI `references`, tests | satisfied |
| 16. Reproducible Linux x86_64 delivery | `tools/verify_linux.sh`, `tools/package.sh`, `dist/SHA256SUMS`, ELF x86-64 verification | satisfied |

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

* Commits: `ca1ef59`, `70b58d2`, `c53b72e`, `46ffca2` (phase 2), plus 1.0.0
  release commit (see `STATE.md`)
* Branch: `wkj-001-20261222-init`
* Release tag: `v1.0.0` (Rust port; upstream C# tag `1.0.0` is separate)
* Pushed to: `gitea` (fork), never upstream
* `copy-rust/` is self-contained; the original C# tree is unmodified.
