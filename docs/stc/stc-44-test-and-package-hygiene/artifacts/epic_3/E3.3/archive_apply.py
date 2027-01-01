#!/usr/bin/env python3
"""Archive the approved rows of a delete list: `git mv` each to archived-tests/<path>, write INVENTORY.tsv.

  archive_apply.py DELETE_LIST.md DATE

DELETE_LIST.md is the operator-approved table (`| # | Path | What it checked | Why its job is done |
What still covers the behaviour |`). Every row is moved; the commit column of INVENTORY.tsv is written
`pending` and filled by the commit that follows the move.
"""
import subprocess, sys
from pathlib import Path

ROOT = Path(subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True,
                           check=True).stdout.strip())
ARCHIVE = ROOT / "archived-tests"
HEADER = ["original_path", "archive_path", "what_it_checked", "why_archived", "still_covered_by", "date", "commit"]


def rows(md):
    out = []
    for line in Path(md).read_text().splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 5 and cells[0].isdigit():
            out.append([c.strip("`") if i == 1 else c for i, c in enumerate(cells)])
    return out


def main():
    md, date = sys.argv[1], sys.argv[2]
    table = rows(md)
    inv = ["\t".join(HEADER)]
    for _n, path, what, why, covered in table:
        dest = Path("archived-tests") / path
        (ROOT / dest).parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "mv", path, str(dest)], cwd=ROOT, check=True)
        inv.append("\t".join([path, str(dest), what, why, covered, date, "pending"]))
    (ARCHIVE / "INVENTORY.tsv").write_text("\n".join(inv) + "\n")
    print(f"archived {len(table)} rows", file=sys.stderr)


if __name__ == "__main__":
    main()
