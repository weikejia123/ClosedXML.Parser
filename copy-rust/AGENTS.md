# Agent working rules for this project

## Scope and boundaries

* `copy-rust/` is the only writable project area.
* The sibling original C# project (`../src/`, `../LICENSE.txt`, root grammar/data
  files) is read-only. Never modify, delete, move or reformat it.
* Do not update the upstream project automatically or commit to the upstream
  remote. The baseline is recorded in `docs/upstream.md`.
* .NET may be used during development only (reference adapter/tests); the final
  Rust product must build, test and run without .NET or C#.

## Required workflow

1. Before changing code, read `STATE.md` and the relevant docs.
2. Keep work inside `copy-rust/`; use `tools/` for upstream asset conversion or
   reference comparison.
3. After code changes: `cargo test`, `cargo build --release`, and for parser
   changes `cargo bench --bench parse`. Run dataset tests too.
4. Update `STATE.md` (status, verified facts, next steps) and the relevant
   document when a feature, test, or known issue changes.
5. Before commit: review `git status`/diff; ensure no original C# files or
   build artifacts are staged. Never commit `target/`, caches, or temporary
   files.
6. Commit/push only when authorized. Push to the fork remote, never upstream.

## Quality rules

* Do not drop upstream capabilities to make porting easier.
* Do not mark unverified capabilities as implemented.
* Do not relax assertions, delete tests, or hide failures. Document upstream
  defects separately from Rust regressions.
* Expected values in tests must come from upstream tests, grammar rules, or
  manually constructed expectations, never from the parser under test.
* Preserve upstream license/copyright; generated assets need provenance and
  regeneration tools.
* Prefer automated conversion over manual transcription for large tables.

## Continuation

* Read `STATE.md` section 4 for the next priority.
* The C# adapter is development-only: `tools/csharp-reference/` compiled via
  Docker (`mcr.microsoft.com/dotnet/sdk:8.0`).
* The Rust comparison dump is `examples/reference_dump.rs`.
* Differential report target: `docs/diff-report.md`.

## Documentation obligations

Every session should leave enough information for another agent to continue:
* what was actually implemented,
* what was actually verified (commands/results),
* remaining work and blockers,
* current git/commit state.
