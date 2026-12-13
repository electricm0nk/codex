#!/usr/bin/env python3
"""Names the mechanism of every row of the two committed difference lists (STC-45 E1.7; STC-47 E0.3 adds
the rules for the rows E0.4 made the comparison read: `classlist.<class>.<spell>` and `feat.<feat>.<target>`).

    python3 -I classify.py --characters tests/fixtures/pcg_characters \
        --exports scripts/oracle_harness/pcg_import_parity/exports \
        --rows <the desktop gate's PCG_PARITY_OUT folder> --mechanisms mechanisms.tsv --out difference-table.tsv \
        [--prior <an earlier difference-table.tsv> --disagree <file>]

`--rows` holds `<build>.rows.tsv` (every engine row of the imported sheet), written by
`pcg_import_parity_desktop` when `PCG_PARITY_OUT` is set. A row is named by the first rule that takes it;
a row no rule takes stops the script (no default mechanism).

What the names rest on, and what they do not: see the receipt's `Does not cover`.
"""
import argparse
import collections
import csv
import glob
import os
import re
import sys

ABILITIES = {"fortitude": ["CON"], "reflex": ["DEX"], "will": ["WIS"]}
SKILL_ABILITY = {
    "acrobatics": "DEX", "appraise": "INT", "bluff": "CHA", "climb": "STR", "craft": "INT", "diplomacy": "CHA",
    "disabledevice": "DEX", "disguise": "CHA", "escapeartist": "DEX", "fly": "DEX", "handleanimal": "CHA", "heal": "WIS",
    "intimidate": "CHA", "linguistics": "INT", "perception": "WIS", "perform": "CHA", "profession": "WIS", "ride": "DEX",
    "sensemotive": "WIS", "sleightofhand": "DEX", "spellcraft": "INT", "stealth": "DEX", "survival": "WIS", "swim": "STR",
    "usemagicdevice": "CHA",
}
ARMOUR_CHECK_SKILLS = {"acrobatics", "climb", "escapeartist", "fly", "ride", "stealth", "swim"}
# The racial modifiers Codex applies and PCGen's export of these builds does not.
RACE_ABILITIES = {"Tiefling": {"DEX", "INT", "CHA"}, "Aasimar": {"WIS", "CHA"}}
# Spell books PCGen names that are not an item: the class's own, and the race's.
CLASS_BOOKS = {"knownspells", "preparedspells", "class"}
RACE_BOOKS = {"racial", "innate"}
# The classes that manifest powers (their numbers are power points, not slots).
PSIONIC = {"aegis", "cryptic", "dread", "marksman", "psion", "psychicwarrior", "soulknife", "tactician", "vitalist", "wilder"}
# The removed ledger's `codex-rule` and `oracle-departs` rows (e1.2/ledger-rows-removed.tsv), by build and field.
RULE_ROWS = {
    ("pf_Paladin", "gear.gauntlet@notcarried"): "item-outside-the-equipment-set",
    ("pf_Paladin", "gear.1_flail_heavy@equipped"): "pcgen-lists-a-both-hands-item-twice",
    ("pf_Cleric", "weapon.crossbow_light.attack.0"): "carried-weapon-attack-as-if-wielded",
    ("pf_Rogue", "weapon.dagger.attack.0"): "two-weapon-penalty-not-in-the-weapon-row",
    ("pf_Rogue", "weapon.rapier.attack.0"): "two-weapon-penalty-not-in-the-weapon-row",
    ("pf_Cleric", "spells.cleric.1.per_day"): "domain-slot-counted-apart",
    ("pf_Cleric", "spells.cleric.2.per_day"): "domain-slot-counted-apart",
    ("sf_mechanic", "skill.perception"): "pcgen-omits-a-worn-item-skill-bonus",
    ("sf_mechanic", "skill.sensemotive"): "pcgen-omits-a-worn-item-skill-bonus",
    ("sf_soldier", "skill.acrobatics"): "pcgen-omits-the-armour-check-penalty",
    ("sf_soldier", "skill.athletics"): "pcgen-omits-the-armour-check-penalty",
    ("sf_soldier", "skill.stealth"): "pcgen-omits-the-armour-check-penalty",
    ("pf_Paladin", "initiative"): "trait-number-held-by-no-record",
    ("pf_Rogue", "skill.disabledevice"): "worn-item-skill-bonus",
    ("pf_Rogue", "skill.knowledgegeography"): "item-granted-skill-ranks",
}


