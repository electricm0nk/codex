#!/usr/bin/env python3
"""Census: every feat, class feature and weapon property in our data that changes which ability a
weapon adds to its attack or damage roll.

A record is in the census when it is a feat, a class feature, an ability, a race trait, a trait or a
weapon special ability (`equipment/equipmods`), not a monster, companion or template, and either

  * a BONUS chain of its own sends an ability term (STR, DEX, CON, INT, WIS, CHA, or a stat
    variable such as `WitchHexStat`) to `DAMAGE`, `TOHIT`, `STATDAMAGE` or `DAMAGEMULT` -- read from
    the record's `raw_tokens`, its `raw_bonus_chains`, or its rules-table `effect` qualifiers; or
  * its description says an ability modifier is used instead of another on attack or damage rolls
    (`Dexterity modifier instead of your Strength modifier`), for a record whose rule is prose only.

Records that state the same rule (a feat and the bonus-feat list entry naming it) are one census
row, keyed by the rule's name. Output: TSV, one row per rule, sorted by name, with every record path.

  python3 scripts/damage_ability_census.py                 # the census over data/
  python3 scripts/damage_ability_census.py --root <dir>    # over another tree (the test fixture)
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

KINDS = {"feat", "feat_generic", "class_feature", "ability", "race_trait", "race_trait_generic", "trait_generic", "equipmods"}
ROLL = re.compile(r"(?:^|[|.])(DAMAGE|TOHIT|STATDAMAGE|DAMAGEMULT(?::\d)?)(?:[|.]|$)")
ABILITY = re.compile(r"\b(STR|DEX|CON|INT|WIS|CHA)\b|AbilityModifier[A-Z]{3}|[A-Za-z]+Stat\b")
PROSE = re.compile(
    r"(Strength|Dexterity|Constitution|Intelligence|Wisdom|Charisma) (?:modifier|bonus),? (?:instead|in place) of"
    r"|(?:Str|Dex) modifier instead of (?:Str|Dex) modifier",
    re.IGNORECASE,
)
ROLL_WORDS = re.compile(r"\b(damage|attack)", re.IGNORECASE)


def kind_of(path: Path) -> str | None:
    parts = path.parts
    for kind in KINDS:
        if kind in parts:
            return kind
    return None


def ability_chains(chains: list[str]) -> list[str]:
    hits = []
    for chain in chains:
        if ROLL.search(chain) and ABILITY.search(chain):
            hits.append(chain)
    return hits


def record_chains(data: dict) -> list[str]:
    chains = [t["value"] for t in data.get("raw_tokens") or [] if t.get("key") == "BONUS"]
    chains += ["|".join(c.get("qualifiers", [])) for c in data.get("raw_bonus_chains") or []]
    return chains


def rule_name(data: dict) -> str:
    key = data.get("key") or data.get("name") or ""
    # `Unchained Rogue ~ Finesse Training Choice` -> `Finesse Training Choice`; `Special Ability ~ Agile ~ Melee`.
    name = data.get("name") or key
    if name.isupper():
        name = name.title()
    return name


def corpus_rows(root: Path) -> dict[str, dict]:
    rows: dict[str, dict] = {}
    for path in sorted((root / "corpus").rglob("*.json")):
        kind = kind_of(path.relative_to(root))
        if kind is None:
            continue
        try:
            data = json.loads(path.read_text())["data"]
        except (ValueError, KeyError, TypeError):
            continue
        hits = ability_chains(record_chains(data))
        description = data.get("description") or ""
        prose = bool(PROSE.search(description) and ROLL_WORDS.search(description))
        if not hits and not prose:
            continue
        name = rule_name(data)
        row = rows.setdefault(name, {"kind": kind, "chains": [], "paths": [], "by": set()})
        row["paths"].append(str(path.relative_to(root.parent)))
        row["chains"].extend(c for c in hits if c not in row["chains"])
        row["by"].add("token" if hits else "prose")
    return rows


def rules_table_rows(root: Path, rows: dict[str, dict]) -> None:
    for path in sorted((root / "rules_tables").rglob("*.json")):
        try:
            table = json.loads(path.read_text())
        except ValueError:
            continue
        stack = [table]
        while stack:
            node = stack.pop()
            if isinstance(node, list):
                stack.extend(node)
                continue
            if not isinstance(node, dict):
                continue
            stack.extend(v for v in node.values() if isinstance(v, (list, dict)))
            effects = node.get("effect")
            if not isinstance(effects, list) or not node.get("key"):
                continue
            hits = ability_chains(["|".join(e.get("qualifiers", [])) for e in effects if isinstance(e, dict)])
            if not hits:
                continue
            row = rows.setdefault(node["key"], {"kind": "feat", "chains": [], "paths": [], "by": set()})
            row["paths"].append(str(path.relative_to(root.parent)) + "#" + node["key"])
            row["chains"].extend(c for c in hits if c not in row["chains"])
            row["by"].add("token")


APPLIED_DAMAGE = "applied: damage_total::DAMAGE_ABILITY_RULES"
APPLIED_ATTACK = "applied: the attack rows (damage_total::ATTACK_ABILITY_RULES)"
# Proved by `python3 scripts/tests/test_damage_ability_census.py` (the mythic rows' keys) and the hub's
# duplicate-feat tests (`feat_duplicate_*`): what makes the 2 mythic rows unreachable, not a carve-out.
NO_INPUT_MYTHIC = ("no input holds it: the mythic feat's catalog KEY is its base feat's (Weapon Finesse, Guided Hand), "
                   "so a pick saves the base feat's key, which the feat guard refuses a second time "
                   "(character_hub::duplicate_feat_refusal); the PCGen import keeps a CATEGORY=Mythic Feat line as a "
                   "custom feat; and no input records a mythic tier (MythicTierLevel) - 2 of the census's 2 mythic rows")
APPLIED_BOW = APPLIED_DAMAGE + (" (Strength on a bow: the copy's EQMOD BOWSTR|n, damage_total::composite_bow_rating;"
                                " its -2 to hit under the rating on the attack row: damage_total::composite_bow_attack_penalty)")
NO_WEAPON_ROW = "no weapon row: an attack (natural, blast, bomb, hex) the sheet holds no weapon row for"
APPLIED_BOMB = APPLIED_DAMAGE + " (an alchemist's Bomb row: damage_total::granted_attack_rows, its Intelligence once)"
# Proved by `test_monster_and_race_builder_attacks_are_on_no_playable_race`: a monster's or the Race
# Builder's trait, which no race the race picker serves lists, so no character holds the attack.
NO_INPUT_MONSTER_RULES = [
    "Canine Lord (Dog)", "Canine Lord (Hyena)", "Canine Lord (Riding Dog)", "Canine Lord (Wolf)", "Rat Lord (Giant Rat)",
    "Serpent Lord (Constrictor Snake)", "Serpent Lord (Venomous Snake)", "Shark Lord (Shark)", "Gore", "Sleep Spittle",
    "Incorporeal Traits", "Rock Throwing",
]
NO_INPUT_MONSTER = ("no input holds it: a monster's trait (race_trait_generic, a monster ability) or the Race Builder's "
                    "(ARG BuilderOffenseTrait); no race in race_resolver::RACE_CORPUS_BOOKS lists its key among its traits "
                    "or alternates, no picker offers the Race Builder, and the PCGen import keeps an unknown ability as a "
                    f"custom feature - {len(NO_INPUT_MONSTER_RULES)} of the census's 24 no-weapon-row rows")
NOT_A_ROLL = "not a weapon roll: the ability changes a check, a DC, a skill or one roll a day"
APPLIED_CLASS_ATTACK = ("applied: damage_total::class_feature_attacks (a Weapons row of its own, no corpus weapon "
                        "record behind it, with its attack row and damage total)")
# A held melee weapon flown at a foe with Wisdom to hit: a line of the weapon's own beside its thrown line.
APPLIED_THROWN_LINE = ("applied: damage_total::thrown_line_rows (a melee weapon in hand gets a Hand of the Acolyte line: "
                       "its attack row with Wisdom in place of Dexterity, 30 ft., its damage total with Strength; the "
                       "printed Weapons block prints it under the weapon's line)")

# Where each census rule stands. A rule the census finds that is not here fails `--check`.
DISPOSITION = {
    "Slashing Grace": APPLIED_DAMAGE,
    "Fencing Grace": APPLIED_DAMAGE,
    "Starry Grace": APPLIED_DAMAGE,
    "Dervish Dance": APPLIED_DAMAGE + "; its attack half " + APPLIED_ATTACK,
    "Agile": APPLIED_DAMAGE,
    "Weapon Finesse": "applied: the attack rows (feat_effects::holds_weapon_finesse)",
    "Two-handed: 1.5 times Strength": "applied: damage_total::str_damage_modifier_for (WIELD:TwoHanded)",
    "Off hand: half Strength": "applied: damage_total::str_damage_modifier_for (WeaponHandSlot::OffHand); the weapon rows read the primary hand, since no input records a hand",
    "Swashbuckler Finesse": APPLIED_ATTACK,
    "Champion's Finesse": APPLIED_ATTACK,
    "Inspired Finesse": APPLIED_ATTACK,
    "Musketeer Instruction": APPLIED_ATTACK,
    "Two-Weapon Finesse": APPLIED_ATTACK,
    "Classically Trained": APPLIED_ATTACK,
    "Sabre Fighting": APPLIED_ATTACK,
    "Zen Archery": APPLIED_ATTACK,
    "Furious Huntress": APPLIED_ATTACK,
    "Replace All with Wisdom": APPLIED_ATTACK,
    "Gun Training Choice": APPLIED_DAMAGE,
    "Musket Training": APPLIED_DAMAGE,
    "Pistol Training": APPLIED_DAMAGE,
    "Crossbow Training Selection": APPLIED_DAMAGE,
    "Weapon Choice": APPLIED_DAMAGE + " (Finesse Training, the Unchained Rogue's weapon choice)",
    "Finesse Training": APPLIED_DAMAGE + " (through its weapon choice)",
    "Weapon Finesse (Mythic)": NO_INPUT_MYTHIC,
    "Guided Hand (Mythic)": NO_INPUT_MYTHIC,
    "Composite Bow Strength Rating": APPLIED_BOW,
    "Bowstr": APPLIED_BOW,
    "Adaptive": APPLIED_DAMAGE + " (an adaptive bow: Strength in full)",
    "Bomb": APPLIED_BOMB,
    "Throw Anything": APPLIED_DAMAGE + " (Intelligence on a held splash weapon)",
    # Its Intelligence is on the bull rush its blast makes, a combat maneuver check.
    "Blackstar Bomb*": NOT_A_ROLL,
    **{name: NO_INPUT_MONSTER for name in NO_INPUT_MONSTER_RULES},
    **{name: APPLIED_CLASS_ATTACK for name in [
        "KB Selector", "Dark Studies", "Emotional Intensity", "Dragon Bite", "Prehensile Hair",
    ]},
    "Shifter Claw": APPLIED_CLASS_ATTACK + " (two claws, so a sole natural attack's half Strength more never reaches them)",
    "Mind Blade Finesse": APPLIED_ATTACK + " (a carried mind blade, the pick held)",
    "Focused Offense": APPLIED_ATTACK + " (any melee weapon, printed as the rule while psionically focused)",
    "Hand of the Acolyte": APPLIED_THROWN_LINE,
    **{name: NOT_A_ROLL for name in [
        "Arcane Blast (Mythic)", "Awe-Inspiring Smash", "Bowling Infusion", "Clear the Rail", "Default",
        "Disciplined Body", "Elemental Might", "Fey Speech", "Infusion", "Major Aspect of the Mouse",
        "Mind Over Matter", "Pushing Infusion", "Ranged Disarm", "Spirit Warrior", "Tsunami Burst",
    ]},
}

# The Core Rulebook's Strength Bonus rule (Chapter 8): no record states it, the engine does.
CORE_RULES = [
    {"name": "Two-handed: 1.5 times Strength", "kind": "core_rule", "chains": [], "paths": ["Core Rulebook, Strength Bonus"], "by": {"rule"}},
    {"name": "Off hand: half Strength", "kind": "core_rule", "chains": [], "paths": ["Core Rulebook, Strength Bonus"], "by": {"rule"}},
]


def census(root: Path) -> list[dict]:
    rows = corpus_rows(root)
    rules_table_rows(root, rows)
    found = [dict(name=name, **row) for name, row in sorted(rows.items())]
    for row in found + CORE_RULES:
        row["disposition"] = DISPOSITION.get(row["name"], "UNCLASSIFIED")
    return found + CORE_RULES


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent / "data"))
    ap.add_argument("--check", action="store_true", help="exit 1 when a rule has no disposition")
    args = ap.parse_args(argv)
    rows = census(Path(args.root))
    out = sys.stdout
    out.write("rule\tkind\tread_by\tdisposition\tchains\trecords\n")
    for row in rows:
        out.write("\t".join([row["name"], row["kind"], ",".join(sorted(row["by"])), row["disposition"], " ; ".join(row["chains"]) or "-", " ; ".join(row["paths"])]) + "\n")
    unclassified = [row["name"] for row in rows if row["disposition"] == "UNCLASSIFIED"]
    print(f"rules: {len(rows)}; unclassified: {len(unclassified)}", file=sys.stderr)
    for name in unclassified:
        print(f"UNCLASSIFIED: {name}", file=sys.stderr)
    return 1 if args.check and unclassified else 0


if __name__ == "__main__":
    sys.exit(main())
