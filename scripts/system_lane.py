"""A game system of the PCGen data that is not Pathfinder, read by its `.pcc` files (system lane 35e).

In such a system a book is one `.pcc` file, not a folder: one folder can hold two `.pcc` (a book and its
variant), and a `.pcc` can list files of another folder (`../basics/x.lst`, `@/35e/...`). So:

- `pcc_file_refs(corpus, pcc)`: every `TAG:file.lst` line of the `.pcc`, resolved (`@/` and `*/` from the data
  root, any other path from the `.pcc`'s folder), with its tag and any `|(INCLUDE:...)`/`|(EXCLUDE:...)` option.
- `owned_files(corpus, pcc)`: the files the book holds as its own. A file is owned by the `.pcc` that lists it from
  the deepest folder that holds the file (the file's own folder or an ancestor); a tie goes to the first `.pcc` by
  path. A file that no listing `.pcc` sits above (`x/x_35e/x.pcc` lists `../x_races.lst`) is owned by the listing
  `.pcc` whose folder shares the longest path with the file's (tie: first by path). A `.pcc` that lists only files
  another `.pcc` owns, or only other `.pcc`, owns none: it is a campaign.
- `book_id(corpus, pcc)`: `<system>_<the .pcc file name in snake_case>`, without the publisher's short name, the
  words of its publisher folder and the system tag. The same `.pcc` always gives the same id (it reads only the
  `.pcc` itself and its path).
- `SYSTEMS`: what the tools need to know of a system: the game mode folder under `system/gameModes/`.
"""
from __future__ import annotations

import os
import re

# A3: the smallest game-mode entry the writers and the check need. The game mode folder is read by
# `book_lane_data --game-mode` (the ability categories of the member typing).
SYSTEMS = {
    # G3d: `core`, the folder of the open SRD books whose TYPE values, token keys and row names are the system's
    # rules words (every book `.pcc` under it: basics, divine, epic, epic psionics, monsters, psionics)
    # fix lane 5 F6 a, fix lane 6 G3 c: the race rule `d20` (`book_inventory_producer.is_monster_race_row`): a RACE
    # row is a monster when it names a `MONSTERCLASS:` (the RSRD creature frames carry it and no `CR:`), else a race
    # when it names a `FAVCLASS:`; a row with neither is a race when its TYPE has a `PC` segment or it names a
    # `LEVELADJUSTMENT:` (a player option: the half-dragon rows of a players guide), else a monster when it has a `CR:`
    "35e": {"game_mode": "35e", "core": "35e/wizards_of_the_coast/rsrd", "race_rule": "d20"},
    # system lane 3e B1: the 3.0 SRD books under `3e/wizards_of_the_coast/srd` (basics, advanced, monsters, psionics);
    # fix lane 6 G3 a: the 35e race rule (the same rows are races and monsters in both)
    "3e": {"game_mode": "3e", "core": "3e/wizards_of_the_coast/srd", "race_rule": "d20"},
    # system lane modern B1: the MSRD books under `modern/wizards_of_the_coast/msrd` (basics, arcana, future,
    # menaces); the game mode folder is `system/gameModes/Modern`. The weapons locker beside it is not MSRD.
    # M2 `race_rule`: a modern RACE row is a monster when it names a `MONSTERCLASS:` (the MSRD races carry `CR:`)
    "modern": {"game_mode": "Modern", "core": "modern/wizards_of_the_coast/msrd", "race_rule": "monsterclass"},
    # Small systems lane S2: `srd`, the open SRD folder whose rows are the system's rules words and SRD words (a
    # system with no SRD of its own reads the SRD its OGL names; a book under `srd` is an SRD book); `core`, the
    # folder of the book the others need (its files are a `.COPY=` base); it is screened like any other book.
    # deadlands: the core rulebook needs no other book; its OGL is v1.0 of 2000 (the 3.0 era): the 3e SRD.
    "deadlands": {"game_mode": "Deadlands", "core": "deadlands/pinnacle_entertainment/deadlands/deadlands_d20",
                  "srd": "3e/wizards_of_the_coast/srd"},
    # gaslight: one book (no core); its Section 15 names the SRD and the MSRD and d20 Modern books: the MSRD.
    # rulings lane T4 (b): gaslight and darwins_world_2 are d20 Modern based; their RACE rows with `CR:` and no
    # `MONSTERCLASS:` are races (gaslight 6, darwins_world_2 1), as in modern (M2): the same `race_rule`.
    "gaslight": {"game_mode": "Gaslight", "srd": "modern/wizards_of_the_coast/msrd", "race_rule": "monsterclass"},
    # sagaborn_rpg: one book (no core); game mode Sagaborn; its Section 15 names the SRD of 2000: the 3e SRD.
    # fix lane 6 G3 b: the 35e race rule (a 3.x game)
    "sagaborn_rpg": {"game_mode": "Sagaborn", "srd": "3e/wizards_of_the_coast/srd", "race_rule": "d20"},
    # 5e: the SRD 5 folder is its own open SRD (core, as 35e, 3e, modern); the universal rules book beside it.
    "5e": {"game_mode": "5e", "core": "5e/wizards_of_the_coast/srd5"},
    # fantasy_craft: one book (no core); its `.pcc` writes `GAMEMODE:FantasyCraft` (`pcc_mode`), the game mode
    # folder is `system/gameModes/Fantasy_Craft` (`game_mode`); its OGL names the SRD of 2000: the 3e SRD.
    "fantasy_craft": {"game_mode": "Fantasy_Craft", "pcc_mode": "FantasyCraft",
                      "srd": "3e/wizards_of_the_coast/srd"},
    # darwins_world_2: the terrors book needs the survivors guide; their OGL Section 15 names the MSRD: the MSRD.
    "darwins_world_2": {"game_mode": "Darwins_World_2",
                        "core": "darwins_world_2/rpg_objects/darwins_world_2/survivors_guide",
                        "srd": "modern/wizards_of_the_coast/msrd", "race_rule": "monsterclass"},
    # spycraft: the setting book needs the core rules (`BOOKTYPE:Core Rules`); their OGL is v1.0 of 2000 and the
    # Section 15 names the SRD of 2000 (the 3.0 era): the 3e SRD.
    "spycraft": {"game_mode": "Spycraft", "core": "spycraft/crafty_games/spycraft/spycraft",
                 "srd": "3e/wizards_of_the_coast/srd"},
    # sidewinder: the magazine needs the recoiled book; their Section 15 names the SRD and the MSRD (a d20 Modern
    # based game): the MSRD.
    "sidewinder": {"game_mode": "Sidewinder", "core": "sidewinder/doghouse_rules/sidewinder_recoiled_rpg",
                   "srd": "modern/wizards_of_the_coast/msrd"},
}
HOMEBREW = "homebrew"
GENERIC_WORDS = frozenset({"games", "press", "publishing", "group", "entertainment", "interactive", "of", "the",
                           "and", "to"})