def fold(text):
    return re.sub(r"[^a-z0-9]", "", text.lower())


def weapon_key(name):
    """The comparison's own key (pcg_import_parity_desktop.rs `weapon_key`)."""
    words = [w.lower() for w in re.split(r"[^A-Za-z0-9+]+", name.lstrip("*")) if w and not w.startswith("+")]
    return "_".join(sorted(w for w in words if w not in ("masterwork", "small")))


def listed(path):
    lines = open(path, encoding="utf-8").read().split("\n")[1:]
    return [line.split("\t") for line in lines if line.strip()]


def first_number(text):
    match = re.match(r"-?\d+", text.split("/")[0])
    return int(match.group()) if match else None


class Build:
    """What one build's names rest on: its sheet differences, its engine rows, its export, its build row."""

    def __init__(self, name, differences, args, build_rows):
        self.name = name
        self.diff = {field: (pcgen, codex) for field, pcgen, codex in differences}
        path = os.path.join(args.rows, f"{name}.rows.tsv")
        self.rows = [line.split("\t", 2) for line in open(path, encoding="utf-8").read().split("\n") if line.strip()] if os.path.exists(path) else []
        self.ids = {row[0] for row in self.rows}
        self.folded = {fold(part) for row in self.rows for part in row[0].split(".")}
        found = glob.glob(os.path.join(args.characters, name, "*.values.txt")) or [os.path.join(args.exports, f"{name}.txt")]
        self.export = dict(line.split("=", 1) for line in open(found[0], encoding="utf-8").read().split("\n") if "=" in line) if os.path.exists(found[0]) else {}
        self.row = build_rows.get(name, [])
        self.race = self.export.get("RACE", "")
        self.level = int(self.export.get("TOTALLEVELS") or 0)
        self.classes = {fold(v) for k, v in self.export.items() if re.fullmatch(r"CLASS\.\d+\.NAME", k)}
        self.abilities = {fold(v) for k, v in self.export.items() if re.fullmatch(r"SA\.\d+\.NAME", k)}
        # PCGen's class list per class, read as the desktop gate reads it (book 0 at a level with no number known).
        self.class_list = collections.defaultdict(set)
        for key, text in self.export.items():
            m = re.fullmatch(r"SPELLMEM\.(\d+)\.0\.(\d+)\.\d+\.NAME", key)
            if m and self.export.get(f"SPELLLISTKNOWN.{m[1]}.{m[2]}", "").strip() in ("", "null", "0") and text.strip():
                self.class_list[fold(self.export.get(f"SPELLLISTCLASS.{m[1]}", ""))].add(fold(text))
        self.off_hand = len(self.row) > 20 and bool(self.row[20].strip())
        # Codex's weapon rows by the comparison's key -> the engine's own word for the weapon.
        self.weapons = {}
        for row in self.rows:
            if row[0].startswith("combat.weapon_attack_bonus.") and "with the equipped " in row[2]:
                self.weapons[weapon_key(row[2].split("with the equipped ")[1].split(":")[0])] = row[0].rsplit(".", 1)[1]
        # PCGen's modifier minus Codex's, per ability the two disagree on.
        self.mod = {field.split(".")[1]: int(p) - int(c) for field, (p, c) in self.diff.items() if field.startswith("stat.") and field.endswith(".mod") and c != "absent"}

    def has_row(self, pattern):
        return any(re.search(pattern, row_id) for row_id in self.ids)

    def ability_mechanism(self, ability):
        if ability in RACE_ABILITIES.get(self.race, ()):
            return "tiefling-aasimar-ability-modifiers"
        items = " ".join(self.row).lower()
        if ("belt of physical might" in items and ability in ("STR", "CON")) or ("headband of mental prowess" in items and ability in ("WIS", "CHA")):
            return "item-kept-not-carried"
        if ability == "STR" and "dragondisciple" in self.classes:
            return "dragon-disciple-ability-boost"
        return "ability-score-unattributed"

    def from_abilities(self, pcgen, codex, abilities, times=1):
        """The mechanism of the ability difference that alone explains `pcgen - codex`, if one does."""
        p, c = first_number(pcgen), first_number(codex)
        moved = [a for a in abilities if self.mod.get(a)]
        if p is None or c is None or not moved:
            return None
        return self.ability_mechanism(moved[0]) if p - c == times * sum(self.mod[a] for a in moved) else None


