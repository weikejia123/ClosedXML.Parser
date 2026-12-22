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
* `cargo test --offline`: all 102 integration tests passed on macOS arm64 and
  Linux x86_64:
  * dataset tests: 3
  * JSON tests: 6
  * lexer tests: 10
  * reference tests: 9
  * parser tests: 10
  * pratt tests: 11
  * robustness tests: 7
  * contract tests: 11
  * reference extraction tests: 8
  * safety tests: 10
  * visitor tests: 8
  * CLI tests: 9
  * converter tests: 8
  (The exact per-file output is in the run log; totals are 102.)
* CLI smoke test: `SUM` (display of the function node).
* `--version`: `closedxml-formula 1.0.0`.

No parent-directory files were needed. The fixture tests use
`CARGO_MANIFEST_DIR`, so they remain valid in the copied directory.

## Notes

* `Cargo.lock` is included; no registry access is needed (no third-party crates).
* Linux x86_64 was verified with Docker `rust:1.98-slim` and
  `--platform linux/amd64`; the packaged binary is an ELF x86-64 PIE and was
  executed successfully in the container.
* Source package: `dist/closedxml-parser-1.0.0-src.tar.gz`; runtime package:
  `dist/closedxml-parser-1.0.0-linux-x86_64.tar.gz`; both have SHA-256 sums in
  `dist/SHA256SUMS`.
* Current SHA-256:
  `7a84eb0c60e46fed0d17ca7febb68a98198aa9fa46a288078af0cba43f7d4721`
  (source) and
  `60527c935c1dd58e74ab473324c3c40f96fe2b9471c29c62985515f0109024ac`
  (Linux runtime).
* `tools/csharp-reference/` needs the upstream Fork sources and .NET, but it is
  not part of `cargo build`/`cargo test` and is not needed by the final product.
* `data/upstream/` is provenance/generation input; the Rust build does not read
  it at runtime. Tests read only `fixtures/`.
