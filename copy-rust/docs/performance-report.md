# Performance report

All values below are measured with the repository's benchmark
(`cargo bench --bench parse`), not estimated or fabricated.

## Environment

* macOS arm64 development machine
* Rust 1.98.0, release profile (`opt-level=3`, thin LTO, codegen-units=1)
* Input corpus: upstream Enron/Euses/Contributions formula fixtures

## Measured results

| Measurement | Result |
| --- | ---: |
| Enron: 946,320 formulas (avg 20.7 chars) | 707.8 ms total, **0.748 µs/formula** |
| Enron: ok / error | 943,069 / 3,251 |
| Euses: 89,295 formulas (avg 23.3 chars) | 72.9 ms total, **0.816 µs/formula** |
| Euses: ok / error | 89,173 / 122 |
| Contributions: 1 formula (112 chars) | 6.3 µs for one parse (single-sample) |
| A1↔R1C1 conversion (4,000 operations in 1,000 iterations) | 3.961 ms, **3.961 µs/conversion** |
| 40,001-character flat formula (20,000 additions) | 1.946 ms |

## Interpretation

* The parser's measured throughput is comfortably below the upstream README's
  reported `1.942 µs/formula` on its own machine; hardware/toolchain differ, so
  this is not a cross-machine benchmark comparison.
* The long flat formula demonstrates iterative binary parsing and iterative AST
  drop; it does not overflow the stack.
* Memory probe (`cargo bench --bench memory`, allocator high-water mark, not RSS):
  baseline after reading the Enron corpus = 44,766,063 bytes; peak during parsing
  = 65,310,922 bytes; a 40,001-character flat formula adds ~3,840,000 bytes at
  its peak and returns to baseline after drop. This is allocator-level, not
  process RSS.

## Reproduce

```bash
cd copy-rust
cargo bench --bench parse
```

Results vary by machine and load. Re-run before publishing any performance claim.