def pcc_mode(system: str):
    """Small systems lane (fantasy_craft S2): the game mode name a `.pcc` of the system writes in `GAMEMODE:`
    (`pcc_mode`, else the game mode folder name `game_mode`)."""
    e = SYSTEMS.get(system, {})
    return e.get("pcc_mode", e.get("game_mode"))


def srd_folder(system: str):
    """Small systems lane S2: the open SRD folder of the system (`srd`, else its `core`), or None."""
    e = SYSTEMS.get(system, {})
    return e.get("srd", e.get("core"))


def srd_pccs(corpus: str, system: str) -> list[str]:
    """Small systems lane S2: every `.pcc` under the system's SRD folder (it may sit in another system's folder)."""
    srd = srd_folder(system)
    if not srd:
        return []
    return [p for p in system_pccs(corpus, srd.split("/", 1)[0]) if p.startswith(srd.rstrip("/") + "/")]


def system_of(rel: str):
    top = rel.strip("/").split("/", 1)[0]
    return top if top in SYSTEMS else None


# Combine lane C3: the books of a system are parked data with no rules engine. They live outside `data/corpus` (the
# folder the app lists, bundles and ships), at `data/pcgen-systems/<S>/corpus/<id>/`, as other games keep
# `data/<game>/corpus`. A Pathfinder or Starfinder book stays at `data/corpus/<id>/`. Every lane tool finds a book's
# folder through `book_rel` / `book_root`.
SYSTEMS_DATA = "data/pcgen-systems"


def system_of_book(book: str):
    """The system of a book id (`<system>_<short title>`, `book_id`), the longest system name that prefixes it; None
    for a Pathfinder or Starfinder id."""
    return max((s for s in SYSTEMS if book.startswith(f"{s}_")), key=len, default=None)


