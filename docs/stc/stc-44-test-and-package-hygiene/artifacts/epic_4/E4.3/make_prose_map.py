#!/usr/bin/env python3
"""Write the E4.3 wave-2 prose map rows for one sub-cause (decisions.md section 21 D-15, D-17).

Reads the guard's hit list (`package_name_guard.py --hits`), keeps the counted hits of the named
sub-cause, and writes one map row per changed line to stdout (JSON lines; apply_prose_map.py
applies them). A line no rule handles is reported on stderr and gets no row.

Usage: python3 make_prose_map.py HITS.tsv SUB_CAUSE > rows.jsonl
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, "scripts")
import package_name_guard as guard  # noqa: E402

COUNTED = set(guard.COUNTED_CLASSES)
# --- D-15 prose rules: drop the package token and the card id, keep the rest of the sentence ---
PK=r"(?:SD-?\d+|sd-?\d+|[Tt]ranche-\d+(?:-[a-z]+)?)"
PKRE=re.compile(r"(?<![A-Za-z0-9])"+PK+r"(?![0-9])",re.I)
DOC=r"(?:`?[\w./-]+\.md`?(?: ?(?:§|row |rows )[\w.'§\-/]*)?|§[\w.'\-]+(?: [A-Z]+-?\d+)?)"

def lead_cut(v):
    """v starts with a package token: drop the citation prefix up to the first depth-0 ': ' or '. '."""
    depth=0; i=0
    while i<len(v):
        c=v[i]
        if c=='(': depth+=1
        elif c==')': depth=max(0,depth-1)
        elif depth==0 and v.startswith(': ',i): return v[i+2:]
        elif depth==0 and v.startswith('. ',i) and not re.match(r'.*\b(?:E\d+|§\d+)$', v[:i]): return v[i+2:]
        elif depth==0 and v.startswith('. ',i): return v[i+2:]
        i+=1
    return None

CARD_WORDS = r"(?:[ -](?:card-?\d+\S*|T\d+\w*|E\d[\w.]*|Epic [\w.-]+|F\d[\w.-]*|wave[- ]\d+(?:/\d+)*|round \d+|criterion [\w.]+|cycle \d+|`[A-Z]+-[\w-]+`))*"


def drop_tokens(p):
    """Remove a package token with its card words (and a possessive) from a phrase."""
    p = re.sub(r"(?:\bthe )?(?<![A-Za-z0-9/_.])" + PK + r"(?:-[A-Za-z0-9]+)*" + CARD_WORDS + r"(?:\\?'s)?\s*", "", p)
    return re.sub(r"  +", " ", p).strip()


def clean_paren(m):
    inner=m.group(1)
    if not PKRE.search(inner): return m.group(0)
    # "(SD-43: x)" -> "(x)"
    inner2=re.sub(r"^"+PK+r"(?:-[A-Za-z0-9]+)*(?:[ -]E[\w.]+)*(?: ?\([^()]*\))?: ","",inner)
    if inner2!=inner and not PKRE.search(inner2): return " ("+inner2+")"
    parts=[p.strip() for p in re.split(r'(?:[;,]| and | \+ )\s*',inner) if p.strip()]
    parts=[drop_tokens(p) if PKRE.search(p) else p for p in parts]
    parts=[p for p in parts if re.search(r"[A-Za-z0-9]{2}", p)]
    keep=[p for p in parts if not PKRE.search(p) and not re.fullmatch(DOC,p) and not re.fullmatch(r"(?:E\d[\w.]*|R\d+|OPERATOR [A-Z0-9 +-]+|operator rulings? [R\d, ]+)",p)]
    return " ("+", ".join(keep)+")" if keep else ""

def strip(v):
    o=v
    if re.match(PK,v,re.I):
        c=lead_cut(v)
        if c is not None and c:
            v=c[0].upper()+c[1:]
    v=re.sub(r" ?\(((?:[^()]|\([^()]*\))*)\)",clean_paren,v)
    v=re.sub(r"(?<=[.;)] )"+PK+r"(?:[ -]E[\w.]+)*(?: \([^()]*\))?: (\w)",lambda m:m.group(1).upper(),v)
    v=re.sub(r"(?<=[;,] )(?:rewritten|re-?run|re-?checked|moved|added|extended|widened|updated) (?:by |in )?"+PK+r"(?:[ -]E[\w.]+)*",lambda m:m.group(0).split()[0],v)
    v=re.sub(r" (?:in|by) "+PK+r"(?=[.,;])","",v)
    v=re.sub(r"\b(since|until|before|after) "+PK+r"(?: E[\w.]+)? (?=[a-z])",r"\1 then ",v)
    # a card id glued to the package token (SD31-E6-F4-003, SD34-AT-34-E6-001), with its possessive
    G = r"(?<![A-Za-z0-9\[])(?:SD|sd)-?\d+(?:-[A-Za-z0-9]+)+(?![\w\]])"
    v=re.sub(r"\b(?:by|from|in|per) (?:the )?"+G+r"(?:\\?'s)?(?=[;,)\"]|$)","",v)
    v=re.sub(r"\b(?:the )?"+G+r"\\?'s ","",v)
    v=re.sub(G+r",? ?","",v)
    v=v.replace("`` ", "").replace("``", "")
    v=re.sub(r"  +"," ",v)
    v=re.sub(r" ([,;:.)])(?=[\s\"']|$)",r"\1",v)
    return v


JSON_STR = re.compile(r'"((?:[^"\\]|\\.)*)"')


def rewrite_json_strings(text):
    """Every JSON string on the line that is prose (holds a space) and names a package."""
    return JSON_STR.sub(lambda m: '"' + strip(m.group(1)) + '"'
                        if " " in m.group(1) and PKRE.search(m.group(1)) else m.group(0), text)


def rule_json_prose(path, text):
    """A row is written when the line holds fewer package names than before (a partial clean counts)."""
    new = rewrite_json_strings(text)
    left = len(guard.NAME_RE.findall(new))
    if left:
        print(f"PARTIAL {path}: {left} left", file=sys.stderr)
    return new, len(guard.NAME_RE.findall(new)) < len(guard.NAME_RE.findall(text))


_SEGS = {}


def string_spans_on_line(path, n):
    """(start, end) column spans of the guard lexer's string segments on line n (1-based)."""
    if path not in _SEGS:
        text = Path(path).read_text()
        lang = guard.language(path, text)
        starts = [0] + [m.end() for m in re.finditer("\n", text)]
        _SEGS[path] = (starts, [s for s in guard.lex(text, lang) if s[2] == guard.STRING], len(text))
    starts, segs, total = _SEGS[path]
    a = starts[n - 1]
    b = starts[n] - 1 if n < len(starts) else total
    return [(max(s, a) - a, min(e, b) - a) for s, e, _k, _f in segs if s < b and e > a]


