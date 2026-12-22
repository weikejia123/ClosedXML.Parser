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
* Verified: Linux x86_64 under `rust:1.98-slim` (`--platform linux/amd64`),
  complete build/test and packaged binary smoke test.
* Verified: macOS arm64 (development environment), 118 tests in the current
  phase (102 in the prior release phase).
* Windows should work with the standard Cargo toolchain; no OS-specific code.
* The CLI is a single native executable; it does not require Rust or .NET at
  runtime once built.

Current phase scope: local macOS arm64 build/test only. Linux packaging and
cross-compilation are deliberately deferred to the real target environment;
Windows is not required.

## Quality and packaging scripts

```bash
tools/quality.sh        # fmt check + tests + release build
tools/verify_linux.sh   # Docker Linux x86_64 build, tests and smoke commands
tools/package.sh        # deterministic source and Linux x86_64 runtime packages
tools/package_source.sh # deterministic source package only (no platform build)
tools/check_assets.sh   # regenerate DFA/masks and verify reproducibility
```

`tools/package.sh` writes versioned packages such as
`dist/closedxml-parser-1.0.1-src.tar.gz` and
`dist/closedxml-parser-1.0.1-linux-x86_64.tar.gz`, plus `dist/SHA256SUMS`.
`dist/` is intentionally not committed.

## New CLI resource flags

```bash
closedxml-formula parse --formula 'SUM(A1:B2)' --safe
closedxml-formula parse --formula 'SUM(A1:B2)' --max-input-len 8192 --max-tokens 4096
closedxml-formula parse --formula 'SUM(A1:B2)' --max-depth 64 --max-array-cells 8192
```

`--safe` uses `ParseOptions::excel_safe()` (8192 bytes, 64 nesting levels,
16384 tokens, 8192 array cells). The library defaults remain permissive for
backward-compatible parsing of existing formulas; callers serving untrusted
input should use explicit limits.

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
