# AST JSON data contract

Formal schemas:

* `docs/ast-json-schema.json` — one AST node (JSON Schema Draft 2020-12)
* `docs/ast-document-schema.json` — document envelope with formula/mode

Machine-readable version: `closedxml_parser::CONTRACT_VERSION` (`"1.0"`).

Version: `1.0` (field names and types below are stable; additive fields may be
introduced without breaking consumers).

The CLI and `closedxml_parser::ast_to_json` emit one JSON object per AST node.
All nodes have:

```json
{
  "type": "<node type>",
  "range": { "start": 0, "end": 3 },
  ...
}
```

`range` is a UTF-8 byte range in the original formula. It is diagnostic metadata
and does not affect semantic identity.

### UTF-8 versus UTF-16 positions

`range.start` / `range.end` are **UTF-8 byte offsets** because Rust strings are
UTF-8. C#, Excel and many other consumers use **UTF-16 code-unit offsets**. The
two are identical for ASCII formulas, but they differ for any non-BMP character
(for example `😀` is 4 bytes but 2 UTF-16 code units).

Use `closedxml_parser::PositionMapper` rather than assuming one coordinate
system:

```rust
let mapper = PositionMapper::new(formula);
assert_eq!(mapper.to_utf16(4), Some(2)); // after one astral char
assert_eq!(mapper.to_byte(2), Some(4));
mapper.position(4); // byte, utf16, line, column_utf16, column_bytes
```

The contract deliberately keeps one canonical range (UTF-8 bytes) and converts
at the boundary; it does not duplicate every range in both systems.

## Common primitives

### Scalar value

In array elements and value nodes, scalar values are represented by:

```json
{ "type": "number", "value": 1.5 }
{ "type": "logical", "value": true }
{ "type": "text", "value": "Hello" }
{ "type": "error", "value": "#N/A" }
{ "type": "blank", "value": null }
```

Errors are normalized to upper case where the upstream factory normalizes them.

### Axis and row/column

```json
{ "type": "relative", "value": 1 }
{ "type": "absolute", "value": 3 }
{ "type": "none", "value": 0 }
```

Row/column endpoint:

```json
{
  "style": "A1",
  "row": { "type": "relative", "value": 1 },
  "column": { "type": "absolute", "value": 3 }
}
```

`style` is `"A1"` or `"R1C1"`. Relative R1C1 values may be negative.

### Area

```json
{
  "style": "A1",
  "first": { ... row/column ... },
  "second": { ... row/column ... }
}
```

For a single-cell area, `first` and `second` are identical.

### Structured reference area

```json
{
  "flags": 2,
  "items": ["Data"]
}
```

Flags use the upstream bit values: Data=2, Headers=4, Totals=8, All=14,
This Row=16. `items` is a canonical list: `["All"]`, `["Data"]`,
`["Headers"]`, `["Totals"]`, `["This Row"]`, `["Headers","Data"]`,
`["Data","Totals"]`, or `[]`.

## Node types

| `type` | Fields |
| --- | --- |
| `value` | `valueType`, `value` |
| `array` | `rows`, `columns`, `elements` (array of scalar objects) |
| `reference` | `area` |
| `sheetReference` | `sheet`, `area` |
| `bangReference` | `area` |
| `reference3D` | `firstSheet`, `lastSheet`, `area` |
| `externalSheetReference` | `workbookIndex`, `sheet`, `area` |
| `externalReference3D` | `workbookIndex`, `firstSheet`, `lastSheet`, `area` |
| `function` | `sheet` (string or null), `name`, `arguments` (array of nodes) |
| `externalFunction` | `workbookIndex`, `sheet` (string or null), `name`, `arguments` |
| `cellFunction` | `cell` (row/column object), `arguments` |
| `structureReference` | `table` (string or null), `area`, `firstColumn`, `lastColumn` |
| `externalStructureReference` | `workbookIndex`, `table`, `area`, `firstColumn`, `lastColumn` |
| `name` | `name` |
| `sheetName` | `sheet`, `name` |
| `bangName` | `name` |
| `externalName` | `workbookIndex`, `name` |
| `externalSheetName` | `workbookIndex`, `sheet`, `name` |
| `binary` | `operator`, `left`, `right` |
| `unary` | `operator`, `operand` |