def sheet_mechanism(b, field, pcgen, codex):
    parts = field.split(".")
    family = parts[0]
    absent = codex == "absent"
    # The monster file is refused only while the import yields no engine rows for it. Once it imports, the sheet
    # holds the dragon's class levels but not its creature race's scores, size, natural armour and attacks: every
    # other number follows from those, so the file's rows share one name until those reach the sheet.
    if b.name == "pf_goldielocks":
        return "creature-race-not-on-the-sheet" if b.rows else "monster-character-refused"
    if (b.name, field) in RULE_ROWS:
        return RULE_ROWS[(b.name, field)]

    if family == "ability":
        return "special-ability-row-not-read" if parts[1] in b.folded else "special-ability-no-engine-row"

    if family == "skill":
        skill = parts[1]
        if len(parts) == 3:
            return "skill-parts-no-engine-row"
        if absent:
            return "untrained-knowledge-line" if skill == "knowledge" else "one-skill-per-craft-perform-profession"
        ability = SKILL_ABILITY.get(skill, "INT")
        inherited = b.from_abilities(pcgen, codex, [ability])
        if inherited:
            return inherited
        rest = int(pcgen) - int(codex) - b.mod.get(ability, 0)
        if skill in ARMOUR_CHECK_SKILLS:
            others = {int(b.diff[f"skill.{s}"][0]) - int(b.diff[f"skill.{s}"][1]) - b.mod.get(SKILL_ABILITY[s], 0) for s in ARMOUR_CHECK_SKILLS if f"skill.{s}" in b.diff}
            if len([s for s in ARMOUR_CHECK_SKILLS if f"skill.{s}" in b.diff]) == len(ARMOUR_CHECK_SKILLS) and others == {rest}:
                return "armour-check-penalty"
        if b.race in RACE_ABILITIES and rest == -2:
            return "tiefling-aasimar-skill-bonus"
        return "worn-item-skill-bonus"

    if family in ("armor", "shield", "armor_check", "max_dex", "spell_failure"):
        return "armour-and-shield-lines-no-engine-row"
    if family in ("carried", "load"):
        return "load-and-carried-weight-no-engine-row"
    if family in ("level", "sr"):
        return "level-and-spell-resistance-no-engine-row"
    if family == "vision":
        return "vision-row-not-read" if b.has_row(r"^race\..*\.senses$") else "vision-no-engine-row"
    if family == "dr":
        return "damage-reduction-row-not-read" if b.has_row(r"damage_reduction") else "damage-reduction-no-engine-row"
    if field in ("ac.base", "ac.dodge", "initiative.misc", "initiative.bonus") or (parts[-1] == "misc" and family in ("attack", "save")):
        return "total-parts-no-engine-row"

    if family == "spell":
        book = parts[1]
        if book in CLASS_BOOKS or book in b.classes:
            return "per-spell-numbers-no-engine-row"
        return "racial-spell-like-abilities" if book in RACE_BOOKS else "item-spell-numbers"

    if family == "classlist":
        if not absent:
            return None
        # Every spell of PCGen's list for the class reads absent: the engine holds no list for the class.
        missing = {f for f, (_, c) in b.diff.items() if f.startswith(f"classlist.{parts[1]}.") and c == "absent"}
        whole = len(missing) == len(b.class_list.get(parts[1], ())) > 0
        return "class-list-not-held-by-the-engine" if whole else "class-list-spell-codex-lacks"

    if family == "spells":
        if not absent:
            return "casting-total-unattributed"
        rest = parts[2:]
        if parts[1] in PSIONIC:
            return "psionic-manifesting-numbers"
        # The class as an engine row spells it (`psychic_warrior` for the export's `psychicwarrior`).
        cls = "_?".join(parts[1])
        if len(rest) == 2:
            level, kind = rest
            pattern = {
                "per_day": rf"{cls}\.(.*\.)?total_(spells|extracts)_per_day\.(spell|extract)_level_{level}$",
                "dc": rf"{cls}\.(.*\.)?(spell|extract)_save_dc\.(spell|extract)_level_{level}$",
                "known": rf"{cls}\.(.*\.)?spells_known\.spell_level_{level}$",
            }[kind]
            return "casting-row-not-read" if b.has_row(pattern) else "casting-no-engine-row"
        if rest == ["casterlevel"] and b.has_row(rf"{cls}\.caster_level$"):
            return "casting-row-not-read"
        return "casting-no-engine-row"

    if family == "weapon":
        weapon, sub = parts[1], ".".join(parts[2:])
        base = weapon.split("#")[0]
        words = set(base.split("_"))
        if weapon not in b.weapons:
            if "thrown" in words:
                return "thrown-weapon-line"
            if words & {"shield", "buckler"}:
                return "shield-as-a-weapon-line"
            if base in b.weapons:
                return "second-copy-of-a-weapon"
            if any(set(key.split("_")) <= words for key in b.weapons):
                return "weapon-row-names-the-base-weapon"
            return "weapon-with-no-codex-row"
        if sub == "crit" and not absent:
            # PCGen's threat range is wider: the Improved Critical PCGen holds and the import does not (E4.13g's relabel).
            return "class-granted-bonus-feats" if first_number(pcgen.split("-")[0]) < first_number(codex.split("-")[0]) else None
        if not absent:
            if "N/A" in pcgen or pcgen == "N":
                return "pcgen-prints-no-attack-for-a-weapon"
            if sub == "damage":
                return b.from_abilities(pcgen.split("+")[-1] if "+" in pcgen else "0", codex.split("+")[-1] if "+" in codex else "0", ["STR"]) or "weapon-damage-ability"
            if "pistol" in words:
                return "firearm-attack"
            inherited = b.from_abilities(pcgen, codex, ["STR"]) or b.from_abilities(pcgen, codex, ["DEX"])
            if inherited:
                return inherited
            # PCGen's line carries the two-weapon penalty when the build holds a weapon in each hand.
            return "two-weapon-penalty-not-in-the-weapon-row" if b.off_hand and int(pcgen) - int(codex) in (-2, -4) else "weapon-attack-total"
        if re.fullmatch(r"attack\.[1-9]\d*", sub):
            return "iterative-attack-row-not-read" if f"combat.weapon_iterative_attack.{b.weapons[weapon]}.{sub.split('.')[1]}" in b.ids else "iterative-attack-no-engine-row"
        return {"crit": "critical-range-no-engine-row", "range": "weapon-range-no-engine-row"}.get(sub, "weapon-line-parts-no-engine-row")

    if absent:
        return None
    if family == "stat":
        return b.ability_mechanism(parts[1])
    if family == "attack":
        return "baseline-attack-figure"
    if family == "spells":
        return "casting-total-unattributed"
    if family == "save":
        save = parts[1]
        if len(parts) == 3:
            return "base-save-bonus"
        # A paladin adds Charisma to every save (Divine Grace).
        inherited = b.from_abilities(pcgen, codex, ABILITIES[save]) or ("paladin" in b.classes and b.from_abilities(pcgen, codex, ABILITIES[save] + ["CHA"]))
        if inherited:
            return inherited
        if "antipaladin" in b.classes:
            return "antipaladin-charisma-to-saves"
        base = b.diff.get(f"save.{save}.base")
        if base and int(base[0]) - int(base[1]) == int(pcgen) - int(codex) - sum(b.mod.get(a, 0) for a in ABILITIES[save]):
            return "base-save-bonus"
        return "save-bonus-unattributed"
    if family == "hp":
        return b.from_abilities(pcgen, codex, ["CON"], times=b.level) or ("psionic-body-hit-points" if "psionic body" in " ".join(b.row).lower() else "hit-points-unattributed")
    if family == "bab":
        return "base-attack-bonus"
    if family == "initiative":
        return b.from_abilities(pcgen, codex, ["DEX"]) or "initiative-unattributed"
    if family == "move":
        return "armour-or-load-slows-speed" if int(pcgen) < int(codex) else "class-speed-bonus"
    if family in ("cmb", "cmd"):
        inherited = b.from_abilities(pcgen, codex, ["STR"] if family == "cmb" else ["STR", "DEX"])
        if inherited:
            return inherited
        bab = b.diff.get("bab")
        return "base-attack-bonus" if bab and int(bab[0]) - int(bab[1]) == int(pcgen) - int(codex) else "combat-maneuver-totals"
    if family == "ac":
        part = {"ac.naturalarmor": "natural-armour-bonus", "ac.armor": "armour-or-shield-bonus-of-an-item", "ac.shield": "armour-or-shield-bonus-of-an-item"}
        if field in part:
            return part[field]
        if field == "ac.misc":
            # PCGen exports a dodge bonus as its own part (`ac.dodge`); Codex's misc row holds it.
            dodge = int(b.export.get("AC.DODGE") or 0)
            return "dodge-bonus-counted-in-the-misc-part" if dodge and int(codex) - int(pcgen) == dodge else "armour-class-misc-part"
        if field == "ac.ability":
            return b.from_abilities(pcgen, codex, ["DEX"]) or "armour-class-dexterity-part"
        # A total: named by its largest differing part when its parts' differences sum to its own.
        reach = {"ac": ["ac.naturalarmor", "ac.armor", "ac.shield", "ac.misc", "ac.ability"], "ac.touch": ["ac.misc", "ac.ability"], "ac.flatfooted": ["ac.naturalarmor", "ac.armor", "ac.shield", "ac.misc"]}[field]
        # Uncanny Dodge keeps the Dexterity part in flat-footed AC, so that part can explain the total too.
        if field == "ac.flatfooted" and b.abilities & {"uncannydodge", "improveduncannydodge"}:
            reach = reach + ["ac.ability"]
        named = {name: sheet_mechanism(b, name, *b.diff[name]) for name in reach if name in b.diff and b.diff[name][1] != "absent"}
        moved = {name: int(b.diff[name][0]) - int(b.diff[name][1]) for name, mechanism in named.items() if mechanism != "dodge-bonus-counted-in-the-misc-part"}
        if moved and sum(moved.values()) == int(pcgen) - int(codex):
            return named[max(moved, key=lambda name: abs(moved[name]))]
        if field == "ac.flatfooted" and b.abilities & {"uncannydodge", "improveduncannydodge"}:
            return "uncanny-dodge-flat-footed"
        return "armour-class-total-unattributed"
    return None


