# Upstream provenance and asset tracking

## Upstream project

* Repository: https://github.com/ClosedXML/ClosedXML.Parser
* License: MIT
* Copyright: Copyright (c) 2023, Jan Havlíček
* Port baseline: `fa7daca41c21e6f7916c8b345f25f37b85fa73c7`
  (`Deduplicate code`)
* Fork HEAD at port start: `3a3044a` (`docs: 加入 ClosedXML.Parser fork 说明 (README-WAKE.md)`)

The fork contains the original C# project. The Rust port lives in
`copy-rust/` and does not modify the C# sources.

## Copied reference assets (`data/upstream/`)

| Asset | Upstream path | Use |
| --- | --- | --- |
| `rolex/RolexA1Dfa.cs` | `src/ClosedXML.Parser/Rolex/RolexA1Dfa.cs` | Source for A1 DFA table |
| `rolex/RolexR1C1Dfa.cs` | `src/ClosedXML.Parser/Rolex/RolexR1C1Dfa.cs` | Source for R1C1 DFA table |
| `rolex/LexerA1.rl` | `src/ClosedXML.Parser/Rolex/LexerA1.rl` | Rolex grammar reference |
| `rolex/LexerR1C1.rl` | `src/ClosedXML.Parser/Rolex/LexerR1C1.rl` | Rolex grammar reference |
| `csharp/NameUtils.cs` | `src/ClosedXML.Parser/NameUtils.cs` | Validation of quotation masks |
| `antlr/FormulaLexer.g4` | `src/ClosedXML.ANTLR/FormulaLexer.g4` | Grammar source of truth |
| `antlr/FormulaParser.g4` | `src/ClosedXML.ANTLR/FormulaParser.g4` | Grammar source of truth |
| `antlr/FormulaLexer.tokens` | `src/ClosedXML.ANTLR/FormulaLexer.tokens` | Token ids |
| `ident/ident-sheet-first.txt` | repository root | Sheet-name quotation observations |
| `ident/ident-sheet-next.txt` | repository root | Sheet-name quotation observations |
| `LICENSE.txt` | repository root | Upstream MIT license |

## Generated assets

`tools/build_generated.py` deterministically produces:

* `src/dfa/table_a1.rs`: A1 DFA (364 states, 1273 transitions, 6782 packed ranges)
* `src/dfa/table_r1c1.rs`: R1C1 DFA (465 states, 1417 transitions, 6328 packed ranges)
* `src/name_quotes.rs`: 2048 × `u32` masks for first and subsequent characters
* `data/generated-manifest.json`: counts, SHA-256 hashes, set-bit totals

The script parses both upstream C# entry forms:

```csharp
new DfaEntry(new DfaTransitionEntry[] { ... }, accept)
new DfaEntry(new DfaTransitionEntry[0], accept)   // empty-terminal state
```

It validates the generated quotation masks bit-for-bit against the masks
embedded in upstream `NameUtils.cs`.

Source SHA-256 values (from `data/generated-manifest.json`):

```
RolexA1Dfa.cs          5423f5c13712c97887c64c6786f623a52ab3e6d561aa603048e8488efc76c18d
RolexR1C1Dfa.cs        c9caabcc207383235114878aef6a2600c274e409b6646541e2b512454b3325dd
ident-sheet-first.txt  714853bcf7a2484434923dd30c0e408aa659d133747e399ea1f012003a4907cd
ident-sheet-next.txt   9cf2dbedf5b0357b27565b3349375e1c6254f0792eefab211a9886ef95534a43
NameUtils.cs           e568e10e5ce1a7c83ec2c1deb2406c042a41e3c24988c3230b2570e90db32d18
```

## Fixtures

`tools/convert_dataset.py` converts upstream CSV test data into plain-text
fixtures under `fixtures/formulas/`:

* Enron: 946319 formulas, 3154 invalid-external-reference formulas, 40 known-fail formulas
* Euses: 89295 formulas, 120 invalid-external-reference formulas
* Contributions: 1 formula

`DataSets.ReadCsv` in upstream uses no header row; the conversion preserves the
formula text and removes CSV quoting.

## Upstream changes and synchronization

For a future upstream commit:

1. `git diff <baseline>..<new> -- src/ClosedXML.Parser src/ClosedXML.ANTLR`
2. Re-run `python3 tools/build_generated.py` after refreshing `data/upstream/`.
3. Re-run `cargo test`; the dataset tests will show parser/grammar differences.
4. Compare the generated manifest counts/hashes; update this document and
   `docs/mapping.md`.
5. Add new tests for newly added grammar features; do not silently accept
   upstream changes without review.

No auto-merge of upstream code is implemented; synchronization is deliberate.
