# Final acceptance checklist

Evidence references are relative to `copy-rust/`.

| Criterion | Evidence | Status |
| --- | --- | --- |
| 1. Upstream formal functions are semantically ported, or proven non-runtime | `docs/mapping.md`, `docs/inventory.md`; ANTLR/Azure/web/solution assets classified as reference or non-runtime | satisfied |
| 2. Traceable source mapping and verification | `docs/mapping.md` (source → Rust location → tests), `docs/upstream.md` hashes | satisfied |
| 3. Upstream tests migrated or equivalent | `docs/test-mapping.md`; 43 C# test files mapped; 118 Rust integration tests | satisfied |
| 4. Independent formula corpus passes | `tests/parser_tests.rs`, `tests/converter_tests.rs`, `tests/json_tests.rs`, `tests/robustness_tests.rs`, `tests/safety_tests.rs`, `tests/contract_tests.rs`, `tests/reference_extraction_tests.rs`, `fixtures/curated_samples.txt` | satisfied |
| 5. No unexplained semantic differences vs upstream | `docs/diff-report.md`: 0 token/parse/semantic differences on 946,320 Enron formulas and 89,295 Euses formulas, plus curated/R1C1/conversion samples; documented upstream quirks | satisfied |
| 6. Library and CLI build/run | `cargo build --release`; 118 tests; CLI smoke tests on macOS arm64. Linux was verified in the prior release phase and is deferred here | satisfied locally |
| 7. No .NET runtime dependency | `Cargo.toml` has no dependencies; final build/test/CLI offline | satisfied |
| 8. Data interface, usage and build docs complete | `docs/api.md`, `docs/ast-json-contract.md`, `docs/ast-json-schema.json`, `docs/ast-document-schema.json`, `README.md`, `docs/build.md` | satisfied |
| 9. No undisclosed omission/defect/failure | `docs/quality-review.md`, `docs/known-issues.md` (deep serialization/clone/equality/JSON deserialization fixed; upstream quirks and opt-in limits documented) | satisfied |
| 10. Maintainable and upstream-sync capable | `tools/build_generated.py`, `tools/audit_upstream.py`, `tools/convert_dataset.py`, `docs/upstream.md` sync procedure | satisfied |
| 11. Original C# project untouched | `git status` clean; commits contain only `copy-rust/`; original sources read-only | satisfied |
| 12. Standalone copy builds/tests/runs | `docs/build-verification.md`: deterministic source package, clean extraction without `target/`, `cargo build --offline`, `cargo test --offline` (118 tests), CLI smoke test | satisfied |
| 13. AST contract versioned and round-trips | node/document schemas, `CONTRACT_VERSION`, iterative `json_to_ast`, `ast_document_json`, `document_to_ast`, contract tests | satisfied |
| 14. Resource safety boundaries | `ParseOptions` limits, `excel_safe` resource policy, iterative clone/equality/serialization/deserialization, safety tests, CLI batch regression | satisfied |
| 15. Generic reference extraction and position mapping | `src/references.rs`, `src/position.rs`, CLI `references`, tests | satisfied |
| 16. Reproducible generated assets | `tools/build_generated.py --check`, `tools/check_assets.sh`, source hashes in manifest | satisfied |
| 17. Linux x86_64 delivery | prior release artifacts; deferred to real target environment in this phase | deferred |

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

* Commits: `ca1ef59`, `70b58d2`, `c53b72e`, `46ffca2` (phase 2), `ac816b2` /
  `f65cacc` (1.0.0 release), plus 1.0.1 release commit (see `STATE.md`)
* Branch: `wkj-001-20261222-init`
* Release tags: `v1.0.0` (prior) and `v1.0.1` (current Rust port; upstream C#
  tag `1.0.0` is separate)
* Pushed to: `gitea` (fork), never upstream
* `copy-rust/` is self-contained; the original C# tree is unmodified.
