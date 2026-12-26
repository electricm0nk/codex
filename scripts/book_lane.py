#!/usr/bin/env python3
"""The lane tool: one book of the pinned PCGen data, worked alone, writing only `data/corpus/<id>/` (a system book:
`data/pcgen-systems/<system>/corpus/<id>/`, `system_lane.book_rel`).

  book_lane.py needs <pcgen path>                       the books the book's .pcc requires, one per line:
                                                        campaign name, PCGen path, status (held:<id>, lane:<id>,
                                                        excluded: not in the pinned data, ambiguous), tab-separated
  book_lane.py run --id <id> --pcgen-path <path> [--repo <root>]
                                                        writes <repo>/data/corpus/<id>/book.json and LICENSE.json
  book_lane.py check --id <id> [--repo <root>] [--after-join]
                                                        the lane check (below); exit 0 = green
  book_lane.py make --id <id> --kind <k> [--kind ...] [--repo <root>]
                                                        on a lane folder (its book.json gives the path): make the
                                                        records of the named Python kinds (MADE_KINDS) for the units
                                                        not held, then recount book.json, its registry kept
  book_lane.py files --id <id> --kind <k> [--kind ...] [--repo <root>]
                                                        the PCGen files (corpus-relative, sub-folder included) the
                                                        kind's units come from, from book.json, one per line; a file
                                                        the gap generator must not read is printed as a # line
  book_lane.py license --id <id> [--repo <root>]        a system book: the true texts into its LICENSE.json, no
                                                        other file (fix lane 5 F5)
  book_lane.py done --id <id> [--repo <root>]           exit 0 when the book is done: its folder is on the branch
                                                        (tracked in git) and its check is green; `run` on a done
                                                        book does nothing and says so (`run --again` reruns it)

A book of a game system other than Pathfinder (`system_lane.SYSTEMS`, e.g. `35e`) is one `.pcc` file: its
`--pcgen-path` is the `.pcc`, its id is `system_lane.book_id` (`35e_<short title>`), its files are the ones the
`.pcc` lists as its own, each named by its `.pcc` tag. Its `run` writes the records of every kind into the book
folder (no kind is left to a join): the Python ingests of the Pathfinder lane for their kinds, and
`ingest_generic_kind` (the `<kind>_generic/` record shape) for every other kind. Its check is red on a book with
units in PCGen and no record, on a unit left to a join, and when the units held differ from the records on disk.

`run` counts the book's units with the work-inventory rules (`book_inventory_producer.enumerate_corpus`, the
book added in memory beside the `BOOK_DIRS` rows, so no shared file is edited), reads the license split from the
book's `.pcc`, counts the records already on disk per kind, and names every unit not held by its reason. A unit
not held is made at the batch join by the whole-tree generators (workflow-instruction.md 4.1): the per-kind
generators are keyed by compiled per-book tables and have no one-book mode yet. Each such kind is one todo entry
in book.json. Running `run` again after the join's generators wrote records recounts them.

`check` reads only the book's own folder and the PCGen oracle: book.json schema; per kind held plus excluded
equals PCGen; the held count equals the records on disk; every record has a `license`; a redacted record's
`pi_field` carries the marker; each needed book is held (its folder is in data/corpus) or is a PCGen book folder
(a lane), or is an excluded need with its reason (run writes a todo entry for it); every JSON file parses; the oracle is on the pin book.json names;
the folder holds a record, unless units still wait for the join (with `--after-join`, the join is done: none may wait).

Exit: 0 ok; 1 check failed or refused; 2 usage.
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from collections import Counter

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import book_inventory_producer as INV  # noqa: E402
from supersession_register_gate import FileFinder  # noqa: E402
import system_lane as S  # noqa: E402
import system_records as SR  # noqa: E402

REPO = os.path.dirname(SCRIPTS)
SCHEMA_VERSION = 1
MARKER = "[redacted PI]"
JOIN = "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)"
THIRD_PARTY = "third-party COPYRIGHT line of the .pcc names it"
NOT_WRITTEN = "not written: the writer of its kind did not resolve its row (system lane)"
TOP = ("schema_version", "id", "pcgen_path", "campaign", "oracle_sha", "license", "kinds", "needs", "todo",
       "generated_by")
SKIP_FILES = ("LICENSE.json", "book.json")
SKIP_DIRS = ("_parity", "_settled")


class Refused(Exception):
    pass


# --- the .pcc -----------------------------------------------------------------------------------------

def pcc_texts(book_dir: str) -> list[str]:
    """The book folder's own .pcc files (not sub-folders), sorted, as `closure.rs` `foreign_rows` reads them. A
    `.pcc` path (a system book) is that one file."""
    if book_dir.endswith(".pcc") and os.path.isfile(book_dir):
        with open(book_dir, encoding="utf-8", errors="replace") as fh:
            return [fh.read()]
    names = sorted(f for f in os.listdir(book_dir) if f.endswith(".pcc"))
    out = []
    for f in names:
        with open(os.path.join(book_dir, f), encoding="utf-8", errors="replace") as fh:
            out.append(fh.read())
    return out


def required_campaigns(pcc: str) -> list[str]:
    """Port of `closure.rs` `required_campaigns`: each `INCLUDES=` of a `PRECAMPAIGN:` clause."""
    out = []
    for line in pcc.splitlines():
        for clause in line.replace("\t", "|").split("|"):
            clause = clause.strip()
            if not clause.startswith("PRECAMPAIGN:"):
                continue
            for part in clause[len("PRECAMPAIGN:"):].split(","):
                part = part.strip()
                if part.startswith("INCLUDES="):
                    out.append(part[len("INCLUDES="):].strip())
    return out


def system_required_campaigns(pcc: str, known=None) -> list[str]:
    """H1: the needs a system book's `PRECAMPAIGN:` clauses name: each `INCLUDES=` part, each part that is a campaign
    name (bare, or inside `[...]`), and a `BOOKTYPE=` value only when it is a campaign name or key of `known` (a book
    type such as `Core Rules` names no book). The first part (the count) is skipped. Pathfinder keeps
    `required_campaigns` (INCLUDES= only)."""
    out = []
    for line in pcc.splitlines():
        if line.lstrip().startswith("#"):
            continue
        for clause in line.replace("\t", "|").split("|"):
            clause = clause.strip().lstrip("!")
            if not clause.startswith("PRECAMPAIGN:"):
                continue
            parts = [x.strip() for x in clause[len("PRECAMPAIGN:"):].split(",")]
            for part in parts[1:] if parts and parts[0].isdigit() else parts:
                if part.startswith("[") and part.endswith("]"):
                    part = part[1:-1].strip()
                if part.startswith("INCLUDES="):
                    part = part[len("INCLUDES="):].strip()
                elif part.startswith("BOOKTYPE="):
                    part = part[len("BOOKTYPE="):].strip()
                    if known is None or part not in known:
                        continue
                if part and part not in out:
                    out.append(part)
    return out


def campaign_name(pcc: str):
    for line in pcc.splitlines():
        first = line.split("\t", 1)[0].strip()
        if first.startswith("CAMPAIGN:"):
            return first[len("CAMPAIGN:"):].strip()
    return None


def campaign_keys(pcc: str) -> set[str]:
    """Every name a `.pcc` answers to in an `INCLUDES=`: its `CAMPAIGN:` and its `KEY:` (a second .pcc of a book
    folder, e.g. `_bestiary_for_players.pcc`, is named by `KEY:Bestiary ~ Player Options Only`)."""
    out = set()
    for line in pcc.splitlines():
        first = line.split("\t", 1)[0].strip()
        for tag in ("CAMPAIGN:", "KEY:"):
            if first.startswith(tag):
                out.add(first[len(tag):].strip())
    return out


def lane_id(rel: str) -> str:
    """decisions.md D-7: the folder name; an adventure path part is `<path folder>_<part folder>`."""
    parts = rel.strip("/").split("/")
    if len(parts) >= 5 and parts[2] == "adventure_path":
        return f"{parts[3]}_{parts[4]}"
    return parts[-1]


def campaign_dirs(corpus: str, system: str = "pathfinder") -> dict[str, set[str]]:
    """Campaign name or key -> the PCGen folders (relative to the corpus root) whose .pcc declares it. For a system
    of `system_lane.SYSTEMS` a book is a `.pcc`: the values are the `.pcc` paths."""
    out: dict[str, set[str]] = {}
    for dirpath, _dirs, files in os.walk(os.path.join(corpus, system)):
        for f in files:
            if f.endswith(".pcc"):
                with open(os.path.join(dirpath, f), encoding="utf-8", errors="replace") as fh:
                    names = campaign_keys(fh.read())
                where = os.path.relpath(os.path.join(dirpath, f) if system in S.SYSTEMS else dirpath, corpus)
                for name in names:
                    out.setdefault(name, set()).add(where)
    return out


def system_status(corpus: str, repo: str, path: str) -> str:
    """A needed `.pcc` of a system: held (its folder is in the system's folder, `system_lane.book_root`), campaign
    (owns no file), or a lane."""
    if path.split("/")[1:2] == [S.HOMEBREW]:
        return "excluded"
    bid = S.book_id(corpus, path)
    if os.path.isdir(S.book_root(repo, bid)):
        return f"held:{bid}"
    return f"campaign:{bid}" if S.pcc_type(corpus, path) == "campaign" else f"lane:{bid}"


def system_needs(corpus: str, rel: str, repo: str = REPO) -> list[dict]:
    """The needs of a system book: each `PRECAMPAIGN` `INCLUDES=` and each `PCC:` include of its `.pcc`."""
    dirs = campaign_dirs(corpus, S.system_of(rel))
    seen, out = set(), []
    for name in system_required_campaigns(S.read(corpus, rel), dirs):  # H1
        if name in seen:
            continue
        seen.add(name)
        found = sorted(dirs.get(name, ()))
        if not found:
            out.append({"campaign": name, "path": None, "status": "excluded", "reason": "not in the pinned data"})
        elif len(found) != 1:
            out.append({"campaign": name, "path": None, "status": "ambiguous"})
        else:
            out.append({"campaign": name, "path": found[0], "status": system_status(corpus, repo, found[0])})
    for inc in S.pcc_includes(corpus, rel):
        if inc in seen:
            continue
        seen.add(inc)
        if not os.path.isfile(os.path.join(corpus, inc)):
            out.append({"campaign": f"PCC:{inc}", "path": None, "status": "excluded", "reason": "not in the pinned data"})
        elif S.HOMEBREW in inc.split("/")[:2]:  # the system's homebrew folder or PCGen's top-level one
            out.append({"campaign": f"PCC:{inc}", "path": inc, "status": "excluded",
                        "reason": "homebrew: never ingested (a PCGen support include)"})
        elif inc.split("/")[0] != S.system_of(rel):
            out.append({"campaign": f"PCC:{inc}", "path": inc, "status": "excluded",
                        "reason": "outside the system folder: not a book of this lane"})
        else:
            out.append({"campaign": f"PCC:{inc}", "path": inc, "status": system_status(corpus, repo, inc)})
    return out


def needs(corpus: str, rel: str, repo: str = REPO) -> list[dict]:
    if S.system_of(rel):
        return system_needs(corpus, rel, repo)
    held = {d: b for b, d in FileFinder.BOOK_DIRS.items()}
    dirs = campaign_dirs(corpus)
    seen, out = set(), []
    for text in pcc_texts(os.path.join(corpus, rel)):
        for name in required_campaigns(text):
            if name in seen:
                continue
            seen.add(name)
            found = sorted(dirs.get(name, ()))
            if not found:  # never resolved by pretence: recorded, and run writes a todo entry for it
                out.append({"campaign": name, "path": None, "status": "excluded", "reason": "not in the pinned data"})
                continue
            if len(found) != 1:
                out.append({"campaign": name, "path": None, "status": "ambiguous"})
                continue
            path = found[0]
            status = f"held:{held[path]}" if path in held else f"lane:{lane_id(path)}"
            out.append({"campaign": name, "path": path, "status": status})
    return out


def needs_todo(rel: str, ns: list[dict], corpus: str | None = None) -> list[dict]:
    if rel.endswith(".pcc"):  # a system book: the needed name is a `PCC:` line or an `INCLUDES=` of its one .pcc
        out = []
        for n in ns:
            if n["status"] != "excluded":
                continue
            raw = n["campaign"][len("PCC:"):] if n["campaign"].startswith("PCC:") else None
            if raw is not None:
                line = next((f"PCC:{v}" for t, v in S.pcc_tags(S.read(corpus or INV.oracle_paths()[0], rel)) if t == "PCC"
                             and S.resolve("", rel, v.split("|", 1)[0].strip()) == raw), f"PCC:{raw}")
            else:
                line = f"INCLUDES={n['campaign']}"
            out.append({"what": f"needed campaign {n['campaign']!r} excluded: {n['reason']}", "where": rel,
                        "command": f"grep -n -F '{line}' \"$PCGEN_CORPUS_ROOT/{rel}\""})
        return out
    return [{"what": f"needed campaign {n['campaign']!r} excluded: {n['reason']}", "where": f"{rel}/*.pcc",
             "command": f"grep -n -F 'INCLUDES={n['campaign']}' \"$PCGEN_CORPUS_ROOT/{rel}\"/*.pcc"}
            for n in ns if n["status"] == "excluded"]


def license_split(corpus: str, rel: str) -> tuple[dict, list[str]]:
    texts = pcc_texts(os.path.join(corpus, rel))
    lines = [l.split("\t", 1)[0].strip() for t in texts for l in t.splitlines()]
    title = next((l[len("SOURCELONG:"):].strip() for l in lines if l.startswith("SOURCELONG:")), "")
    copyright = [l[len("COPYRIGHT:"):].strip() for l in lines if l.startswith("COPYRIGHT:")]
    own = ("Open Game License", "System Reference Document", "PCGen")
    third = [i for i, c in enumerate(copyright, 1) if not any(o in c for o in own) and not (title and title in c)]
    # Only the count and the place go in the repo, never the line: it names other publishers (no third-party
    # brand name in the public repo). The names stay in memory to match units.
    return {"isogl": any(l == "ISOGL:YES" for l in lines), "copyright_lines": len(copyright),
            "third_party_copyright_lines": third}, [copyright[i - 1] for i in third]


def third_party_names(third: list[str]) -> set[str]:
    """The creature a third-party line credits: the text before ` from the ` ("Bat, Mobat from the ...")."""
    names = set()
    for line in third:
        head = line.split(" from the ", 1)[0] if " from the " in line else ""
        names |= {n.strip().lower() for n in head.split(",") if n.strip()}
    return names


# --- the folder ---------------------------------------------------------------------------------------

def records(book_root: str):
    """(kind folder, path) of every record file: json under a kind folder, never LICENSE/book/_parity/_settled."""
    if not os.path.isdir(book_root):
        return
    for kind in sorted(os.listdir(book_root)):
        kd = os.path.join(book_root, kind)
        if not os.path.isdir(kd) or kind in SKIP_DIRS:
            continue
        for dirpath, dirs, files in os.walk(kd):
            dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
            for f in sorted(files):
                if f.endswith(".json") and f not in SKIP_FILES:
                    yield kind, os.path.join(dirpath, f)


def is_mod_folder(kind: str) -> bool:
    """G5, G7: `<kind>_mod/` holds a system book's records of `.MOD` rows of another book's records (no unit)."""
    return kind.endswith("_mod") and kind[:-len("_mod")] in INV.KINDS


def held_sources(book_root: str) -> dict[str, set[tuple[str, int]]]:
    """Kind folder -> (basename, line) of each record's cited PCGen row (a `<kind>_mod/` record is no unit: left
    out)."""
    out: dict[str, set[tuple[str, int]]] = {}
    for kind, path in records(book_root):
        if is_mod_folder(kind):
            continue
        with open(path, encoding="utf-8") as fh:
            src = json.load(fh).get("source") or {}
        if src.get("path"):
            out.setdefault(kind, set()).add((os.path.basename(src["path"]), int(src.get("line") or 0)))
    return out


def system_books(corpus: str, system: str) -> tuple[dict[str, str], dict[str, list]]:
    """Every book of the system (a `.pcc` that owns files): id -> its folder, id -> its (path, tag) files. The
    whole system is the enumeration's context, as the whole table is for Pathfinder (the `.MOD` rescue and the
    class-name set are corpus-wide)."""
    dirs, files = {}, {}
    for pcc in S.system_pccs(corpus, system):
        own = S.owned_files(corpus, pcc)
        if own:
            bid = S.book_id(corpus, pcc)
            dirs[bid] = os.path.dirname(pcc)
            files[bid] = [(os.path.join(corpus, r["path"]), r["tag"]) for r in own]
    return dirs, files


def system_book_options(corpus: str, system: str) -> dict[str, dict[str, list]]:
    """F10: id -> {absolute file path: parsed INCLUDE/EXCLUDE groups} of each own file line that carries one."""
    out = {}
    for pcc in S.system_pccs(corpus, system):
        opts = {os.path.join(corpus, r["path"]): S.parse_option(r["option"]) for r in S.owned_files(corpus, pcc)
                if r["option"] and S.parse_option(r["option"])}
        if opts:
            out[S.book_id(corpus, pcc)] = opts
    return out


def run_system(repo: str, book: str, rel: str, corpus: str, sha: str, tool=None) -> dict:
    """`run` for a book of `system_lane.SYSTEMS` (module docstring)."""
    if not rel.endswith(".pcc") or not os.path.isfile(os.path.join(corpus, rel)):
        raise Refused(f"{rel}: a book of system {S.system_of(rel)} is a .pcc file under {corpus}")
    kind_of = S.pcc_type(corpus, rel)
    if kind_of == "homebrew":
        raise Refused(f"{rel}: homebrew is never ingested")
    if not S.is_open(corpus, rel):
        raise Refused(f"{rel}: not open content (ISOGL:NO, or no ISOGL: line and no Open Game License line)")
    if S.book_id(corpus, rel) != book:
        raise Refused(f"--id {book} is not the id of {rel} ({S.book_id(corpus, rel)})")
    if kind_of == "campaign":
        raise Refused(f"{rel}: a campaign (it owns no file; it lists the files of other books): no folder")
    tool = tool or os.environ.get("BOOK_LANE_DATA") or shutil.which("book_lane_data")
    if not tool:  # F7: never go on without it
        raise Refused("book_lane_data not on PATH (cargo build --locked --release -p codex-ingest --bin book_lane_data, "
                      "then put its folder on PATH or set BOOK_LANE_DATA)")
    S.READ_AS_CP1252.clear()
    with patched(INV, CP1252_FALLBACK=True):  # T4 (c): a file that is not UTF-8 is read as Windows-1252
        return _run_system(repo, book, rel, corpus, sha, tool)


def _run_system(repo: str, book: str, rel: str, corpus: str, sha: str, tool) -> dict:
    dirs, files = system_books(corpus, S.system_of(rel))
    en, units = INV.enumerate_corpus(corpus, dirs, book_files=files,
                                     book_options=system_book_options(corpus, S.system_of(rel)))
    if en[book]["unknown"]:
        raise Refused("UNCLASSIFIED_FILES " + " ".join(en[book]["unknown"]))
    units = [u for u in units if u["source_book"] == book]
    # H4: a `.MOD` row is never an ordinary record of a system book: the enumeration's rescued `.MOD` units (a target
    # no row of the same kind declares) are no units here; each such row is merged into the own record of its key
    # (any kind, same `.pcc` tag) or written as a `<kind>_mod/` record below
    units = [u for u in units if u.get("origin") != "mod_only"]
    second = "a second unit of a key already held (no row of its own)"
    mod_row_names = {f"{fn}:{ln}" for _k, _b, fn, ln, _r in en[book]["mod_targets"]}
    if second in en[book]["not_units"]:
        en[book]["not_units"][second] = [x for x in en[book]["not_units"][second] if x not in mod_row_names]
        if not en[book]["not_units"][second]:
            del en[book]["not_units"][second]
    root = S.book_root(repo, book)
    os.makedirs(root, exist_ok=True)
    # A system book's records are written from scratch on every run (a record of an earlier run whose kind or name
    # moved would stay otherwise); LICENSE.json, a reviewed file, is kept, book.json is written again.
    for entry in sorted(os.listdir(root)):
        if os.path.isdir(os.path.join(root, entry)):
            shutil.rmtree(os.path.join(root, entry))
    by_base: dict[str, str] = {}
    for path, _tag in files[book]:
        if os.path.basename(path) in by_base:
            raise Refused(f"two own files named {os.path.basename(path)} (records cite a file by its name)")
        by_base[os.path.basename(path)] = path
    # F2: the book's (and its needs') NAMEISPI:YES names; G3d: a name that is a rules word only in its own records
    pi_names, pi_narrow = SR.split_pi(corpus, rel)
    # F3, G1: the .MOD rows of the files PCGen loads for this .pcc (its own file lines, then its PCC: includes'),
    # own files first; a needed book's other files are not loaded by this .pcc, so their .MOD rows do not apply
    own_refs = S.owned_files(corpus, rel)
    own_set = {r["path"] for r in own_refs}
    mod_files = [(r["path"], r["tag"]) for r in own_refs]
    mod_files += [(r["path"], r["tag"]) for r in S.loaded_files(corpus, rel) if r["path"] not in own_set]
    # G5: the own .MOD rows that change a record of another book (no own row of the same .pcc tag declares the
    # name), class rows: written as `<kind>_mod/` records of this book
    tag_of = {os.path.basename(p): t for p, t in files[book]}
    declared: dict[str, set] = {}
    for u in units:  # H4, H5: by key; K3: and category (a FEAT .MOD is not merged into a Special Ability of its key)
        cat = re.search(r"(?:^|\t)CATEGORY:([^\t]*)", u.get("row_text") or "")
        declared.setdefault(tag_of.get(u["file"]), set()).update(
            (x.lower(), cat.group(1).strip().lower() if cat else None) for x in (u["key"],) if x)
    unit_rows = {(u["file"], u["line"]) for u in units}

    def is_declared(fn, ln, base):
        row = SR.mod_target(SR.read_line(by_base[fn], ln).split("\t", 1)[0]) or (base, None)
        rcat = row[1].lower() if row[1] else None
        return any(k == base.lower() and (rcat is None or c is None or c == rcat)
                   for k, c in declared.get(tag_of.get(fn), set()))
    mod_rows = [(k, base, os.path.relpath(by_base[fn], corpus), ln) for k, base, fn, ln, _r in en[book]["mod_targets"]
                if fn in by_base and (fn, ln) not in unit_rows and not is_declared(fn, ln, base)
                and k in MOD_RECORD_KINDS]
    mod_rows, mod_twins = mod_rows_without_twins(corpus, mod_rows)  # fix lane 6 G3 e
    # more books lane M5 (c): a RACE .MOD row is filed with its target: `monster_mod/` for a monster row
    mod_rows = [(race_mod_kind(corpus, rel, base, book) if k == "race" else k, base, p, ln)
                for k, base, p, ln in mod_rows]
    for fn, ln in mod_twins:
        en[book]["not_units"]["exact twin of an earlier row"].append(f"{fn}:{ln}")
    report = {}
    lane_todo = make_records(repo, corpus, book, rel, units, root, by_base=by_base, tool=tool, mod_rows=mod_rows,
                             ctx=SR.Context(pi_names=pi_names, pi_narrow=pi_narrow,
                                            defined_vars=SR.book_variables(corpus, rel),
                                            mods=SR.mod_index(corpus, mod_files), corpus=corpus,
                                            system_files=copy_base_files(corpus, rel)), report=report)
    merged = {(os.path.basename(p), ln) for p, ln in report.get("merged_mod_rows", [])}
    own_mods = [(fn, ln, base) for _k, base, fn, ln, _r in en[book]["mod_targets"]]
    as_mod_records = {(os.path.basename(p), ln) for p, ln in report.get("mod_records", [])}
    mods_elsewhere = sorted(f"{fn}:{ln} {base}" for fn, ln, base in own_mods
                            if (fn, ln) not in merged and (fn, ln) not in unit_rows and (fn, ln) not in as_mod_records
                            and (fn, ln) not in mod_twins)
    src = S.licence_source(corpus, rel)  # M2: a listed book with no licence line carries its needing book's
    lic, third_lines = license_split(corpus, src)
    notice = SR.license_notice(corpus, src)
    lic = {**lic, **notice, "pi_names": len(pi_names) + len(pi_narrow)}  # R3: no fixed term list
    if src != rel:
        lic["licence_from"] = S.book_id(corpus, src)
    perm = permission_lines(corpus, rel)
    notice_lines = book_notice(corpus, rel, pi_names)  # P4: and the designation, flagged names hidden
    if perm:  # H3: the permission or policy sentence, verbatim (the book is held; it is kept with the run)
        lic["permission_lines"] = perm
    if pi_narrow:  # G3d: a marked name that is a rules word stays inside tokens: an operator reads it
        # more books lane part 2, P3: a count and the 8-hex hashes (`name_hash`), never the word in clear
        lic["pi_rules_words_count"] = len(pi_narrow)
        lic["pi_rules_word_hashes"] = sorted({name_hash(n) for n in pi_narrow})
        lic["pi_review"] = "needed"
        lic["pi_review_note"] = PI_REVIEW_NOTE.format(n=len(pi_narrow))
    tp_names = third_party_names(third_lines)
    held = held_sources(root)
    held_all = {s for v in held.values() for s in v}
    kinds: dict[str, dict] = {}
    for u in units:
        k = kinds.setdefault(u["kind"], {"pcgen": 0, "held": 0, "excluded": {}})
        k["pcgen"] += 1
        if (u["file"], u["line"]) in held_all:
            k["held"] += 1
            continue
        third = u["id"] in INV.THIRD_PARTY_LEFT_OUT or any(re.search(rf"\b{re.escape(n)}\b", u["name"].lower()) for n in tp_names)
        k["excluded"].setdefault(THIRD_PARTY if third else NOT_WRITTEN, []).append(u["id"])
    for k in kinds.values():
        for ids in k["excluded"].values():
            ids.sort()
    by_id = {u["id"]: u for u in units}
    todo = [{"what": f"{kind} unit {uid} not written (its writer did not resolve the row)",
             "where": f"{by_id[uid]['file']}:{by_id[uid]['line']}",
             "command": f"sed -n '{by_id[uid]['line']}p' \"$PCGEN_CORPUS_ROOT/{os.path.relpath(by_base[by_id[uid]['file']], corpus)}\""}
            for kind, k in sorted(kinds.items()) for reason, ids in sorted(k["excluded"].items()) for uid in ids]
    todo += [{"what": f".COPY= base {base!r} found in no file the book loads, no loaded file of a needed book and no "
                      "SRD book: the copy holds only its own tokens",
              "where": f"{os.path.basename(p)}:{ln}", "command": f"sed -n '{ln}p' \"$PCGEN_CORPUS_ROOT/{p}\""}
             for p, ln, base in report.get("copy_base_missing", [])]
    todo += lane_todo
    if lic["third_party_copyright_lines"]:
        todo.append({"what": f"third-party COPYRIGHT line(s) {lic['third_party_copyright_lines']} (1-based, among the "
                     "COPYRIGHT: lines): review the units they name before records ship", "where": src,
                     # P5: the .pcc that supplies the licence (M2: the needing book's, for a listed book)
                     "command": f"grep -h '^COPYRIGHT:' \"$PCGEN_CORPUS_ROOT/{src}\""})
    if pi_narrow:
        todo.append({"what": f"PI review needed: {len(pi_narrow)} marked name(s) are also rules words of the system "
                     "(a TYPE value, token key or row name of the open SRD books), redacted only in the name, key, "
                     "description and file name of the marked record, never inside tokens; by the 8 hex of the "
                     "SHA-256 of the name (`book_lane.name_hash`): " + ", ".join(sorted({name_hash(n) for n in pi_narrow})),
                     "where": rel,
                     "command": f"grep -rn 'NAMEISPI:YES' \"$PCGEN_CORPUS_ROOT/{os.path.dirname(rel)}\""})
    if notice["pi_review"] == "needed":
        todo.append({"what": f"PI review needed: LICENSE: line(s) {notice['license_lines_claiming_names']} of the .pcc "
                     "claim names of a kind (deities, equipment, feats, spells, ...) that NAMEISPI need not mark",
                     "where": rel, "command": f"grep -n '^LICENSE:' \"$PCGEN_CORPUS_ROOT/{rel}\""})
    # G6: the rows of own files no kind enumerates (KIT, WEAPONPROF, ABILITYCATEGORY, ...): counted, one todo per tag
    not_ingested = {os.path.relpath(p, corpus): {"tag": t, "rows": file_rows(p)} for p, t in files[book]
                    if os.path.basename(p) in en[book]["not_enumerated"]}
    by_tag: dict[str, list] = {}
    for f, v in sorted(not_ingested.items()):
        by_tag.setdefault(v["tag"], []).append(f)
    for tag, fs in sorted(by_tag.items()):
        todo.append({"what": f"{sum(not_ingested[f]['rows'] for f in fs)} row(s) of {len(fs)} {tag} file(s) not "
                     "ingested: no record shape for the kind (book.json files.not_ingested)", "where": fs[0],
                     "command": f"grep -c -v -E '^(#|[[:space:]]*$|SOURCE[A-Z]*:)' \"$PCGEN_CORPUS_ROOT/{fs[0]}\""})
    tagged = en[book]["not_units"].get(INV.TAG_HEADED_ROW, [])
    if tagged:  # small systems lane (gaslight S3): a row form the tools do not read, counted
        todo.append({"what": f"{len(tagged)} row(s) headed by a tag (<TAG>:...) not ingested: a row form the tools "
                     "do not read (book.json rows.not_units)", "where": sorted(tagged)[0],
                     "command": "grep -n -E '^[A-Z]+:' <the file>, without SOURCE...: and CLASS: lines"})
    if as_mod_records:  # G7: the change is held, but not merged into the record it changes
        todo.append({"what": f"{len(as_mod_records)} .MOD row(s) of another book's records held as <kind>_mod/ records "
                     "of this book, not merged into the record they change (book.json rows.mod_rows_as_records)",
                     "where": sorted(as_mod_records)[0][0], "command": f"find {S.book_rel(book)} -path '*_mod/*.json' | wc -l"})
    if mods_elsewhere:  # G6: a .MOD row of another book's record that is merged nowhere
        todo.append({"what": f"{len(mods_elsewhere)} .MOD row(s) of another book's records not ingested: merged "
                     "nowhere (book.json rows.mod_rows_not_merged)", "where": mods_elsewhere[0].split(" ", 1)[0],
                     "command": f"python3 -c \"import json;print(len(json.load(open('{S.book_rel(book)}/book.json'))"
                                "['rows']['mod_rows_not_merged']))\""})
    cp1252 = sorted(os.path.relpath(p, corpus) for p, _t in files[book]
                    if os.path.abspath(p) in S.READ_AS_CP1252)
    if cp1252:  # T4 (c): read as Windows-1252, not refused and not changed in silence
        todo.append({"what": f"{len(cp1252)} own file(s) not UTF-8, read as Windows-1252 (book.json "
                     "files.read_as_windows_1252): check the accented letters of their records", "where": cp1252[0],
                     "command": f"python3 -c \"open('$PCGEN_CORPUS_ROOT/{cp1252[0]}', encoding='utf-8').read()\""})
    rule_lines = S.pcc_rule_lines(corpus, rel)
    if rule_lines:  # B3: a .pcc line that carries rules is in no record and no row count
        todo.append({"what": f"{len(rule_lines)} .pcc rule line(s) ({', '.join(sorted({r['tag'] for r in rule_lines}))}) "
                     "not ingested: rules stated in the .pcc itself, in no record (book.json rows.pcc_rule_lines)",
                     "where": rel, "command": "grep -n -E '(^|\t)(" + "|".join(sorted({r["tag"] for r in rule_lines}))
                     + f"):' \"$PCGEN_CORPUS_ROOT/{rel}\""})
    foreign = S.foreign_files(corpus, rel)
    missing = S.missing_files(corpus, rel)
    own_paths = {r["path"] for r in S.owned_files(corpus, rel)}
    options_elsewhere = [r["raw"] for r in S.pcc_file_refs(corpus, rel) if r["option"] and r["path"] not in own_paths]
    book_needs = needs(corpus, rel, repo)
    todo += needs_todo(rel, book_needs, corpus)
    recs = list(records(root))
    redacted = 0
    for _k, p in recs:
        with open(p, encoding="utf-8") as fh:
            d = json.load(fh)
        redacted += bool(d.get("pi_field") or d.get("pi_marker") or str(d.get("license", "")).upper() != "OGL")
    manifest = {
        "schema_version": SCHEMA_VERSION, "id": book, "pcgen_path": rel, "system": S.system_of(rel),
        "game_mode": S.SYSTEMS[S.system_of(rel)]["game_mode"],
        "campaign": campaign_name(S.read(corpus, rel)), "oracle_sha": sha,
        "license": {**lic, "records_processed": len(recs), "records_redacted": redacted},
        "files": {"own": [os.path.relpath(p, corpus) for p, _t in files[book]], "listed_from_other_books": foreign,
                  # F10: an option on a line of another book's file changes this book's load of it, not that book's
                  # records (they are in that book's folder)
                  "options_on_files_of_other_books": options_elsewhere,
                  "listed_but_absent": missing,
                  "read_as_windows_1252": cp1252,
                  "not_enumerated": en[book]["not_enumerated"],
                  "not_ingested": not_ingested},
        "rows": {"source_rows": source_rows(files[book]),
                 # G5: own .MOD rows of another book's records, held as `<kind>_mod/` records (not merged into it)
                 "mod_rows_as_records": len(as_mod_records),
                 "mod_rows_merged": len({m for m in merged if m[0] in by_base}),
                 "mod_rows_not_merged": mods_elsewhere,
                 "not_units": {k: sorted(v) for k, v in sorted(en[book]["not_units"].items())},
                 # B3 (system lane modern): rules stated by lines of the `.pcc` itself, in no record
                 "pcc_rule_lines": rule_lines},
        "kinds": dict(sorted(kinds.items())), "needs": book_needs, "todo": todo,
        "generated_by": "scripts/book_lane.py",
    }
    sec15, sec15_sources = S.section_15_parts(corpus, src)  # G2 (b): and the lines an OGL text file adds
    sec15_hit = [i for i, line in enumerate(sec15, 1) if SR.redact_text(line, pi_names)[1]]
    if sec15_hit:  # F2: a COPYRIGHT title holds a NAMEISPI name: the folder carries none, so the line is redacted too
        sec15 = [SR.redact_text(line, pi_names)[0] for line in sec15]
        manifest["license"]["section_15_lines_redacted"] = sec15_hit
        manifest["todo"].append({
            "what": f"operator ruling: Section 15 line(s) {sec15_hit} (1-based, among the COPYRIGHT: lines) hold a name "
                    "the book marks NAMEISPI:YES and are redacted in LICENSE.json; the OGL asks for them verbatim",
            "where": src, "command": f"grep -n '^COPYRIGHT:' \"$PCGEN_CORPUS_ROOT/{src}\""})
    if pi_names:  # F2: the manifest names units and rows; PCGen paths stay as they are (the check reads them)
        keep = {k: manifest[k] for k in ("schema_version", "id", "pcgen_path", "system", "game_mode", "needs", "files",
                                         "oracle_sha", "generated_by")}  # the book id is the folder name (`35e_undead`)
        manifest = {**SR.redact_manifest(manifest, pi_names), **keep}
    write_json(os.path.join(root, "book.json"), manifest)
    write_license(root, book, rel, manifest["license"], section_15=sec15, notice=notice_lines or None, sources=sec15_sources,
                  licence_from=None if src == rel else {"book": S.book_id(corpus, src), "pcgen_path": src,
                                                        "ruling": S.LICENCE_FROM_NEEDING_BOOK_RULING})
    return manifest


def mod_rows_without_twins(corpus: str, rows):
    """Fix lane 6 G3 e: the `.MOD` rows of another book's records (kind, target, data-root path, line) without their
    exact twins: a row of the same kind and target whose text is that of an earlier row (the tab runs between the
    fields aside, `book_inventory_producer.twin_text`) is no second record. `(kept rows, twins as (file, line))`."""
    seen, kept, twins = set(), [], []
    for row in rows:
        k, base, rel, ln = row
        key = (k, base.lower(), INV.twin_text(SR.read_line(os.path.join(corpus, rel), ln)))
        if key in seen:
            twins.append((os.path.basename(rel), ln))
            continue
        seen.add(key)
        kept.append(row)
    return kept, twins


def race_mod_kind(corpus: str, rel: str, name: str, book: str) -> str:
    """More books lane M5 (c): the kind of the target of a RACE `.MOD` row of another book's record: the first RACE
    row named `name` (first column or `KEY:`) in the book's loaded files, then `copy_base_files`, is `monster` when the
    system's race rule makes it one (`book_inventory_producer.is_monster_race_row`); else (or not found) `race`."""
    rule = INV.race_rule_of(book)
    files = [(r["path"], r["tag"]) for r in S.loaded_files(corpus, rel)] + copy_base_files(corpus, rel)
    for path, tag in files:
        if tag != "RACE" or not os.path.isfile(os.path.join(corpus, path)):
            continue
        for line in S.read(corpus, path).splitlines():
            fields = line.split("\t")
            head = fields[0].strip()
            if not head or head.startswith("#") or any(m in head for m in (".MOD", ".COPY", ".FORGET")):
                continue
            if head == name or (INV.token_value(fields, "KEY:") or "").strip() == name:
                return "monster" if INV.is_monster_race_row(fields, True, rule) else "race"
    return "race"


