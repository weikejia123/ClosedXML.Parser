use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use closedxml_parser::ast::AstNode;
use closedxml_parser::factory::AstFactoryImpl;
use closedxml_parser::json::{
    area_to_json, encode_json, parse_json, rowcol_to_json, structured_area_to_json, JsonValue,
};
use closedxml_parser::parser::{parse_a1_with_options, parse_r1c1_with_options, ParseOptions};
use closedxml_parser::reference::ReferenceStyle;
use closedxml_parser::references::{extract_references, ExtractedReference};
use closedxml_parser::{FormulaConverter, ParseError, VERSION};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }
    match args[0].as_str() {
        "--version" | "-V" | "version" => {
            println!("closedxml-formula {}", VERSION);
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "parse" => run_parse(&args[1..]),
        "references" => run_references(&args[1..]),
        "convert" => run_convert(&args[1..]),
        other => {
            eprintln!("Unknown command '{}'.", other);
            print_help();
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!(
        "closedxml-formula {} — Excel formula parser / converter",
        VERSION
    );
    println!();
    println!("Usage:");
    println!("  closedxml-formula parse <formula> [--mode a1|r1c1] [--json] [--pretty]");
    println!("  closedxml-formula references <formula> [--mode a1|r1c1] [--json]");
    println!("  closedxml-formula parse --formula <formula> [--mode a1|r1c1] [--json]");
    println!("  closedxml-formula parse --file <path> [--mode a1|r1c1] [--json|--jsonl]");
    println!("  closedxml-formula parse --file <path> --json-input [--pretty]");
    println!("  closedxml-formula convert <formula> --to a1|r1c1 --row N --col N [--json]");
    println!("  Resource limits: --safe, --max-depth N, --max-input-len N, --max-tokens N, --max-array-cells N");
    println!(
        "  --document emits {{ contractVersion, formula, mode, ast }} instead of a bare AST node."
    );
    println!("  closedxml-formula --version");
    println!();
    println!("Batch --jsonl output emits one JSON object per input formula; a failure on");
    println!("one formula does not stop processing of later formulas.");
}

struct ParsedArgs {
    formula: Option<String>,
    file: Option<String>,
    json: bool,
    jsonl: bool,
    json_input: bool,
    pretty: bool,
    mode_a1: bool,
    document: bool,
    safe: bool,
    max_depth: Option<usize>,
    max_input_len: Option<usize>,
    max_tokens: Option<usize>,
    max_array_cells: Option<usize>,
}

fn parse_args(args: &[String], _allow_mode: bool) -> Result<ParsedArgs, String> {
    let mut out = ParsedArgs {
        formula: None,
        file: None,
        json: false,
        jsonl: false,
        json_input: false,
        pretty: false,
        mode_a1: true,
        document: false,
        safe: false,
        max_depth: None,
        max_input_len: None,
        max_tokens: None,
        max_array_cells: None,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--formula" => {
                i += 1;
                if i >= args.len() {
                    return Err("--formula requires a value.".to_string());
                }
                if out.formula.is_some() || out.file.is_some() {
                    return Err("Only one formula/file source may be supplied.".to_string());
                }
                out.formula = Some(args[i].clone());
            }
            "--file" | "-f" => {
                i += 1;
                if i >= args.len() {
                    return Err("--file requires a path.".to_string());
                }
                if out.formula.is_some() || out.file.is_some() {
                    return Err("Only one formula/file source may be supplied.".to_string());
                }
                out.file = Some(args[i].clone());
            }
            "--json" => out.json = true,
            "--jsonl" => {
                out.json = true;
                out.jsonl = true;
            }
            "--json-input" => out.json_input = true,
            "--pretty" => out.pretty = true,
            "--document" => out.document = true,
            "--safe" => out.safe = true,
            "--max-depth" => {
                i += 1;
                if i >= args.len() {
                    return Err("--max-depth requires a value.".to_string());
                }
                out.max_depth = Some(
                    args[i]
                        .parse::<usize>()
                        .map_err(|_| "--max-depth must be a non-negative integer.".to_string())?,
                );
            }
            "--max-input-len" => {
                i += 1;
                if i >= args.len() {
                    return Err("--max-input-len requires a value.".to_string());
                }
                out.max_input_len =
                    Some(args[i].parse::<usize>().map_err(|_| {
                        "--max-input-len must be a non-negative integer.".to_string()
                    })?);
            }
            "--max-tokens" => {
                i += 1;
                if i >= args.len() {
                    return Err("--max-tokens requires a value.".to_string());
                }
                out.max_tokens = Some(
                    args[i]
                        .parse::<usize>()
                        .map_err(|_| "--max-tokens must be a non-negative integer.".to_string())?,
                );
            }
            "--max-array-cells" => {
                i += 1;
                if i >= args.len() {
                    return Err("--max-array-cells requires a value.".to_string());
                }
                out.max_array_cells = Some(args[i].parse::<usize>().map_err(|_| {
                    "--max-array-cells must be a non-negative integer.".to_string()
                })?);
            }
            "--mode" => {
                i += 1;
                if i >= args.len() {
                    return Err("--mode requires a value (a1 or r1c1).".to_string());
                }
                out.mode_a1 = match normalize(args[i].as_str()).as_str() {
                    "a1" => true,
                    "r1c1" => false,
                    other => {
                        return Err(format!("--mode must be 'a1' or 'r1c1', got '{}'.", other))
                    }
                };
            }
            arg if !arg.starts_with('-') && out.formula.is_none() && out.file.is_none() => {
                out.formula = Some(arg.to_string());
            }
            other => {
                return Err(format!("Unknown option or extra argument '{}'.", other));
            }
        }
        i += 1;
    }
    Ok(out)
}