### Operators

Binary: `concat`, `add`, `subtract`, `multiply`, `divide`, `power`,
`greaterOrEqual`, `lessOrEqual`, `less`, `greater`, `notEqual`, `equal`,
`union`, `intersection`, `range`.

Unary: `plus`, `minus`, `percent`, `implicitIntersection`, `spill`.

## Example

Formula: `Sheet!$A$1:$B$2`

```json
{
  "type": "sheetReference",
  "range": { "start": 0, "end": 18 },
  "sheet": "Sheet",
  "area": {
    "style": "A1",
    "first": {
      "style": "A1",
      "row": { "type": "absolute", "value": 1 },
      "column": { "type": "absolute", "value": 1 }
    },
    "second": {
      "style": "A1",
      "row": { "type": "absolute", "value": 2 },
      "column": { "type": "absolute", "value": 2 }
    }
  }
}
```

## Consumer guidance

* Treat `type` as a discriminated tag.
* Unknown additive fields should be ignored.
* `range` is not semantic; consumers must not use it as an identity.
* `sheet`/`table`/column fields may be `null`.
* The contract intentionally does not contain TSIR/business semantics; consumers
  derive dependencies and workbook logic themselves.

## Deserialization and round-trip guarantees

`closedxml_parser::json_to_ast(value)` validates and reconstructs an AST node.
It rejects unknown node types, missing fields, inconsistent array dimensions,
reversed ranges, and invalid axis/area combinations with `ErrorCode::JsonError`.
Empty function argument lists are serialized as `[]`, never `null`.
The deserializer is iterative and has an explicit depth limit
(`json_to_ast_with_limit`), so deeply nested programmatic `JsonValue` input
cannot exhaust the stack.

`ast_document_json(node, formula, style)` emits a versioned envelope:

```json
{
  "contractVersion": "1.0",
  "formula": "SUM(A1:B2)",
  "mode": "A1",
  "ast": { ... }
}
```

`document_to_ast(document)` requires `contractVersion`, `formula`, `mode` and
`ast`; it checks the version and mode, rejects an empty formula, validates that
every AST range is within the formula and on a UTF-8 character boundary, then
deserializes the AST. Round-trip tests cover all node types, including R1C1.

## Error diagnostics

Errors returned by parsing/conversion carry a stable `code` plus an optional
UTF-8 byte `position` and a human-readable message. Codes are stable contract
surface; messages are diagnostic and may be refined. CLI JSON error objects
include `code`, `position`, and `error`.

Stable codes: `parse_error`, `empty_formula`, `input_too_long`,
`token_limit_exceeded`, `lexical_error`, `unexpected_token`, `trailing_input`,
`invalid_reference`, `reference_out_of_range`, `empty_sheet_name`,
`invalid_array`, `nesting_too_deep`, `json_error`, `conversion_error`,
`invalid_number`.

## Reference extraction

`closedxml_parser::extract_references(&ast)` returns literal reference
occurrences with a classification:

* `Static` — fixed A1/A1 absolute/R1C1 absolute area.
* `Contextual` — relative R1C1 or structured/table/#This Row references that
  require an anchor or table context.
* `Dynamic` — defined names and references nested under `INDIRECT`/`OFFSET`.

It reports ranges, sheet/workbook/table fields and flags (`isExternal`, `is3D`)
without performing dependency solving.

## Compatibility rules

* Additive fields (including future `utf16Range` annotations) may be introduced
  in a minor contract revision; consumers must ignore unknown fields.
* The documented field types above will not change incompatibly within `1.x`.
* Field order is not part of the contract.
* Deep ASTs should be consumed with the iterative serializer (`ast_to_json` is
  iterative; CLI output uses it); avoid unbounded recursive consumers.