def copy_base_files(corpus: str, rel: str) -> list[tuple[str, str]]:
    """H2: the files a `.COPY=` base is looked up in after the book's own loaded files (`Context.mods`), in order: the
    loaded files of each needed book (direct and through needs of needs), then the own files of the open SRD books
    (`system_lane.SYSTEMS[system]["core"]`). Never a file of any other book of the system."""
    system = S.system_of(rel)
    out, seen = [], {r["path"] for r in S.loaded_files(corpus, rel)}
    for p in SR.needed_pccs(corpus, rel):
        for r in S.loaded_files(corpus, p):
            if r["path"] not in seen:
                seen.add(r["path"])
                out.append((r["path"], r["tag"]))
    core = S.SYSTEMS.get(system, {}).get("core")
    for p in S.system_pccs(corpus, system):
        if core and p.startswith(core.rstrip("/") + "/"):
            for r in S.owned_files(corpus, p):
                if r["path"] not in seen:
                    seen.add(r["path"])
                    out.append((r["path"], r["tag"]))
    return out


def file_rows(path: str) -> int:
    """G6: the rows of a file: not blank, not a comment, not a `SOURCE...:` header line."""
    n = 0
    for line in INV.lines_of(path) or []:
        first = line.split("\t", 1)[0].strip()
        if first and not first.startswith("#") and not re.match(r"^SOURCE[A-Z]*:", first):
            n += 1
    return n


