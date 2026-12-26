"""The last pass of a system book's run (system lane, `book_lane.run_system`): after the writers, every record of the
book is finished from its PCGen rows. It runs for a book of `system_lane.SYSTEMS` only; no Pathfinder or Starfinder
record is ever read or written here.

- `.MOD` rows (F3) of the book or of a book it needs are merged into the record they change: the record keeps the
  cited row's own `raw_tokens` verbatim, lists each `.MOD` row in `data.mods` (path, line, raw tokens) and holds the
  result in `data.effective_tokens` (PCGen `.MOD` meaning: tokens add; `X:.CLEAR`/`X:.CLEARALL` clear every `X`,
  `X:.CLEAR.v` takes `v` out of each `X`, `PRE:.CLEAR` clears every prerequisite). `description` (H6) joins the
  real text (cut at its first `|`) of every DESC of the effective tokens that has no PRE part, in order; with none
  such, the first real DESC; `completeness` is `full` only when there is one.
- `.COPY=` rows (F4): `data.copy_of` names the base (key, path, line) and `data.effective_tokens` holds the base row's
  tokens with the copy row's own tokens applied as a `.MOD` (then the `.MOD` rows of the new key).
- Class records (F11): `data.class_lines` holds the lines under the class's `CLASS:` row (its other `CLASS:` lines,
  level lines, `SUBCLASS` lines): line number, first field (`head`), raw tokens; a class `.MOD` entry holds its own.
- Product Identity (F1, F2): every name the book (and the books it needs) marks `NAMEISPI:YES`, and the printed name
  of a record renamed for it, is redacted as a whole word in every string of the record (name, key, description,
  each token, the source key) and in the record's file name. The marker replaces only the matched words.

`finish_book(root, corpus, units, ctx)` rewrites the records under `root` in place and returns a report.
"""
from __future__ import annotations

import json
import os
import re

MARKER = "[redacted PI]"
PATH_FIELDS = ("path", "pcgen_path")
# a PCGen path or file name inside a string (`35e/x/y.lst`, `$PCGEN_CORPUS_ROOT/35e/x.pcc`, `x_feats.lst:30`)
FILE_REF = re.compile(r"((?:\$PCGEN_CORPUS_ROOT/)?[\w./\-]*\.(?:lst|pcc)\b)")
SKIP_FILES = ("LICENSE.json", "book.json")
SKIP_DIRS = ("_parity", "_settled")


class Context:
    """What the pass knows of the book beyond its records: `pi_names`, the names to redact in every record; `mods`,
    the `ModIndex` of the book's and its needs' files."""

    def __init__(self, pi_names=(), mods=None, corpus=None, system_files=None, pi_narrow=None, defined_vars=()):
        self.defined_vars = frozenset(v.lower() for v in defined_vars)  # F2: the book's DEFINE: variables
        self.pi_names = sorted({n for n in pi_names if n and n.strip()}, key=lambda n: (-len(n), n))
        # G3d: a marked name that is a rules word -> the rows that mark it (redacted in those records only)
        self.pi_narrow = {n: {(p, int(l)) for p, l in w} for n, w in (pi_narrow or {}).items()}
        self.mods = mods or ModIndex({}, {})
        self._corpus, self._system_files, self._system = corpus, system_files, None

    def system_rows(self):
        """The declaring rows of `system_files` (built once, on the first miss): the `.COPY=` base after the book's
        own loaded files (H2: the loaded files of its needed books, then the SRD books; `book_lane.copy_base_files`)."""
        if self._system is None:
            self._system = mod_index(self._corpus, self._system_files) if self._corpus and self._system_files \
                else ModIndex({}, {})
        return self._system


def row_tokens(line: str) -> list[dict]:
    """`ingest_generic_kind.row_tokens`: skip the identity column, split each other field on its first `:`."""
    out = []
    for field in [f.strip() for f in line.split("\t") if f.strip()][1:]:
        key, _sep, value = field.partition(":")
        out.append({"key": key, "value": value})
    return out


def desc_value(tokens):
    return next((t["value"] for t in tokens if t["key"] == "DESC"), None)


def _read(path: str) -> str:
    """T4 (c): a data file as text, UTF-8 or else Windows-1252 (`system_lane.decode`)."""
    import system_lane as S
    return S.read_file(path)


def read_line(path: str, line: int) -> str:
    try:
        lines = _read(path).split("\n")
    except OSError:
        return ""
    return lines[line - 1] if 1 <= line <= len(lines) else ""


def tag_group(tag: str) -> str:
    return tag


def mod_head(first: str) -> tuple[str, list[dict]]:
    """K3: a `.MOD` identity column with tokens after a space (`CLASS:X.MOD PRE:.CLEAR`, PCGen data written with a
    space for a tab): (the `.MOD` column, the tokens after it); any other column: (itself, [])."""
    m = re.match(r"^(\S.*?\.MOD)\s+([A-Z!][A-Z0-9]*:.*)$", first.strip())
    if not m:
        return first, []
    return m.group(1), [{"key": k, "value": v} for k, _s, v in (x.partition(":") for x in
                                                                    re.split(r"\s+(?=!?[A-Z][A-Z0-9]*:)", m.group(2)))]


def mod_target(first: str):
    """(key, category or None) a `.MOD` row's identity column names, else None."""
    first = mod_head(first)[0].strip()
    if not first.endswith(".MOD"):
        return None
    base, cat = first[:-len(".MOD")], None
    if base.startswith("CATEGORY=") and "|" in base:
        cat, base = base[len("CATEGORY="):].split("|", 1)
    for p in ("CLASS:",):
        if base.startswith(p):
            base = base[len(p):]
    return base.strip(), (cat.strip() if cat else None)


class ModIndex:
    """`tags`: data-root path -> `.pcc` tag; `by_key`: (tag, key lowercased) -> the `.MOD` rows naming it, in
    file-list order then line order: dicts of path, line, category, raw_tokens; `rows`: (tag, name or key
    lowercased) -> the declaring rows (path, line, the row), for a `.COPY=` base (F4)."""

    def __init__(self, tags, by_key, rows=None):
        self.tags, self.by_key, self.rows = tags, by_key, rows or {}