def import_mechanism(build, field, pcgen, codex, fields, spell_books, classes):
    family = field.split(".")[0]
    # A file the import still refuses carries an `import` row whose Codex side says so.
    refused = "import" in fields
    if build == "sf_mechanic_drone":
        # Imported onto its mechanic, the drone's own numbers are held nowhere the comparison reads.
        return "drone-file-refused" if refused else "drone-values-not-on-the-import"
    if build == "pf_goldielocks" and refused and family in ("class", "race"):
        return "monster-character-refused"
    if (build, field) in RULE_ROWS:
        return RULE_ROWS[(build, field)]
    # The import maps a `<Class> ~ Unchained Class` line to the unchained class record,
    # which the import names `class.unchained<class>`; PCGen's export names the core class.
    if family == "class" and build.startswith("unchained_"):
        return "unchained-class-named-apart"
    # A natural attack's name carries its type (`gear.bite_natural_primary@...`, `gear.natural_primary_wing@...`);
    # an amulet of natural armour carries the word alone.
    if family == "gear" and re.search(r"natural_(primary|secondary)", field):
        return "natural-attack-as-a-gear-line"
    if family == "gear":
        if build == "sf_mechanic" and field.startswith("gear.10_alarm_artificial") and not field.endswith(".weight"):
            return "custom-name-cut-at-120-characters"
        if field.endswith(".weight"):
            return "gear-weight-not-read"
        item = field.split("@")[0]
        if codex == "absent" and f"{item}@notcarried" in fields or pcgen == "absent" and field.endswith("@notcarried"):
            return "item-kept-not-carried"
        return None
    if family == "feat":
        name = field.split(".", 1)[1]
        if field.count(".") > 1 and ".".join(field.split(".")[:2]) not in fields:
            # Both sides hold the feat; only its chosen target (`feat.<feat>.<target>`) differs.
            return "feat-target-not-resolved" if codex == "absent" else "feat-target-only-codex-holds"
        if not name:
            return "pcgen-feat-line-with-no-name"
        if pcgen == "absent":
            return "feat-only-codex-holds"
        return "class-granted-proficiency-feats" if "proficiency" in name else "class-granted-bonus-feats"
    if family == "spell":
        if pcgen == "absent":
            return "spell-only-codex-holds"
        if build == "pf_goldielocks" and "import" in fields:
            return "monster-character-refused"
        # The sheet list names the book PCGen holds the spell in.
        books = spell_books.get((build, field.split(".", 1)[1]), set())
        if books and not books & (CLASS_BOOKS | RACE_BOOKS | classes.get(build, set())):
            return "item-spell-not-imported"
        return "racial-spell-not-imported" if books & RACE_BOOKS else "class-spell-not-imported"
    if build.startswith("sf_"):
        if family in ("class_feature", "racial_trait", "theme"):
            return "starfinder-ability-names"
        if family in ("bulk", "credits"):
            return "starfinder-bulk-and-credits"
    return None