def source_rows(own) -> int:
    """F7: the rows of a book's own object files: not blank, not a comment, not a header directive (a `.MOD` row
    counts, so a `.MOD`-only book holds rows)."""
    n = 0
    for path, tag in own:
        if tag in INV.NON_OBJECT_TAGS:
            continue
        for line in INV.lines_of(path) or []:
            first = line.split("\t", 1)[0].strip()
            if first and not first.startswith("#") and (not INV.is_directive(first) or first.startswith("CLASS:")
                                                         or first.split(":", 1)[0].isdigit()):  # G5
                n += 1
    return n


def kind_files(book_dir: str, units: list[dict]) -> dict[str, list[str]]:
    """Kind -> the files its units come from, relative to the book folder (sub-folder included: the inventory
    names only the file)."""
    where: dict[str, list[str]] = {}
    for dirpath, _d, files in os.walk(book_dir):
        for f in files:
            where.setdefault(f, []).append(os.path.relpath(os.path.join(dirpath, f), book_dir))
    out: dict[str, set[str]] = {}
    for u in units:
        out.setdefault(u["kind"], set()).update(where.get(u["file"], [u["file"]]))
    return {k: sorted(v) for k, v in out.items()}


def run(repo: str, book: str, rel: str, only: set[str] | None = None) -> dict:
    """`only`: make the records of these Python kinds alone (`make`); the recount is the whole book either way."""
    corpus, repo_dir = INV.oracle_paths()
    sha = INV.pinned_sha(REPO, repo_dir)
    if S.system_of(rel):
        return run_system(repo, book, rel, corpus, sha)
    if not os.path.isdir(os.path.join(corpus, rel)) or not any(f.endswith(".pcc") for f in os.listdir(os.path.join(corpus, rel))):
        raise Refused(f"{rel}: not a PCGen book folder (no .pcc) under {corpus}")
    if lane_id(rel) != book:
        raise Refused(f"--id {book} is not the D-7 id of {rel} ({lane_id(rel)})")
    book_dirs = dict(FileFinder.BOOK_DIRS)
    if book_dirs.get(book, rel) != rel:
        raise Refused(f"{book}: a BOOK_DIRS row with another path ({book_dirs[book]})")
    book_dirs[book] = rel  # in memory only: no shared file is edited
    en, units = INV.enumerate_corpus(corpus, book_dirs)
    if en[book]["unknown"]:
        raise Refused("UNCLASSIFIED_FILES " + " ".join(en[book]["unknown"]))
    units = [u for u in units if u["source_book"] == book]
    root = os.path.join(repo, "data", "corpus", book)
    before = {p: open(p, "rb").read() for _k, p in records(root)}
    lane_todo = make_records(repo, corpus, book, rel, units, root, only)
    keep_unchanged_stamps(before)
    lic, third_lines = license_split(corpus, rel)
    tp_names = third_party_names(third_lines)
    held = held_sources(root)
    kinds: dict[str, dict] = {}
    for u in units:
        k = kinds.setdefault(u["kind"], {"pcgen": 0, "held": 0, "excluded": {}})
        k["pcgen"] += 1
        # any folder: a kind's records may sit in another kind's folder (race_trait -> race_trait_generic/,
        # equipment_modifier -> equipment/)
        if any((u["file"], u["line"]) in v for v in held.values()):
            k["held"] += 1
            continue
        third = u["id"] in INV.THIRD_PARTY_LEFT_OUT or any(re.search(rf"\b{re.escape(n)}\b", u["name"].lower()) for n in tp_names)
        k["excluded"].setdefault(THIRD_PARTY if third else JOIN, []).append(u["id"])
    for kind, files in kind_files(os.path.join(corpus, rel), units).items():
        kinds[kind]["files"] = files
    for k in kinds.values():
        for ids in k["excluded"].values():
            ids.sort()
    todo = [{"what": f"{kind}: {sum(len(v) for r, v in k['excluded'].items() if r == JOIN)} unit(s) not made in the lane",
             "where": f"data/corpus/{book}/{kind}/", "command": f"python3 scripts/book_lane.py run --id {book} "
             f"--pcgen-path {rel} (after the join's generators), then check"}
            for kind, k in sorted(kinds.items()) if JOIN in k["excluded"]]
    todo += lane_todo
    if lic["third_party_copyright_lines"]:
        todo.append({"what": f"third-party COPYRIGHT line(s) {lic['third_party_copyright_lines']} (1-based, among the "
                     "COPYRIGHT: lines): review the units they name before records ship", "where": f"{rel}/*.pcc",
                     "command": f"grep -h '^COPYRIGHT:' \"$PCGEN_CORPUS_ROOT/{rel}\"/*.pcc"})
    book_needs = needs(corpus, rel)
    todo += needs_todo(rel, book_needs)
    os.makedirs(root, exist_ok=True)
    recs = list(records(root))
    redacted = 0
    for _k, p in recs:
        with open(p, encoding="utf-8") as fh:
            d = json.load(fh)
        redacted += bool(d.get("pi_field") or d.get("pi_marker") or str(d.get("license", "")).upper() != "OGL")
    manifest = {
        "schema_version": SCHEMA_VERSION, "id": book, "pcgen_path": rel,
        "campaign": next((campaign_name(t) for t in pcc_texts(os.path.join(corpus, rel)) if campaign_name(t)), None),
        "oracle_sha": sha,
        "license": {**lic, "records_processed": len(recs), "records_redacted": redacted},
        "kinds": dict(sorted(kinds.items())), "needs": book_needs, "todo": todo,
        "generated_by": "scripts/book_lane.py",
    }
    path = os.path.join(root, "book.json")
    if os.path.isfile(path):  # keys run does not make (`registry`, written by book_registry.py --join) stay
        old = json.load(open(path, encoding="utf-8"))
        manifest.update({k: v for k, v in old.items() if k not in manifest})
    write_json(path, manifest)
    write_license(root, book, rel, manifest["license"])
    return manifest