def rule_code_prose(path, text, n):
    """Prose inside a code string literal (the part on this line) that names a package. A literal
    with no space on the line is a value, not prose, and is left for a value map."""
    out, last = [], 0
    for a, b in string_spans_on_line(path, n):
        part = text[a:b]
        out.append(text[last:a])
        if " " in part and PKRE.search(part):
            q = re.match(r'^(?:b?r#*"|b?"|[\'"`]{1,3})?', part).group()  # keep the opening quote out of the prose
            part = q + strip(part[len(q):])
        out.append(part)
        last = b
    out.append(text[last:])
    new = "".join(out)
    if guard.NAME_RE.search(new):
        print(f"PARTIAL {path}:{n}", file=sys.stderr)
    return new, len(guard.NAME_RE.findall(new)) < len(guard.NAME_RE.findall(text))


PROVENANCE_PKG = re.compile(r"^provenance=programs/codex/requirements/\S*$")


def hit_lines(hits_tsv, select):
    lines = defaultdict(set)
    for row in open(hits_tsv).read().splitlines()[1:]:
        path, line, cls, _match = row.split("\t")
        if cls in COUNTED and int(line) > 0 and select(path):
            lines[path].add(int(line))
    return lines


def rule_p(path, text):
    """Fixture provenance= that only points at a package document: drop the line."""
    if PROVENANCE_PKG.match(text) and guard.NAME_RE.search(text):
        return None, True
    return text, False


RULES = {
    "P": (lambda p: p.startswith("tests/fixtures/"), rule_p),
    "U": (lambda p: p == "apps/desktop/scripts/ui-smoke/spec.json", rule_json_prose),
    "D": (lambda p: p.startswith("data/") and p.endswith(".json"), rule_json_prose),
    "S": (lambda p: p.endswith((".rs", ".ts", ".tsx", ".py", ".mjs", ".sh")) and not p.startswith("data/"),
          rule_code_prose),
}


def main():
    hits_tsv, sub = sys.argv[1], sys.argv[2]
    select, rule = RULES[sub]
    unhandled = 0
    for path, nums in sorted(hit_lines(hits_tsv, select).items()):
        lines = Path(path).read_text().split("\n")
        for n in sorted(nums):
            old = lines[n - 1]
            new, ok = rule(path, old, n) if rule is rule_code_prose else rule(path, old)
            if not ok:
                unhandled += 1
                print(f"UNHANDLED {path}:{n}: {old[:160]}", file=sys.stderr)
                continue
            print(json.dumps({"sub_cause": sub, "path": path, "line": n, "old": old, "new": new}))
    print(f"unhandled {unhandled}", file=sys.stderr)


if __name__ == "__main__":
    main()