def mod_index(corpus: str, files) -> ModIndex:
    """`files`: (data-root path, `.pcc` tag) of the book's own files and of its needs' files."""
    tags, by_key, rows = {}, {}, {}
    for rel, tag in files:
        tags.setdefault(rel, tag)
        try:
            text = _read(os.path.join(corpus, rel))
        except OSError:
            continue
        for n, line in enumerate(text.split("\n"), 1):
            first = line.split("\t", 1)[0].strip()
            if not first or first.startswith("#"):
                continue
            target = mod_target(first)
            if target is None:
                if first.endswith(".FORGET") or (re.match(r"^[A-Z0-9]+:", first) and not first.startswith("CLASS:")):
                    continue
                names = row_names(first.split(".COPY=", 1)[1] if ".COPY=" in first else first, line.split("\t")[1:])
                for nm in names:  # a copy row answers to its new name only
                    rows.setdefault((tag_group(tag), nm.lower()), []).append((rel, n, line))
                continue
            key, cat = target
            by_key.setdefault((tag_group(tag), key.lower()), []).append(
                {"path": rel, "line": n, "category": cat, "raw_tokens": mod_head(first)[1] + row_tokens(line)})
    return ModIndex(tags, by_key, rows)


def _clears(key: str, value: str):
    """None, or (key matcher, value to take out or None for all)."""
    if value in (".CLEAR", ".CLEARALL") or value.startswith(".CLEARALL"):
        what = None
    elif value.startswith(".CLEAR."):
        what = value[len(".CLEAR."):]
    else:
        return None
    if key == "PRE":
        return (lambda k: k.lstrip("!").startswith("PRE")), what
    return (lambda k, key=key: k == key), what


def class_block(path: str, line: int) -> list[dict]:
    """F11: the lines of a class file under the `CLASS:` (or class `.MOD`) row at `line`, up to the next `CLASS:`
    row of another class or a class `.MOD` row: the class's further `CLASS:` lines, its numbered level lines, its
    `SUBCLASS`/`SUBCLASSLEVEL`/`SUBSTITUTION...` lines. Each: line number, its first field (`head`), raw tokens."""
    try:
        lines = _read(path).split("\n")
    except OSError:
        return []
    start = lines[line - 1].split("\t", 1)[0].strip() if 1 <= line <= len(lines) else ""
    name = start[len("CLASS:"):].strip() if start.startswith("CLASS:") else ""
    if name.endswith(".MOD"):
        name = None  # a .MOD block: it ends at the next CLASS: row of any kind
    out = []
    for n in range(line + 1, len(lines) + 1):
        raw = lines[n - 1]
        first = raw.split("\t", 1)[0].strip()
        if not first or first.startswith("#"):
            continue
        if first.startswith("CLASS:"):
            if name is None or first[len("CLASS:"):].strip() != name:
                break
        out.append({"line": n, "head": first, "raw_tokens": row_tokens(raw)})
    return out


# H7: tokens that hold one value: a later value (a `.MOD` row, a `.COPY=` row's own) replaces the earlier one.
# The H7 hand list is kept for every tag; M1 adds the tokens derived from the PCGen Java source per tag
# (`scripts/single_value_tokens.tsv`, made by `scripts/derive_single_value_tokens.py`).
SINGLE_VALUE = ("SOURCEPAGE", "SIZE", "FACE", "REACH", "COST", "WT", "TARGETAREA", "RANGE", "MOVE")
SINGLE_VALUE_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "single_value_tokens.tsv")
_SINGLE_ROWS = None


def single_value_rows() -> frozenset:
    """M1: (tag, token) of every derived single-value token; tag `*` for a token of every kind."""
    global _SINGLE_ROWS
    if _SINGLE_ROWS is None:
        rows = set()
        for line in open(SINGLE_VALUE_FILE, encoding="utf-8"):
            if line.strip() and not line.startswith("#"):
                tag, tok = line.rstrip("\n").split("\t")[:2]
                rows.add((tag, tok))
        _SINGLE_ROWS = frozenset(rows)
    return _SINGLE_ROWS


def is_single_value(key: str, tag: str | None = None) -> bool:
    rows = single_value_rows()
    return key in SINGLE_VALUE or ("*", key) in rows or (tag is not None and (tag_group(tag), key) in rows)


def apply_mod(tokens: list[dict], mod_tokens: list[dict], tag: str | None = None) -> list[dict]:
    """PCGen `.MOD` meaning over raw tokens (module docstring); H7/M1: a single-value token (`is_single_value` for
    the row's tag) replaces its earlier value."""
    out = [dict(t) for t in tokens]
    for t in mod_tokens:
        clear = _clears(t["key"], t["value"])
        if clear is None:
            if is_single_value(t["key"], tag):
                out = [o for o in out if o["key"] != t["key"]]
            out.append(dict(t))
            continue
        match, what = clear
        kept = []
        for o in out:
            if not match(o["key"]):
                kept.append(o)
            elif what is not None:
                parts = [p for p in o["value"].split("|") if p != what]
                if parts and parts != [""]:
                    kept.append({"key": o["key"], "value": "|".join(parts)})
        out = kept
    return out


def drop_twins(tokens: list[dict]) -> list[dict]:
    """G2: each exact (key, value) twin after the first is dropped; tokens that differ are kept, in order. (H7: a
    later single-value token replaces the earlier one in `apply_mod`.)"""
    seen, out = set(), []
    for t in tokens:
        k = (t["key"], t["value"])
        if k not in seen:
            seen.add(k)
            out.append(t)
    return out


def real_text(value):
    """The display text of a DESC value: before its first `|`; None for `.CLEAR` forms, a bare `%1`, or blank."""
    if value is None:
        return None
    text = value.split("|", 1)[0].strip()
    if not text or text.startswith(".CLEAR") or not re.search(r"[A-Za-z]", re.sub(r"%\d*", "", text)):
        return None
    return text


def first_real_desc(tokens):
    return next((real_text(t["value"]) for t in tokens if t["key"] == "DESC" and real_text(t["value"])), None)


def has_pre(value: str) -> bool:
    """H6: a DESC value with a PRE part (`text|...|PRECLASS:1,Wizard=1`, `!PRE...`) is shown only on a condition."""
    return any(re.match(r"^!?PRE[A-Z]*:", p.strip()) for p in (value or "").split("|")[1:])


def description_text(tokens):
    """H6: the real text of every DESC token that has no PRE part, in token order, joined by one space; with none
    such, the first real DESC."""
    parts = [real_text(t["value"]) for t in tokens if t["key"] == "DESC" and not has_pre(t["value"])
             and real_text(t["value"])]
    return " ".join(parts) if parts else first_real_desc(tokens)