# The gap generators (gen_feat_gap_tables, gen_equipment_gap_tables) read every row of a listed file as the kind.
GAP_FILE_WORD = {"feat": "feat", "equipment": "equip", "equipment_modifier": "equip"}
# G5, G7: the kinds whose .MOD rows of another book's records are written as `<kind>_mod/` records: every kind
MOD_RECORD_KINDS = tuple(INV.KINDS)
PY_KINDS = ("template", "power", "domain", "language", "skill", "deity")  # ingest_simple_filename_kinds TARGET_KINDS
MADE_KINDS = PY_KINDS + ("ability", "race_trait", "trait")
# The kinds a system book writes with `ingest_generic_kind` (`<kind>_generic/`, the shape Pathfinder folders hold for
# feat, race, monster, class and trait): every kind that neither the simple ingest nor ingest_ability nor
# ingest_race_trait_generic writes. The curated Pathfinder shapes of these kinds are made by generators keyed by
# compiled per-book tables, which have no one-book mode.
GENERIC_KINDS = tuple(k for k in INV.KINDS if k not in PY_KINDS + ("ability", "race_trait"))


class patched:
    """Set module attributes for one call and put them back (the ingests resolve files through module globals)."""

    def __init__(self, module, **attrs):
        self.m, self.attrs, self.saved = module, attrs, {}

    def __enter__(self):
        for k, v in self.attrs.items():
            self.saved[k] = getattr(self.m, k)
            setattr(self.m, k, v)
        return self.m

    def __exit__(self, *exc):
        for k, v in self.saved.items():
            setattr(self.m, k, v)


def make_records(repo: str, corpus: str, book: str, rel: str, units: list[dict], root: str,
                 only: set[str] | None = None, by_base=None, tool=None, ctx=None, report=None,
                 mod_rows=()) -> list[dict]:
    """The one-book record steps. The Python ingests read a work-inventory made in memory for this book only (a
    temp file outside the repo) and write `<repo>/data/corpus/<book>/`; then `book_lane_data` (the prebuilt Rust
    part, workflow-instruction.md 4.1) runs on that folder. Returns todo entries for steps that could not run."""
    import contextlib
    import importlib
    import tempfile
    inv_units = [{"id": u["id"], "book": book, "kind": u["kind"], "name": u["name"], "corpus_key": u["key"],
                  "source_file": u["file"], "source_line": u["line"]}
                 for u in units if u["id"] not in INV.THIRD_PARTY_LEFT_OUT]
    held = {(f, l) for v in held_sources(root).values() for f, l in v}
    todo = []
    with tempfile.TemporaryDirectory(prefix=f"book_lane_{book}_") as tmp:
        inv_path = os.path.join(tmp, "inventory.json")
        write_json(inv_path, {"books": [{"id": book, "dir": rel}], "units": inv_units})
        ledger = os.path.join(tmp, "ledger.json")
        write_json(ledger, {"rows": [{"id": u["id"], "kind": u["kind"], "join_status": "no_record"}
                                     for u in inv_units if (u["source_file"], u["source_line"]) not in held]})
        out_root = os.path.dirname(root)  # data/corpus; a system book: its system's folder (C3)
        if by_base is not None:  # a system book: its files by name, never a walk of the data by folder name
            make_system_records(repo, corpus, book, inv_units, inv_path, ledger, out_root, by_base)
            written = SR.write_mod_records(root, corpus, mod_rows)  # G5: before the last pass (PI screen)
            # the last pass over every record the writers wrote (system_records: Product Identity, ...)
            done_report = SR.finish_book(root, corpus, units, ctx or SR.Context())
            cap_record_names(repo, root)  # fix lane 7 G3: after every Python writer, before book_lane_data
            if report is not None:
                report.update(done_report)
                report["mod_records"] = written
        with open(os.devnull, "w") as null, contextlib.redirect_stdout(null):
            if by_base is not None:
                pass
            elif any(u["kind"] in PY_KINDS and (only is None or u["kind"] in only) for u in inv_units):
                simple = importlib.import_module("ingest_simple_filename_kinds")
                if simple.main(["--inventory", inv_path, "--pcgen-root", corpus, "--out-root", out_root,
                                "--book", book]) != 0:
                    raise Refused("ingest_simple_filename_kinds failed")
            for mod, kind, argv in (("ingest_ability", "ability", []),
                                    ("ingest_race_trait_generic", "race_trait", ["--ledger", ledger]),
                                    ("ingest_generic_kind", "trait", ["--kind", "trait", "--ledger", ledger])):
                if (by_base is not None or not any(u["kind"] == kind for u in inv_units)
                        or (only is not None and kind not in only)):
                    continue
                m = importlib.import_module(mod)
                m.REPO_ROOT, m.INVENTORY_PATH = repo, inv_path  # module globals: the lane's tree, this book only
                # The ingests find a book's folder by its name; an adventure-path part's id is not its folder name.
                tree_index = m.__dict__.setdefault("_tree_dir_index", m.build_dir_index)
                m.build_dir_index = lambda r, _t=tree_index: {**_t(r), book: [os.path.join(corpus, rel)]}
                saved, sys.argv = sys.argv, [mod] + argv
                try:
                    if m.main() != 0:
                        raise Refused(f"{mod} failed")
                finally:
                    sys.argv = saved
    tool = tool or os.environ.get("BOOK_LANE_DATA") or shutil.which("book_lane_data")
    if not tool:
        todo.append({"what": "book_lane_data not on PATH: member typing and the _settled bundles not made",
                     "where": f"{S.book_rel(book)}/", "command": "export PATH=$HOME/cargo-target/stc50-lane-tool/bin:$PATH"
                     f"; python3 scripts/book_lane.py run --id {book} --pcgen-path {rel}"})
    elif os.path.isdir(root):
        mode = ["--game-mode", S.SYSTEMS[S.system_of(rel)]["game_mode"]] if S.system_of(rel) else []
        r = subprocess.run([tool, "--repo", repo, "--book", book, "--pcgen-path", rel, "--out", root] + mode,
                           capture_output=True, text=True)
        if r.returncode != 0:
            raise Refused(f"book_lane_data exit {r.returncode}: {r.stderr.strip()}")
        print(r.stdout.strip(), file=sys.stderr)
    return todo


# Fix lane 7 G3: the longest repo-relative path of a system book's record. Windows allows 259 characters, and the
# runner's folder prefix takes 17; 200 leaves room. The Pathfinder writers are not changed (their books are not here).
MAX_REPO_PATH = 200


def capped_record_path(rel: str) -> str:
    """`rel` (repo-relative, `/`) if it fits in MAX_REPO_PATH; else its file name cut so the path is MAX_REPO_PATH
    long, ending in `_` and the first 10 hex of the SHA-256 of the full file name (unique in its folder)."""
    if len(rel) <= MAX_REPO_PATH:
        return rel
    folder, name = rel.rsplit("/", 1)
    stem, ext = os.path.splitext(name)
    tag = "_" + hashlib.sha256(name.encode()).hexdigest()[:10]
    keep = MAX_REPO_PATH - len(folder) - 1 - len(tag) - len(ext)
    if keep < 1:
        raise Refused(f"{folder}/: the folder leaves no room for a file name in {MAX_REPO_PATH} characters")
    return f"{folder}/{stem[:keep]}{tag}{ext}"


def cap_record_names(repo: str, root: str) -> int:
    """Rename every file under the book folder `root` whose repo-relative path is longer than MAX_REPO_PATH to
    `capped_record_path`; a name that fits is not touched. Returns the number renamed."""
    n = 0
    for dirpath, _dirs, files in os.walk(root):
        for f in sorted(files):
            rel = os.path.relpath(os.path.join(dirpath, f), repo).replace(os.sep, "/")
            new = capped_record_path(rel)
            if new == rel:
                continue
            dest = os.path.join(repo, *new.split("/"))
            if os.path.exists(dest):
                raise Refused(f"{new}: a capped name is taken")
            os.rename(os.path.join(dirpath, f), dest)
            n += 1
    return n


def keep_unchanged_stamps(before: dict[str, bytes]) -> None:
    """A rerun re-stamps `ingested_at` on every record it rewrites; a record that differs in nothing else keeps
    its old bytes, so a rerun changes only the records it really changed."""
    def unstamped(raw: bytes) -> dict:
        d = json.loads(raw)
        d.pop("ingested_at", None)
        return d
    for p, old in before.items():
        if not os.path.isfile(p):
            continue
        new = open(p, "rb").read()
        if new != old and unstamped(new) == unstamped(old):
            with open(p, "wb") as fh:
                fh.write(old)


