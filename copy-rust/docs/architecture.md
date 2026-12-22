# Rust architecture

## Overview

The port keeps the upstream two-stage design:

```
formula text
   │
   ▼
Rolex DFA lexer (A1 / R1C1 table)
   │  Vec<Token> (symbol id, byte start, byte length)
   ▼
recursive-descent parser
   │  AstFactory calls
   ▼
typed AST (AstNode) or transformed formula text (TransformedSymbol)
```

The final library has no .NET, ANTLR, JSON, or benchmarking dependencies.

## Modules

| Module | Upstream counterpart | Purpose |
| --- | --- | --- |
| `dfa` | `Rolex/DfaEntry.cs`, `DfaTransitionEntry.cs`, `Rolex*.Dfa.cs` | Flat DFA tables and transition lookup |
| `lexer` | `Rolex/RolexLexer.cs` | Tokenization, EOF/error handling |
| `token` | `Token.cs`, ANTLR token ids | Symbol ids, token struct, symbol names |
| `token_parser` | `TokenParser.cs`, `ReferenceParser.cs` | Sheet prefixes, table references, A1/R1C1 payload parsing, public reference parser |
| `parser` | `FormulaParser.cs` | Grammar, precedence, ref backtracking, argument lists, constants |
| `factory` | `IAstFactory.cs`, `AstFactory.cs` | Generic factory trait and typed AST factory |
| `ast` | `ClosedXML.Parser.Ast/*` | AST nodes, display strings, structural equality |
| `reference` | `RowCol.cs`, `ReferenceArea.cs`, `StructuredReferenceArea.cs`, `ReferenceAxisType.cs`, `ReferenceStyle.cs` | Coordinates and display/conversion |
| `name_utils` | `NameUtils.cs` | Excel sheet-name quotation masks and validation |
| `visitor` | `CopyVisitor.cs`, `RefModVisitor.cs`, `TransformedSymbol.cs`, `ModContext.cs` | Formula rebuilding and reference modification hooks |
| `converter` | `FormulaConverter.cs` | A1 <-> R1C1 and generic modification |
| `json` | `ClosedXML.Parser.Function/AstNodeConverter.cs` (contract equivalent) | Self-contained JSON encoder/decoder and AST JSON |
| `contract` | Azure `AstNodeConverter` (public capability equivalent) | Versioned AST document envelope, validated JSON deserialization, round-trip |
| `position` | none (Rust representation boundary) | UTF-8 byte ↔ UTF-16, line/column mapping |
| `references` | none (generic library capability) | Static/contextual/dynamic reference extraction |
| `pratt` | `Pratt/*` | Upstream alternative Pratt parser and lexer, retained for test parity |
| `error` | upstream exception messages | Stable error codes + diagnostic messages/positions |
| `cli` | `ClosedXML.Parser.Function`, upstream visualizer API | Standalone CLI |

## Generic factory

The upstream generic type parameters

```csharp
FormulaParser<TScalarValue, TNode, TContext>
IAstFactory<TScalarValue, TNode, TContext>
```

become a Rust trait with associated types:

```rust
pub trait AstFactory {
    type Scalar;
    type Node;
    type Context;
    ...
}
```

The parser is generic over `F: AstFactory`, so the same recursive descent code
can produce:

* `ScalarValue` + `AstNode` (`AstFactoryImpl`),
* `TransformedSymbol` for `CopyVisitor` / `RefModVisitor`.

## AST

`AstNode` stores a semantic `NodeKind` plus a `SymbolRange`. Ranges are
diagnostic metadata; `PartialEq` compares semantic fields only, matching the
upstream AST records which do not store ranges. `Clone` and `PartialEq` are
iterative so deep left-associative trees do not exhaust the stack.

`Nested` is intentionally omitted from the typed AST, like upstream `F.Nested`.
Parenthesised reference expressions still affect precedence and the converted
text because the factory receives the relevant ranges.

## Visitors

`RefModVisitor` is a generic hook-based factory, not an inheritance hierarchy:

```rust
pub trait RefModHooks {
    fn modify_sheet(...) -> Option<String>;
    fn modify_table(...) -> Option<String>;
    fn modify_function(...) -> String;
    fn modify_ref(...) -> Option<ReferenceArea>;
    fn modify_cell_function(...) -> Option<RowCol>;
}
```

`None` maps to the upstream `null`, which becomes `#REF!` (or `!#REF!` for bang
references). `FormulaConverter` implements these hooks for A1/R1C1 conversion.
CLI/argument validation is separate from formula grammar and rejects invalid
options with exit status 2.

## Safety and resource limits

* `ParseOptions.max_depth` defaults to 128 internal recursion entries.
* `ParseOptions.max_input_len` is optional and defaults to unlimited.
* `ParseOptions.max_tokens` and `max_array_cells` are optional limits; typed
  errors (`token_limit_exceeded`, `invalid_array`) are returned.
* `ParseOptions::excel_safe()` provides an Excel-aligned conservative profile.
* `AstNode::drop`, `AstNode::clone`, `AstNode::PartialEq`, AST JSON conversion,
  JSON encoding, `JsonValue` drop and `json_to_ast` are iterative.
* `json_to_ast_with_limit` bounds AST JSON depth and returns `nesting_too_deep`.
* AST JSON conversion, JSON encoding and `JsonValue` release are iterative;
  JSON parsing has a configurable nesting limit.
* `document_to_ast` validates version, formula, mode and AST ranges against the
  original formula.
* The lexer returns an error token plus EOF semantics exactly like upstream;
  parser errors are `ParseError` with position where available.

## Differences from upstream internals

* Source positions are UTF-8 byte offsets instead of UTF-16 code-unit indexes.
  This is a Rust representation choice; semantic slicing is preserved.
* Lone surrogate handling is unreachable because Rust `str` is valid UTF-8.
* `AstNode` is a typed enum/struct with a stable JSON contract, not a C#
  record hierarchy.
* `ReferenceArea` / `RowCol` constructors return `Result` where upstream throws.
* `should_quote("")` returns `true` instead of throwing `ArgumentException`; the
  parser never passes an empty name.
