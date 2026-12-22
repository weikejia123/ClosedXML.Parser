# Automated test report

Date: 2026-12-22
Command: `cargo test` (debug) and `cargo test --offline` in a standalone copy.

## Rust integration tests (118 total)

| Test file | Tests | Result |
| --- | ---: | --- |
| `tests/converter_tests.rs` | 8 | pass |
| `tests/cli_tests.rs` | 10 | pass |
| `tests/contract_tests.rs` | 14 | pass |
| `tests/dataset_tests.rs` | 3 | pass |
| `tests/json_tests.rs` | 6 | pass |
| `tests/lexer_tests.rs` | 10 | pass |
| `tests/parser_tests.rs` | 10 | pass |
| `tests/pratt_tests.rs` | 11 | pass |
| `tests/reference_extraction_tests.rs` | 10 | pass |
| `tests/reference_tests.rs` | 9 | pass |
| `tests/robustness_tests.rs` | 7 | pass |
| `tests/safety_tests.rs` | 12 | pass |
| `tests/visitor_tests.rs` | 8 | pass |

No ignored, skipped, or failing tests. Doc-tests: 0.

## Dataset coverage (actual counts)

* Enron: 946,320 formulas; 943,069 parse; 3,251 errors consistent with the
  upstream failure lists (18 documented `#REF!A1` exceptions accepted by both
  implementations).
* Euses: 89,295 formulas; 89,173 parse; 122 errors consistent with upstream.
* Contributions: 1 formula; parses.

## Differential tests (actual results)

* Enron: token streams 0 differences; normalized AST/status 0 differences;
  semantic AST fields 0 differences (946,320 formulas).
* Euses: token streams 0 differences; normalized AST/status 0 differences;
  semantic AST fields 0 differences (89,295 formulas).
* Contributions: token/parse/semantic 0 differences; conversion 0 differences.
* R1C1 sample: tokens, AST and semantic 0 differences; conversion 0 differences.
* Curated samples: token/parse/semantic 0 differences; conversion 0 differences.
* See `docs/diff-report.md`.

## Robustness

* Depth limit rejects 2,000 nested parentheses without crashing.
* 40,001-character flat formula parses and serializes to JSON without stack overflow.
* 20,000-node AST clone and equality checks pass without stack overflow.
* 20,000-level `JsonValue` drop and 5,000-node AST JSON serialization pass.
* Programmatic deep AST JSON input returns `nesting_too_deep`, not a crash.
* 5,000 deterministic random formula strings and 2,000 random JSON strings return
  Ok/Err without panics.
* Unicode/astral text and names parse; UTF-8/UTF-16 mapping is tested.
* Extreme A1 coordinates: valid/invalid reference behavior verified.

## Benchmark

* Enron 725.2 ms / 946,320 = 0.766 µs/formula (release, macOS arm64).
* Euses 73.8 ms / 89,295 = 0.826 µs/formula.
* 3.818 µs/conversion (4,000 conversions).
* See `docs/performance-report.md`.