def make_system_records(repo, corpus, book, inv_units, inv_path, ledger, out_root, by_base) -> None:
    """The writers of a system book, each pointed at the book's own files by name (`by_base`)."""
    import contextlib
    import importlib
    kinds = {u["kind"] for u in inv_units}
    book_dir = os.path.dirname(next(iter(by_base.values())))
    resolve = lambda _index, _root, _book, fn: [by_base[fn]] if fn in by_base else []  # noqa: E731
    with open(os.devnull, "w") as null, contextlib.redirect_stdout(null), unflagged_names_kept(), \
            contextlib.ExitStack() as stack:
        if kinds & set(PY_KINDS):
            simple = importlib.import_module("ingest_simple_filename_kinds")
            # The Pathfinder 5-segment source.path check does not hold for a system book (`35e/<pub>/<book>/x.lst`):
            # the path relative to the data root, as `ingest_generic_kind` writes it.
            rel_path = lambda file_path, root: os.path.relpath(file_path, root).replace(os.sep, "/")  # noqa: E731
            with patched(simple, build_book_index=lambda _root, _inv: ({book: book_dir}, {}),
                         find_file=lambda _b, _bp, _inc, basename, _cache: by_base.get(basename),
                         compose_source_path=rel_path):
                if simple.main(["--inventory", inv_path, "--pcgen-root", corpus, "--out-root", out_root,
                                "--book", book]) != 0:
                    raise Refused("ingest_simple_filename_kinds failed")
        steps = [("ingest_ability", "ability", []), ("ingest_race_trait_generic", "race_trait", ["--ledger", ledger])]
        steps += [("ingest_generic_kind", k, ["--kind", k, "--ledger", ledger]) for k in GENERIC_KINDS]
        # `ingest_race_trait_generic` skips a row whose name is Product Identity; `ingest_generic_kind` writes it into
        # the same `race_trait_generic/` folder under a Codex-made name (decisions §24): it takes the rows left.
        # The same for a unit of a simple kind the simple ingest refuses (a rescued `.MOD` row: citation check):
        # `ingest_generic_kind` writes it into `<kind>_generic/`.
        for k in ("race_trait",) + PY_KINDS:
            steps.append(("ingest_generic_kind", k, ["--kind", k, "--ledger", ledger]))
        root = os.path.join(out_root, book)
        writer_repo = stack.enter_context(writer_view(repo, out_root))
        for mod, kind, argv in steps:
            if kind not in kinds:
                continue
            if mod == "ingest_generic_kind" and kind in ("race_trait",) + PY_KINDS:
                held = {s for v in held_sources(root).values() for s in v}
                left = [{"id": u["id"], "kind": u["kind"], "join_status": "no_record"} for u in inv_units
                        if u["kind"] == kind and (u["source_file"], u["source_line"]) not in held]
                if not left:
                    continue
                write_json(ledger, {"rows": left})
            m = importlib.import_module(mod)
            saved, sys.argv = sys.argv, [mod] + argv
            try:
                with patched(m, REPO_ROOT=writer_repo, INVENTORY_PATH=inv_path, build_dir_index=lambda _root: {},
                             resolve_file=resolve):
                    if m.main() != 0:
                        raise Refused(f"{mod} --kind {kind} failed")
            finally:
                sys.argv = saved


@contextlib.contextmanager
def writer_view(repo: str, out_root: str):
    """Combine lane C3: the writers (`ingest_generic_kind`, `ingest_ability`, `ingest_race_trait_generic`, shared with
    Pathfinder) write `<REPO_ROOT>/data/corpus/<book>/`. For a book whose folder is not under `<repo>/data/corpus`
    (a system book, `system_lane.book_root`) they get a scratch REPO_ROOT whose `data/corpus` is a link to `out_root`,
    the folder that holds the book, so they write into it and never into `data/corpus`."""
    import tempfile
    if os.path.abspath(out_root) == os.path.abspath(os.path.join(repo, "data", "corpus")):
        yield repo
        return
    with tempfile.TemporaryDirectory(prefix="book_lane_view_") as view:
        os.makedirs(os.path.join(view, "data"))
        os.symlink(os.path.abspath(out_root), os.path.join(view, "data", "corpus"))
        yield view


# Operator ruling R1 (2026-12-25): in a system book only PCGen's own flags (`NAMEISPI:YES`, `DESCISPI:YES`) hide a
# name or a text. The writers are shared with Pathfinder, which keeps its fixed term list (`pi_scrub.
# PI_BLACKLIST_TERMS`) and its rename of every deity (`ingest_simple_filename_kinds.NAME_ALWAYS_PI_KINDS`); for a
# system book both are switched off for the call, in every writer module that binds them.
WRITER_MODULES = ("ingest_simple_filename_kinds", "ingest_ability", "ingest_race_trait_generic", "ingest_generic_kind")
# `pi_term_hit`: the name of the same check in the writers on develop (an alias of the concatenated-term scan).
LIST_CHECKS = ("normalized_term_hit", "blacklist_term_hit_including_concatenated", "pi_term_hit")
# Rulings lane T4 (c): the writers' row readers, pointed at `system_lane.read_file` (UTF-8, else Windows-1252) for a
# system book; `ingest_simple_filename_kinds.read_line` also turns a soft hyphen into `-`, kept.
ROW_READERS = {"ingest_generic_kind": "read_row", "ingest_ability": "read_row", "ingest_race_trait_generic": "read_row",
               "ingest_simple_filename_kinds": "read_line"}


def _row_reader(soft_hyphen: bool):
    def read(path: str, line_no: int):
        lines = S.read_file(path).split("\n")
        if line_no < 1 or line_no > len(lines):
            return None if soft_hyphen else ""
        row = lines[line_no - 1]
        return row.replace("\u00ad", "-") if soft_hyphen else row
    return read


@contextlib.contextmanager
def unflagged_names_kept():
    import importlib
    saved = []
    try:
        for name in WRITER_MODULES:
            m = importlib.import_module(name)
            for attr in LIST_CHECKS:
                if hasattr(m, attr):
                    saved.append((m, attr, getattr(m, attr)))
                    setattr(m, attr, lambda *_a, **_k: None)
            reader = ROW_READERS.get(name)
            if reader and hasattr(m, reader):
                saved.append((m, reader, getattr(m, reader)))
                setattr(m, reader, _row_reader(name == "ingest_simple_filename_kinds"))
            if hasattr(m, "scrub_name_pi_tokens"):  # fix lane 5 F3, F4: only the name, and no fixed term list
                saved.append((m, "scrub_name_pi_tokens", m.scrub_name_pi_tokens))
                m.scrub_name_pi_tokens = SR.own_name_tokens
            if hasattr(m, "NAME_ALWAYS_PI_KINDS"):
                saved.append((m, "NAME_ALWAYS_PI_KINDS", m.NAME_ALWAYS_PI_KINDS))
                m.NAME_ALWAYS_PI_KINDS = frozenset()
        yield
    finally:
        for m, attr, v in reversed(saved):
            setattr(m, attr, v)


def write_json(path: str, doc: dict) -> None:
    tmp = f"{path}.tmp{os.getpid()}"
    with open(tmp, "w", encoding="utf-8") as fh:
        fh.write(json.dumps(doc, indent=2, sort_keys=True, ensure_ascii=False) + "\n")
    os.replace(tmp, path)


# Fix lane 5 F5 (operator rulings R1-R3): what a system book's LICENSE.json says about its names, true for every
# system book: only the source's own flags hide a name or a text; no fixed term list acts on it.
SYSTEM_PI_NOTE = ("Names and texts the source flags (NAMEISPI:YES, DESCISPI:YES in its rows, or in the rows of a book "
                  "it needs) are hidden; names the source does not flag are kept as shipped. Rules text is Open Game "
                  "Content.")
# Fix lane 6 G2 (a): where a system book's hidden names come from (the row flags, never its Section 15).
SYSTEM_PI_SOURCE = ("the source's own row flags: a name is hidden where its row (or a row of a book it needs) says "
                    "NAMEISPI:YES, a text where it says DESCISPI:YES; section_15 is the copyright notice the licence "
                    "asks to carry, not a list of Product Identity")
SYSTEM_POLICY = {"blacklist_source": "none: no fixed term list acts on a system book (operator rulings R1, R3)",
                 "blacklist_version_reviewed": None, "flags": "NAMEISPI:YES, DESCISPI:YES"}


def system_license_texts(doc: dict) -> dict:
    """F5: `doc` (a LICENSE.json) with the true texts of a system book (`SYSTEM_PI_NOTE`, `SYSTEM_POLICY`); every
    other field kept."""
    doc = json.loads(json.dumps(doc))
    doc.setdefault("license_declaration", {})["product_identity_note"] = SYSTEM_PI_NOTE
    doc["license_declaration"]["product_identity_source"] = SYSTEM_PI_SOURCE  # G2 (a)
    doc.setdefault("redaction_policy", {}).update(SYSTEM_POLICY)
    return doc


def write_license(root: str, book: str, rel: str, lic: dict, section_15=None, notice=None, sources=None,
                  licence_from=None) -> None:
    """docs/governance/ogl-pi-blacklist.md section 5 shape; `classified_at` kept from an earlier run. `section_15`
    (a system book): the book's COPYRIGHT lines, verbatim, the Section 15 the licence requires to be carried.
    `notice` (H3): the `.pcc`'s permission or policy sentences, verbatim. `sources` (G2 b): where the `section_15`
    lines come from (`system_lane.section_15_parts`). `licence_from` (M2): `{book, pcgen_path, ruling}` of the book
    whose licence fields a listed book with no licence line carries (`system_lane.licence_source`)."""
    path = os.path.join(root, "LICENSE.json")
    if os.path.isfile(path):  # kept as written (a reviewed file stays reviewed); only the counts follow the folder
        old = json.load(open(path, encoding="utf-8"))
        if notice is not None and old.get("notice") != notice:
            old["notice"] = notice
            write_json(path, old)
        if section_15 is not None and old.get("section_15") != section_15:
            old["section_15"] = section_15
            write_json(path, old)
        if sources is not None and old.get("section_15_sources") != sources:
            old["section_15_sources"] = sources
            write_json(path, old)
        if section_15 is not None and system_license_texts(old) != old:  # F5: a system book (it has a Section 15)
            old = system_license_texts(old)
            write_json(path, old)
        if (old.get("records_processed"), old.get("records_redacted")) != (lic["records_processed"], lic["records_redacted"]):
            note = old.get("screening_method_note", "")
            if note.startswith(f"records_processed {old.get('records_processed')} = "):  # the tool's own note quotes the counts
                note = re.sub(r"^records_processed \d+ = ", f"records_processed {lic['records_processed']} = ", note)
                old["screening_method_note"] = re.sub(r"records_redacted \d+ = ", f"records_redacted {lic['records_redacted']} = ", note, count=1)
            old.update(records_processed=lic["records_processed"], records_redacted=lic["records_redacted"])
            write_json(path, old)
        return
    stamp = subprocess.run(["date", "-u", "+%Y-%m-%dT%H:%M:%SZ"], capture_output=True,
                                                       text=True).stdout.strip()
    ogl = "ISOGL:YES" if lic["isogl"] else "no ISOGL: line"
    extra = {"section_15": section_15} if section_15 is not None else {}
    if sources is not None:
        extra["section_15_sources"] = sources
    if notice is not None:
        extra["notice"] = notice
    carries = f"the book's .pcc carries {ogl} and {lic['copyright_lines']} COPYRIGHT line(s)"
    if licence_from is not None:  # M2: said in plain words
        extra["licence_from"] = licence_from
        carries = (f"the book's own .pcc carries no licence line; by {licence_from['ruling']}, it carries the licence "
                   f"of the book that needs it, {licence_from['book']} ({licence_from['pcgen_path']}), whose .pcc "
                   f"carries {ogl} and {lic['copyright_lines']} COPYRIGHT line(s)")
    doc = {**extra,
        "book": book,
        "classified_at": stamp,
        "classified_by_cycle": "book lane (scripts/book_lane.py run)",
        "license_declaration": {
            "open_game_content": f"OGL 1.0a (Wizards of the Coast), inlined verbatim per docs/governance/ogl-pi-blacklist.md "
                                 f"§2.2; {carries}",
            "product_identity_source": "the book's OGL Section 15 Product Identity section (its .pcc COPYRIGHT block)",
            "product_identity_note": "Named deities, NPCs and unique places are Product Identity; rules text is Open Game "
                                     "Content. Records are screened by the generators against the blacklist term list "
                                     "and the row's NAMEISPI:/DESCISPI: tokens.",
        },
        "operator_sign_off": {"note": "Set true only after an operator has reviewed this book's classification pass, per "
                                      "docs/governance/ogl-pi-blacklist.md's DRAFT header.",
                              "signed_off": False, "signed_off_at": None},
        "records_processed": lic["records_processed"],
        "records_redacted": lic["records_redacted"],
        "redaction_policy": {"blacklist_source": "docs/governance/ogl-pi-blacklist.md",
                             "blacklist_version_reviewed": "2026-07-27", "marker": MARKER,
                             "pi_field_recorded": True, "schema_preserving": True},
        "redistribution_posture": "ogl-notice-attached",
        "screening_method_note": f"records_processed {lic['records_processed']} = find {S.book_rel(book)} -mindepth 2 "
                                 "-name '*.json' ! -name LICENSE.json ! -name book.json -not -path '*/_parity/*' "
                                 f"-not -path '*/_settled/*' | wc -l; records_redacted {lic['records_redacted']} = those "
                                 "whose pi_marker or pi_field is set or whose license is not OGL. Third-party COPYRIGHT "
                                 f"lines: {len(lic['third_party_copyright_lines'])} (book.json license). Written by "
                                 "scripts/book_lane.py; not an exhaustive human legal review.",
    }
    write_json(path, system_license_texts(doc) if section_15 is not None else doc)


def relicense(repo: str, book: str) -> bool:
    """F5: write the true texts into a system book's kept LICENSE.json (`system_license_texts`); G2 (b): and its
    `section_15` again (`system_lane.section_15_parts`, the flagged names redacted as the run does) when its
    book.json names a `.pcc` of the corpus. No other file is written. True when the file changed."""
    path = os.path.join(S.book_root(repo, book), "LICENSE.json")
    if not system_of_id(book):
        raise Refused(f"{book}: not a system book")
    old = json.load(open(path, encoding="utf-8"))
    new = system_license_texts(old)
    try:
        rel = json.load(open(os.path.join(os.path.dirname(path), "book.json"), encoding="utf-8")).get("pcgen_path")
    except (OSError, ValueError):
        rel = None
    corpus = INV.oracle_paths()[0] if rel else None
    if rel and os.path.isfile(os.path.join(corpus, rel)):  # G2 (b): the Section 15 an OGL text file adds
        sec15, sources = S.section_15_parts(corpus, S.licence_source(corpus, rel))  # M2: a listed book's source
        strong, _narrow = SR.split_pi(corpus, rel)
        hit = [i for i, line in enumerate(sec15, 1) if SR.redact_text(line, strong)[1]]
        sec15 = [SR.redact_text(line, strong)[0] for line in sec15]
        if hit and new.get("section_15") != sec15:  # the redacted places are named in book.json, which is not written
            print(f"{book}: Section 15 line(s) {hit} hold a flagged name (redacted)", file=sys.stderr)
        new["section_15"], new["section_15_sources"] = sec15, sources
        notice = book_notice(corpus, rel, strong)  # P4: the designation of Product Identity, names hidden
        if notice:
            new["notice"] = notice
    if new != old:
        write_json(path, new)
    return new != old


