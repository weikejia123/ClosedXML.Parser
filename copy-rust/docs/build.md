# Build, test and deployment

## Requirements

* Rust 1.70+ (edition 2021)
* Cargo
* No .NET, C#, ANTLR, JSON or Python dependency for normal build/test/run
* Python 3 is only needed to regenerate upstream-derived tables

## Standard commands

From `copy-rust/`:

```bash
cargo build --release
cargo test
cargo bench --bench parse
cargo bench --bench memory
```

Artifacts:

* library: `target/release/libclosedxml_parser.rlib`
* CLI: `target/release/closedxml-formula`

## Helper scripts

```bash
tools/build.sh          # build + test
tools/test.sh           # full test suite
tools/run_bench.sh      # performance benchmark
tools/build_generated.py  # regenerate DFA tables and quotation masks
tools/convert_dataset.py  # regenerate formula fixtures (needs upstream CSVs)
```

## Offline build

The crate has no third-party dependencies, so no network is required:

```bash
cargo build --release --offline
cargo test --offline
```

`Cargo.lock` is checked in. On a machine with only Rust installed, the build
and CLI work offline.

## Cross-platform

* Primary target: Linux x86_64
* Also verified on macOS arm64 (this development environment)
* Windows should work with the standard Cargo toolchain; no OS-specific code
* The CLI is a single native executable; it does not require Rust or .NET at
  runtime once built

## Standalone copy verification

`copy-rust/` is self-contained. To verify:

```bash
rm -rf /tmp/closedxml-parser-standalone
cp -R copy-rust /tmp/closedxml-parser-standalone
cd /tmp/closedxml-parser-standalone
cargo build --release --offline
cargo test --offline
./target/release/closedxml-formula parse 'SUM(A1:B2)'
./target/release/closedxml-formula --version
```

The test suite reads fixtures through `CARGO_MANIFEST_DIR`, so it remains valid
after copying.

## Regenerating upstream assets

Only when the upstream baseline is intentionally updated:

```bash
# refresh data/upstream/ from the new upstream commit
python3 tools/build_generated.py
cargo test
```

Do not commit regenerated tables without reviewing the manifest changes.
