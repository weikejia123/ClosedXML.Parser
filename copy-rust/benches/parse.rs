//! Performance benchmark (no external dependencies).
//!
//! Run with `cargo bench --bench parse` from copy-rust/.
//! Results are actual measured wall-clock values, not estimates.

use std::fs;
use std::path::Path;
use std::time::Instant;

use closedxml_parser::parser::parse_a1_default;
use closedxml_parser::FormulaConverter;

fn read_formulas(relative: &str) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {}", relative, e))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn bench_dataset(name: &str, relative: &str) {
    let formulas = read_formulas(relative);
    // Warm-up, and ensure only parsing is timed.
    let start = Instant::now();
    let mut ok = 0usize;
    let mut err = 0usize;
    for formula in &formulas {
        match parse_a1_default(formula) {
            Ok(_) => ok += 1,
            Err(_) => err += 1,
        }
    }
    let elapsed = start.elapsed();
    let total = ok + err;
    let avg_len: f64 = formulas.iter().map(|f| f.len() as f64).sum::<f64>() / total as f64;
    println!(
        "{name}: {total} formulas, ok={ok}, err={err}, avg_len={avg_len:.1}, elapsed={:.3} ms, {:.3} us/formula",
        elapsed.as_secs_f64() * 1000.0,
        elapsed.as_secs_f64() * 1_000_000.0 / total as f64
    );
}

fn bench_conversion() {
    let formulas = read_formulas("fixtures/formulas/contributions-formulas.txt");
    let start = Instant::now();
    let mut count = 0usize;
    for _ in 0..1_000 {
        for formula in &formulas {
            let _ = FormulaConverter::to_r1c1(formula, 1, 1);
            let _ = FormulaConverter::to_a1(formula, 1, 1);
            count += 1;
        }
    }
    let elapsed = start.elapsed();
    println!(
        "convert: {count} conversions, elapsed={:.3} ms, {:.3} us/conversion",
        elapsed.as_secs_f64() * 1000.0,
        elapsed.as_secs_f64() * 1_000_000.0 / count as f64
    );
}

fn bench_long_formula() {
    let mut formula = String::from("1");
    for _ in 0..20_000 {
        formula.push_str("+1");
    }
    let start = Instant::now();
    let node = parse_a1_default(&formula).unwrap();
    let elapsed = start.elapsed();
    println!(
        "long formula: len={}, depth-ish nodes, elapsed={:.3} ms",
        formula.len(),
        elapsed.as_secs_f64() * 1000.0
    );
    drop(node);
}

fn main() {
    println!("closedxml-parser benchmark (release build)");
    bench_dataset("enron", "fixtures/formulas/enron-formulas.txt");
    bench_dataset("euses", "fixtures/formulas/euses-formulas.txt");
    bench_dataset(
        "contributions",
        "fixtures/formulas/contributions-formulas.txt",
    );
    bench_conversion();
    bench_long_formula();
}