# More books lane M3: the note a book written by the ruling keeps in book.json (`license.pi_review_note`)
PI_REVIEW_NOTE = ("operator ruling 2026-12-26: the book is written; its {n} marked name(s) that are also rules words of "
                  "the system are hidden in their own record only (name, key, description, file name), never inside "
                  "tokens; pi_review stays needed")


# --- holds (H3) ---------------------------------------------------------------------------------------

# a `.pcc` INFOTEXT:/LICENSE: line that speaks of permission, a trademark or a use policy (fix lane 3 step 0 d)
PERMISSION = re.compile(r"permission|trademark|community use|used under|closed content|authori[sz]ed", re.IGNORECASE)
_OWN_HOLDS: dict[tuple, list] = {}


def holds_file(repo: str, system: str) -> str:
    return os.path.join(repo, "docs", "stc", "system-lanes", f"{system}-holds.tsv")


def hand_holds(repo: str, system: str) -> dict[str, str]:
    """H3: the operator's hand list `docs/stc/system-lanes/<system>-holds.tsv` (columns id, reason; a header line)."""
    out = {}
    try:
        lines = open(holds_file(repo, system), encoding="utf-8").read().splitlines()
    except OSError:
        return out
    for line in lines[1:]:
        if line.strip() and not line.startswith("#"):
            bid, _sep, why = line.partition("\t")
            out[bid.strip()] = why.strip()
    return out


def permission_lines(corpus: str, pcc: str) -> list[str]:
    """H3: the `.pcc`'s INFOTEXT:/LICENSE: lines (verbatim, `TAG:value`) that speak of permission, a trademark or a
    use policy, and (system lane modern B5) its COPYRIGHT: lines with such a sentence that is not about artwork."""
    return [x for _n, x in permission_line_places(corpus, pcc)]


def permission_line_places(corpus: str, pcc: str) -> list[tuple[int, str]]:
    """`(line number, TAG:value)` of each line `permission_lines` gives (system lane modern B5: the hold reason
    names the line numbers, never the sentence, which can hold a trademark or a setting name)."""
    out = []
    for n, line in enumerate(S.read(corpus, pcc).splitlines(), 1):
        by_permission = open_by_permission_line(line)
        for t, v in S.pcc_tags(line):
            # fix lane 5 F7: the artwork exception reads INFOTEXT: and LICENSE: sentences too (no real book changes
            # its hold state: test CopyrightPermission.test_fix5_f7_no_real_book_changes_its_hold_state)
            if t in ("INFOTEXT", "LICENSE", "COPYRIGHT") and any(
                    PERMISSION.search(s) and not ARTWORK_ONLY.search(s)
                    and not (by_permission and any(r.search(s) for r in ORDINARY_LICENCE_SENTENCES))
                    for s in re.split(r"(?<=[.!?;])\s+", v)):
                out.append((n, f"{t}:{v}"))
    return out


# More books lane part 2, P4: a `.pcc` INFOTEXT:/LICENSE: line that designates Product Identity (what is not open,
# and the notice it asks a user to bear) is carried in LICENSE.json `notice`, from the designation to the end of the
# line, verbatim, with the book's own flagged names hidden (35e_shadmar, its line 29, the one parked book with one).
DESIGNATION = re.compile(r"\bdesignation of product identity\b", re.IGNORECASE)


def designation_lines(corpus: str, pcc: str) -> list[str]:
    out = []
    for line in S.read(corpus, pcc).splitlines():
        for t, v in S.pcc_tags(line):
            m = DESIGNATION.search(v) if t in ("INFOTEXT", "LICENSE") else None
            if m:
                out.append(v[m.start():].strip())
    return out


def book_notice(corpus: str, pcc: str, names) -> list[str]:
    """The LICENSE.json `notice` of a book: its permission or policy lines (H3), then its Product Identity
    designation (P4), each with the flagged names `names` hidden by the marker."""
    return [SR.redact_text(x, names)[0] for x in permission_lines(corpus, pcc) + designation_lines(corpus, pcc)]


# More books lane M1 (operator ruling 2026-12-26): a public statement in a `.pcc` that the book is printed under the
# open licences 'by permission' of the system's publisher is the ordinary open licence statement, not a private deal.
# The shape (one real line over the 11 systems, test OpenLicenceByPermission): the sentence names the Open Game
# License and says the book is done under it "by permission from Wizards of the Coast".
OPEN_BY_PERMISSION = re.compile(r"\bopen game license\b.*?\bby permission (?:from|of) wizards of the coast\b",
                                re.IGNORECASE)
# The ordinary licence sentences that stand beside it in that line; they hold no book only in a line with the
# by-permission statement (each shape taken from that line): the statement itself, the OGL use sentence, the
# reservation of the closed portions (`except ... the limited license`), the trademark disclaimer, and the system
# publisher's trademark notice. A sentence may end in a closing quote of the source (`\W*$`).
ORDINARY_LICENCE_SENTENCES = (
    OPEN_BY_PERMISSION,
    re.compile(r"^open game content may only be used under and in accordance with the terms of the ogl\b",
               re.IGNORECASE),
    re.compile(r"^reproduction or use without the written permission of the publisher is expressly forbidden, except "
               r"for the purpose of review or use consistent with the limited license above\W*$", re.IGNORECASE),
    re.compile(r"\bis not a challenge to the trademark or copyright concerned\W*$", re.IGNORECASE),
    re.compile(r"^are registered trademarks of wizards of the coast, and are used with permission\W*$", re.IGNORECASE),
)


def open_by_permission_line(line: str) -> bool:
    """M1: the `.pcc` line holds the open-licence-by-permission statement in an `INFOTEXT:`, `LICENSE:` or
    `COPYRIGHT:` field (`OPEN_BY_PERMISSION`)."""
    return any(t in ("INFOTEXT", "LICENSE", "COPYRIGHT") and OPEN_BY_PERMISSION.search(v) for t, v in S.pcc_tags(line))


# System lane modern B5: a sentence of a `COPYRIGHT:` line that speaks of artwork, a cover or a logo (`Included
# artwork is <artist> and is included by permission.`) holds no book: no image is ever written. Read in `COPYRIGHT:`
# lines, and (fix lane 5 F7) in `INFOTEXT:`/`LICENSE:` lines.
ARTWORK_ONLY = re.compile(r"\b(?:art|artwork|artworks|artist|artists|cover|covers|logo|logos|illustrations?|images?|"
                          r"maps?|cartography)\b", re.IGNORECASE)


def mode_hold(corpus: str, pcc: str):
    """H3: the game mode is not the system's: a `GAMEMODE:` line without it, or no active `GAMEMODE:` line and a
    commented one that names another mode (`#GAMEMODE:Modern`)."""
    want = S.pcc_mode(S.system_of(pcc) or "")  # the name a .pcc writes (small systems lane: pcc_mode)
    mode = S.game_mode(corpus, pcc)
    if mode is not None:
        return None if want in [m.strip() for m in mode.split("|")] else f"game mode {mode} is not {want}"
    for line in S.read(corpus, pcc).splitlines():
        m = re.match(r"^\s*#+\s*GAMEMODE:\s*(\S[^\t]*)", line)
        if m and want not in [x.strip() for x in m.group(1).split("|")]:
            return f"no active GAMEMODE line; its commented line names game mode {m.group(1).strip()}"
    return None


def hold_rules(corpus: str, pcc: str, repo: str = REPO) -> list[tuple[str, str]]:
    """H3: (rule, reason) of every hold rule that holds the book; empty: not held (`own_hold_rules`, and a needed
    book, direct or through needs of needs (`system_records.needed_pccs`), that its own rules hold)."""
    out = list(own_hold_rules(corpus, pcc, repo))
    for p in SR.needed_pccs(corpus, pcc):
        own = own_hold_rules(corpus, p, repo)
        if own:
            out.append(("pi", f"needs held book {S.book_id(corpus, p)} ({'; '.join(r for _k, r in own)[:120]})"))
    return out


def own_hold_rules(corpus: str, pcc: str, repo: str = REPO) -> list[tuple[str, str]]:
    """H3: the book's own hold rules (no need read), cached: `ISLICENSED:YES`; `ISOGL:NO` (not open content); under
    `homebrew`; game mode not the system's (`mode_hold`); `pi_review: needed` (a `LICENSE:` line claims names; M3,
    ruling 2026-12-26: a marked name that is a rules word no longer holds); a permission or policy sentence in `INFOTEXT:`/`LICENSE:`/`COPYRIGHT:`; a line of
    the hand list (operator ruling R1: only licence or permission reasons). The `pi` rules are the Product Identity
    ones."""
    key = (os.path.abspath(corpus), pcc, os.path.abspath(repo))
    if key not in _OWN_HOLDS:
        _OWN_HOLDS[key] = _own_hold_rules(corpus, pcc, repo)
    return _OWN_HOLDS[key]


def _own_hold_rules(corpus: str, pcc: str, repo: str) -> list[tuple[str, str]]:
    text = S.read(corpus, pcc)
    out = []
    if (S.tag_value(text, "ISLICENSED") or "").upper() == "YES":
        out.append(("licence", "ISLICENSED:YES in its .pcc"))
    if not S.is_open(corpus, pcc):
        out.append(("licence", "not open content (ISOGL:NO, or no ISOGL: line and no Open Game License line)"))
    if S.HOMEBREW in pcc.split("/")[:2]:
        out.append(("licence", "under homebrew: never ingested"))
    mode = mode_hold(corpus, pcc)
    if mode:
        out.append(("mode", mode))
    notice = SR.license_notice(corpus, pcc)
    _strong, narrow = SR.split_pi(corpus, pcc)
    # More books lane M3 (operator ruling 2026-12-26): a marked name that is also a rules word no longer holds the
    # book (it is hidden in its own record only; book.json keeps the `pi_review` note); a `LICENSE:` line that claims
    # names still holds
    if notice["pi_review"] == "needed":
        part = ([f"LICENSE: line(s) {notice['license_lines_claiming_names']} claim names"]
                if notice["license_lines_claiming_names"] else [])
        # small systems lane: the count, not the words (the reason goes into the committed status file)
        part += [f"marked rules word(s): {len(narrow)}"] if narrow else []
        out.append(("pi", "pi_review needed (" + "; ".join(part) + ")"))
    perm = permission_line_places(corpus, pcc)
    if perm:  # B5 (system lane modern): the place, not the sentence (the repo is public)
        out.append(("pi", f"permission or policy sentence in its .pcc (line(s) {', '.join(str(n) for n, _x in perm)})"))
    files = permission_file_places(corpus, pcc)
    if files:  # fix lane 5 F1 b (R4): a private permission mail in the book's folder
        out.append(("licence", f"permission file in its folder ({', '.join(r[len('permission file '):] for _p, _n, r in files)})"))
    # Operator ruling R1 (2026-12-25): a name PCGen ships with no flag holds no book, so the 3e B4 rule (`many
    # unmarked names`) and the H3 designation rule (a term a folder text designates, found in a row) are gone.
    hand = hand_holds(repo, S.system_of(pcc) or "").get(S.book_id(corpus, pcc))
    if hand:
        out.append(("pi", f"hand list {os.path.basename(holds_file(repo, S.system_of(pcc) or ''))}: {hand}"))
    return out


EXTRAFILE = re.compile(r"^\s*#*\s*EXTRAFILE:\s*(\S[^\t]*?)\s*$")


def permission_file_places(corpus: str, pcc: str) -> list[tuple[str, int, str]]:
    """Fix lane 5 F1 b (R4): `(path, line, rule)` of each permission file of the book's folder (a private mail): a
    file the `.pcc` names in an `EXTRAFILE:` line (the `#EXTRAFILE:` comment too) whose name holds `permission`
    (`(<pcc>, <line>, ...)`), and a file of the `.pcc`'s folder whose name starts with `permission`
    (`(<file>, 0, ...)`), case ignored. The file must be there."""
    folder = os.path.dirname(pcc)
    out, seen = [], set()
    for n, line in enumerate(S.read(corpus, pcc).splitlines(), 1):
        m = EXTRAFILE.match(line)
        if not m:
            continue
        rel = os.path.normpath(os.path.join(folder, m.group(1).strip()))
        if "permission" in os.path.basename(rel).lower() and os.path.isfile(os.path.join(corpus, rel)):
            out.append((pcc, n, f"permission file {os.path.basename(rel)}"))
            seen.add(rel)
    try:
        names = sorted(os.listdir(os.path.join(corpus, folder)))
    except OSError:
        names = []
    for f in names:
        rel = os.path.join(folder, f)
        if f.lower().startswith("permission") and rel not in seen and os.path.isfile(os.path.join(corpus, rel)):
            out.append((rel, 0, f"permission file {f}"))
    return out


