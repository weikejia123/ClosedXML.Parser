// Development-only reference adapter around the upstream C# ClosedXML.Parser.
//
// It reads JSONL formulas from stdin (an object with a "formula" field, or a
// raw formula), and emits JSONL with tokens, parse status, normalized AST tree
// and optional conversion result.
//
// The adapter compiles the upstream sources from the Fork repository and is not
// part of the Rust crate's runtime or build.


using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.Json;
using ClosedXML.Parser;
using ClosedXML.Parser.Rolex;

namespace JetBrains.Annotations
{
    public sealed class PublicAPI : System.Attribute { }
}


internal static class Program
{
    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        MaxDepth = 8192
    };

    private static int Main(string[] args)
    {
        var mode = "parse";
        var a1 = true;
        var convertTo = "";
        var compact = true;
        var row = 1;
        var col = 1;

        for (var i = 0; i < args.Length; ++i)
        {
            switch (args[i])
            {
                case "--tokens":
                    mode = "tokens";
                    break;
                case "--semantic":
                    mode = "semantic";
                    break;
                case "--full":
                    compact = false;
                    break;
                case "--convert":
                    mode = "convert";
                    if (i + 1 < args.Length)
                        convertTo = args[++i];
                    break;
                case "--mode":
                    if (i + 1 < args.Length)
                        a1 = args[++i].Equals("a1", StringComparison.OrdinalIgnoreCase);
                    break;
                case "--row":
                    if (i + 1 < args.Length)
                        row = int.Parse(args[++i]);
                    break;
                case "--col":
                    if (i + 1 < args.Length)
                        col = int.Parse(args[++i]);
                    break;
            }
        }

        var style = a1 ? ReferenceStyle.A1 : ReferenceStyle.R1C1;

        string? line;
        while ((line = Console.ReadLine()) != null)
        {
            if (line.Trim().Length == 0)
                continue;

            string formula = line.Trim();
            if (formula.StartsWith("{", StringComparison.Ordinal))
            {
                try
                {
                    using var doc = JsonDocument.Parse(formula);
                    formula = doc.RootElement.GetProperty("formula").GetString() ?? formula;
                }
                catch
                {
                    // fall through: treat the line as a raw formula
                }
            }

            var result = new Dictionary<string, object>();
            result["formula"] = formula;
            result["mode"] = a1 ? "a1" : "r1c1";

            if (mode == "tokens")
            {
                var tokens = a1
                    ? RolexLexer.GetTokensA1(formula.AsSpan())
                    : RolexLexer.GetTokensR1C1(formula.AsSpan());
                result["tokens"] = tokens.Select(t => new
                {
                    symbol = t.SymbolId,
                    start = t.StartIndex,
                    length = t.Length
                }).ToArray();
            }
            else if (mode == "convert")
            {
                try
                {
                    result["result"] = convertTo == "to-a1"
                        ? FormulaConverter.ToA1(formula, row, col)
                        : FormulaConverter.ToR1C1(formula, row, col);
                    result["ok"] = true;
                }
                catch (Exception e)
                {
                    result["ok"] = false;
                    result["error"] = e.Message;
                }
            }
            else
            {
                try
                {
                    var node = a1
                        ? FormulaParser<ScalarValue, AstNode, Ctx>.CellFormulaA1(formula, new Ctx(), new F())
                        : FormulaParser<ScalarValue, AstNode, Ctx>.CellFormulaR1C1(formula, new Ctx(), new F());
                    result["ok"] = true;
                    result["display"] = node.GetDisplayString(style);
                    result["tree"] = NodeCompact(node, style);
                    if (mode == "semantic")
                        result["semantic"] = NodeSemantic(node, style);
                    if (compact == false)
                        result["ast"] = NodeJson(node, style);
                }
                catch (Exception e)
                {
                    result["ok"] = false;
                    result["error"] = e.Message;
                }
            }

            Console.WriteLine(JsonSerializer.Serialize(result, JsonOptions));
        }

        return 0;
    }

    private static object NodeJson(AstNode node, ReferenceStyle style)
    {
        return new Dictionary<string, object>
        {
            ["type"] = node.GetTypeString(),
            ["display"] = node.GetDisplayString(style),
            ["children"] = node.Children.Select(c => NodeJson(c, style)).ToArray()
        };
    }

    private static string NodeCompact(AstNode node, ReferenceStyle style)
    {
        var children = node.Children.Select(c => NodeCompact(c, style)).ToArray();
        return children.Length == 0
            ? $"{node.GetTypeString()}[{node.GetDisplayString(style)}]"
            : $"{node.GetTypeString()}[{node.GetDisplayString(style)}]{{{string.Join(",", children)}}}";
    }

    private static object NodeSemantic(AstNode node, ReferenceStyle style)
    {
        var fields = new Dictionary<string, object>
        {
            ["type"] = RustType(node.GetTypeString()),
            ["display"] = node.GetDisplayString(style),
            ["children"] = node.Children.Select(c => NodeSemantic(c, style)).ToArray()
        };

        switch (node)
        {
            case ValueNode value:
                fields["valueType"] = ScalarType(value.Type);
                fields["value"] = ScalarJson(value.Type, value.Value);
                break;
            case ArrayNode array:
                fields["rows"] = array.Rows;
                fields["columns"] = array.Columns;
                fields["elements"] = array.Elements
                    .Select(e => new Dictionary<string, object>
                    {
                        ["type"] = ScalarType(e.Type),
                        ["value"] = ScalarJson(e.Type, e.Value)
                    })
                    .ToArray();
                break;
            case ReferenceNode reference:
                fields["area"] = AreaJson(reference.Reference);
                break;
            case SheetReferenceNode sheetReference:
                fields["sheet"] = sheetReference.Sheet;
                fields["area"] = AreaJson(sheetReference.Reference);
                break;
            case BangReferenceNode bangReference:
                fields["area"] = AreaJson(bangReference.Reference);
                break;
            case Reference3DNode reference3D:
                fields["firstSheet"] = reference3D.FirstSheet;
                fields["lastSheet"] = reference3D.LastSheet;
                fields["area"] = AreaJson(reference3D.Reference);
                break;
            case ExternalSheetReferenceNode externalSheetReference:
                fields["workbookIndex"] = externalSheetReference.WorkbookIndex;
                fields["sheet"] = externalSheetReference.Sheet;
                fields["area"] = AreaJson(externalSheetReference.Reference);
                break;
            case ExternalReference3DNode externalReference3D:
                fields["workbookIndex"] = externalReference3D.WorkbookIndex;
                fields["firstSheet"] = externalReference3D.FirstSheet;
                fields["lastSheet"] = externalReference3D.LastSheet;
                fields["area"] = AreaJson(externalReference3D.Reference);
                break;
            case FunctionNode function:
                fields["sheet"] = function.Sheet;
                fields["name"] = function.Name;
                break;
            case ExternalFunctionNode externalFunction:
                fields["workbookIndex"] = externalFunction.WorkbookIndex;
                fields["sheet"] = externalFunction.Sheet;
                fields["name"] = externalFunction.Name;
                break;
            case CellFunctionNode cellFunction:
                fields["cell"] = RowColJson(cellFunction.RowCol);
                break;
            case StructureReferenceNode structure:
                fields["table"] = structure.Table;
                fields["area"] = new Dictionary<string, object>
                {
                    ["flags"] = (int)structure.Area
                };
                fields["firstColumn"] = structure.FirstColumn;
                fields["lastColumn"] = structure.LastColumn;
                break;
            case ExternalStructureReferenceNode externalStructure:
                fields["workbookIndex"] = externalStructure.WorkbookIndex;
                fields["table"] = externalStructure.Table;
                fields["area"] = new Dictionary<string, object>
                {
                    ["flags"] = (int)externalStructure.Area
                };
                fields["firstColumn"] = externalStructure.FirstColumn;
                fields["lastColumn"] = externalStructure.LastColumn;
                break;
            case NameNode name:
                fields["name"] = name.Name;
                break;
            case SheetNameNode sheetName:
                fields["sheet"] = sheetName.Sheet;
                fields["name"] = sheetName.Name;
                break;
            case BangNameNode bangName:
                fields["name"] = bangName.Name;
                break;
            case ExternalNameNode externalName:
                fields["workbookIndex"] = externalName.WorkbookIndex;
                fields["name"] = externalName.Name;
                break;
            case ExternalSheetNameNode externalSheetName:
                fields["workbookIndex"] = externalSheetName.WorkbookIndex;
                fields["sheet"] = externalSheetName.Sheet;
                fields["name"] = externalSheetName.Name;
                break;
            case BinaryNode binary:
                fields["operator"] = BinaryName(binary.Operation);
                break;
            case UnaryNode unary:
                fields["operator"] = UnaryName(unary.Operation);
                break;
        }

        return fields;
    }

    private static string RustType(string type)
    {
        return type switch
        {
            "Number" or "Logical" or "Text" or "Error" or "Blank" => "value",
            _ => char.ToLowerInvariant(type[0]) + type[1..]
        };
    }

    private static string ScalarType(string type)
    {
        return type.ToLowerInvariant();
    }

    private static object ScalarJson(string type, object value)
    {
        if (type == "Blank")
            return null;
        return value;
    }

    private static object AxisJson(ReferenceAxisType type, int value)
    {
        return new Dictionary<string, object>
        {
            ["type"] = type switch
            {
                ReferenceAxisType.Relative => "relative",
                ReferenceAxisType.Absolute => "absolute",
                _ => "none"
            },
            ["value"] = value
        };
    }

    private static object RowColJson(RowCol rowCol)
    {
        return new Dictionary<string, object>
        {
            ["style"] = rowCol.Style == ReferenceStyle.A1 ? "A1" : "R1C1",
            ["row"] = AxisJson(rowCol.RowType, rowCol.RowValue),
            ["column"] = AxisJson(rowCol.ColumnType, rowCol.ColumnValue)
        };
    }

    private static object AreaJson(ReferenceArea area)
    {
        return new Dictionary<string, object>
        {
            ["style"] = area.Style == ReferenceStyle.A1 ? "A1" : "R1C1",
            ["first"] = RowColJson(area.First),
            ["second"] = RowColJson(area.Second)
        };
    }

    private static string BinaryName(BinaryOperation operation)
    {
        return operation switch
        {
            BinaryOperation.Concat => "concat",
            BinaryOperation.Addition => "add",
            BinaryOperation.Subtraction => "subtract",
            BinaryOperation.Multiplication => "multiply",
            BinaryOperation.Division => "divide",
            BinaryOperation.Power => "power",
            BinaryOperation.GreaterOrEqualThan => "greaterOrEqual",
            BinaryOperation.LessOrEqualThan => "lessOrEqual",
            BinaryOperation.LessThan => "less",
            BinaryOperation.GreaterThan => "greater",
            BinaryOperation.NotEqual => "notEqual",
            BinaryOperation.Equal => "equal",
            BinaryOperation.Union => "union",
            BinaryOperation.Intersection => "intersection",
            BinaryOperation.Range => "range",
            _ => "unknown"
        };
    }

    private static string UnaryName(UnaryOperation operation)
    {
        return operation switch
        {
            UnaryOperation.Plus => "plus",
            UnaryOperation.Minus => "minus",
            UnaryOperation.Percent => "percent",
            UnaryOperation.ImplicitIntersection => "implicitIntersection",
            UnaryOperation.SpillRange => "spill",
            _ => "unknown"
        };
    }
}
