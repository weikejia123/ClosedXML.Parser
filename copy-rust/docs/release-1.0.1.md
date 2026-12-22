# Release 1.0.1

Date: 2026-12-22 (Asia/Shanghai)
Crate version: `1.0.1`
Release tag: `v1.0.1`

This is a hardening release over `1.0.0`; it does not expand the product scope.

## Changes

* AST `clone` and `PartialEq` are iterative; a 20,000-node regression passes.
* AST JSON deserialization is iterative and enforces an explicit depth limit;
  deep programmatic input returns `nesting_too_deep` instead of stack overflow.
* AST Document contract now requires `contractVersion`, `formula`, `mode`, `ast`
  and validates every AST range against the formula and UTF-8 boundaries.
* Added `docs/ast-document-schema.json`.
* Reference extraction now exposes 3D `first_sheet`/`last_sheet`, cell-function
  `cell`, `ReferenceRole` (`Direct`, `DynamicArgument`, `DynamicTarget`) and
  `dynamic_parent`, separating dynamic arguments from dynamic targets.
* CLI argument parsing is strict: unknown/missing/invalid arguments exit 2
  instead of being silently ignored.
* `excel_safe()` is documented as a resource-safety policy, not an Excel
  legality oracle.
* Generated DFA tables and quotation masks are reproducible with
  `tools/build_generated.py --check` and `tools/check_assets.sh`.

## Verification

* 118 integration tests pass on macOS arm64.
* C#↔Rust differential rerun:
  * Enron 946,320: tokens 0 diff, parse 0 diff, semantic AST 0 diff.
  * Euses 89,295: tokens 0 diff, parse 0 diff, semantic AST 0 diff.
  * Contributions, R1C1 samples, curated samples, and conversions: 0 diff.
* Deep 40,001-character formula JSON, 20,000-node clone/equality, deep
  `JsonValue` drop and deep AST JSON deserialization all verified without stack
  overflow.

## Artifacts

This phase produces a source package for independent audit:

```text
dist/closedxml-parser-1.0.1-src.tar.gz
dist/SHA256SUMS
```

Linux runtime packaging is intentionally deferred to the target environment in
this phase.
