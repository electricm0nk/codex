#!/usr/bin/env python3
"""The lead's return check for a dispatched card. Exit 1 on any refusal.

  receipt_return_check.py <receipt.md> <base-sha> <sha>

Refuses (1) a `Does not cover` item that names neither a card id of the package's kanban.md nor
"needs no card" with a reason, (2) a file in base..sha that is not in the card's files_you_own.txt (as a path, or as
the redaction line files_you_own.py prints for a path that holds a guarded word),
its own receipt/evidence folder, kanban.md, progress.md, a retro events file, the generated test inventories, or named in the receipt
as a fence exit, (3) a card with no files_you_own.txt, (4) a board row with no resolvable commit SHA.
The package is the receipt's grandparent-of-grandparent folder (<pkg>/artifacts/<epic>/<ID>_cycle_receipt.md).
"""
import hashlib, re, subprocess, sys
from pathlib import Path

REDACTION = re.compile(r"<existing path redacted: holds a guarded word; sha256 ([0-9a-f]{12})>")


def git(repo, *a):
    return subprocess.run(["git", "-C", str(repo), *a], capture_output=True, text=True)


def check(receipt, base, sha):
    receipt = Path(receipt).resolve()
    card = receipt.name.removesuffix("_cycle_receipt.md")
    pkg = receipt.parents[2]
    repo = Path(git(receipt.parent, "rev-parse", "--show-toplevel").stdout.strip())
    rel = lambda p: p.relative_to(repo).as_posix()
    text = receipt.read_text()
    fence = "\n".join(l for l in text.splitlines() if re.search(r"fence exit", l, re.I))
    errs = []
    kanban = (pkg / "kanban.md").read_text()
    ids = set(re.findall(r"^\| (\S+) \|", kanban, re.M))

    m = re.search(r"^- \*\*Does not cover:\*\*(.*)$", text, re.M)
    if not m:
        errs.append("receipt has no `Does not cover` field")
    else:
        body = m.group(1).strip()
        items = [i for i in re.split(r"\s*\((?:\d+|[a-z])\)\s", " " + body) if i.strip()]
        for n, item in enumerate(items, 1):
            if re.fullmatch(r"\W*(none|n/a)\b.*", item.strip(), re.I) and len(items) == 1:
                continue
            named = {t for t in re.findall(r"\b[A-Z]+\d+(?:\.(?:\d+|MC))?\b", item) if t in ids and t != card}
            if not named and not re.search(r"needs no card\W+\w+", item, re.I):
                errs.append(f"Does-not-cover item {n} names no card and no 'needs no card' reason: {item.strip()[:90]}")

    row = re.search(rf"^\| {re.escape(card)} \|.*$", kanban, re.M)
    shas = re.findall(r"\b[0-9a-f]{7,40}\b", row.group(0).split("|")[-2]) if row else []
    if not row:
        errs.append(f"no kanban row for {card}")
    elif not any(git(repo, "cat-file", "-e", s + "^{commit}").returncode == 0 for s in shas):
        errs.append(f"board row of {card} carries no resolvable commit SHA")

    fyo = pkg / "artifacts" / receipt.parent.name / card.lower() / "files_you_own.txt"
    owned = set()
    if not fyo.exists():
        errs.append(f"no files_you_own.txt at {rel(fyo)}")
    else:
        owned = {l[2:].strip() for l in fyo.read_text().splitlines() if l.startswith("  ")}
    # files_you_own.py prints a path that holds a guarded word as a redaction line with the first 12 hex
    # digits of the path's SHA-256; the file is owned when that exact value is on a line of this card's list.
    redacted = {m.group(1) for l in owned if (m := REDACTION.fullmatch(l))}
    diff = git(repo, "diff", "--name-only", f"{base}..{sha}")
    if diff.returncode:
        errs.append(f"git diff {base}..{sha} failed")
    always = {rel(pkg / "kanban.md"), rel(pkg / "progress.md"), rel(receipt),
              "docs/testing/test-inventory.tsv", "docs/testing/test-inventory.md", "docs/testing/ui-smoke-inventory.md"}
    evidence = rel(fyo.parent) + "/"
    for f in diff.stdout.split():
        if f in owned or hashlib.sha256(f.encode()).hexdigest()[:12] in redacted or f in always or f.startswith(evidence) or re.fullmatch(r"docs/retro/events/[^/]+\.jsonl", f) or f in fence:
            continue
        errs.append(f"file outside the closure list and not named as a fence exit: {f}")
    return errs


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    errs = check(*sys.argv[1:])
    print("\n".join(f"REFUSED: {e}" for e in errs) or "OK")
    sys.exit(1 if errs else 0)
