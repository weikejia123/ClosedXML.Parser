# Automated test report

Date: 2026-12-22
Command: `cargo test` (debug) and `cargo test --offline` in a standalone copy.

## Rust integration tests (77 total)

| Test file | Tests | Result |
| --- | ---: | --- |
| `tests/converter_tests.rs` | 8 | pass |
| `tests/cli_tests.rs` | 5 | pass |
| `tests/dataset_tests.rs` | 3 | pass |
| `tests/json_tests.rs` | 6 | pass |
| `tests/lexer_tests.rs` | 10 | pass |
| `tests/parser_tests.rs` | 10 | pass |
| `tests/pratt_tests.rs` | 11 | pass |
| `tests/reference_tests.rs` | 9 | pass |
| `tests/robustness_tests.rs` | 7 | pass |
| `tests/visitor_tests.rs` | 8 | pass |

No ignored, skipped, or failing tests. Doc-tests: 0.

## Dataset coverage (actual counts)

* Enron: 946,320 formulas; 943,069 parse; 3,251 errors consistent with the
  upstream failure lists (18 documented `#REF!A1` exceptions accepted by both
  implementations).
* Euses: 89,295 formulas; 89,173 parse; 122 errors consistent with upstream.
* Contributions: 1 formula; parses.

## Differential tests (actual results)

* Enron: token streams 0 differences; normalized AST/status 0 differences.
* Euses: token streams 0 differences; normalized AST/status 0 differences.
* R1C1 sample: tokens and AST 0 differences.
* Conversion samples: 0 differences.
* See `docs/diff-report.md`.

## Robustness

* Depth limit rejects 2,000 nested parentheses without crashing.
* 40,001-character flat formula parses.
* 5,000 deterministic random formula strings return Ok/Err without panics.
* Unicode/astral text and names parse.
* Extreme A1 coordinates: valid/invalid reference behavior verified.

## Benchmark

* Enron 725.2 ms / 946,320 = 0.766 µs/formula (release, macOS arm64).
* Euses 73.8 ms / 89,295 = 0.826 µs/formula.
* 3.818 µs/conversion (4,000 conversions).
* See `docs/performance-report.md`.
