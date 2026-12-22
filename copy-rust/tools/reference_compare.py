#!/usr/bin/env python3
"""Compare the Rust port with the upstream C# implementation.

The C# adapter is development-only and is compiled/run in Docker.  This script
compares:

  * Rolex token streams for a formula corpus,
  * parse success/failure and normalized AST tree/display strings,
  * A1<->R1C1 conversion results for a sample.

Usage:
    python3 tools/reference_compare.py \
        fixtures/formulas/enron-formulas.txt --tokens --parse

The C# adapter must already be built:
    docker run --rm -v <repo>:/work -w <repo>/copy-rust/tools/csharp-reference \
        mcr.microsoft.com/dotnet/sdk:8.0 dotnet build -c Release
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent          # copy-rust/
REPO = ROOT.parent
CS_DIR = ROOT / "tools" / "csharp-reference"
IMAGE = "mcr.microsoft.com/dotnet/sdk:8.0"


MODE = "a1"

def run_csharp(args: list[str], formulas: Path) -> list[dict]:
    cmd = [
        "docker", "run", "--rm", "-i",
        "-v", f"{REPO}:/work",
        "-w", "/work/copy-rust/tools/csharp-reference",
        IMAGE,
        "dotnet", "run", "--no-build", "-c", "Release", "--", *args, "--mode", MODE,
    ]
    data = formulas.read_bytes()
    proc = subprocess.run(cmd, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if proc.returncode != 0:
        raise SystemExit(
            "C# adapter failed: " + proc.stderr.decode("utf-8", "replace")[:2000]
        )
    return [json.loads(line) for line in proc.stdout.decode("utf-8", "replace").splitlines() if line.strip()]


def run_rust(args: list[str], formulas: Path) -> list[dict]:
    cmd = [
        "cargo", "run", "--release", "--quiet", "--example", "reference_dump", "--", *args, "--mode", MODE,
    ]
    data = formulas.read_bytes()
    proc = subprocess.run(cmd, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, cwd=ROOT)
    if proc.returncode != 0:
        raise SystemExit("Rust dump failed: " + proc.stderr.decode("utf-8", "replace")[:2000])
    return [json.loads(line) for line in proc.stdout.decode("utf-8", "replace").splitlines() if line.strip()]


def compare_tokens(formulas: Path) -> tuple[int, int, list[str]]:
    cs = run_csharp(["--tokens"], formulas)
    rs = run_rust(["--tokens"], formulas)
    if len(cs) != len(rs):
        return len(cs), len(rs), [f"line count differs: C#={len(cs)} Rust={len(rs)}"]
    diffs = []
    for i, (c, r) in enumerate(zip(cs, rs)):
        if c.get("formula") != r.get("formula"):
            diffs.append(f"line {i+1}: formula differs")
            continue
        ct = c.get("tokens") or []
        rt = r.get("tokens") or []
        if len(ct) != len(rt):
            diffs.append(f"line {i+1}: token count {len(ct)} vs {len(rt)} for {c['formula']}")
            continue
        for j, (a, b) in enumerate(zip(ct, rt)):
            # Compare symbol and token text/positions; positions are UTF-16 vs
            # UTF-8 for non-ASCII, so compare symbol and length for ASCII only.
            if a["symbol"] != b["symbol"]:
                diffs.append(f"line {i+1} token {j}: symbol {a['symbol']} vs {b['symbol']} for {c['formula']}")
                break
            formula = c["formula"]
            if formula.isascii():
                if a["start"] != b["start"] or a["length"] != b["length"]:
                    diffs.append(
                        f"line {i+1} token {j}: pos/len {a['start']},{a['length']} vs {b['start']},{b['length']} for {c['formula']}"
                    )
                    break
        if len(diffs) > 20:
            break
    return len(cs), len(rs), diffs


def compare_parse(formulas: Path) -> tuple[int, int, list[str]]:
    cs = run_csharp(["--compact"], formulas)
    rs = run_rust(["--compact"], formulas)
    if len(cs) != len(rs):
        return len(cs), len(rs), [f"line count differs: C#={len(cs)} Rust={len(rs)}"]
    diffs = []
    for i, (c, r) in enumerate(zip(cs, rs)):
        if c.get("formula") != r.get("formula"):
            diffs.append(f"line {i+1}: formula differs")
            continue
        if c.get("ok") != r.get("ok"):
            diffs.append(
                f"line {i+1}: status C#={c.get('ok')} Rust={r.get('ok')} for {c['formula']} | C#: {c.get('error')} | Rust: {r.get('error')}"
            )
            continue
        if c.get("ok"):
            ct = c.get("tree", "")
            rt = r.get("tree", "")
            # Normalize the C# PascalCase type names to the Rust lower-case names.
            norm_ct = normalize_tree(ct)
            norm_rt = normalize_tree(rt)
            if norm_ct != norm_rt:
                diffs.append(
                    f"line {i+1}: tree differs for {c['formula']} | C#={norm_ct} | Rust={norm_rt}"
                )
        if len(diffs) > 30:
            break
    return len(cs), len(rs), diffs


def normalize_tree(tree: str) -> str:
    # Lower-case the leading type token before '['.
    out = []
    i = 0
    while i < len(tree):
        if tree[i].isalpha():
            j = i
            while j < len(tree) and (tree[j].isalpha() or tree[j].isdigit()):
                j += 1
            word = tree[i:j].lower()
            if word in ("number", "logical", "text", "error", "blank"):
                word = "value"
            out.append(word)
            i = j
        else:
            out.append(tree[i])
            i += 1
    return "".join(out)


def compare_convert(formulas: Path, row: int = 10, col: int = 5) -> tuple[int, int, list[str]]:
    data_lines = [l for l in formulas.read_text(encoding="utf-8").splitlines() if l.strip()][:200]
    sample = formulas.parent / "_compare_sample.txt"
    sample.write_text("\n".join(data_lines) + "\n", encoding="utf-8")
    try:
        cs_r1 = run_csharp(["--convert", "to-r1c1", "--row", str(row), "--col", str(col)], sample)
        rs_r1 = run_rust(["--convert", "to-r1c1", "--row", str(row), "--col", str(col)], sample)
        cs_a1 = run_csharp(["--convert", "to-a1", "--row", str(row), "--col", str(col)], sample)
        rs_a1 = run_rust(["--convert", "to-a1", "--row", str(row), "--col", str(col)], sample)
    finally:
        sample.unlink(missing_ok=True)
    diffs = []
    for direction, c_list, r_list in (("to-r1c1", cs_r1, rs_r1), ("to-a1", cs_a1, rs_a1)):
        for i, (c, r) in enumerate(zip(c_list, r_list)):
            if c.get("ok") != r.get("ok"):
                diffs.append(f"{direction} line {i+1}: status C#={c.get('ok')} Rust={r.get('ok')} for {c['formula']}")
            elif c.get("ok") and c.get("result") != r.get("result"):
                diffs.append(f"{direction} line {i+1}: {c.get('result')} vs {r.get('result')} for {c['formula']}")
    return len(cs_r1) + len(cs_a1), len(rs_r1) + len(rs_a1), diffs


def main() -> None:
    args = sys.argv[1:]
    if not args:
        print("usage: reference_compare.py <formulas.txt> [--tokens] [--parse] [--convert] [--mode a1|r1c1]", file=sys.stderr)
        raise SystemExit(2)
    global MODE
    formulas = Path(args[0])
    checks = [a for a in args[1:] if a in ("--tokens", "--parse", "--convert")]
    if "--mode" in args:
        MODE = args[args.index("--mode") + 1]
    if not checks:
        checks = ["--tokens", "--parse"]

    output = []
    if "--tokens" in checks:
        n, m, diffs = compare_tokens(formulas)
        output.append({"check": "tokens", "csharp": n, "rust": m, "diff_count": len(diffs), "diffs": diffs})
    if "--parse" in checks:
        n, m, diffs = compare_parse(formulas)
        output.append({"check": "parse", "csharp": n, "rust": m, "diff_count": len(diffs), "diffs": diffs})
    if "--convert" in checks:
        n, m, diffs = compare_convert(formulas)
        output.append({"check": "convert", "csharp": n, "rust": m, "diff_count": len(diffs), "diffs": diffs})

    print(json.dumps(output, indent=2))


if __name__ == "__main__":
    main()