PLURAL_MIN = 3  # fix lane 6 G1: a flagged name of 3 letters or more is matched with a plural or possessive ending too
PLURAL_RE = r"(?:e?s)?"  # `s`, `es`; `'s` and `s'` are the name (or its plural) and a mark, so the whole word still ends


def plural_ok(name: str) -> bool:
    """G1: the name has `PLURAL_MIN` letters or digits or more, so its plural (`s`, `es`) is a match too."""
    return len(re.sub(r"[\W_]", "", name or "")) >= PLURAL_MIN


_PATTERNS: dict[tuple, re.Pattern] = {}


def _name_regex(name: str) -> str:
    """G3a: a name's words joined by any run of marks that are no letter or digit (spaces, `_`, `-`, `.`): `Saffron Road`
    matches `Saffron_Road`, `Ostrevan Wheelgun` matches `Ostrevan.Wheelgun` (the gate's rule, `book_lane._norm`).
    Inside a word the name is matched as written (`Bear's`)."""
    words = [w for w in re.split(r"[\s_\-]+", name.strip()) if w]
    return r"[\W_]+".join(re.escape(w) for w in words) + (PLURAL_RE if plural_ok(name) else "")


def _pattern(names) -> re.Pattern | None:
    key = tuple(names)
    if not key:
        return None
    if key not in _PATTERNS:
        alts = "|".join(_name_regex(n) for n in sorted(set(key), key=lambda n: (-len(n), n)))
        # G3a: `_` is a word break (`Favored Bonus__Saffron_Road`): a word is letters and digits only
        _PATTERNS[key] = re.compile(rf"(?<![^\W_])(?:{alts})(?![^\W_])", re.IGNORECASE)
    return _PATTERNS[key]


def redact_text(text: str, names) -> tuple[str, bool]:
    """Each name of `names`, as a whole word (case ignored, the longest first), replaced by the marker."""
    pat = _pattern(names)
    if pat is None or not isinstance(text, str):
        return text, False
    out = pat.sub(MARKER, text)
    return out, out != text


def _redact_any(value, names):
    if isinstance(value, str):
        return redact_text(value, names)
    if isinstance(value, list):
        changed, out = False, []
        for v in value:
            nv, c = _redact_any(v, names)
            out.append(nv)
            changed |= c
        return out, changed
    if isinstance(value, dict):
        changed, out = False, {}
        token = set(value) == {"key", "value"}
        for k, v in value.items():
            if k in PATH_FIELDS or (token and k == "key"):  # G3c: a path, or the key of a token, is never redacted
                out[k] = v
                continue
            nv, c = _redact_any(v, names)
            out[k] = nv
            changed |= c
        return out, changed
    return value, False


NARROW_FIELDS = ("name", "key", "description")

# Fix lane 5 F2 (R2): a flagged name glued into a longer word of a formula (`<name>SR`, `Val<name>`). A prose
# string (these token keys, and a record's name, key and description) is read only in its formula part, after its
# first `|` (`SAB:Resist (Su) [SR: %]|<var>`, `DESC:... %1|<var>`); every other token value is read whole.
PROSE_KEYS = frozenset({"DESC", "BENEFIT", "TEMPDESC", "SAB", "SPROP", "ASPECT", "INFO", "OUTPUTNAME"})
GLUED_MIN = 4  # a shorter flagged name is glued only inside a variable the book defines
_WORD_RUN = re.compile(r"[A-Za-z0-9]+")
DEFINE_VAR = re.compile(r"(?:^|\t)DEFINE:([A-Za-z0-9_]+)\|")


def glued_key(word: str) -> str:
    """F2: the neutral key that stands for a word holding a flagged name: the same word (case ignored) gives the same
    key in every record and book, so a `DEFINE:` and the formulas that read it still agree."""
    import hashlib
    return "CodexVar" + hashlib.sha1(word.lower().encode("utf-8")).hexdigest()[:10]


COMPOUND = re.compile(r"[a-z][A-Z]|[A-Za-z][0-9]|[0-9][A-Za-z]")


def glued_word(word: str, names, defined) -> bool:
    """F2: the word is a formula word that holds a flagged name glued to letters or digits (the word is longer than
    the name). A formula word: a variable of `defined` (lowercased), or for a name of `GLUED_MIN` letters or more a
    compound word (`COMPOUND`: a capital after a small letter, or letters and digits: `<Name>SR`, `<Name>Control1`);
    an ordinary word that happens to hold the letters (`Academic`, `Friendship`) is not one."""
    low = word.lower()
    formula = low in defined or bool(COMPOUND.search(word))
    if not formula:
        return False
    for n in names:
        nl = n.lower()
        if " " in nl or not nl.isalnum() or len(low) <= len(nl) or nl not in low:
            continue
        if low in defined or len(nl) >= GLUED_MIN:
            return True
    return False


def redact_glued_text(text: str, names, defined=frozenset(), prose: bool = False) -> tuple[str, bool]:
    """F2: each word of `text` (letters and digits) that holds a glued flagged name (`glued_word`) replaced by its
    `glued_key`; a prose string only after its first `|`."""
    if not isinstance(text, str) or not names:
        return text, False
    head, sep, tail = text.partition("|") if prose else ("", "", text)
    if prose and not sep:
        return text, False
    new = _WORD_RUN.sub(lambda m: glued_key(m.group(0)) if glued_word(m.group(0), names, defined) else m.group(0),
                        tail)
    return head + sep + new, new != tail


def _glued_any(value, names, defined, prose=False):
    if isinstance(value, str):
        return redact_glued_text(value, names, defined, prose)
    if isinstance(value, list):
        changed, out = False, []
        for v in value:
            nv, c = _glued_any(v, names, defined, prose)
            out.append(nv)
            changed |= c
        return out, changed
    if isinstance(value, dict):
        changed, out = False, {}
        token = set(value) == {"key", "value"}
        tprose = token and str(value.get("key", "")).upper() in PROSE_KEYS
        for k, v in value.items():
            if k in PATH_FIELDS or (token and k == "key"):
                out[k] = v
                continue
            nv, c = _glued_any(v, names, defined, tprose if token else prose)
            out[k] = nv
            changed |= c
        return out, changed
    return value, False


