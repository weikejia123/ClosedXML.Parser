# Release 1.0.0

Date: 2026-12-22 (Asia/Shanghai)
Crate version: `1.0.0`
Release tag: `v1.0.0`

## Why `v1.0.0` rather than `1.0.0`

The upstream C# repository already owns the tag `1.0.0` (and several other
release tags). The Rust port must not overwrite or reinterpret upstream tags.
It therefore uses the distinct tag `v1.0.0` for its own release.

## Scope of this release

This is the first functional-complete release of the Rust port:

* Rolex DFA lexer for A1 and R1C1.
* Recursive-descent parser with the upstream grammar, precedence, backtracking,
  constants, arrays, function calls, references and structured references.
* Full AST node set, display strings and typed factory.
* Reference models, `ReferenceParser`, `NameUtils`, visitors and A1/R1C1
  converters.
* Pratt alternative parser retained as an independent subset cross-check.
* Standalone CLI: parse, batch JSONL/JSON, convert, references, document mode.
* Versioned AST JSON contract `1.0` with schema, validated deserialization and
  round-trip tests.
* UTF-8/UTF-16 position mapping, stable error codes and generic reference
  extraction.
* Configurable resource limits and iterative deep-tree serialization/drop.

## Deliberately not copied

* ANTLR C# runtime and generated parser (reference asset only).
* Azure Functions endpoint byte format (replaced by the stable CLI/JSON contract).
* Web visualizer, .NET solution/signing/build configuration.

These are not runtime features of the formula parser library.

## Verification

* 102 integration tests pass on macOS arm64 and Linux x86_64.
* Linux x86_64 build/test/run verified with Docker `rust:1.98-slim`,
  `--platform linux/amd64`.
* Packaged Linux binary is ELF 64-bit x86-64 PIE.
* Offline source package builds and tests from a clean extraction.
* Deep 40,001-character formula JSON output no longer aborts the CLI.

## Artifacts

```text
dist/closedxml-parser-1.0.0-src.tar.gz
dist/closedxml-parser-1.0.0-linux-x86_64.tar.gz
dist/SHA256SUMS
```

SHA-256 of the generated artifacts:

```text
7a84eb0c60e46fed0d17ca7febb68a98198aa9fa46a288078af0cba43f7d4721  closedxml-parser-1.0.0-src.tar.gz
60527c935c1dd58e74ab473324c3c40f96fe2b9471c29c62985515f0109024ac  closedxml-parser-1.0.0-linux-x86_64.tar.gz
```

The `dist/` directory is intentionally not committed; packages are produced by
`tools/package.sh`.

## Known boundaries

* `AstNode::clone` / `PartialEq` remain recursive for very deep trees.
* AST JSON parsing has a default nesting-depth limit (512); deeper ASTs need a
  documented raised limit or iterative deserialization.
* Prior 1.03M-formula differential results are preserved evidence, not a fresh
  rerun in this release.
* Upstream behavioural quirks are preserved and documented in
  `docs/known-issues.md`.
