# E0.1 scout (read-only)
SHA read: 3bdb823931fd204b0c7d9a82555ac66969533dd6 (origin/tranche-47; b7de7a56a5 is an ancestor). origin/stc47/e0.1 does not exist yet (no earlier attempt).
Kanban: C0 complete; E0.1 todo, Depends C0 -> clear.

## Still holds
- RED: scripts/oracle_harness/monster_class_census.py and scripts/tests/test_monster_class_census.py absent at the SHA (ls-tree = 0 entries) -> `test -f ...` exits 1.
- scripts/oracle_harness/ exists; PCGEN_CORPUS_ROOT convention: make_build_characters.py:560 `default=os.environ.get("PCGEN_CORPUS_ROOT")`, errors with the fetch-pcgen-oracle.sh hint (line 563), checks `<root>/pathfinder`. Copy that.
- scripts/test_inventory.py and docs/testing/test-inventory.tsv exist; columns: path kind purpose verdict evidence tier run_cost renamed_from (tab). scripts/tests/ has 93 files.
- Scout count command, run on the pinned oracle: `310 54` (distinct class names / monster-typed) - agrees with the card.
- first-three present in pathfinder/: Guardian Naga (4 CLASS lines) and Spirit Naga (4) in paizo/roleplaying_game/bestiary/b1_classes_race.lst; Sorcerer/Cleric (Arcane) (2 lines, VISIBLE:NO) in paizo/roleplaying_game/core_essentials/ce_classes_race.lst.

## What moved / facts the card does not state (commands: awk/find over $PCGEN_CORPUS_ROOT/pathfinder, *.lst)
- A class is defined across SEVERAL `CLASS:<name>` lines (HD, PRERACE, STARTSKILLPTS, ...); TYPE:Monster and VISIBLE:NO may sit on any one, so the census must union per name (the card's awk does for TYPE).
- Kit `CLASS:<name>\tLEVEL:n` lines: 20 distinct names (awk: `\tLEVEL:` on a ^CLASS: line). These are INCLUDED in the 310, so 310 mixes definitions and kit grants; the TSV must keep `kit-granted` as a separate flag and say so in the predicate.
- MONSTERCLASS: 92 files, 2107 lines in pathfinder/ (grep -rlE / -rhE MONSTERCLASS | wc -l). Race lines carry it as a `MONSTERCLASS:<class>:<n>` token; "racial-hit-dice" = race line (`^RACE:` ) carrying it. The raw 2107 includes non-RACE lines (e.g. templates/.MOD); the build must restrict to ^RACE: lines and say how many dropped.
- Publisher folders under pathfinder/: 14 (4_winds..tripod_machine, incl. pcgen, paizo, dreamscarred_press, homebrew). Files with ^CLASS: by folder: paizo 99, dreamscarred_press 11, super_genius 5, ascension 2, everyman 2, alluria 1, storm_bunny 1. MONSTERCLASS files: paizo 79, dsp 5, alluria 2, others 1 each.
- 2939 .lst files under pathfinder/.
- Not-card: "pathfinder/" holds other publishers' data; "first-party folder" is not named in the card. See Q1.

## File list (matches card)
scripts/oracle_harness/monster_class_census.py (new), scripts/tests/test_monster_class_census.py (new), docs/stc/stc-47-pcgen-import/artifacts/epic_0/monster-kit-classes.tsv (new; dir absent today), docs/testing/test-inventory.tsv + rendered test-inventory.md. Run files_you_own.py for the symbols before first write. No cargo, no tokens, lane inst-a.

## RED command
`cd <lane tree> && test -f scripts/oracle_harness/monster_class_census.py` -> exit 1, no output (matches the lead's RED).

## Open questions (D-14 default)
Q1 "first-party folder" denominator: default = the `paizo` publisher folder only (decisions.md section 28 item 3 calls Paizo-origin PF1e books the first-party ones; no other folder named). State it in the receipt predicate.
Q2 Name keying: class and race names share one namespace in "one row per distinct class or race name"; default = key (kind, name) so a class and a race with the same name get two rows, `either` counted per distinct name. Document it.
Q3 Which test text can name Monster/Naga: "Pathfinder, Starfinder, PCGen may be named"; Naga/Monster are rule words not game names - fine; fault test uses a planted synthetic line, no book text. Guard run at audit.
Q4 `--check` with oracle absent: default = exit 2 with the fetch hint (not a pass).
Q5 Independent awk second count goes in the receipt only (card says so), not in the script.

Claims moved: 0 of the card's stated facts (310/54 reproduced); 3 gaps added (multi-line class defs, kit lines inside the 310, MONSTERCLASS 2107 lines not all RACE lines).
