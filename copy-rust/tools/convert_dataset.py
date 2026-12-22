#!/usr/bin/env python3
"""Convert upstream CSV test datasets to self-contained text fixtures.

The upstream `DataSetTests` uses CsvHelper with no header row.  This tool
unquotes the first CSV column and writes one formula per line, so the Rust
tests do not need a CSV dependency.  It is deterministic and preserves order.

Run from copy-rust/ with the fork's upstream datasets available at
../src/ClosedXML.Parser.Tests/data (development only):

    python3 tools/convert_dataset.py
"""

from __future__ import annotations

import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
UPSTREAM = ROOT.parent / "src" / "ClosedXML.Parser.Tests" / "data"
OUT = ROOT / "fixtures" / "formulas"


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for dataset in ("enron", "euses", "contributions"):
        source_dir = UPSTREAM / dataset
        if not source_dir.is_dir():
            raise SystemExit(f"missing upstream dataset: {source_dir}")
        for source in sorted(source_dir.glob("*.csv")):
            with source.open(encoding="utf-8", newline="") as fh:
                rows = list(csv.reader(fh))
            target = OUT / f"{dataset}-{source.stem}.txt"
            with target.open("w", encoding="utf-8", newline="\n") as fh:
                for row in rows:
                    if row:
                        fh.write(row[0] + "\n")
            print(f"{source.name}: {len(rows)} rows -> {target.name}")


if __name__ == "__main__":
    main()
