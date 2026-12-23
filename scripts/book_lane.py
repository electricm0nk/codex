#!/usr/bin/env python3
"""The lane tool: one book of the pinned PCGen data, worked alone, writing only `data/corpus/<id>/`.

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

REPO = os.path.dirname(SCRIPTS)
SCHEMA_VERSION = 1
MARKER = "[redacted PI]"
JOIN = "join: made by the whole-tree generators at the batch join (workflow-instruction.md 4.1)"
THIRD_PARTY = "third-party COPYRIGHT line of the .pcc names it"
TOP = ("schema_version", "id", "pcgen_path", "campaign", "oracle_sha", "license", "kinds", "needs", "todo",
       "generated_by")
SKIP_FILES = ("LICENSE.json", "book.json")
SKIP_DIRS = ("_parity", "_settled")


class Refused(Exception):
    pass


# --- the .pcc -----------------------------------------------------------------------------------------

def pcc_texts(book_dir: str) -> list[str]:
    """The book folder's own .pcc files (not sub-folders), sorted, as `closure.rs` `foreign_rows` reads them."""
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


def campaign_dirs(corpus: str) -> dict[str, set[str]]:
    """Campaign name or key -> the PCGen folders (relative to the corpus root) whose .pcc declares it."""
    out: dict[str, set[str]] = {}
    for dirpath, _dirs, files in os.walk(os.path.join(corpus, "pathfinder")):
        for f in files:
            if f.endswith(".pcc"):
                with open(os.path.join(dirpath, f), encoding="utf-8", errors="replace") as fh:
                    names = campaign_keys(fh.read())
                for name in names:
                    out.setdefault(name, set()).add(os.path.relpath(dirpath, corpus))
    return out


def needs(corpus: str, rel: str) -> list[dict]:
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


def needs_todo(rel: str, ns: list[dict]) -> list[dict]:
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


def held_sources(book_root: str) -> dict[str, set[tuple[str, int]]]:
    """Kind folder -> (basename, line) of each record's cited PCGen row."""
    out: dict[str, set[tuple[str, int]]] = {}
    for kind, path in records(book_root):
        with open(path, encoding="utf-8") as fh:
            src = json.load(fh).get("source") or {}
        if src.get("path"):
            out.setdefault(kind, set()).add((os.path.basename(src["path"]), int(src.get("line") or 0)))
    return out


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
PY_KINDS = ("template", "power", "domain", "language", "skill", "deity")  # ingest_simple_filename_kinds TARGET_KINDS
MADE_KINDS = PY_KINDS + ("ability", "race_trait", "trait")


def make_records(repo: str, corpus: str, book: str, rel: str, units: list[dict], root: str,
                 only: set[str] | None = None) -> list[dict]:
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
        out_root = os.path.join(repo, "data", "corpus")
        with open(os.devnull, "w") as null, contextlib.redirect_stdout(null):
            if any(u["kind"] in PY_KINDS and (only is None or u["kind"] in only) for u in inv_units):
                simple = importlib.import_module("ingest_simple_filename_kinds")
                if simple.main(["--inventory", inv_path, "--pcgen-root", corpus, "--out-root", out_root,
                                "--book", book]) != 0:
                    raise Refused("ingest_simple_filename_kinds failed")
            for mod, kind, argv in (("ingest_ability", "ability", []),
                                    ("ingest_race_trait_generic", "race_trait", ["--ledger", ledger]),
                                    ("ingest_generic_kind", "trait", ["--kind", "trait", "--ledger", ledger])):
                if not any(u["kind"] == kind for u in inv_units) or (only is not None and kind not in only):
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
    tool = os.environ.get("BOOK_LANE_DATA") or shutil.which("book_lane_data")
    if not tool:
        todo.append({"what": "book_lane_data not on PATH: member typing and the _settled bundles not made",
                     "where": f"data/corpus/{book}/", "command": "export PATH=$HOME/cargo-target/stc50-lane-tool/bin:$PATH"
                     f"; python3 scripts/book_lane.py run --id {book} --pcgen-path {rel}"})
    elif os.path.isdir(root):
        r = subprocess.run([tool, "--repo", repo, "--book", book, "--pcgen-path", rel, "--out", root],
                           capture_output=True, text=True)
        if r.returncode != 0:
            raise Refused(f"book_lane_data exit {r.returncode}: {r.stderr.strip()}")
        print(r.stdout.strip(), file=sys.stderr)
    return todo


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