fn options_for(parsed: &ParsedArgs) -> ParseOptions {
    let mut options = if parsed.safe {
        ParseOptions::excel_safe()
    } else {
        ParseOptions::default()
    };
    if let Some(value) = parsed.max_depth {
        options.max_depth = value;
    }
    if let Some(value) = parsed.max_input_len {
        options.max_input_len = Some(value);
    }
    if let Some(value) = parsed.max_tokens {
        options.max_tokens = Some(value);
    }
    if let Some(value) = parsed.max_array_cells {
        options.max_array_cells = Some(value);
    }
    options
}

fn normalize(s: &str) -> String {
    s.to_ascii_lowercase()
}

fn run_parse(args: &[String]) -> ExitCode {
    let parsed = match parse_args(args, true) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("Invalid arguments: {}", error);
            print_help();
            return ExitCode::from(2);
        }
    };
    let options = options_for(&parsed);

    if let Some(ref path) = parsed.file {
        return run_batch(&path, &parsed, options);
    }
    let formula = match &parsed.formula {
        Some(f) => f.clone(),
        None => {
            eprintln!("No formula supplied.");
            return ExitCode::from(2);
        }
    };
    let style = if parsed.mode_a1 {
        ReferenceStyle::A1
    } else {
        ReferenceStyle::R1C1
    };
    let result = if parsed.mode_a1 {
        parse_a1_with_options(&formula, &(), &AstFactoryImpl, options)
    } else {
        parse_r1c1_with_options(&formula, &(), &AstFactoryImpl, options)
    };
    match result {
        Ok(node) => {
            print_ast(&node, style, &parsed, &formula);
            ExitCode::SUCCESS
        }
        Err(e) => {
            print_error(&formula, &e, parsed.json, parsed.pretty);
            ExitCode::from(1)
        }
    }
}

