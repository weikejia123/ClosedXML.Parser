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
                    if (compact == false)
                        result["ast"] = NodeJson(node, style);
                }
                catch (Exception e)
                {
                    result["ok"] = false;
                    result["error"] = e.Message;
                }
            }

            Console.WriteLine(JsonSerializer.Serialize(result));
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
}