def private_deal_places(corpus: str, pcc: str) -> list[tuple[str, int, str]]:
    """Operator ruling R4 (2026-12-25): `(PCGen path, line, rule)` of each line of the `.pcc` that marks a private
    deal: `ISLICENSED:YES`, or a permission or use-policy sentence (`permission_line_places`: `INFOTEXT:`,
    `LICENSE:`, `COPYRIGHT:`, a sentence only about artwork, a cover or a logo aside). Its own lines only."""
    out = []
    for n, line in enumerate(S.read(corpus, pcc).splitlines(), 1):
        if any(t == "ISLICENSED" and v.strip().upper() == "YES" for t, v in S.pcc_tags(line)):
            out.append((pcc, n, "ISLICENSED:YES"))
    out += [(pcc, n, "permission or policy sentence") for n, _x in permission_line_places(corpus, pcc)]
    return sorted(out, key=lambda x: x[1]) + permission_file_places(corpus, pcc)


def private_deal(corpus: str, pcc: str) -> list[tuple[str, int, str, str | None]]:
    """R4: `(path, line, rule, None)` of the book's own private-deal lines, then `(path, line, rule, <need id>)` of
    each needed book's (direct or through needs of needs, `system_records.needed_pccs`). Empty: no private deal."""
    out = [(p, n, r, None) for p, n, r in private_deal_places(corpus, pcc)]
    for need in SR.needed_pccs(corpus, pcc):
        out += [(p, n, r, S.book_id(corpus, need)) for p, n, r in private_deal_places(corpus, need)]
    return out


def hold_reason(corpus: str, pcc: str, repo: str = REPO):
    """H3: `<reason>; <reason>` of every hold rule that holds the book (`hold_rules`), or None."""
    return "; ".join(r for _k, r in hold_rules(corpus, pcc, repo)) or None


# --- the check ----------------------------------------------------------------------------------------

def _norm(text: str) -> str:
    """G4: lowercased words (letters and digits; `_`, `-` and every other mark a break), space-joined and padded."""
    return " " + " ".join(re.findall(r"[^\W_]+", str(text).lower())) + " "


def _gate_pattern(names):
    """Fix lane 6 G1: a name of 3 letters or more matches with a plural ending (`s`, `es`) too; a possessive (`'s`,
    `s'`) is a break in `_norm`, so it is the name (or its plural) as a whole word."""
    alts = sorted({_norm(n).strip() for n in names if _norm(n).strip()}, key=lambda n: (-len(n), n))
    parts = [re.escape(a) + ("(?:e?s)?" if len(a.replace(" ", "")) >= 3 else "") for a in alts]
    return re.compile("(?<= )(?:" + "|".join(parts) + ")(?= )") if alts else None


def _gate_strings(v, skip_keys=("path", "pcgen_path")):
    """Every string of a JSON value, but a path field's and a token's key (G3c)."""
    if isinstance(v, str):
        yield v
    elif isinstance(v, list):
        for x in v:
            yield from _gate_strings(x, skip_keys)
    elif isinstance(v, dict):
        token = set(v) == {"key", "value"}
        for k, x in v.items():
            if k in skip_keys or (token and k == "key"):
                continue
            yield from _gate_strings(x, skip_keys)


GATE_PROSE = ("DESC", "BENEFIT", "TEMPDESC", "SAB", "SPROP", "ASPECT", "INFO", "OUTPUTNAME")


def _gate_glued(v, names, defined, prose=False, top=True):
    """Fix lane 5 F2: the strings of a record that hold a flagged name glued into a longer word (letters and digits),
    the gate's own matcher: a single-word name inside a variable the book defines (`defined`, lowercased), or one of 4
    letters or more inside a compound word (a capital after a small letter, or letters and digits); a prose string (a token of `GATE_PROSE`, a record's name, key, description)
    only after its first `|`. Yields `(name, word)` once per string."""
    if isinstance(v, str):
        part = v.split("|", 1)[1] if prose and "|" in v else ("" if prose else v)
        for word in re.findall(r"[^\W_]+", part):
            w = word.lower()
            compound = any(a.islower() and b.isupper() or a.isalpha() != b.isalpha() for a, b in zip(word, word[1:]))
            n = next((n for n in names if n != w and n in w and (w in defined or len(n) >= 4 and compound)), None)
            if n:
                yield n, w
                return
    elif isinstance(v, list):
        for x in v:
            yield from _gate_glued(x, names, defined, prose, False)
    elif isinstance(v, dict):
        token = set(v) == {"key", "value"}
        for k, x in v.items():
            if k in ("path", "pcgen_path") or (token and k == "key"):
                continue
            p = (str(v.get("key", "")).upper() in GATE_PROSE) if token else (top and k in ("name", "key", "description")
                                                                             or (prose and not top))
            yield from _gate_glued(x, names, defined, p, False)


def pi_gate(root: str, corpus: str, pcc: str) -> list[str]:
    """G4: the Product Identity gate of a system book folder, one line per hit (empty: clean). Its matcher is its own
    (`_norm`), not the redactor's regex. A name the book marks (`system_records.split_pi`) found as whole words, case
    ignored, `_` and `-` as breaks: in any record string (path fields and token keys skipped), in any file or folder
    name under the folder, or in `book.json`/`LICENSE.json` (PCGen paths and file names inside a string skipped, and
    the book id, which is the folder name). A marked rules word (G3d) is a hit only in the name, key, description or
    file name of the record its row marks. 0 marked names: no hit."""
    strong, narrow = SR.split_pi(corpus, pcc)
    pat = _gate_pattern(strong)
    if pat is None and not narrow:
        return []
    book = os.path.basename(root.rstrip("/"))
    hits = []
    glue = sorted({n.lower() for n in strong if n.strip() and n.strip().isalnum()}, key=lambda n: (-len(n), n))
    defined = SR.book_variables(corpus, pcc) if glue else frozenset()

    def find(text, p=pat):
        if p is None:
            return None
        m = p.search(_norm(text))
        return m.group(0) if m else None
    for dirpath, dirs, files in os.walk(root):
        dirs.sort()
        for f in sorted(files) + [d + "/" for d in dirs]:
            rel = os.path.relpath(os.path.join(dirpath, f), root)
            w = find(rel.replace(".json", ""))
            if w:
                hits.append(f"{rel}: file name holds {w!r}")
    for f in ("book.json", "LICENSE.json"):
        try:
            doc = json.load(open(os.path.join(root, f), encoding="utf-8"))
        except (OSError, ValueError):
            continue
        doc = {k: v for k, v in doc.items() if k != "files"}  # PCGen file paths (G3c)
        for t in _gate_strings(doc):
            w = find(SR.FILE_REF.sub(" ", t.replace(S.book_rel(book), " ").replace(f"data/corpus/{book}", " ").replace(book, " ")))
            if w:
                hits.append(f"{f}: holds {w!r}")
    for _kind, p in records(root):
        rec = json.load(open(p, encoding="utf-8"))
        rel = os.path.relpath(p, root)
        for t in _gate_strings(rec):
            w = find(t)
            if w:
                hits.append(f"{rel}: holds {w!r}")
                break
        src = rec.get("source") or {}
        for n, w in _gate_glued(rec.get("data") or {}, glue, defined):  # F2: one line per string
            hits.append(f"{rel}: glued {n!r} in {w!r}")
        for n, w in _gate_glued(src.get("record_key") or "", glue, defined, True):
            hits.append(f"{rel}: glued {n!r} in its record key {w!r}")
        where = (src.get("path") or "", int(src.get("line") or 0))
        mine = [n for n, rows in narrow.items() if where in {(a, int(b)) for a, b in rows}]
        if mine:
            np = _gate_pattern(mine)
            data = rec.get("data") or {}
            for t in [os.path.basename(p)[:-len(".json")], src.get("record_key")] + [data.get(k) for k in SR.NARROW_FIELDS]:
                w = find(t, np) if isinstance(t, str) else None
                if w:
                    hits.append(f"{rel}: its own marked rules word {w!r} in its name, key, description or file name")
                    break
    return hits


def name_hash(name: str) -> str:
    """P1: 8 hex of the SHA-256 of a name in its `_norm` form (lowercased words, one space): the way a report names a
    flagged name without printing it."""
    return hashlib.sha256(_norm(name).strip().encode()).hexdigest()[:8]


def own_flag_gate(root: str, corpus: str, pcc: str) -> tuple[list[str], dict[str, int]]:
    """More books lane part 2, P1 (operator ruling R1, 2026-12-25: a name a book ships unflagged is kept, also when
    another book flags it): the book gate. The names the book's OWN files (`system_lane.owned_files`) mark
    `NAMEISPI:YES` must not stand as whole words (with `s`, `es`; `'s` is a break) in a record's name, key or
    description (`data.name`, `data.key`, `data.description`, `source.record_key`) or in any file or folder name
    under the folder. A flagged name that is a rules word of the system (ruling M3) is a hit only in the records its
    own rows make; where it stands in another record it is kept and counted. Returns (hits, {name hash: records}); a
    hit names the path by the first 12 hex of the SHA-256 of its folder-relative path, the field and the name hash,
    never the name. Not covered: tokens (`raw_tokens`), `book.json`, `LICENSE.json`, names other books flag."""
    marks: dict[str, set] = {}
    for r in S.owned_files(corpus, pcc):
        for nm, where in SR.file_pi_marks(os.path.join(corpus, r["path"]), r["path"]).items():
            marks.setdefault(nm, set()).update((a, int(b)) for a, b in where)
    rw = SR.rules_words(corpus, S.system_of(pcc) or pcc.split("/", 1)[0])
    narrow = {n: w for n, w in marks.items() if n.lower() in rw or _norm(n).strip() in rw}
    strong = [n for n in marks if n not in narrow]
    by_norm = {}
    for n in marks:
        by_norm.setdefault(_norm(n).strip(), n)
    pat = _gate_pattern(strong)
    npat = {n: _gate_pattern([n]) for n in narrow}

    def ph(rel):
        return hashlib.sha256(rel.encode()).hexdigest()[:12]

    def found(p, text):
        if p is None or not isinstance(text, str):
            return None
        m = p.search(_norm(text))
        return m.group(0) if m else None

    def which(word):  # the flagged name a match stands for (a plural ending dropped)
        for cand in (word, re.sub(r"es$", "", word), re.sub(r"s$", "", word)):
            if cand in by_norm:
                return by_norm[cand]
        return word
    hits: list[str] = []
    kept: dict[str, int] = {}
    for dirpath, dirs, files in os.walk(root):
        dirs.sort()
        for f in sorted(files) + [d + "/" for d in dirs]:
            rel = os.path.relpath(os.path.join(dirpath, f), root)
            w = found(pat, os.path.basename(rel.rstrip("/")).replace(".json", ""))
            if w:
                hits.append(f"{ph(rel)} file name {name_hash(which(w))}")
    for _kind, p in records(root):
        rec = json.load(open(p, encoding="utf-8"))
        rel = os.path.relpath(p, root)
        data, src = rec.get("data") or {}, rec.get("source") or {}
        fields = [("name", data.get("name")), ("key", data.get("key")), ("description", data.get("description")),
                  ("record key", src.get("record_key"))]
        for field, text in fields:
            w = found(pat, text)
            if w:
                hits.append(f"{ph(rel)} {field} {name_hash(which(w))}")
        where = (src.get("path") or "", int(src.get("line") or 0))
        for n, np in npat.items():
            places = [field for field, text in fields + [("file name", os.path.basename(p)[:-len(".json")])]
                      if found(np, text)]
            if not places:
                continue
            if where in narrow[n]:
                hits.append(f"{ph(rel)} {places[0]} {name_hash(n)} (its own marked rules word)")
            else:
                kept[name_hash(n)] = kept.get(name_hash(n), 0) + 1
    return hits, kept


