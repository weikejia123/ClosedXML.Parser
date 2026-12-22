# AST JSON data contract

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