fn run_batch(path: &str, parsed: &ParsedArgs, options: ParseOptions) -> ExitCode {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Unable to read '{}': {}", path, e);
            return ExitCode::from(2);
        }
    };

    let lines: Vec<String> = if parsed.json_input {
        match collect_json_formulas(&content) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Invalid JSON input: {}", e);
                return ExitCode::from(2);
            }
        }
    } else if parsed.jsonl {
        content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let trimmed = l.trim();
                if trimmed.starts_with('{') {
                    match parse_json(trimmed) {
                        Ok(v) => v
                            .get("formula")
                            .and_then(|f| f.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| trimmed.to_string()),
                        Err(_) => trimmed.to_string(),
                    }
                } else {
                    trimmed.to_string()
                }
            })
            .collect()
    } else {
        content
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_string())
            .collect()
    };

    let mut any_error = false;
    let mut batch_results: Vec<JsonValue> = Vec::new();
    for (idx, formula) in lines.iter().enumerate() {
        let style = if parsed.mode_a1 {
            ReferenceStyle::A1
        } else {
            ReferenceStyle::R1C1
        };
        let result = if parsed.mode_a1 {
            parse_a1_with_options(formula, &(), &AstFactoryImpl, options)
        } else {
            parse_r1c1_with_options(formula, &(), &AstFactoryImpl, options)
        };
        match result {
            Ok(node) => {
                if parsed.jsonl {
                    let obj = JsonValue::object(vec![
                        (
                            "contractVersion",
                            JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
                        ),
                        ("line", JsonValue::Number((idx + 1) as f64)),
                        ("formula", JsonValue::String(formula.clone())),
                        ("ok", JsonValue::Bool(true)),
                        ("ast", closedxml_parser::ast_to_json(&node)),
                    ]);
                    println!("{}", encode_json(&obj, false));
                } else if parsed.json {
                    batch_results.push(JsonValue::object(vec![
                        (
                            "contractVersion",
                            JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
                        ),
                        ("formula", JsonValue::String(formula.clone())),
                        ("ok", JsonValue::Bool(true)),
                        ("ast", closedxml_parser::ast_to_json(&node)),
                    ]));
                } else {
                    println!("{}", node.display(style));
                }
            }
            Err(e) => {
                any_error = true;
                if parsed.jsonl {
                    let obj = JsonValue::object(vec![
                        (
                            "contractVersion",
                            JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
                        ),
                        ("line", JsonValue::Number((idx + 1) as f64)),
                        ("formula", JsonValue::String(formula.clone())),
                        ("ok", JsonValue::Bool(false)),
                        ("code", JsonValue::String(e.code().as_str().to_string())),
                        (
                            "position",
                            match e.position() {
                                Some(value) => JsonValue::Number(value as f64),
                                None => JsonValue::Null,
                            },
                        ),
                        ("error", JsonValue::String(e.message().to_string())),
                    ]);
                    println!("{}", encode_json(&obj, false));
                } else if parsed.json {
                    batch_results.push(JsonValue::object(vec![
                        (
                            "contractVersion",
                            JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
                        ),
                        ("formula", JsonValue::String(formula.clone())),
                        ("ok", JsonValue::Bool(false)),
                        ("code", JsonValue::String(e.code().as_str().to_string())),
                        (
                            "position",
                            match e.position() {
                                Some(value) => JsonValue::Number(value as f64),
                                None => JsonValue::Null,
                            },
                        ),
                        ("error", JsonValue::String(e.message().to_string())),
                    ]));
                } else {
                    println!("ERROR: {}", e.message());
                }
                eprintln!("Formula {} failed: {}", idx + 1, e.message());
            }
        }
    }
    if parsed.json && !parsed.jsonl {
        println!(
            "{}",
            encode_json(&JsonValue::Array(batch_results), parsed.pretty)
        );
    }
    if any_error {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn collect_json_formulas(content: &str) -> Result<Vec<String>, String> {
    let value = parse_json(content)?;
    let array = match value.get("formulas").and_then(|v| v.as_array()) {
        Some(a) => a,
        None => match value.as_array() {
            Some(a) => a,
            None => {
                return Err(
                    "Expected a JSON array or an object with a 'formulas' array.".to_string(),
                )
            }
        },
    };
    let mut out = Vec::new();
    for item in array {
        match item {
            JsonValue::String(s) => out.push(s.clone()),
            JsonValue::Object(_) => {
                let s = item
                    .get("formula")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "Object item has no string 'formula' field.".to_string())?;
                out.push(s.to_string());
            }
            _ => return Err("Formula array items must be strings or objects.".to_string()),
        }
    }
    Ok(out)
}

fn print_ast(node: &AstNode, style: ReferenceStyle, parsed: &ParsedArgs, formula: &str) {
    if parsed.json {
        let value = if parsed.document {
            closedxml_parser::ast_document_json(node, formula, style)
        } else {
            closedxml_parser::ast_to_json(node)
        };
        println!("{}", encode_json(&value, parsed.pretty));
    } else {
        println!("{}", node.display(style));
    }
}

fn print_error(formula: &str, error: &ParseError, json: bool, pretty: bool) {
    if json {
        let obj = JsonValue::object(vec![
            (
                "contractVersion",
                JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
            ),
            ("formula", JsonValue::String(formula.to_string())),
            ("ok", JsonValue::Bool(false)),
            ("code", JsonValue::String(error.code().as_str().to_string())),
            (
                "position",
                match error.position() {
                    Some(value) => JsonValue::Number(value as f64),
                    None => JsonValue::Null,
                },
            ),
            ("error", JsonValue::String(error.message().to_string())),
        ]);
        println!("{}", encode_json(&obj, pretty));
    } else {
        println!("ERROR: {}", error.message());
    }
    eprintln!("{}", error.message());
}