def system_corpus_rel(system: str) -> str:
    return f"{SYSTEMS_DATA}/{system}/corpus"


def book_rel(book: str) -> str:
    """The book's folder relative to the repo root."""
    system = system_of_book(book)
    return f"{system_corpus_rel(system)}/{book}" if system else f"data/corpus/{book}"


def book_root(repo: str, book: str) -> str:
    return os.path.join(repo, *book_rel(book).split("/"))


def snake(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", text.lower()).strip("_")


# Rulings lane T4 (c): a PCGen data file that is not UTF-8 is read as Windows-1252 (the encoding of the two
# sagaborn files that are not); each such file read is noted here (absolute path) for the book's todo line.
READ_AS_CP1252: set[str] = set()


# More books lane part 2, P4: a file whose only high bytes are the Mac Roman dashes and quotes (0xD0-0xD5: en and em
# dash, the double and single quotes) and none of the Windows-1252 range 0x80-0x9F is Mac Roman (6 OGL text files of
# the 11 systems at the pin, among them 35e_shadmar's: `Adventurer\xd5s` is an apostrophe, not `\u00d5`).
MAC_ROMAN_PUNCT = frozenset(range(0xD0, 0xD6))


def is_mac_roman(raw: bytes) -> bool:
    high = {b for b in raw if b > 0x7F}
    return bool(high) and high <= MAC_ROMAN_PUNCT


def decode(raw: bytes, path: str | None = None) -> str:
    """UTF-8; else Mac Roman when its only high bytes are Mac Roman punctuation (`is_mac_roman`, P4); else
    Windows-1252 (a byte it leaves undefined becomes U+FFFD), noting the file in `READ_AS_CP1252`."""
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        if is_mac_roman(raw):
            return raw.decode("mac_roman")
        if path:
            READ_AS_CP1252.add(os.path.abspath(path))
        return raw.decode("cp1252", errors="replace")


def read_file(path: str) -> str:
    with open(path, "rb") as fh:
        return decode(fh.read(), path)


def read(corpus: str, rel: str) -> str:
    return read_file(os.path.join(corpus, rel))


def pcc_tags(text: str) -> list[tuple[str, str]]:
    """(tag, value) of every line whose first tab field is `TAG:value` (comments skipped)."""
    out = []
    for line in text.splitlines():
        first = line.split("\t", 1)[0].strip().lstrip("\ufeff")
        if not first or first.startswith("#"):
            continue
        head, sep, value = first.partition(":")
        if sep and head and head.isupper():
            out.append((head, value.strip()))
    return out


def tag_value(text: str, tag: str):
    """The first value of `tag`, from any tab field of any line (some `.pcc` put the header on one line)."""
    for line in text.splitlines():
        if line.lstrip().startswith("#"):
            continue
        for field in line.split("\t"):
            field = field.strip()
            if field.startswith(tag + ":"):
                return field[len(tag) + 1:].strip()
    return None


def resolve(corpus: str, pcc: str, path: str) -> str:
    """The data-root-relative path a `.pcc` line names (`@/` and `*/` are the data root, PCGen's `*` also
    searches the vendor folder, which the pinned data has not got)."""
    if path.startswith("@/") or path.startswith("*/"):
        return os.path.normpath(path[2:])
    return os.path.normpath(os.path.join(os.path.dirname(pcc), path))


def pcc_file_refs(corpus: str, pcc: str) -> list[dict]:
    out = []
    for tag, value in pcc_tags(read(corpus, pcc)):
        if tag == "PCC" or ".lst" not in value.lower():
            continue
        path, _sep, option = value.partition("|")
        out.append({"tag": tag, "path": resolve(corpus, pcc, path.strip()), "raw": value, "option": option or None})
    return out


_OPTION = re.compile(r"\((INCLUDE|EXCLUDE):([^()]*)\)")


def parse_option(option) -> list[tuple]:
    """F10: the `(INCLUDE:...)`/`(EXCLUDE:...)` groups of a `.pcc` file line: (mode, category or None, names).
    `CATEGORY=X,a,b` names keys of one ability category (comma list); otherwise the names are a `|` list."""
    out = []
    for mode, body in _OPTION.findall(option or ""):
        cat = None
        if body.startswith("CATEGORY="):
            cat, _sep, body = body[len("CATEGORY="):].partition(",")
            names = [n.strip() for n in body.split(",") if n.strip()]
        else:
            names = [n.strip() for n in body.split("|") if n.strip()]
        out.append((mode, cat, names))
    return out


def option_drops(groups, row_names, row_category) -> bool:
    """Whether the option groups leave a row out: an EXCLUDE names it (in its category), or an INCLUDE (of its
    category) does not."""
    names = {n.lower() for n in row_names if n}
    for mode, cat, listed in groups:
        if cat is not None and (row_category or "").lower() != cat.lower():
            if mode == "INCLUDE":
                return True  # an INCLUDE of one category: rows of another category are not loaded
            continue
        hit = bool(names & {n.lower() for n in listed})
        if (mode == "EXCLUDE" and hit) or (mode == "INCLUDE" and not hit):
            return True
    return False


def pcc_includes(corpus: str, pcc: str) -> list[str]:
    return [resolve(corpus, pcc, v.split("|", 1)[0].strip()) for t, v in pcc_tags(read(corpus, pcc)) if t == "PCC"]


def system_pccs(corpus: str, system: str, homebrew: bool = False) -> list[str]:
    out = []
    for dirpath, dirs, files in os.walk(os.path.join(corpus, system)):
        dirs.sort()
        rel = os.path.relpath(dirpath, corpus)
        if not homebrew and rel.split(os.sep)[1:2] == [HOMEBREW]:
            dirs[:] = []
            continue
        out += [os.path.join(rel, f) for f in sorted(files) if f.endswith(".pcc")]
    return sorted(out)


_OWNERS: dict[tuple[str, str], dict[str, str]] = {}


def owners(corpus: str, system: str) -> dict[str, str]:
    """File (data-root-relative) -> the `.pcc` that owns it (module docstring)."""
    key = (os.path.abspath(corpus), system)
    if key in _OWNERS:
        return _OWNERS[key]
    best: dict[str, tuple[int, str]] = {}
    nearest: dict[str, tuple[int, str]] = {}  # a file no listing .pcc sits above: the nearest listing .pcc
    for pcc in system_pccs(corpus, system, homebrew=True):
        pdir = os.path.dirname(pcc)
        for ref in pcc_file_refs(corpus, pcc):
            f = ref["path"]
            if f.split(os.sep, 1)[0] != system:
                continue  # G1: a shared file outside the system folder (`_universal/races.lst`) has no owner
            if not (os.path.dirname(f) + os.sep).startswith(pdir + os.sep):
                common = os.path.commonpath([pdir, os.path.dirname(f)]).count(os.sep)
                cur = nearest.get(f)
                if cur is None or common > cur[0] or (common == cur[0] and pcc < cur[1]):
                    nearest[f] = (common, pcc)
                continue  # listed from outside the .pcc's folder: its own only if no .pcc above the file lists it
            depth = pdir.count(os.sep)
            cur = best.get(f)
            if cur is None or depth > cur[0] or (depth == cur[0] and pcc < cur[1]):
                best[f] = (depth, pcc)
    out = {f: p for f, (_d, p) in nearest.items()}
    out.update({f: p for f, (_d, p) in best.items()})
    _OWNERS[key] = out
    return _OWNERS[key]


def owned_files(corpus: str, pcc: str) -> list[dict]:
    """The `.pcc`'s own file lines (first line of each file), in `.pcc` order; files absent from the data are kept
    out and listed by `missing_files`."""
    own = owners(corpus, pcc.split("/", 1)[0])
    seen, out = set(), []
    for ref in pcc_file_refs(corpus, pcc):
        if own.get(ref["path"]) == pcc and ref["path"] not in seen and os.path.isfile(os.path.join(corpus, ref["path"])):
            seen.add(ref["path"])
            out.append(ref)
    return out


def loaded_files(corpus: str, pcc: str, _seen=None) -> list[dict]:
    """G1: the file lines PCGen loads for the `.pcc`: its own file lines (a commented line loads nothing), then those
    of its `PCC:` includes, depth first, each `.pcc` once. A homebrew include is left out (never ingested). Each file
    once, at its first line."""
    seen = _seen if _seen is not None else set()
    if pcc in seen or not os.path.isfile(os.path.join(corpus, pcc)):
        return []
    seen.add(pcc)
    out = list(pcc_file_refs(corpus, pcc))
    for inc in pcc_includes(corpus, pcc):
        if HOMEBREW not in inc.split("/")[:2]:
            out += loaded_files(corpus, inc, seen)
    if _seen is None:
        firsts, uniq = set(), []
        for r in out:
            if r["path"] not in firsts and os.path.isfile(os.path.join(corpus, r["path"])):
                firsts.add(r["path"])
                uniq.append(r)
        return uniq
    return out


def missing_files(corpus: str, pcc: str) -> list[str]:
    return sorted({r["path"] for r in pcc_file_refs(corpus, pcc) if not os.path.isfile(os.path.join(corpus, r["path"]))})


def foreign_files(corpus: str, pcc: str) -> list[str]:
    own = owners(corpus, pcc.split("/", 1)[0])
    return sorted({r["path"] for r in pcc_file_refs(corpus, pcc)
                   if own.get(r["path"]) != pcc and os.path.isfile(os.path.join(corpus, r["path"]))})


def ogl_text_files(corpus: str, pcc: str) -> list[str]:
    """Small systems lane 5e S4: the `.txt` files in the `.pcc`'s own folder that hold the licence's title
    (`Open Game License Version 1.0`, case ignored), by name."""
    d = os.path.dirname(os.path.join(corpus, pcc))
    out = []
    for fn in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        p = os.path.join(d, fn)
        if fn.lower().endswith(".txt") and os.path.isfile(p):
            text = read_file(p)
            if re.search(r"open\s+game\s+license\s+version\s+1\.0", text, re.IGNORECASE):
                out.append(fn)
    return out


# More books lane M2 (operator ruling 2026-12-26): the PCGen data team wrote the 5e universal rules book, which has no
# licence line at all; it is open content under the licence of the book that needs it (the SRD 5 book). A book on
# this list, with no licence line of its own, needed by an open book of its system, takes its licence fields from
# that book (`licence_source`). One entry; a new one needs a new operator ruling.
LICENCE_FROM_NEEDING_BOOK = frozenset({"5e/wizards_of_the_coast/universal_rules/_universal_rules.pcc"})
LICENCE_FROM_NEEDING_BOOK_RULING = ("operator ruling 2026-12-26: a book on the short list of system_lane.py with no "
                                    "licence line, written by the PCGen data team and needed by an open book, is open "
                                    "content under the licence of the book that needs it")
LICENCE_TAGS = ("ISOGL", "ISLICENSED", "COPYRIGHT", "LICENSE")


def has_licence_line(corpus: str, pcc: str) -> bool:
    """M2: the `.pcc` has an `ISOGL:`, `ISLICENSED:`, `COPYRIGHT:` or `LICENSE:` line, or an OGL text file in its
    own folder."""
    return any(t in LICENCE_TAGS for t, _v in pcc_tags(read(corpus, pcc))) or bool(ogl_text_files(corpus, pcc))


def licence_source(corpus: str, pcc: str) -> str:
    """M2: the `.pcc` whose licence fields the book carries: the book itself, or, for a book of
    `LICENCE_FROM_NEEDING_BOOK` with no licence line, the first open book of its system (by path) that needs it."""
    if pcc not in LICENCE_FROM_NEEDING_BOOK or has_licence_line(corpus, pcc):
        return pcc
    import system_records as SR
    system = system_of(pcc)
    for p in system_pccs(corpus, system) if system else []:
        if p != pcc and p not in LICENCE_FROM_NEEDING_BOOK and pcc in SR.needed_pccs(corpus, p) and \
                _own_open_basis(corpus, p) is not None:
            return p
    return pcc


def open_basis(corpus: str, pcc: str):
    """Why the book is open content, or None: `ISOGL:YES`; with no `ISOGL:` line, a `COPYRIGHT:` line that names the
    Open Game License (`OGL block in its .pcc`) or (small systems lane 5e S4) an OGL text file in its own folder;
    (M2) for a book of `LICENCE_FROM_NEEDING_BOOK`, the licence of the open book that needs it."""
    basis = _own_open_basis(corpus, pcc)
    if basis is None:
        src = licence_source(corpus, pcc)
        if src != pcc:
            return f"licence of the book that needs it, {book_id(corpus, src)} ({_own_open_basis(corpus, src)})"
    return basis


def _own_open_basis(corpus: str, pcc: str):
    text = read(corpus, pcc)
    isogl = tag_value(text, "ISOGL")
    if isogl is not None:
        return "ISOGL:YES" if isogl.upper() == "YES" else None
    if any("open game license" in (v or "").lower() for t, v in pcc_tags(text) if t == "COPYRIGHT") or \
            "COPYRIGHT:Open Game License" in text:
        return "OGL block in its .pcc"
    files = ogl_text_files(corpus, pcc)
    return f"OGL text in its own folder: {', '.join(files)}" if files else None


def is_open(corpus: str, pcc: str) -> bool:
    """Open content (`open_basis`): `ISOGL:YES`, or (no `ISOGL:` line) a `COPYRIGHT:` line that names the Open Game
    License, or an OGL text file in the `.pcc`'s own folder."""
    return open_basis(corpus, pcc) is not None


def game_mode(corpus: str, pcc: str):
    """F9: the `.pcc`'s `GAMEMODE:` value (it can list several, `35e|3e`), or None."""
    return tag_value(read(corpus, pcc), "GAMEMODE")


def in_game_mode(corpus: str, pcc: str) -> bool:
    """F9: the `.pcc` lists its system's game mode in `GAMEMODE:` (`35e`, `35e|3e`); no `GAMEMODE:` line keeps it in
    the lane (it sits in the system folder)."""
    mode = game_mode(corpus, pcc)
    want = pcc_mode(system_of(pcc) or "")
    return mode is None or want in [m.strip() for m in mode.split("|")]


def pcc_type(corpus: str, pcc: str) -> str:
    if pcc.split("/")[1:2] == [HOMEBREW]:
        return "homebrew"
    return "book" if owned_files(corpus, pcc) else "campaign"


# System lane modern B3: the tags of a `.pcc` line that are no rule line. A file line is a tag of a listed file
# (`book_inventory_producer.TAG_KINDS`, `NON_OBJECT_TAGS`, `PCC`); a licence or info line and a campaign setting line
# are the tags below. Every other tag of a `.pcc` line (`BONUS`, `HIDETYPE`, `ALLOWDUPES`, `COMPANIONLIST`,
# `FORWARDREF`, `DEFINE` over the 35e, 3e and modern data) states rules in the `.pcc` itself, in no record.
PCC_INFO_TAGS = frozenset({"COPYRIGHT", "ISOGL", "ISLICENSED", "LICENSE", "INFOTEXT", "URL", "COVER", "LOGO", "DESC",
                           "ISMATURE"})
PCC_SETTING_TAGS = frozenset({"CAMPAIGN", "KEY", "TYPE", "BOOKTYPE", "GAMEMODE", "GENRE", "SETTING", "SOURCELONG",
                              "SOURCESHORT", "SOURCEWEB", "SOURCEDATE", "PUBNAMELONG", "PUBNAMESHORT", "PUBNAMEWEB",
                              "RANK", "STATUS", "PRECAMPAIGN", "SHOWINMENU"})


def pcc_rule_lines_of(text: str) -> list[dict]:
    """B3: `{line, tag, text}` of every tab field of the `.pcc` text (comments skipped) whose tag is no file line, no
    licence or info line and no campaign setting line."""
    import book_inventory_producer as INV
    files = set(INV.TAG_KINDS) | set(INV.NON_OBJECT_TAGS) | {"PCC"}
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        if line.lstrip().lstrip("\ufeff").startswith("#"):
            continue
        for field in line.split("\t"):
            field = field.strip().lstrip("\ufeff")
            head, sep, _v = field.partition(":")
            tag = head.lstrip("!")
            if not sep or not re.fullmatch(r"[A-Z][A-Z0-9_]*", tag):
                continue
            if tag not in files and tag not in PCC_INFO_TAGS and tag not in PCC_SETTING_TAGS:
                out.append({"line": n, "tag": tag, "text": field})
    return out


def pcc_rule_lines(corpus: str, pcc: str) -> list[dict]:
    return pcc_rule_lines_of(read(corpus, pcc))


def section_15(corpus: str, pcc: str) -> list[str]:
    """The `.pcc`'s `COPYRIGHT:` lines, verbatim: the book's OGL Section 15."""
    return [v for t, v in pcc_tags(read(corpus, pcc)) if t == "COPYRIGHT"]


# Fix lane 6 G2 (b): the Section 15 of an OGL text file in the book's folder.
S15_HEAD = re.compile(r"^\s*15\.?\s*copyright\s+notice\b", re.IGNORECASE)
S15_YEAR = re.compile(r"(?<!\d)(?:19|20)\d\d(?!\d)")  # an entry names its year (`Title Copyright 2002, Holder`)
S15_END = (".", ")", ";", "!", "?", '"', "\u201d", "'")
# More books lane M5 (b): the PCGen data team's conversion line is a Section 15 entry, though it names no year (or
# prints it with five digits)
S15_CONVERSION = re.compile(r"^PCGen dataset conversion for\b", re.IGNORECASE)


def _s15_norm(text: str) -> str:
    return re.sub(r"[^a-z0-9]", "", text.lower())


def text_section_15(path: str) -> list[str]:
    """G2 (b): the entries of the Section 15 of an OGL text file, verbatim (a wrapped entry's lines joined by one
    space), in order. The section starts after its heading (`15 COPYRIGHT NOTICE`); a line goes on the entry before it
    when no blank line is between and that line ends without a full stop or another closing mark (`S15_END`); the
    section ends at the first entry that names no year (19xx, 20xx) and is no PCGen conversion line
    (`S15_CONVERSION`, M5 b): another licence or text follows. Limit: entries
    wrapped with no closing mark between them are carried as one element (the text is whole, the split coarser).
    Empty when the file has no Section 15 heading."""
    lines = read_file(path).splitlines()
    start = next((i for i, line in enumerate(lines) if S15_HEAD.match(line)), None)
    if start is None:
        return []
    entries, cur, prev = [], None, ""
    for line in lines[start + 1:] + [""]:
        text = line.strip()
        if not text:
            if cur is not None:
                entries.append(cur)
            cur, prev = None, ""
            continue
        if cur is not None and prev and not prev.endswith(S15_END):
            cur += " " + text
        else:
            if cur is not None:
                entries.append(cur)
            cur = text
        prev = text
    out = []
    for e in entries:
        if not S15_YEAR.search(e) and not S15_CONVERSION.match(e):
            break
        out.append(e)
    return out


def section_15_parts(corpus: str, pcc: str) -> tuple[list[str], dict]:
    """G2 (b): the book's Section 15: the `.pcc` COPYRIGHT lines (`section_15`), then each entry of an OGL text file
    of the `.pcc`'s folder (`*.txt` with a Section 15 heading, by name) that the lines before it lack (letters and
    digits compared, case ignored; an entry held inside a longer line counts as there). `(lines, sources)`: sources
    counts the lines of each place, `pcc_copyright_lines` and one count per text file that adds a line."""
    lines = list(section_15(corpus, pcc))
    sources = {"pcc_copyright_lines": len(lines)}
    folder = os.path.join(corpus, os.path.dirname(pcc))
    have = [_s15_norm(x) for x in lines]
    for f in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if not f.lower().endswith(".txt") or not os.path.isfile(os.path.join(folder, f)):
            continue
        added = 0
        for e in text_section_15(os.path.join(folder, f)):
            n = _s15_norm(e)
            if n and not any(n == h or n in h for h in have):
                lines.append(e)
                have.append(n)
                added += 1
        if added:
            sources[f] = added
    return lines, sources


def full_section_15(corpus: str, pcc: str) -> list[str]:
    """G2 (b): `section_15_parts` lines."""
    return section_15_parts(corpus, pcc)[0]


def book_id(corpus: str, pcc: str) -> str:
    """A6: `<system>_<short title>`; no publisher or company name (module docstring)."""
    parts = pcc.strip("/").split("/")
    system, publisher = parts[0], parts[1]
    short = snake(tag_value(read(corpus, pcc), "PUBNAMESHORT") or "")
    drop = {t for t in publisher.split("_") if t not in GENERIC_WORDS} | {short, publisher, system}
    stem = os.path.basename(pcc)[:-len(".pcc")]
    words = [w for w in snake(stem).split("_") if w and w not in drop]
    if not words:
        words = [w for w in snake(parts[-2]).split("_") if w and w not in drop] or ["book"]
    return f"{system}_{'_'.join(words)}"