def check(repo: str, book: str, after_join: bool = False) -> list[str]:
    root = S.book_root(repo, book)
    errs: list[str] = []
    for dirpath, _d, files in os.walk(root):
        for f in files:
            if f.endswith(".json"):
                try:
                    json.load(open(os.path.join(dirpath, f), encoding="utf-8"))
                except (ValueError, OSError) as e:
                    errs.append(f"{os.path.relpath(os.path.join(dirpath, f), repo)}: does not parse: {e}")
    if errs:
        return errs
    try:
        m = json.load(open(os.path.join(root, "book.json"), encoding="utf-8"))
    except OSError:
        return [f"{S.book_rel(book)}/book.json: missing"]
    missing = [k for k in TOP if k not in m]
    if missing:
        return [f"book.json: missing key(s) {missing}"]
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    system = S.system_of(m["pcgen_path"])
    if system:
        expect = S.book_id(corpus, m["pcgen_path"]) if corpus and os.path.isfile(os.path.join(corpus, m["pcgen_path"])) else None
    else:
        expect = lane_id(m["pcgen_path"])
    if m["schema_version"] != SCHEMA_VERSION or m["id"] != book or expect != book:
        errs.append(f"book.json: schema_version/id/pcgen_path disagree with {book}")
    if not os.path.isfile(os.path.join(root, "LICENSE.json")):
        errs.append("LICENSE.json: missing")
    elif system and not json.load(open(os.path.join(root, "LICENSE.json"), encoding="utf-8")).get("section_15"):
        errs.append("LICENSE.json: no section_15 (the book's COPYRIGHT lines)")
    if not corpus or not os.path.exists(os.path.join(corpus, m["pcgen_path"])):
        errs.append("NO ORACLE: set PCGEN_CORPUS_ROOT (eval \"$(bash scripts/fetch-pcgen-oracle.sh --quiet)\")")
    else:
        try:
            if INV.pinned_sha(REPO, os.environ.get("PCGEN_REPO_DIR") or os.path.dirname(corpus)) != m["oracle_sha"]:
                errs.append("oracle_sha: book.json was made on another pin")
        except INV.Refused as e:
            errs.append(str(e))
    on_disk = Counter(k for k, _p in records(root))
    for kind, k in m["kinds"].items():
        excluded = sum(len(v) for v in k["excluded"].values())
        if k["held"] + excluded != k["pcgen"]:
            errs.append(f"{kind}: held {k['held']} + excluded {excluded} != pcgen {k['pcgen']}")
        if not all(r for r in k["excluded"]):
            errs.append(f"{kind}: an excluded group has no reason")
    for kind, _p in records(root):
        rec = json.load(open(_p, encoding="utf-8"))
        rel = os.path.relpath(_p, repo)
        if "license" not in rec:
            errs.append(f"{rel}: no license field")
        # A redacted record is marked (pi_marker, a non-OGL license); a redacted name is a Codex name or the marker.
        if rec.get("pi_field"):
            fields = rec["pi_field"].split(",")
            name = str((rec.get("data") or {}).get("name", ""))
            if rec.get("pi_marker") != "redacted" or rec.get("license") == "OGL":
                errs.append(f"{rel}: pi_field {rec['pi_field']} set but the record is not marked redacted")
            elif "name" in fields and not (rec.get("codex_generated_name") or MARKER in name):
                errs.append(f"{rel}: name is PI but neither a Codex name nor {MARKER!r}")
    if system and corpus and os.path.isfile(os.path.join(corpus, m["pcgen_path"])):
        held_why = hold_reason(corpus, m["pcgen_path"], repo)  # H3: a held book is red
        if held_why:
            errs.append(f"held: {held_why}")
        gate = pi_gate(root, corpus, m["pcgen_path"])  # G4: red on any Product Identity hit
        errs += [f"Product Identity gate: {h}" for h in gate[:20]]
        if len(gate) > 20:
            errs.append(f"Product Identity gate: {len(gate) - 20} more hit(s)")
    if system:
        tool = os.environ.get("BOOK_LANE_DATA") or shutil.which("book_lane_data")
        errs += system_state(m, {s for v in held_sources(root).values() for s in v}, tool)[1]
    held_total = sum(k["held"] for k in m["kinds"].values())
    if held_total > sum(on_disk.values()):
        errs.append(f"book.json holds {held_total} unit(s), {sum(on_disk.values())} record(s) on disk")
    waits = sum(len(v) for k in m["kinds"].values() for r, v in k["excluded"].items() if r == JOIN)
    if not on_disk and (after_join or not waits):  # an empty folder is a book the corpus license test refuses
        errs.append(f"zero records on disk ({waits} unit(s) wait for the join): the corpus license test refuses a "
                    "book with no record; the join leaves this book out (workflow-instruction.md section 5)")
    lic = m["license"]
    if lic.get("records_processed") != sum(on_disk.values()):
        errs.append(f"license.records_processed {lic.get('records_processed')} != {sum(on_disk.values())} on disk")
    for n in m["needs"]:
        status = n["status"]
        if status.startswith("held:"):
            if not os.path.isdir(S.book_root(repo, status[5:])):
                errs.append(f"needs {n['campaign']!r}: {status} but {S.book_rel(status[5:])} is absent")
        elif status.startswith("lane:") or status.startswith("campaign:"):
            p = os.path.join(corpus, n["path"]) if corpus else None
            if p and n["path"].endswith(".pcc"):
                if not os.path.isfile(p):
                    errs.append(f"needs {n['campaign']!r}: {n['path']} is not a PCGen .pcc")
            elif status.startswith("campaign:") or (corpus and not any(f.endswith(".pcc") for f in os.listdir(p))):
                errs.append(f"needs {n['campaign']!r}: {n['path']} is not a PCGen book folder")
        elif status == "excluded":
            if not n.get("reason"):
                errs.append(f"needs {n['campaign']!r}: excluded without a reason")
        else:
            errs.append(f"needs {n['campaign']!r}: {status}")
    for t in m["todo"]:
        if not all(t.get(x) for x in ("what", "where", "command")):
            errs.append(f"todo entry without what/where/command: {t}")
    return errs


def system_record_errors(m: dict, on_disk_sources: set) -> list[str]:
    """A5: a system book's check is about records. Red: units in PCGen and 0 records; a unit left to a join; the
    units held differ from the distinct (file, line) rows the records on disk cite."""
    errs = []
    pcgen = sum(k["pcgen"] for k in m["kinds"].values())
    held = sum(k["held"] for k in m["kinds"].values())
    if pcgen and not held:
        errs.append(f"0 records held for {pcgen} unit(s) in PCGen")
    for kind, k in m["kinds"].items():
        if JOIN in k["excluded"]:
            errs.append(f"{kind}: {len(k['excluded'][JOIN])} unit(s) left to a join (a system book has none)")
    if held != len(on_disk_sources):
        errs.append(f"held {held} unit(s) != {len(on_disk_sources)} cited row(s) on disk")
    return errs


def system_state(m: dict, on_disk_sources: set, tool) -> tuple[str, list[str]]:
    """F7: (green | yellow | red, the errors that make it red). Green: every unit written (held = pcgen per kind) and
    no todo line. Yellow: every unit written or named in a todo line, and at least one todo line. Red: a unit
    neither written nor named, 0 records while the book's own files hold rows (`rows.source_rows`, `.MOD` rows
    counted), a `system_record_errors` error, or no `book_lane_data` on PATH."""
    errs = system_record_errors(m, on_disk_sources)
    named = " ".join(t.get("what", "") for t in m.get("todo", []))
    for kind, k in sorted(m["kinds"].items()):
        for reason, ids in sorted(k["excluded"].items()):
            errs += [f"{kind}: unit {i} neither written nor named in a todo line ({reason})" for i in ids
                     if i not in named]
    if (m.get("rows") or {}).get("source_rows") and not on_disk_sources \
            and not (m.get("rows") or {}).get("mod_rows_as_records"):  # G7: a .MOD-only book holds `<kind>_mod/` records
        errs.append(f"0 records while the book's own files hold {m['rows']['source_rows']} row(s)")
    if not tool:
        errs.append("book_lane_data not on PATH: the check stops (never go on without it)")
    if errs:
        return "red", errs
    return ("yellow" if m.get("todo") else "green"), []


def check_state(repo: str, book: str) -> tuple[str, list[str]]:
    """The check of any book as a state: red with its errors; for a system book green or yellow (F7); for any other
    book green."""
    errs = check(repo, book)
    if errs:
        return "red", errs
    try:
        m = json.load(open(os.path.join(S.book_root(repo, book), "book.json"), encoding="utf-8"))
    except (OSError, ValueError):
        return "red", ["book.json: missing"]
    if S.system_of(m.get("pcgen_path", "")):
        return ("yellow" if m.get("todo") else "green"), []
    return "green", []


def system_of_id(book: str):
    return S.system_of_book(book)


def on_system_branch(repo: str, system: str, book: str) -> bool:
    """F7: the book's folder is on `origin/system/<system>` (the pushed branch, not the local index): at its folder
    (`system_lane.book_rel`) or, on a parked branch cut before combine lane C3, at `data/corpus/<id>/`."""
    r = subprocess.run(["git", "-C", repo, "ls-tree", "--name-only", f"origin/system/{system}", "--",
                        f"{S.book_rel(book)}/book.json", f"data/corpus/{book}/book.json"], capture_output=True, text=True)
    return bool(r.stdout.strip())


def done(repo: str, book: str, check_fn=None) -> tuple[bool, str]:
    """A7, F7: a system book is done when its folder is on `origin/system/<system>` (`git ls-tree`) and its check is
    green or yellow (not red); any other book when its book.json is tracked and its check is green."""
    system = system_of_id(book)
    if system:
        if not on_system_branch(repo, system, book):
            return False, f"folder not on origin/system/{system}"
        errs = (check_fn or check)(repo, book)
        if errs:
            return False, f"check red: {errs[0]}"
        return True, f"folder on origin/system/{system}, check green or yellow"
    r = subprocess.run(["git", "-C", repo, "ls-files", f"data/corpus/{book}/book.json"], capture_output=True, text=True)
    if not r.stdout.strip():
        return False, "folder not on the branch"
    errs = (check_fn or check)(repo, book)
    if errs:
        return False, f"check red: {errs[0]}"
    return True, "folder on the branch, check green"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    n = sub.add_parser("needs")
    n.add_argument("path")
    r = sub.add_parser("run")
    r.add_argument("--id", required=True)
    r.add_argument("--pcgen-path", required=True)
    r.add_argument("--repo", default=REPO)
    r.add_argument("--again", action="store_true", help="run a done book again (after a tool fix)")
    mk = sub.add_parser("make", help="make the records of the named Python kinds on a lane folder, then recount")
    mk.add_argument("--id", required=True)
    mk.add_argument("--kind", action="append", required=True)
    mk.add_argument("--repo", default=REPO)
    fl = sub.add_parser("files", help="the PCGen files of the named kinds, for the join's gap lists")
    fl.add_argument("--id", required=True)
    fl.add_argument("--kind", action="append", required=True)
    fl.add_argument("--repo", default=REPO)
    d = sub.add_parser("done")
    d.add_argument("--id", required=True)
    d.add_argument("--repo", default=REPO)
    lc = sub.add_parser("license", help="write the true texts into a system book's LICENSE.json (fix lane 5 F5)")
    lc.add_argument("--id", required=True)
    lc.add_argument("--repo", default=REPO)
    g = sub.add_parser("gate", help="P1: the book's own flagged names in no record name, key, description, file name")
    g.add_argument("--id", required=True)
    g.add_argument("--repo", default=REPO)
    c = sub.add_parser("check")
    c.add_argument("--id", required=True)
    c.add_argument("--repo", default=REPO)
    c.add_argument("--after-join", action="store_true", help="the join's generators have run: an empty book fails")
    a = ap.parse_args(argv)
    try:
        if a.cmd == "needs":
            corpus, _ = INV.oracle_paths()
            for row in needs(corpus, a.path.strip("/")):
                print(f"{row['campaign']}\t{row['path'] or '-'}\t{row['status']}")
            return 0
        if a.cmd == "license":
            changed = relicense(os.path.abspath(a.repo), a.id)
            print(f"{a.id}: LICENSE.json {'written' if changed else 'already true'}")
            return 0
        if a.cmd == "gate":
            root = S.book_root(os.path.abspath(a.repo), a.id)
            with open(os.path.join(root, "book.json"), encoding="utf-8") as fh:
                pcc = json.load(fh)["pcgen_path"]
            corpus, _ = INV.oracle_paths()
            hits, kept = own_flag_gate(root, corpus, pcc)
            for h in hits:
                print(f"HIT {h}")
            for h, n in sorted(kept.items()):
                print(f"kept rules word {h}: {n} record(s)")
            print(f"{a.id}: gate {len(hits)} hit(s), {sum(kept.values())} kept rules word use(s) "
                  f"({len(kept)} word(s))")
            return 1 if hits else 0
        if a.cmd == "done":
            ok, why = done(os.path.abspath(a.repo), a.id)
            print(f"{a.id}: {'done' if ok else 'not done'} ({why})")
            return 0 if ok else 1
        if a.cmd == "run":
            # F8: the skip is for a system book only; a Pathfinder or Starfinder book always runs
            system_book = bool(S.system_of(a.pcgen_path.strip("/")))
            ok, why = done(os.path.abspath(a.repo), a.id) if system_book else (False, "")
            if ok and not a.again:
                print(f"{a.id}: done ({why}); nothing to do (run --again to rerun)")
                return 0
            m = run(os.path.abspath(a.repo), a.id, a.pcgen_path.strip("/"))
            print(f"{a.id}: " + ", ".join(f"{k} {v['pcgen']} pcgen / {v['held']} held" for k, v in m["kinds"].items())
                  + f"; {len(m['needs'])} need(s); {len(m['todo'])} todo entr(ies)")
            return 0
        if a.cmd in ("make", "files"):
            with open(os.path.join(a.repo, "data", "corpus", a.id, "book.json"), encoding="utf-8") as fh:
                m = json.load(fh)
        if a.cmd == "make":
            if set(a.kind) - set(MADE_KINDS):
                raise Refused(f"make: {sorted(set(a.kind) - set(MADE_KINDS))} not made by the lane (MADE_KINDS)")
            m = run(os.path.abspath(a.repo), a.id, m["pcgen_path"], set(a.kind))
            print(f"{a.id}: " + ", ".join(f"{k} {m['kinds'][k]['pcgen']} pcgen / {m['kinds'][k]['held']} held"
                                          for k in a.kind if k in m["kinds"]))
            return 0
        if a.cmd == "files":
            for kind in a.kind:
                if "files" not in m["kinds"].get(kind, {"files": []}):
                    raise Refused(f"{a.id}: book.json names no files for {kind}: run make --id {a.id} --kind {kind}")
                word = GAP_FILE_WORD.get(kind)
                for f in m["kinds"].get(kind, {}).get("files", []):
                    path = f"{m['pcgen_path']}/{f}"
                    if word and word not in os.path.basename(f):
                        print(f"# {kind}\t{path}\tnot a {kind} file: the gap generator reads every row of a listed "
                              f"file as a {kind}")
                    else:
                        print(f"{kind}\t{path}")
            return 0
        errs = check(os.path.abspath(a.repo), a.id, a.after_join)
    except (Refused, INV.Refused) as e:
        print(f"REFUSED {e}", file=sys.stderr)
        return 1
    for e in errs:
        print(f"FAIL {e}", file=sys.stderr)
    if errs:
        print(f"{a.id}: lane check FAILED (red)")
        return 1
    state, _e = check_state(os.path.abspath(a.repo), a.id)
    if state == "yellow":
        m = json.load(open(os.path.join(S.book_root(os.path.abspath(a.repo), a.id), "book.json"), encoding="utf-8"))
        for t in m["todo"]:
            print(f"TODO {t['what']} ({t['where']})", file=sys.stderr)
        print(f"{a.id}: lane check yellow ({len(m['todo'])} todo line(s), every unit written or named)")
        return 0
    print(f"{a.id}: lane check green")
    return 0


if __name__ == "__main__":
    sys.exit(main())