def main():
    ap = argparse.ArgumentParser()
    for name in ("characters", "exports", "rows", "mechanisms", "out"):
        ap.add_argument(f"--{name}", required=True)
    # Later cards relabelled rows by hand and dropped the mechanism the rule names (STC-45: `thrown-weapon-line`,
    # `firearm-attack`). A row whose rule names a mechanism the owner map no longer holds keeps the prior table's
    # name; every other row takes its rule's name, measured at this base.
    ap.add_argument("--prior", help="an earlier difference table (character, value, pcgen, codex, mechanism, list)")
    ap.add_argument("--disagree", help="write the prior rows whose rule names another mechanism here")
    args = ap.parse_args()
    prior = {(r[5], *r[:4]): r[4] for r in listed(args.prior) if len(r) == 6} if args.prior else {}
    sheet = listed(os.path.join(args.characters, "differences-sheet.tsv"))
    imported = listed(os.path.join(args.characters, "differences-import.tsv"))
    build_rows = {row[0]: row for row in csv.reader(open(os.path.join(args.characters, "builds.tsv"), encoding="utf-8"), delimiter="\t") if row and not row[0].startswith("#")}
    known = {row[0] for row in listed(args.mechanisms)}

    by_build = collections.defaultdict(list)
    for build, field, pcgen, codex in sheet:
        by_build[build].append((field, pcgen, codex))
    out, spell_books, classes = [], collections.defaultdict(set), {}
    for build, differences in sorted(by_build.items()):
        b = Build(build, differences, args, build_rows)
        classes[build] = b.classes
        for field, _, _ in differences:
            if field.startswith("spell."):
                spell_books[(build, field.split(".")[3])].add(field.split(".")[1])
        if not b.rows and build != "pf_goldielocks":
            sys.exit(f"{build}: no engine rows under {args.rows} (run the desktop gate with PCG_PARITY_OUT)")
        for field, pcgen, codex in differences:
            out.append(("sheet", build, field, pcgen, codex, sheet_mechanism(b, field, pcgen, codex)))
    fields = collections.defaultdict(set)
    for build, field, _, _ in imported:
        fields[build].add(field)
    for build, field, pcgen, codex in imported:
        out.append(("import", build, field, pcgen, codex, import_mechanism(build, field, pcgen, codex, fields[build], spell_books, classes)))
    if args.disagree:
        with open(args.disagree, "w", encoding="utf-8") as handle:
            handle.write("list\tcharacter\tvalue\tpcgen\tcodex\tprior\trule\n")
            for row in out:
                if row[:5] in prior and prior[row[:5]] != row[5]:
                    handle.write("\t".join(map(str, (*row[:5], prior[row[:5]], row[5]))) + "\n")
    out = [row if row[5] in known else (*row[:5], prior.get(row[:5], row[5])) for row in out]
    unnamed = [row for row in out if row[5] is None or row[5] not in known]
    if unnamed:
        sys.exit(f"{len(unnamed)} rows with no mechanism of {args.mechanisms}:\n" + "\n".join("\t".join(map(str, row)) for row in unnamed[:60]))
    with open(args.out, "w", encoding="utf-8") as handle:
        handle.write("character\tvalue\tpcgen\tcodex\tmechanism\tlist\n")
        for which, build, field, pcgen, codex, mechanism in out:
            handle.write(f"{build}\t{field}\t{pcgen}\t{codex}\t{mechanism}\t{which}\n")
    counts = collections.Counter(row[5] for row in out)
    for mechanism, n in sorted(counts.items(), key=lambda kv: (-kv[1], kv[0])):
        print(f"{n}\t{mechanism}")
    print(f"{len(out)}\trows, {len(counts)} mechanisms")


if __name__ == "__main__":
    main()
