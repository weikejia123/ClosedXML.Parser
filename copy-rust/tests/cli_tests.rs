use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_closedxml-formula")
}

fn temp_file(name: &str, content: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "closedxml-parser-test-{}-{}",
        std::process::id(),
        name
    ));
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn version_and_single_formula() {
    let out = Command::new(bin()).arg("--version").output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("closedxml-formula"));

    let out = Command::new(bin())
        .args(["parse", "SUM(A1:B2)"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!("SUM\n", String::from_utf8(out.stdout).unwrap());

    let out = Command::new(bin())
        .args(["parse", "A1", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"type\":\"reference\""));
}

#[test]
fn parse_error_is_reported_as_json_and_nonzero_exit() {
    let out = Command::new(bin())
        .args(["parse", "A1)", "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"ok\":false"));
    assert!(json.contains("wasn't parsed correctly"));
    assert!(!String::from_utf8(out.stderr).unwrap().is_empty());
}

#[test]
fn jsonl_batch_continues_after_failure() {
    let file = temp_file("batch.jsonl", "A1\nA1)\nB2\n");
    let out = Command::new(bin())
        .args(["parse", "--file", file.to_str().unwrap(), "--jsonl"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(3, lines.len());
    assert!(lines[0].contains("\"ok\":true"));
    assert!(lines[1].contains("\"ok\":false"));
    assert!(lines[2].contains("\"ok\":true"));
    fs::remove_file(file).ok();
}

#[test]
fn json_input_array() {
    let file = temp_file("formulas.json", r#"{"formulas":["A1","SUM(1,2)"]}"#);
    let out = Command::new(bin())
        .args([
            "parse",
            "--file",
            file.to_str().unwrap(),
            "--json-input",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"ok\":true"));
    assert!(json.contains("\"type\":\"function\""));
    fs::remove_file(file).ok();
}

#[test]
fn convert_command() {
    let out = Command::new(bin())
        .args([
            "convert", "C5:Z14", "--to", "r1c1", "--row", "2", "--col", "6",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        "R[3]C[-3]:R[12]C[20]\n",
        String::from_utf8(out.stdout).unwrap()
    );

    let out = Command::new(bin())
        .args([
            "convert", "R[-4]C", "--to", "a1", "--row", "4", "--col", "1", "--json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"result\":\"#REF!\""));
}

#[test]
fn references_command_reports_classification() {
    let out = Command::new(bin())
        .args(["references", "Sheet1!A1 + INDIRECT(B2)", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"kind\":\"static\""));
    assert!(json.contains("\"kind\":\"dynamic\""));
    assert!(json.contains("\"contractVersion\":\"1.0\""));
}

#[test]
fn resource_limits_are_reported_with_stable_codes() {
    let out = Command::new(bin())
        .args(["parse", "SUM(1,2,3)", "--max-input-len", "4", "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"code\":\"input_too_long\""));
}

#[test]
fn document_mode_emits_contract_envelope() {
    let out = Command::new(bin())
        .args(["parse", "SUM(A1)", "--json", "--document"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"contractVersion\":\"1.0\""));
    assert!(json.contains("\"mode\":\"A1\""));
    assert!(json.contains("\"ast\":"));
}

#[test]
fn deep_formula_batch_json_does_not_abort() {
    let mut formula = String::from("1");
    for _ in 0..5_000 {
        formula.push_str("+1");
    }
    let file = temp_file("deep-batch.txt", &format!("{}\n", formula));
    let out = Command::new(bin())
        .args(["parse", "--file", file.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with('['));
    assert!(text.contains("\"ok\":true"));
    fs::remove_file(file).ok();
}

#[test]
fn invalid_arguments_are_rejected_not_ignored() {
    let cases: &[(&[&str], &str)] = &[
        (&["parse", "A1", "--mode", "a2"], "--mode"),
        (&["parse", "A1", "--max-depth", "abc"], "--max-depth"),
        (&["parse", "A1", "--unknown"], "Unknown option"),
        (&["parse", "A1", "B2"], "extra argument"),
        (
            &["convert", "C5", "--to", "r2", "--row", "2", "--col", "6"],
            "--to",
        ),
        (
            &["convert", "C5", "--to", "r1c1", "--row", "x", "--col", "6"],
            "--row",
        ),
    ];

    for (args, needle) in cases {
        let out = Command::new(bin()).args(*args).output().unwrap();
        assert!(
            !out.status.success(),
            "arguments {:?} should be rejected",
            args
        );
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains(needle),
            "stderr {:?} should contain {:?}",
            stderr,
            needle
        );
    }
}