def redact_glued_record(rec: dict, names, defined=frozenset()) -> set[str]:
    """F2: `redact_glued_text` over every string of the record's `data` and its `source.record_key` (path fields and
    token keys never); the name, key and description are prose. Marks the record as `redact_record` does."""
    hit: set[str] = set()
    data = rec.get("data") or {}
    for field in list(data):
        nv, c = _glued_any(data[field], names, defined, field in NARROW_FIELDS)
        if c:
            data[field] = nv
            hit.add(field)
    src = rec.get("source") or {}
    if isinstance(src.get("record_key"), str):
        src["record_key"], c = redact_glued_text(src["record_key"], names, defined, True)
        if c:
            hit.add("key")
    if hit:
        fields = [f for f in (rec.get("pi_field") or "").split(",") if f]
        fields += sorted(f for f in hit if f not in fields)
        rec["pi_field"] = ",".join(fields)
        rec["pi_marker"] = "redacted"
        rec["license"] = "PI-REDACTED"
    return hit


OWN_NAME_MIN = 6  # pi_scrub._MIN_NORMALIZED_NEEDLE_LEN: a shorter own name or key segment is no needle


def own_name_tokens(tokens, name, key, neutral_name=None):
    """Fix lane 5 F3 (R2), in place of `pi_scrub.scrub_name_pi_tokens` for a system book: in a record whose own name
    is flagged, each place a token value holds the name (its `name`, its `key`, a `~` part of the key; letters and
    digits in order, any marks between) is replaced by the marker, or, when it is glued into a longer word, that
    word by its `glued_key`. The rest of the token is kept. No fixed term list (R1, R3). `(tokens, any replaced)`."""
    needles = set()
    for s in [name, key] + (re.split(r"\s*~\s*", key) if key else []):
        norm = re.sub(r"[^a-z0-9]", "", (s or "").lower())
        if len(norm) >= OWN_NAME_MIN:
            needles.add(norm)
    pats = [re.compile(r"[\W_]*".join(re.escape(c) for c in n), re.IGNORECASE)
            for n in sorted(needles, key=lambda n: (-len(n), n))]
    out, hit = [], False

    def sub(value):
        for pat in pats:
            pos, parts = 0, []
            for m in pat.finditer(value):
                a, b = m.start(), m.end()
                if a < pos:
                    continue
                if (a and value[a - 1].isalnum()) or (b < len(value) and value[b].isalnum()):
                    while a and value[a - 1].isalnum():
                        a -= 1
                    while b < len(value) and value[b].isalnum():
                        b += 1
                    rep = glued_key(re.sub(r"[^A-Za-z0-9]", "", value[a:b]))
                else:
                    rep = MARKER
                parts.append(value[pos:a] + rep)
                pos = b
            value = "".join(parts) + value[pos:]
        return value
    for t in tokens:
        v = t.get("value")
        nv = sub(v) if isinstance(v, str) and v and pats else v
        hit |= nv != v
        out.append({**t, "value": nv})
    return out, hit


def book_variables(corpus: str, pcc: str) -> frozenset:
    """F2: the variables the book defines (`DEFINE:<name>|` in a row of its own files), lowercased."""
    import system_lane as S
    out = set()
    for r in S.owned_files(corpus, pcc):
        out |= {m.group(1).lower() for m in DEFINE_VAR.finditer(_read(os.path.join(corpus, r["path"])))}
    return frozenset(out)


def redact_record(rec: dict, names, narrow=()) -> set[str]:
    """Redact `names` in every string of the record's `data` and its `source.record_key`, never in a path field or
    a token's key (G3c); `narrow` (G3d: a marked name that is also a rules word of the system) only in `name`,
    `key`, `description` and `source.record_key`. Returns the fields hit (`name`, `key`, `description`,
    `raw_tokens`, or the other `data` field names)."""
    hit: set[str] = set()
    data = rec.get("data") or {}
    for field in list(data):
        nv, c = _redact_any(data[field], names)
        if narrow and field in NARROW_FIELDS:
            nv, c2 = _redact_any(nv, narrow)
            c |= c2
        if c:
            data[field] = nv
            hit.add(field)
    src = rec.get("source") or {}
    if isinstance(src.get("record_key"), str):
        src["record_key"], c = redact_text(src["record_key"], list(names) + list(narrow))
        if c:
            hit.add("key")
    if hit:
        fields = [f for f in (rec.get("pi_field") or "").split(",") if f]
        fields += sorted(f for f in hit if f not in fields)
        rec["pi_field"] = ",".join(fields)
        rec["pi_marker"] = "redacted"
        rec["license"] = "PI-REDACTED"
    return hit


