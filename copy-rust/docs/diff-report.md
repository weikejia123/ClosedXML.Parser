# Reference comparison report (upstream C# vs Rust)

Date: 2026-12-22 (phase-3 rerun: token/parse/semantic)
Baseline: `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`
Toolchain: Docker `mcr.microsoft.com/dotnet/sdk:8.0`, Rust 1.98.0.

## Method

Development-only adapters:

* C#: `tools/csharp-reference/` compiles the upstream `ClosedXML.Parser` and
  `ClosedXML.Parser.Ast` sources from the Fork repository and emits JSONL.
* Rust: `examples/reference_dump.rs` emits the same JSONL shape.

Comparison driver: `tools/reference_compare.py`.

The normalized AST tree is `Type[display]{children...}`. C# `ValueNode` types
(`Number`, `Logical`, `Text`, `Error`, `Blank`) are normalized to the Rust
`value` tag. Error messages are not compared textually; success/failure status
and successful AST trees are compared.

Commands:

```bash
docker run --rm -v <repo>:/work -w <repo>/copy-rust/tools/csharp-reference \
  mcr.microsoft.com/dotnet/sdk:8.0 dotnet build -c Release

python3 tools/reference_compare.py fixtures/formulas/enron-formulas.txt --tokens --parse
python3 tools/reference_compare.py fixtures/formulas/euses-formulas.txt --tokens --parse
python3 tools/reference_compare.py fixtures/formulas/enron-formulas.txt --semantic
python3 tools/reference_compare.py fixtures/formulas/euses-formulas.txt --semantic
python3 tools/reference_compare.py fixtures/formulas/contributions-formulas.txt --tokens --parse --convert
python3 tools/reference_compare.py fixtures/r1c1_samples.txt --tokens --parse --mode r1c1
python3 tools/reference_compare.py fixtures/formulas/euses-formulas.txt --convert
python3 tools/reference_compare.py fixtures/r1c1_samples.txt --convert --mode r1c1
```

## Results

| Corpus / check | C# rows | Rust rows | Differences |
| --- | ---: | ---: | ---: |
| Enron tokens | 946320 | 946320 | 0 |
| Enron parse + normalized AST | 946320 | 946320 | 0 |
| Enron semantic AST fields | 946320 | 946320 | 0 |
| Euses tokens | 89295 | 89295 | 0 |
| Euses parse + normalized AST | 89295 | 89295 | 0 |
| Euses semantic AST fields | 89295 | 89295 | 0 |
| Contributions tokens | 1 | 1 | 0 |
| Contributions parse + AST | 1 | 1 | 0 |
| Contributions semantic AST fields | 1 | 1 | 0 |
| Contributions A1/R1C1 conversion | 2 | 2 | 0 |
| R1C1 sample tokens | 11 | 11 | 0 |
| R1C1 sample parse + AST | 11 | 11 | 0 |
| R1C1 sample semantic AST fields | 11 | 11 | 0 |
| R1C1 sample conversion (A1/R1C1 directions) | 22 | 22 | 0 |
| Euses conversion sample (400 conversions) | 400 | 400 | 0 |
| Curated edge-case tokens | 58 | 58 | 0 |
| Curated edge-case parse/AST | 58 | 58 | 0 |
| Curated edge-case semantic AST fields | 58 | 58 | 0 |
| Curated edge-case conversion | 116 | 116 | 0 |

The Rust port matches the upstream implementation for every tested token stream,
parse status, successful AST structure/display, and conversion result.

## Notes and limitations

* Phase 3 reran the C# adapter against Enron/Euses/Contributions, R1C1 samples,
  curated samples and conversion samples. All token, parse-status, semantic AST
  and conversion comparisons returned 0 differences.
* The new semantic mode compares node type/display, scalar values, array
  dimensions/elements, row/column axes and styles, sheet/workbook/3D fields,
  structured reference flags, cell-function coordinates, and binary/unary
  operators. It is a stronger check than the earlier display-tree comparison.
* The C# adapter is development-only; it is not linked into the Rust library or
  CLI.
* The `!#REF!` conversion status now matches upstream: upstream throws on an empty sheet name; Rust returns an error via a deferred `RefModVisitor` error.
* Positions/lengths are compared for ASCII formulas. C# uses UTF-16 code units;
  Rust uses UTF-8 bytes, so astral-character positions naturally differ. Symbols
  are still compared.
* The upstream `known-fails` list contains 18 unique `#REF!A1`-style formulas
  that the upstream RDS accepts (confirmed by the C# adapter returning `ok`).
  This is an upstream test/implementation inconsistency, documented in
  `docs/known-issues.md`. The Rust port follows the implementation.
* Conversion samples use anchor `(row=10, col=5)` for the first 200 formulas of
  the chosen fixtures; this is representative, while the full converter test
  suite in `tests/converter_tests.rs` covers the upstream cases explicitly.