def write_json(path: str, doc: dict) -> None:
    tmp = f"{path}.tmp{os.getpid()}"
    with open(tmp, "w", encoding="utf-8") as fh:
        fh.write(json.dumps(doc, indent=2, sort_keys=True, ensure_ascii=False) + "\n")
    os.replace(tmp, path)


def write_license(root: str, book: str, rel: str, lic: dict) -> None:
    """docs/governance/ogl-pi-blacklist.md section 5 shape; `classified_at` kept from an earlier run."""
    path = os.path.join(root, "LICENSE.json")
    if os.path.isfile(path):  # kept as written (a reviewed file stays reviewed); only the counts follow the folder
        old = json.load(open(path, encoding="utf-8"))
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
    write_json(path, {
        "book": book,
        "classified_at": stamp,
        "classified_by_cycle": "book lane (scripts/book_lane.py run)",
        "license_declaration": {
            "open_game_content": f"OGL 1.0a (Wizards of the Coast), inlined verbatim per docs/governance/ogl-pi-blacklist.md "
                                 f"§2.2; the book's .pcc carries {ogl} and {lic['copyright_lines']} COPYRIGHT line(s)",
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
        "screening_method_note": f"records_processed {lic['records_processed']} = find data/corpus/{book} -mindepth 2 "
                                 "-name '*.json' ! -name LICENSE.json ! -name book.json -not -path '*/_parity/*' "
                                 f"-not -path '*/_settled/*' | wc -l; records_redacted {lic['records_redacted']} = those "
                                 "whose pi_marker or pi_field is set or whose license is not OGL. Third-party COPYRIGHT "
                                 f"lines: {len(lic['third_party_copyright_lines'])} (book.json license). Written by "
                                 "scripts/book_lane.py; not an exhaustive human legal review.",
    })


# --- the check ----------------------------------------------------------------------------------------

def check(repo: str, book: str, after_join: bool = False) -> list[str]:
    root = os.path.join(repo, "data", "corpus", book)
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
        return [f"data/corpus/{book}/book.json: missing"]
    missing = [k for k in TOP if k not in m]
    if missing:
        return [f"book.json: missing key(s) {missing}"]
    if m["schema_version"] != SCHEMA_VERSION or m["id"] != book or lane_id(m["pcgen_path"]) != book:
        errs.append(f"book.json: schema_version/id/pcgen_path disagree with {book}")
    if not os.path.isfile(os.path.join(root, "LICENSE.json")):
        errs.append("LICENSE.json: missing")
    corpus = os.environ.get("PCGEN_CORPUS_ROOT")
    if not corpus or not os.path.isdir(os.path.join(corpus, m["pcgen_path"])):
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
            if not os.path.isdir(os.path.join(repo, "data", "corpus", status[5:])):
                errs.append(f"needs {n['campaign']!r}: {status} but data/corpus/{status[5:]} is absent")
        elif status.startswith("lane:"):
            if corpus and not any(f.endswith(".pcc") for f in os.listdir(os.path.join(corpus, n["path"]))):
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


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    n = sub.add_parser("needs")
    n.add_argument("path")
    r = sub.add_parser("run")
    r.add_argument("--id", required=True)
    r.add_argument("--pcgen-path", required=True)
    r.add_argument("--repo", default=REPO)
    mk = sub.add_parser("make", help="make the records of the named Python kinds on a lane folder, then recount")
    mk.add_argument("--id", required=True)
    mk.add_argument("--kind", action="append", required=True)
    mk.add_argument("--repo", default=REPO)
    fl = sub.add_parser("files", help="the PCGen files of the named kinds, for the join's gap lists")
    fl.add_argument("--id", required=True)
    fl.add_argument("--kind", action="append", required=True)
    fl.add_argument("--repo", default=REPO)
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
        if a.cmd == "run":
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
    print(f"{a.id}: lane check {'FAILED' if errs else 'green'}")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main())
