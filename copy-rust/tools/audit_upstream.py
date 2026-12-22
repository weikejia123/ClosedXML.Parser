#!/usr/bin/env python3
"""Audit the upstream C# project (development-only, read-only).

Produces a machine-readable inventory at data/upstream-inventory.json and a
summary on stdout.  It never modifies the upstream files.

Run from copy-rust/:

    python3 tools/audit_upstream.py
"""

from __future__ import annotations

import json
import re
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = ROOT.parent
SRC = REPO / "src"


def category(path: Path) -> str:
    rel = path.relative_to(SRC)
    parts = rel.parts
    if parts[0] == "ClosedXML.Parser.Tests":
        return "tests"
    if parts[0] == "ClosedXML.Parser.Ast":
        return "ast"
    if parts[0] == "ClosedXML.ANTLR":
        return "antlr"
    if parts[0] == "ClosedXML.Parser.Function":
        return "azure-function"
    if parts[0] == "ClosedXML.Parser":
        if parts[1] == "Pratt":
            return "pratt"
        if parts[1] == "Rolex":
            return "rolex"
        return "parser"
    return "other"


TYPE_RE = re.compile(
    r"\b(public|internal)\s+(?:static\s+)?(?:readonly\s+)?(class|interface|enum|record|struct)\s+([A-Za-z_][A-Za-z0-9_]*)"
)


def main() -> None:
    files = sorted(SRC.rglob("*.cs"))
    records = []
    by_category = Counter()
    bytes_by_category = Counter()
    types = defaultdict(list)
    for path in files:
        text = path.read_text(encoding="utf-8-sig", errors="replace")
        cat = category(path)
        by_category[cat] += 1
        bytes_by_category[cat] += len(text.encode("utf-8"))
        found = [m.group(3) for m in TYPE_RE.finditer(text)]
        types[cat].extend(found)
        records.append(
            {
                "path": str(path.relative_to(REPO)),
                "category": cat,
                "bytes": len(text.encode("utf-8")),
                "types": found,
            }
        )

    data = {
        "file_count": len(files),
        "by_category": dict(by_category),
        "bytes_by_category": dict(bytes_by_category),
        "files": records,
    }
    out = ROOT / "data" / "upstream-inventory.json"
    out.write_text(json.dumps(data, indent=2), encoding="utf-8")

    print(f"upstream C# files: {len(files)}")
    for cat, count in sorted(by_category.items()):
        print(f"  {cat}: {count} files, {bytes_by_category[cat]} bytes")
    print("public/internal types by category:")
    for cat, names in sorted(types.items()):
        unique = sorted(set(names))
        print(f"  {cat}: {len(unique)} -> {', '.join(unique[:20])}")
    print(f"inventory: {out}")


if __name__ == "__main__":
    main()