fn run_references(args: &[String]) -> ExitCode {
    let parsed = match parse_args(args, true) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("Invalid arguments: {}", error);
            print_help();
            return ExitCode::from(2);
        }
    };
    let options = options_for(&parsed);
    let style = if parsed.mode_a1 {
        ReferenceStyle::A1
    } else {
        ReferenceStyle::R1C1
    };

    let formulas: Vec<String> = if let Some(ref path) = parsed.file {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("Unable to read '{}': {}", path, error);
                return ExitCode::from(2);
            }
        };
        content
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.trim().to_string())
            .collect()
    } else {
        match parsed.formula {
            Some(formula) => vec![formula],
            None => {
                eprintln!("No formula supplied.");
                return ExitCode::from(2);
            }
        }
    };

    let mut any_error = false;
    let mut results: Vec<JsonValue> = Vec::new();

    for formula in &formulas {
        let result = if parsed.mode_a1 {
            parse_a1_with_options(formula, &(), &AstFactoryImpl, options)
        } else {
            parse_r1c1_with_options(formula, &(), &AstFactoryImpl, options)
        };
        match result {
            Ok(node) => {
                let refs = extract_references(&node);
                if parsed.json {
                    let items: Vec<JsonValue> = refs.iter().map(reference_json).collect();
                    results.push(JsonValue::object(vec![
                        (
                            "contractVersion",
                            JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
                        ),
                        ("formula", JsonValue::String(formula.clone())),
                        ("ok", JsonValue::Bool(true)),
                        ("references", JsonValue::Array(items)),
                    ]));
                } else if refs.is_empty() {
                    println!("(no references)");
                } else {
                    for item in &refs {
                        println!("{}", reference_text(item, style));
                    }
                }
            }
            Err(error) => {
                any_error = true;
                if parsed.json {
                    results.push(JsonValue::object(vec![
                        (
                            "contractVersion",
                            JsonValue::String(closedxml_parser::CONTRACT_VERSION.to_string()),
                        ),
                        ("formula", JsonValue::String(formula.clone())),
                        ("ok", JsonValue::Bool(false)),
                        ("code", JsonValue::String(error.code().as_str().to_string())),
                        ("error", JsonValue::String(error.message().to_string())),
                    ]));
                } else {
                    println!("ERROR: {}", error.message());
                }
                eprintln!("{}", error.message());
            }
        }
    }

    if parsed.json {
        println!("{}", encode_json(&JsonValue::Array(results), parsed.pretty));
    }
    if any_error {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn reference_json(reference: &ExtractedReference) -> JsonValue {
    let mut entries = vec![
        (
            "kind",
            JsonValue::String(reference.kind.as_str().to_string()),
        ),
        (
            "role",
            JsonValue::String(reference.role.as_str().to_string()),
        ),
        ("type", JsonValue::String(reference.node_type.to_string())),
        (
            "range",
            JsonValue::object(vec![
                ("start", JsonValue::Number(reference.range.start as f64)),
                ("end", JsonValue::Number(reference.range.end as f64)),
            ]),
        ),
    ];
    if let Some(sheet) = &reference.sheet {
        entries.push(("sheet", JsonValue::String(sheet.clone())));
    }
    if let Some(first_sheet) = &reference.first_sheet {
        entries.push(("firstSheet", JsonValue::String(first_sheet.clone())));
    }
    if let Some(last_sheet) = &reference.last_sheet {
        entries.push(("lastSheet", JsonValue::String(last_sheet.clone())));
    }
    if let Some(workbook_index) = reference.workbook_index {
        entries.push(("workbookIndex", JsonValue::Number(workbook_index as f64)));
    }
    if let Some(area) = reference.area {
        entries.push(("area", area_to_json(area)));
    }
    if let Some(cell) = reference.cell {
        entries.push(("cell", rowcol_to_json(cell)));
    }
    if let Some(area) = reference.structured_area {
        entries.push(("area", structured_area_to_json(area)));
    }
    if let Some(table) = &reference.table {
        entries.push(("table", JsonValue::String(table.clone())));
    }
    if let Some(first_column) = &reference.first_column {
        entries.push(("firstColumn", JsonValue::String(first_column.clone())));
    }
    if let Some(last_column) = &reference.last_column {
        entries.push(("lastColumn", JsonValue::String(last_column.clone())));
    }
    if let Some(name) = &reference.name {
        entries.push(("name", JsonValue::String(name.clone())));
    }
    if let Some(parent) = &reference.dynamic_parent {
        entries.push(("dynamicParent", JsonValue::String(parent.clone())));
    }
    if reference.is_external {
        entries.push(("isExternal", JsonValue::Bool(true)));
    }
    if reference.is_3d {
        entries.push(("is3D", JsonValue::Bool(true)));
    }
    JsonValue::Object(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn reference_text(reference: &ExtractedReference, style: ReferenceStyle) -> String {
    let mut out = format!(
        "{} {} {}",
        reference.kind.as_str(),
        reference.role.as_str(),
        reference.node_type
    );
    if let Some(workbook_index) = reference.workbook_index {
        out.push_str(&format!(" [{}]", workbook_index));
    }
    if let Some(sheet) = &reference.sheet {
        out.push_str(&format!(" {}!", sheet));
    }
    if let Some(area) = reference.area {
        out.push_str(&format!(" {}", area.display(style)));
    }
    if let Some(cell) = reference.cell {
        out.push_str(&format!(" {}", cell.display(style)));
    }
    if let Some(area) = reference.structured_area {
        if !area.is_none() {
            out.push_str(&format!(" {}", area.display_string()));
        }
    }
    if let Some(table) = &reference.table {
        out.push_str(&format!(" table={}", table));
    }
    if let Some(name) = &reference.name {
        out.push_str(&format!(" name={}", name));
    }
    if let Some(parent) = &reference.dynamic_parent {
        out.push_str(&format!(" dynamicParent={}", parent));
    }
    out
}

fn run_convert(args: &[String]) -> ExitCode {
    let mut formula = None;
    let mut to_a1 = true;
    let mut row = None;
    let mut col = None;
    let mut json = false;
    let mut pretty = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Invalid arguments: --to requires a value (a1 or r1c1).");
                    return ExitCode::from(2);
                }
                to_a1 = match normalize(args[i].as_str()).as_str() {
                    "a1" => true,
                    "r1c1" => false,
                    other => {
                        eprintln!(
                            "Invalid arguments: --to must be 'a1' or 'r1c1', got '{}'.",
                            other
                        );
                        return ExitCode::from(2);
                    }
                };
            }
            "--row" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Invalid arguments: --row requires an integer.");
                    return ExitCode::from(2);
                }
                row = Some(match args[i].parse::<i32>() {
                    Ok(value) => value,
                    Err(_) => {
                        eprintln!("Invalid arguments: --row must be an integer.");
                        return ExitCode::from(2);
                    }
                });
            }
            "--col" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("Invalid arguments: --col requires an integer.");
                    return ExitCode::from(2);
                }
                col = Some(match args[i].parse::<i32>() {
                    Ok(value) => value,
                    Err(_) => {
                        eprintln!("Invalid arguments: --col must be an integer.");
                        return ExitCode::from(2);
                    }
                });
            }
            "--json" => json = true,
            "--pretty" => pretty = true,
            arg if !arg.starts_with('-') && formula.is_none() => formula = Some(arg.to_string()),
            other => {
                eprintln!(
                    "Invalid arguments: unknown option or extra argument '{}'.",
                    other
                );
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let formula = match formula {
        Some(f) => f,
        None => {
            eprintln!("No formula supplied.");
            return ExitCode::from(2);
        }
    };
    let row = match row {
        Some(r) => r,
        None => {
            eprintln!("--row is required.");
            return ExitCode::from(2);
        }
    };
    let col = match col {
        Some(c) => c,
        None => {
            eprintln!("--col is required.");
            return ExitCode::from(2);
        }
    };

    let result = if to_a1 {
        FormulaConverter::to_a1(&formula, row, col).map(|s| (s, ReferenceStyle::A1))
    } else {
        FormulaConverter::to_r1c1(&formula, row, col).map(|s| (s, ReferenceStyle::A1))
    };

    match result {
        Ok((converted, _)) => {
            if json {
                let obj = JsonValue::object(vec![
                    ("formula", JsonValue::String(formula.clone())),
                    (
                        "to",
                        JsonValue::String(if to_a1 { "A1" } else { "R1C1" }.to_string()),
                    ),
                    ("row", JsonValue::Number(row as f64)),
                    ("column", JsonValue::Number(col as f64)),
                    ("result", JsonValue::String(converted.clone())),
                ]);
                println!("{}", encode_json(&obj, pretty));
            } else {
                println!("{}", converted);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            if json {
                let obj = JsonValue::object(vec![
                    ("formula", JsonValue::String(formula)),
                    ("ok", JsonValue::Bool(false)),
                    ("error", JsonValue::String(e.message().to_string())),
                ]);
                println!("{}", encode_json(&obj, pretty));
            } else {
                println!("ERROR: {}", e.message());
            }
            eprintln!("{}", e.message());
            ExitCode::from(1)
        }
    }
}

// Keep Read/Write imported for environments that inspect stdin; the CLI uses
// files and stdout only, but this avoids surprising warnings in future edits.
#[allow(dead_code)]
fn drain_stdin() {
    let mut buffer = String::new();
    let _ = io::stdin().read_to_string(&mut buffer);
    let _ = io::stdout().flush();
}