def slug(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", text.lower()).strip("_") or "unnamed"


def records(root: str):
    if not os.path.isdir(root):
        return
    for kind in sorted(os.listdir(root)):
        kd = os.path.join(root, kind)
        if not os.path.isdir(kd) or kind in SKIP_DIRS:
            continue
        for dirpath, dirs, files in os.walk(kd):
            dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
            for f in sorted(files):
                if f.endswith(".json") and f not in SKIP_FILES:
                    yield kind, os.path.join(dirpath, f)


def _file_needs_rename(stem: str, names) -> bool:
    """The file name holds a name as a whole word; G1: with a plural ending too, for a name of 3 letters or more."""
    padded = f"_{stem}_"
    return any(re.search("_" + re.escape(slug(n)) + (PLURAL_RE if plural_ok(n) else "") + "_", padded) for n in names)


# --- the book's Product Identity list (F2) ------------------------------------------------------------------------

_ROW_PREFIXES = ("CLASS:", "SUBCLASS:", "SUBSTITUTIONCLASS:")


def row_names(first: str, fields) -> list[str]:
    """The names a row answers to: its identity column without the `CLASS:`/`CATEGORY=x|` head and the `.MOD`,
    `.COPY=`, `.FORGET` tails (both sides of a `.COPY=`), and its `KEY:`."""
    first = first.strip()
    for p in _ROW_PREFIXES:
        if first.startswith(p):
            first = first[len(p):]
    if first.startswith("CATEGORY=") and "|" in first:
        first = first.split("|", 1)[1]
    out = []
    if ".COPY=" in first:
        out += [x.strip() for x in first.split(".COPY=", 1)]
    else:
        for tail in (".MOD", ".FORGET"):
            if first.endswith(tail):
                first = first[:-len(tail)]
        out.append(first.strip())
    out += [f.strip()[len("KEY:"):].strip() for f in fields if f.strip().startswith("KEY:")]
    return [n for n in out if n]


def pi_row_names(first: str, fields) -> list[str]:
    """G3b: the names of a row marked `NAMEISPI:YES`: `row_names` (identity column, `KEY:`), its `OUTPUTNAME:`, and
    each of them without a trailing ` (...)` part (`To Hear the Song of Our Queen (Ivvel)` also names
    `To Hear the Song of Our Queen`). A name with no letter outside `[...]` (`[NAME]`) is none."""
    out = list(row_names(first, fields))
    out += [f.strip()[len("OUTPUTNAME:"):].strip() for f in fields if f.strip().startswith("OUTPUTNAME:")]
    out += [re.sub(r"\s*\([^()]*\)\s*$", "", n) for n in out]
    keep = []
    for n in out:
        n = n.strip()
        if n and re.search(r"[A-Za-z]", re.sub(r"\[[^\]]*\]", "", n)) and n not in keep:
            keep.append(n)
    return keep


def file_pi_marks(path: str, rel: str) -> dict[str, set]:
    """Name -> the (data-root path, line) of each `NAMEISPI:YES` row of the file that names it."""
    out: dict[str, set] = {}
    try:
        text = _read(path)
    except OSError:
        return out
    for n, line in enumerate(text.split("\n"), 1):
        fields = line.split("\t")
        first = fields[0].strip()
        if not first or first.startswith("#"):
            continue
        if any(f.strip().upper() == "NAMEISPI:YES" for f in fields[1:]):
            for nm in pi_row_names(first, fields[1:]):
                out.setdefault(nm, set()).add((rel, n))
    return out


def file_pi_names(path: str) -> set[str]:
    return set(file_pi_marks(path, path))


_DIRECT_NEEDS: dict[tuple, set] = {}


def direct_needed_pccs(corpus: str, pcc: str) -> set[str]:
    """The `.pcc` books this book needs directly: its `PRECAMPAIGN` needs (H1: `INCLUDES=` and named campaigns) and
    `PCC:` includes (resolved inside the system), and the books whose files its `.pcc` lists. Cached per `.pcc`
    (its size and time: a scratch test that rewrites it is read again)."""
    try:
        st = os.stat(os.path.join(corpus, pcc))
    except OSError:
        return set()
    key = (os.path.abspath(corpus), pcc, st.st_size, st.st_mtime_ns)
    if key not in _DIRECT_NEEDS:
        _DIRECT_NEEDS[key] = _direct_needed_pccs(corpus, pcc)
    return set(_DIRECT_NEEDS[key])


_REQUIRES = re.compile(r"\brequir\w*\b(.*?)(?:[.!?](?:\s|$)|$)", re.IGNORECASE)
_BOOK_NAMES: dict[tuple, dict] = {}


def _words(text: str) -> str:
    """Lowercase words with single spaces: apostrophes dropped, every other non-alphanumeric a break."""
    return " ".join(re.sub(r"[^a-z0-9]+", " ", text.lower().replace("'", "").replace("\u2019", "")).split())


def system_book_names(corpus: str, system: str) -> dict[str, set[str]]:
    """F1 a: the names a `.pcc` of the system answers to in prose (`_words` form) -> the `.pcc` paths: its
    `CAMPAIGN:` and `KEY:`, and its `CAMPAIGN:` without a leading `<publisher> - ` part when that part is its
    `PUBNAMESHORT:` or `PUBNAMELONG:`, or when the rest holds two words or more (`TGM - Modern Player's Companion`;
    `MSRD - Future` keeps only its whole name)."""
    import system_lane as S
    key = (os.path.abspath(corpus), system)
    if key not in _BOOK_NAMES:
        out: dict[str, set[str]] = {}
        for dirpath, _dirs, files in os.walk(os.path.join(corpus, system)):
            for f in files:
                if not f.endswith(".pcc"):
                    continue
                rel = os.path.relpath(os.path.join(dirpath, f), corpus)
                tags = S.pcc_tags(S.read(corpus, rel))
                pubs = {v.strip() for t, v in tags if t in ("PUBNAMESHORT", "PUBNAMELONG") and v.strip()}
                names = set()
                for t, v in tags:
                    if t in ("CAMPAIGN", "KEY") and v.strip():
                        names.add(v.strip())
                        head, sep, rest = v.partition(" - ")
                        if sep and rest.strip() and (head.strip() in pubs or len(_words(rest).split()) >= 2):
                            names.add(rest.strip())
                for n in names:
                    if _words(n):
                        out.setdefault(_words(n), set()).add(rel)
        _BOOK_NAMES[key] = out
    return _BOOK_NAMES[key]


def infotext_needed_pccs(corpus: str, pcc: str) -> set[str]:
    """F1 a: the books of the same system an `INFOTEXT:` sentence of the `.pcc` says it requires (`requires`,
    `required`, ...): each name of `system_book_names` found as whole words in the sentence after that word."""
    import system_lane as S
    system = S.system_of(pcc)
    if not system:
        return set()
    names = system_book_names(corpus, system)
    out = set()
    for t, v in S.pcc_tags(S.read(corpus, pcc)):
        if t != "INFOTEXT":
            continue
        for m in _REQUIRES.finditer(v):
            text = f" {_words(m.group(1))} "
            for n, paths in names.items():
                if f" {n} " in text:
                    out |= paths
    out.discard(pcc)
    return out


def _direct_needed_pccs(corpus: str, pcc: str) -> set[str]:
    import book_lane as L  # the lane tool imports this module; read it at call time
    import system_lane as S
    out = {n["path"] for n in L.needs(corpus, pcc) if (n.get("path") or "").endswith(".pcc")
           and n["status"] != "excluded"}
    out |= {p for p in infotext_needed_pccs(corpus, pcc) if S.HOMEBREW not in p.split("/")[:2]}
    own = S.owners(corpus, S.system_of(pcc) or pcc.split("/", 1)[0])
    out |= {own[f] for f in S.foreign_files(corpus, pcc) if f in own}
    out.discard(pcc)
    return out


def needed_pccs(corpus: str, pcc: str) -> list[str]:
    """H1: every `.pcc` book this book needs, direct and through needs of needs (`direct_needed_pccs`)."""
    seen, todo = set(), [pcc]
    while todo:
        cur = todo.pop()
        for p in sorted(direct_needed_pccs(corpus, cur)):
            if p not in seen and p != pcc:
                seen.add(p)
                todo.append(p)
    return sorted(seen)


def book_pi_marks(corpus: str, pcc: str) -> dict[str, set]:
    """F2, G3b: name -> the rows that mark it, over the book's own files, a needed book's, and the files its `.pcc`
    lists from other books."""
    import system_lane as S
    files = {r["path"] for r in S.owned_files(corpus, pcc)} | set(S.foreign_files(corpus, pcc))
    for p in needed_pccs(corpus, pcc):
        files |= {r["path"] for r in S.owned_files(corpus, p)}
    marks: dict[str, set] = {}
    for f in sorted(files):
        for nm, where in file_pi_marks(os.path.join(corpus, f), f).items():
            marks.setdefault(nm, set()).update(where)
    return marks


def book_pi_names(corpus: str, pcc: str) -> list[str]:
    """F2: every name a row of the book's own files, or of a needed book's, marks `NAMEISPI:YES`; and of the files
    its `.pcc` lists from other books."""
    return sorted(book_pi_marks(corpus, pcc))


_RULES: dict[tuple, frozenset] = {}


def rules_words(corpus: str, system: str) -> frozenset:
    """G3d: the rules words of the system, lowercased: every `TYPE:` value part (split on `.`), every token key and
    every row name of the own files of the open SRD books (every `.pcc` under `system_lane.SYSTEMS[system]["core"]`). A marked name that is
    one of them (`Undead`, `Proficiency`, `Shield`, `Hawk`) is redacted in its own record's name, key, description
    and file name only, never inside tokens."""
    import system_lane as S
    key = (os.path.abspath(corpus), system)
    if key in _RULES:
        return _RULES[key]
    words: set[str] = set()
    cores = S.srd_pccs(corpus, system)  # small systems lane S2: the SRD folder (`srd`, else `core`)
    for r in [r for p in cores for r in S.owned_files(corpus, p)]:
        try:
            text = _read(os.path.join(corpus, r["path"]))
        except OSError:
            continue
        for line in text.split("\n"):
            fields = [f.strip() for f in line.split("\t") if f.strip()]
            if not fields or fields[0].startswith("#"):
                continue
            if not re.match(r"^[A-Z0-9]+:", fields[0]) or fields[0].startswith("CLASS:"):
                words.update(n.lower() for n in row_names(fields[0], fields[1:]))
            for f in fields[1:]:
                k, sep, v = f.partition(":")
                if sep:
                    words.add(k.lstrip("!").lower())
                if k == "TYPE":
                    words.update(t.strip().lower() for t in v.split(".") if t.strip())
    _RULES[key] = frozenset(words)
    return _RULES[key]


# System lane 3e B4: the words of the SRD rows (`srd_words`; read by the tool files' name guard test). The count of
# unmarked names that used them is gone (operator ruling R1, 2026-12-25).
_SRD_WORDS: dict[tuple, frozenset] = {}
_WORD = re.compile(r"[A-Za-z']+")


def _object_rows(corpus: str, pcc: str):
    """The fields of every row of the `.pcc`'s own object files (not a comment, not a header directive)."""
    import system_lane as S
    import book_inventory_producer as INV
    for r in S.owned_files(corpus, pcc):
        if r["tag"] in INV.NON_OBJECT_TAGS:
            continue
        try:
            text = _read(os.path.join(corpus, r["path"]))
        except OSError:
            continue
        for line in text.split("\n"):
            f = [x.strip() for x in line.split("\t") if x.strip()]
            if not f or f[0].startswith("#") or (re.match(r"^[A-Z0-9]*[A-Z][A-Z0-9]*:", f[0])
                                                 and not f[0].startswith("CLASS:")):
                continue
            yield f


def srd_words(corpus: str, system: str) -> frozenset:
    """B4: every word of every row of the open SRD books of the system (`SYSTEMS[system]["core"]`), lowercased."""
    import system_lane as S
    key = (os.path.abspath(corpus), system)
    if key not in _SRD_WORDS:
        words: set[str] = set()
        for p in S.srd_pccs(corpus, system):  # small systems lane S2: the SRD folder (`srd`, else `core`)
            for f in _object_rows(corpus, p):
                for x in f:
                    words.update(w.lower().strip("'") for w in _WORD.findall(x))
        _SRD_WORDS[key] = frozenset(words)
    return _SRD_WORDS[key]


# Operator ruling R1 (2026-12-25): a name PCGen ships with no flag is no Product Identity. The K1 rule (every deity
# name redacted book-wide, after the writers' rename of every deity) and its `None` exception (modern B5) are gone:
# the writers do not rename an unflagged deity in a system book (`book_lane.unflagged_names_kept`).


# Operator ruling R3 (2026-12-25): the fixed list of reserved core-rules names (`srd_pi_terms.txt`, 3e B3, M3's
# endings) is dropped: no gate, no redaction, no hold from it.


def split_pi(corpus: str, pcc: str):
    """G3d: (names redacted everywhere, {rules-word name: the rows that mark it}) of the book: the names its rows and
    the rows of its needs flag `NAMEISPI:YES` (operator ruling R2; no name by kind, R1; no fixed term list, R3)."""
    import system_lane as S
    marks = book_pi_marks(corpus, pcc)
    rw = rules_words(corpus, S.system_of(pcc) or pcc.split("/", 1)[0])
    narrow = {n: w for n, w in marks.items() if n.lower() in rw}
    return sorted(n for n in marks if n not in narrow), narrow


NAME_CLAIM = re.compile(r"\bnames?\b", re.IGNORECASE)


def license_notice(corpus: str, pcc: str) -> dict:
    """F2: the `.pcc`'s `ISLICENSED:` value and its `LICENSE:` lines; `pi_review` is `needed` when a notice claims
    names (of deities, equipment, feats, spells, ...), which the `NAMEISPI` list need not hold."""
    import system_lane as S
    text = S.read(corpus, pcc)
    lines = [v for t, v in S.pcc_tags(text) if t == "LICENSE"]
    claims = [i for i, v in enumerate(lines, 1) if NAME_CLAIM.search(v)]
    return {"islicensed": S.tag_value(text, "ISLICENSED"), "license_lines": len(lines),
            "license_lines_claiming_names": claims, "pi_review": "needed" if claims else "not needed"}


def redact_manifest(doc, names):
    """`book.json` strings: each name as a whole word, and its slug form inside an id (`35e_x:race:<slug>`)."""
    slugs = sorted({slug(n) for n in names if slug(n) != "unnamed"}, key=lambda n: (-len(n), n))
    slug_pat = re.compile(rf"(?<![a-z0-9])(?:{'|'.join(re.escape(x) for x in slugs)})(?![a-z0-9])") if slugs else None

    unit_id = re.compile(r"^[a-z0-9_]+:[a-z_]+:\S+$")  # `35e_x:race:<slug>`; a file name (`x_feats.lst:30`) is kept

    def walk(v):
        if isinstance(v, str):
            # G3c: a PCGen path or file name inside the string is kept (`oskaru_feats_flaws.lst:30`)
            parts = FILE_REF.split(v)
            v = "".join(p if i % 2 else redact_text(p, names)[0] for i, p in enumerate(parts))
            return slug_pat.sub("redacted_pi", v) if slug_pat and unit_id.match(v) else v
        if isinstance(v, list):
            return [walk(x) for x in v]
        if isinstance(v, dict):
            return {k: (x if k in PATH_FIELDS else walk(x)) for k, x in v.items()}
        return v
    return walk(doc)


def _blacklist_scrub(tokens, desc_redacted):
    """The description a flag hides (`DESCISPI:YES`) is the marker. Operator ruling R1 (2026-12-25): no fixed term
    list (`pi_scrub`) hides a token of a system book; only PCGen's flags do."""
    out, hit = [], False
    for t in tokens:
        if desc_redacted and t["key"] == "DESC":
            out.append({"key": "DESC", "value": MARKER})
            hit = True
        else:
            out.append(dict(t))
    return out, hit


def copy_base(corpus, ctx, tag, first, path, depth=0, index=None):
    """(tokens, (path, line)) of the base a `.COPY=` row names: the declaring row of the same tag, in the same file
    first, then in file-list order; a base that is itself a copy is resolved first (PCGen: `.COPY` before `.MOD`,
    so the base's `.MOD` rows are not taken)."""
    names = row_names(first.split(".COPY=", 1)[0], [])
    if not names:
        return [], None
    index = index or ctx.mods
    hits = list(index.rows.get((tag_group(tag), names[0].lower()), []))
    head = first.split(".COPY=", 1)[0]
    if head.startswith("CATEGORY=") and "|" in head:  # `CATEGORY=FEAT|X.COPY=Y`: the base of that category
        cat = head[len("CATEGORY="):].split("|", 1)[0].strip().lower()
        hits = [h for h in hits if any(f.strip().lower() == f"category:{cat}" for f in h[2].split("\t")[1:])]
    order = {p: i for i, p in enumerate(index.tags)}
    hits.sort(key=lambda h: (h[0] != path, order.get(h[0], 0), h[1]))
    if not hits:
        return [], None
    rel, n, line = hits[0]
    toks = row_tokens(line)
    bfirst = line.split("\t", 1)[0].strip()
    if ".COPY=" in bfirst and depth < 5:
        btoks, where = copy_base(corpus, ctx, tag, bfirst, rel, depth + 1, index=index)
        if where is not None:
            toks = apply_mod(btoks, toks, tag)
    return toks, (rel, n)


def _scrub_lines(lines, desc_redacted):
    hit = False
    for c in lines:
        c["raw_tokens"], h = _blacklist_scrub(c["raw_tokens"], desc_redacted)
        hit |= h
    return lines, hit


def finish_tokens(rec: dict, corpus: str, unit, ctx: Context) -> None:
    """F3: the `.MOD` rows merged (module docstring); `description` and `completeness` from the effective tokens.
    The writers' own screens are kept: a description they redacted stays the marker, and every token this pass adds
    goes through the same blacklist scan."""
    data = rec.setdefault("data", {})
    src = rec.get("source") or {}
    path = src.get("path") or ""
    own = row_tokens(read_line(os.path.join(corpus, path), int(src.get("line") or 0))) if path else []
    # fix lane 5 F3: a description is hidden whole only when its row says `DESCISPI:YES`
    desc_redacted = any(t["key"].upper() == "DESCISPI" and t["value"].strip().upper() == "YES" for t in own)
    tag = ctx.mods.tags.get(path)
    first = read_line(os.path.join(corpus, path), int(src.get("line") or 0)).split("\t", 1)[0].strip() if path else ""
    # rulings lane S4 (35e): a single-value token written twice in the row itself holds its later value (PCGen
    # stores it with `put`), so the merge starts from the row read that way; `raw_tokens` keep the row as written
    effective = apply_mod([], own, tag)
    copied = False
    if ".COPY=" in first and tag is not None:  # F4: the base's tokens, then the copy row's own changes
        base_tokens, where = copy_base(corpus, ctx, tag, first, path)
        if where is None:  # H2: a needed book's loaded files, then the SRD books (PRECAMPAIGN:...BOOKTYPE=Core Rules)
            base_tokens, where = copy_base(corpus, ctx, tag, first, path, index=ctx.system_rows())
        base_name = (row_names(first.split(".COPY=", 1)[0], []) or [first])[0]
        data["copy_of"] = {"key": base_name, "path": where[0] if where else None, "line": where[1] if where else None}
        if where is not None:
            effective = apply_mod(base_tokens, own, tag)
            copied = True
        else:
            rec.setdefault("_copy_missing", []).append((path, int(src.get("line") or 0), base_name))
    mods = []
    if unit is not None and tag is not None:
        cat = next((t["value"] for t in own if t["key"] == "CATEGORY"), None)
        seen = set()
        for k in (unit.get("key") or unit.get("name"),):  # H5: PCGen's X.MOD targets KEY X (the name when no KEY)
            for m in ctx.mods.by_key.get((tag_group(tag), (k or "").lower()), []):
                if (m["path"], m["line"]) in seen or (m["path"], m["line"]) == (path, int(src.get("line") or 0)) \
                        or (m["category"] and cat and m["category"].lower() != cat.lower()):  # H4: never itself
                    continue
                seen.add((m["path"], m["line"]))
                mods.append(m)
    added_hit = False
    if mods or copied:
        order = {p: i for i, p in enumerate(ctx.mods.tags)}
        mods.sort(key=lambda m: (order.get(m["path"], 0), m["line"]))
        for m in mods:
            mdesc = desc_redacted or any(t["key"].upper() == "DESCISPI" and t["value"].strip().upper() == "YES"
                                         for t in m["raw_tokens"])
            effective = apply_mod(effective, m["raw_tokens"], tag)
            desc_redacted = mdesc
        if mods:
            data["mods"] = []
        for m in mods:
            toks, h = _blacklist_scrub(m["raw_tokens"], desc_redacted)
            added_hit |= h
            entry = {"path": m["path"], "line": m["line"], "raw_tokens": toks}
            if tag == "CLASS":
                entry["class_lines"], h = _scrub_lines(class_block(os.path.join(corpus, m["path"]), m["line"]),
                                                       desc_redacted)
                added_hit |= h
            data["mods"].append(entry)
        effective = drop_twins(effective)  # G2: the same change reaching the record twice is held once
        effective, h = _blacklist_scrub(effective, desc_redacted)
        added_hit |= h
        data["effective_tokens"] = effective
        rec.setdefault("_merged", []).extend((m["path"], m["line"]) for m in mods)
    else:
        effective, _h = _blacklist_scrub(effective, desc_redacted)  # the description below reads the screened tokens
    if tag == "CLASS" and first.startswith("CLASS:") and ".MOD" not in first:  # F11: the class's other lines
        data["class_lines"], h = _scrub_lines(class_block(os.path.join(corpus, path), int(src.get("line") or 0)),
                                              desc_redacted)
        added_hit |= h
    desc = MARKER if desc_redacted and desc_value(effective) is not None else description_text(effective)
    data["description"] = desc
    rec["completeness"] = "full" if desc and desc != MARKER else "chassis_only"
    if added_hit:
        fields = [f for f in (rec.get("pi_field") or "").split(",") if f]
        for f in ("mods", "effective_tokens", "class_lines"):
            if f in data and f not in fields:
                fields.append(f)
        rec.update(pi_field=",".join(fields), pi_marker="redacted", license="PI-REDACTED")


def finish_book(root: str, corpus: str, units: list[dict], ctx: Context) -> dict:
    """Finish every record under `root` (module docstring). `units`: the book's units (kind, name, key, file,
    line), to know the printed name of a record the writers renamed."""
    by_source = {(u["file"], int(u["line"])): u for u in units}
    report = {"records": 0, "pi_redacted": 0, "renamed_files": 0}
    paths = list(records(root))
    taken = {os.path.join(os.path.dirname(p), f) for _k, p in paths for f in os.listdir(os.path.dirname(p))}
    for _kind, path in paths:
        with open(path, encoding="utf-8") as fh:
            rec = json.load(fh)
        report["records"] += 1
        src = rec.get("source") or {}
        unit = by_source.get((os.path.basename(src.get("path") or ""), int(src.get("line") or 0)))
        finish_tokens(rec, corpus, unit, ctx)
        report.setdefault("merged_mod_rows", []).extend(rec.pop("_merged", []))
        report.setdefault("copy_base_missing", []).extend(rec.pop("_copy_missing", []))
        names = list(ctx.pi_names)
        if rec.get("codex_generated_name") and unit:  # F1: the printed name of a renamed record
            names += [n for n in (unit.get("name"), unit.get("key")) if n]
        names = sorted(set(names), key=lambda n: (-len(n), n))
        where = (src.get("path") or "", int(src.get("line") or 0))
        narrow = sorted((n for n, w in ctx.pi_narrow.items() if where in w), key=lambda n: (-len(n), n))
        hit = redact_record(rec, names, narrow) if names or narrow else set()
        if names:  # F2: a flagged name glued into a formula word
            hit |= redact_glued_record(rec, names, ctx.defined_vars)
        report["pi_redacted"] += bool(hit)
        new_path = path
        stem = os.path.basename(path)[:-len(".json")]
        if (names or narrow) and _file_needs_rename(stem, names + narrow):
            base = slug(str((rec.get("data") or {}).get("name") or "unnamed").replace(MARKER, "redacted pi"))
            if _file_needs_rename(base, names + narrow):  # the name kept the word (it was only in the key)
                base = "redacted_pi"
            n, cand = 2, base
            while os.path.join(os.path.dirname(path), cand + ".json") in taken:
                cand, n = f"{base}_{n}", n + 1
            new_path = os.path.join(os.path.dirname(path), cand + ".json")
            taken.add(new_path)
            report["renamed_files"] += 1
        with open(new_path, "w", encoding="utf-8") as fh:
            json.dump(rec, fh, indent=2, ensure_ascii=False)
            fh.write("\n")
        if new_path != path:
            os.remove(path)
            taken.discard(path)
    return report


def mod_folder(kind: str) -> str:
    """G5, G7: the folder of a book's records of `.MOD` rows that change a record of another book."""
    return f"{kind}_mod"


def write_mod_records(root: str, corpus: str, rows) -> list[tuple[str, int]]:
    """G5, G7: one record per own `.MOD` row that changes a record of another book (`rows`: kind, target name,
    data-root path, line), in `<kind>_mod/`: `data.mod_of` (kind, key, category), the row's `raw_tokens`, and for a
    class `.MOD` the lines under it (`data.class_lines`, F11 shape). Data only: the change is not merged into the
    other book's record. Returns the (path, line) of each row written."""
    import hashlib
    out, taken = [], set()
    for kind, name, rel, line in rows:
        path = os.path.join(corpus, rel)
        raw = read_line(path, line)
        first = raw.split("\t", 1)[0].strip()
        target = mod_target(first[:first.index(".MOD") + len(".MOD")] if ".MOD" in first else first)
        cat = target[1] if target else None
        with open(path, "rb") as fh:
            sha = hashlib.sha256(fh.read()).hexdigest()
        toks = mod_head(first)[1] + row_tokens(raw)  # K3: a token after a space in the `.MOD` column
        desc_pi = any(t["key"].upper() == "DESCISPI" and t["value"].strip().upper() == "YES" for t in toks)
        toks, hit = _blacklist_scrub(toks, desc_pi)  # the writers' blacklist screen, as finish_tokens applies it
        data = {"key": name, "name": name, "description": None, "mod_of": {"kind": kind, "key": name, "category": cat},
                "raw_tokens": toks}
        if kind == "class":
            data["class_lines"], h = _scrub_lines(class_block(path, line), desc_pi)
            hit |= h
        rec = {"population": "in_scope", "completeness": "chassis_only", "data": data,
               "source": {"kind": "lst_token", "path": rel, "sha256": sha, "line": line, "record_key": first},
               "license": "OGL", "pi_field": None, "pi_marker": None, "codex_generated_name": False, "rename": None}
        if hit:
            rec.update(pi_field="raw_tokens", pi_marker="redacted", license="PI-REDACTED")
        folder = os.path.join(root, mod_folder(kind))
        os.makedirs(folder, exist_ok=True)
        base, n = slug(name), 2
        cand = base
        while cand in taken or os.path.exists(os.path.join(folder, cand + ".json")):
            cand, n = f"{base}_{n}", n + 1
        taken.add(cand)
        with open(os.path.join(folder, cand + ".json"), "w", encoding="utf-8") as fh:
            json.dump(rec, fh, indent=2, ensure_ascii=False)
            fh.write("\n")
        out.append((rel, line))
    return out
