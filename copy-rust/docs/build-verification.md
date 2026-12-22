# Standalone build verification

Requirement: `copy-rust/` must build, test and run after being copied to another
directory, without the parent C# project or .NET.

## Verified procedure

```bash
rm -rf /tmp/closedxml-parser-standalone
mkdir -p /tmp/closedxml-parser-standalone
cd copy-rust
tar --exclude=target --exclude=.git -cf - . | tar -xf - -C /tmp/closedxml-parser-standalone
cd /tmp/closedxml-parser-standalone
cargo build --release --offline
cargo test --offline
./target/release/closedxml-formula parse 'SUM(A1:B2, TRUE)'
./target/release/closedxml-formula --version
```

## Actual results (2026-12-22)

* `cargo build --release --offline`: succeeded from a clean source copy with no
  `target/` directory.
* `cargo test --offline`: all 77 integration tests passed:
  * dataset tests: 3
  * JSON tests: 6
  * lexer tests: 10
  * reference tests: 9
  * parser tests: 10
  * pratt tests: 11
  * robustness tests: 7
  * visitor tests: 8
  * CLI tests: 5
  * converter tests: 8
  (The exact per-file output is in the run log; totals are 77.)
* CLI smoke test: `SUM` (display of the function node).
* `--version`: `closedxml-formula 0.1.0`.

No parent-directory files were needed. The fixture tests use
`CARGO_MANIFEST_DIR`, so they remain valid in the copied directory.

## Notes

* `Cargo.lock` is included; no registry access is needed (no third-party crates).
* `tools/csharp-reference/` needs the upstream Fork sources and .NET, but it is
  not part of `cargo build`/`cargo test` and is not needed by the final product.
* `data/upstream/` is provenance/generation input; the Rust build does not read
  it at runtime. Tests read only `fixtures/`.
