# STC-51 intake

Items for the requirements intake of the STC-51 package. The operator opened the intake on 2026-12-27. Nothing here is
built yet. Open questions are marked **OPEN**.

## Goal (operator, 2026-12-27)

*"The focus will be assorted improvements and bug fixes as found through ui testing."*

## Rulings so far

1. **All pack differences are fixed in STC-51 (operator, 2026-12-27: "2").** The lead asked: fix only what the
   operator sees in testing (1), fix all pack differences in STC-51, also the parts not seen (2), or move all of it
   to a later package (3). The operator picked 2. This agrees with STC-50 intake ruling 6 (operator, 2026-12-22):
   *"I don't like the way other packs were treated differently from core in stc-49. We need them to all act as
   indistinguishable from each other."* Item 1 below is the first visible part. The package build lists every place
   where the code treats a pack apart from core (screens, engine, print path) before it sets the scope.
   **Depth: level 1 for now (operator, 2026-12-27: "level 1 for now").** The lead offered three levels: (1) same
   list and same actions; (2) also one save store and one set of commands; (3) also one build screen and one print
   path. In STC-51 a pack character is in the one list and every action on that list works for it: load, delete,
   preview and the others. Levels 2 and 3 are not in STC-51; they are candidates for a later package. The list of
   places where the code treats a pack apart is still made at package build, so the later package starts from it.
2. **An import is judged on totals (operator, 2026-12-27).** *"We should focus on totals with our imports."* The
   case: the operator rebuilt a corrupted PCGen character from scratch and the per-level skill points never matched
   again (item 4). The lead's reading: where a PCGen file is uneven inside (too many points at one level, too few at
   another) and its total is right, Codex shows the total and raises no error and no leftover. The same rule for
   the check: the import check compares the totals a player reads (Armor Class, skill points left, saves, attack
   lines), for every operator sample. The operator confirmed this reading on 2026-12-27: *"your reading on ruling 2 is
   correct."*

## Items found in UI testing

The operator adds items here, or files a YouTrack card (project `CODEX`, type `Feature` or `Bug`) with the tag
`STC-51-intake`. One row per item: what the operator saw, where (screen, character, book), and what is expected.

| # | Screen | What was seen | What is expected | Card |
|---|---|---|---|---|
| 1 | Load character (`apps/desktop/src/characterHub/LoadCharacterScreen.tsx`) | Rule-pack characters are below a line, apart from the default characters and the imported character. They have their own Open button. They cannot be selected for load, delete, preview or the other actions. | *"That is wrong. There should be no difference."* A rule-pack character is one row like every other character: same list, same selection, same actions. | none yet |
| 2 | PCGen import, then the character in Codex | The operator imported "a couple" of characters and sees "obvious differences" from PCGen. First example (operator, 2026-12-27): the Skald 8 / Shifter 1 sample in `~/workspace/outbox/codex/samples/` has Armor Class 26 in PCGen and 29 in Codex. More values: the package reads them from the import (answers of 2026-12-27). | *"After the import they look the same in codex unless there is an obvious bug in the pcgen code."* | none yet |
| 3 | PCGen import log, then the feats of the character | The import log of the same sample lists 22 lines under "Lines kept as custom feats": 17 `TEMPLATESAPPLIED` lines (6 race bonus languages, the race, class and gear templates) and 5 `ABILITY` lines (the favored class "Skald", the gnome knowledge choice, the region, 2 traits). Under "Eqmods kept as text": 3 lines. Under "Custom parts not applied": 1 line (a charged Disguise Kit). | *"The languages are not custom feats, they are selected during character generation. Skald ability is not a custom feat. Traits are not custom feats. Most of these are stock, not custom."* A stock PCGen part lands as what it is: a language, a trait, a favored class, a racial choice. Only a part the operator made by hand is custom. | none yet |
| 4 | PCGen import, then the skills of the character | The same sample shows 5 unallocated skill points in Codex. PCGen shows 0. | 0, as in PCGen. | none yet |
| 5 | Character sheet, Biography | *"Languages do not display at all in biography on codex"* (operator, 2026-12-27, both samples). | The languages the character knows are listed in the biography. | none yet |
| 6 | Character sheet, Skills panel, Languages line | The languages are on one line and the line is too long to show in full. First sample: Common, Druidic, Giant, Gnome, Sylvan. | The whole list is readable (it wraps, or the field grows). | none yet |
| 7 | Character sheet, attack lines | A ranged weapon's attack line does not show its range bands. Seen on the second sample's cane sword pistol; the operator names the first sample's ranged weapon too. | *"The attack should show the range bands. This is true of all ranged weapons."* | none yet |
| 8 | Character sheet, attack lines, after a PCGen import | The second sample has several attacks by level. PCGen shows +20/+15/+10 for its named sword. Codex shows +20 only (operator, 2026-12-27). | *"We need to ensure that all the attack values are present."* Every attack of the full attack shows, with the same values as PCGen. | none yet |
| 9 | Character sheet, hit points, after a PCGen import | The second sample has 115 hit points in Codex, and a Fortitude save of +8. | 126 hit points and Fortitude +9, as in PCGen. | none yet |
| 10 | Gear and attack lines: the estoc | The second sample's named sword is an estoc. In PCGen the operator built it as a custom masterwork longsword with 2d4 damage, because PCGen did not let it work as an estoc: one-handed with the exotic proficiency feat, with Dexterity on the attack. The operator also granted an extra feat in PCGen to work around it. | *"Next one is a bug in pcgen. Maybe you can fix it."* In Codex the sword is a real estoc: with Exotic Weapon Proficiency (Estoc) it is wielded in one hand and takes the Dexterity bonus. No workaround feat is needed. | none yet |
| 11 | The whole app: speed after a character is loaded | *"Switching between tabs can take upwards of 10 seconds."* | *"I get it taking several seconds to load the character but there is no reason for that kind of sluggishness once the character is loaded."* A tab switch on a loaded character is fast: no new compute for a tab that only shows data already held. | none yet |
| 12 | Printed sheet, weapons | Page 1 holds the weapons. | *"Let's have that set to unarmed and what is equipped. Page 2 should be every other weapon in the inventory."* Page 1: the unarmed attack and each equipped weapon. Page 2: every other weapon the character holds. | none yet |
| 13 | Printed sheet, skills table | The skills table has a total at the bottom. | *"Skills doesn't need a total at the bottom of the table."* No total at the bottom. Each skill keeps its own total. | none yet |
| 14 | Printed sheet, languages | The languages print on page 1. | *"Move languages on the printed page to the Bio section."* On paper the languages are in the Bio section, not on page 1. | none yet |
| 15 | Printed sheet, attack boxes | A box with several attack values is too small. The melee box shows +11/+6/+1; the text wraps and goes outside the box. | *"You need more room in the boxes to support upwards of 3 figures."* The full set of values prints on one line inside its box. | none yet |
| 16 | Printed sheet, feats | On the second sample's printed page the descriptions of Combat Expertise and Slashing Grace are missing. | Each feat prints with its description. | none yet |

Item 1 note (lead): the split is in the code, not only on the screen. A pack character opens through its own path
(`onOpenPackCharacter` in `apps/desktop/src/characterHub/CharacterHubPage.tsx`, then the pack screen
`apps/desktop/src/packs/build/PackBuildScreen.tsx`). This is one visible part of the STC-49 pack handling (ruling 1).

Item 2 note (lead), looked up on 2026-12-27 on `develop` at `95a0a22eb43`:

- The import work was STC-47 (`docs/stc/stc-47-pcgen-import/`) and its rest went to STC-48, not STC-49.
- The repo's own check reports no open difference: `cat tests/fixtures/pcg_characters/difference-count.txt` -> 0,
  over the committed characters (`ls tests/fixtures/pcg_characters/*/*.pcg | awk 'END{print NR}'` -> 55).
- What that check does not cover: (a) any character not in that set, such as the operator's own; (b) the
  differences the check accepts as explained: `awk 'NR>1&&NF' scripts/oracle_harness/pcg_import_parity/explained.tsv | awk 'END{print NR}'`
  -> 52 and the same on `explained_desktop.tsv` -> 232. A difference the operator sees can be a new one or an
  accepted one. The package must find out which, per character.

Item 2, the Armor Class example (lead, 2026-12-27; the file stays out of the repo, STC-45 Q-5.3):

- **This character was never compared with PCGen's totals.** The check on the operator's file takes, of several
  `.pcg` files in that folder, the one that has a PCGen export beside it (`operator_pcg` in
  `crates/codex-ingest/tests/common/operator_samples.rs`). `ls ~/workspace/outbox/codex/samples/parity/*.txt` shows one
  export, and it is for the other sample. So the totals check ran on the other sample only. For this character the
  tests cover the import counts and the held list, not the numbers.
- **26 is right by hand count from the file** (`grep -a -E '^(STAT|EQUIPSET|EQUIPNAME)' <file>`): 10, +1 size (Gnome),
  +1 Dexterity (13), +2 deflection (Ring of Protection +2), +3 shield (light steel shield +2), +9 armour (Celestial
  Armor: chainmail 6 with +3). Sum 26.
- **Where the extra 3 comes from is a guess, not looked up:** the worn armour carries `Special Ability ~ +3 ~ Armor`
  on an item whose base already holds the +3 (counted twice gives exactly 3); or the helmet's
  `Bonus AC / Enhancement +2` stacks where it must not, plus 1 from another cause. The package finds it with the
  engine's own explanation rows.
- **Seen by the operator, 2026-12-27:** in Codex the gear list holds Celestial Armor and a separate line
  "Celestial Armor enhancement". *"Feels like an import bug to me."* This fits the first guess: the item's own +3
  and the `+3 ~ Armor` eqmod both count.
- **What the package needs first:** a PCGen export for every operator sample, so the totals check reads each of
  them, not one.

Item 3 note (lead, 2026-12-27; counts are of the log the operator pasted):

- The lines come from `crates/codex-ingest/src/pcg_import/map.rs` (`NoteKind::CustomFeat`, "Lines kept as custom
  feats"). The file has 17 `TEMPLATESAPPLIED` lines (`grep -a -c '^TEMPLATESAPPLIED' <file>`) and all 17 became custom
  feats. So the importer has no path at all for a template line; it is not a miss on a few names.
- By kind, what each line is in PCGen: templates that PCGen adds by itself as bookkeeping (`Creature with Class
  Levels`, `REACH_5`, `Gnome`, `Gear Gnome`, the claw and activation templates); bonus language picks
  (`Race Bonus Language ~ ...`); a favored class pick (`ABILITY:Favored Class ... KEY:Skald`); a racial pick
  (`Gnome Knowledge Selection`, applied to Knowledge (Engineering)); a region; two traits (`TYPE:Trait...`).
- The operator: *"this might all be related."* Possible link to item 2, not looked up: the worn armour is one of the
  three "kept as text" lines (`Enhancement Cost|13100`), so its eqmods take an unusual path.
- **Languages (operator, 2026-12-27, on both samples):** *"I believe we decided to list languages in the biography.
  They are instead added as custom feats."* The decision exists: STC-45 intake item on the second sample's import,
  *"languages to the character's languages. None of them is a custom record"*
  (`grep -n 'languages\*\* to the character' docs/stc/stc-45-abilities-feedback/intake.md`). The importer does it for
  the file's `LANGUAGE:` line (`"LANGUAGE"` -> `bio.languages` in `crates/codex-ingest/src/pcg_import/map.rs`).
  What lands as custom feats is another line: `TEMPLATESAPPLIED:[NAME:Race Bonus Language ~ <name>]`.
- **Those template lines are not the languages the character knows.** The first sample's `LANGUAGE:` line holds
  Common, Druidic, Giant, Gnome, Sylvan. Its six `Race Bonus Language ~` templates are Draconic, Dwarven, Elven,
  Giant, Goblin, Orc: the race's offer list, of which the character knows one. So the fix is not "move them to the
  languages": that would add five languages the character does not know. The fix: such a line makes no record at
  all, and the languages come from the `LANGUAGE:` line only. Whether the app shows those five today: item 5.
- Not looked up: whether a line kept as a custom feat changes a number (a trait bonus that is lost, a language that
  is missing from the language list) or only shows in the wrong place.

Item 4 note (lead, 2026-12-27):

- The file's per-level lines hold `SKILLSREMAINING` values of -5 (Skald 4), 1 (Skald 7) and 4 (Skald 8); the others
  are 0. The sum is 0; the positive values alone sum to 5
  (`grep -a '^CLASSABILITIESLEVEL' <file>`, then add the `SKILLSREMAINING:` fields). PCGen let the operator overspend
  at one level and underspend at two.
- The total is even: 45 points gained (the `SKILLSGAINED:` fields added) and 45 ranks bought
  (`grep -a '^SKILL:' <file> | grep -a -o 'RANKS:[0-9.]*' | awk -F: '{s+=$2} END{print s}'`).
- The operator, 2026-12-27: the PCGen character was rebuilt from scratch after a corrupted file, and the levels
  never matched again. Ruling 2 follows from it.
- **The second sample (Swashbuckler 10 / Gunslinger 1) also shows leftover skill points in Codex (operator,
  2026-12-27).** The same commands on its file: 66 gained, 66 ranks bought, `SKILLSREMAINING` 1 (Swashbuckler 1) and
  -1 (Swashbuckler 10), sum 0, positive values alone 1. So PCGen's total is 0 here too. One more field differs from
  the first sample: its Gunslinger class line holds `SKILLPOOL:5` (`grep -a '^CLASS:' <file>`); both class lines of
  the first sample hold `SKILLPOOL:0`. The number Codex shows tells the cause apart: 1 fits the positive-only
  guess, 5 fits the `SKILLPOOL` field, 6 fits both. The number: read by the package (answers of 2026-12-27).
  The operator, 2026-12-27: PCGen shows 0 remaining for this sample; *"He has a -1 and +1 in his history probably
  causing some problems with the import."* That is the same cause as the first sample. The number Codex shows is
  still not given, so the `SKILLPOOL:5` cause is not ruled out. The package reads the number from the import itself.
- A guess, not looked up: Codex counts only the positive values, or counts the points per level and drops the
  overspent level. Either gives exactly 5.

Item 5 note (lead, 2026-12-27; this answers Q8 in part):

- By the code, the languages are saved with the biography data (`CharacterBioDto.languages`, file `bio.json`) and
  shown in another place: the **Languages** line of the Skills panel (`spokenLanguages` and the field with
  `aria-label="Languages"` in `apps/desktop/src/characterHub/CharacterSheet.tsx`). The Biography screen has no
  languages field (`grep -rn -i 'languages' apps/desktop/src --include='*.tsx' | grep -v -E 'test|fixture|packs/'`
  names only `CharacterSheet.tsx`). That placement is STC-40 (`docs/stc/stc-40-pf-sheet-design/decisions.md`,
  the amendment that puts `languages` on page 1).
- So two things can be true and are not told apart yet: (a) the import's languages are on the Skills panel line and
  the operator looked in the Biography, which shows none by design; (b) they are on neither. **Answered
  (operator, 2026-12-27): (a).** The Skills panel shows Common, Druidic, Giant, Gnome, Sylvan for the first sample,
  the same five as its `LANGUAGE:` line. The import of languages is right. The line is too long: item 6.
- **Ruled (operator, 2026-12-27): "skills panel and biography."** The languages show in both places, from the one
  saved list (`CharacterBioDto.languages`). A change in one place shows in the other.

Item 6 note (lead): the line also carries the text "+N bonus language slot (not yet selectable)" when the
Intelligence modifier is positive (`spokenLanguages` in `apps/desktop/src/characterHub/CharacterSheet.tsx`). The first
sample has Intelligence 12, so that text is on its line and adds to the length. An imported character has its
languages picked already; whether that text belongs on its line is for the package to settle.

Item 7 and 8 notes (lead, 2026-12-27):

- PCGen's export of the second sample agrees with the operator: `grep -a -A4 'WEAPON.0.NAME' ~/workspace/outbox/codex/samples/parity/<sample>.txt`
  gives the named sword with `TOTALHIT=+20/+15/+10`, and its pepperbox rifle with `+18/+13/+8`.
- The export holds five fields per weapon (name, total hit, damage, crit, multiplier) and no range increment:
  `grep -a -E '^WEAPON\.[0-9]+\.' <the same file> | sed 's/^WEAPON\.[0-9]*\.//; s/=.*//' | sort | uniq -c` lists
  CRIT, DAMAGE, MULT, NAME, TOTALHIT. The only lines with "range" in them are the ranged attack total and its
  misc part (`grep -a -n -i 'RANGE' <the same file>` -> 2 lines, `ATTACK.RANGED.*`). So the totals check of ruling 2 cannot see a range today. Item 7
  needs the range in the export too, or a check against the weapon's record.
- The first sample's file holds a light crossbow as its ranged weapon (`grep -a -i -E '^EQUIPNAME:.*(Rifle|Crossbow)' <file>`);
  no rifle is in it. The pepperbox rifle is in the second sample.
- "Range bands" as the lead reads it: the range increment and the attack penalty per band (in Pathfinder, -2 for
  each full increment past the first, up to the weapon's maximum).
- **Ruled (operator, 2026-12-27): each band with its own value.** The attack line of a ranged weapon lists each
  range band with the attack value at that band, for example 20 ft. +18, 40 ft. +16, 60 ft. +14. Not ruled, for the
  package: how a weapon with several attacks by level shows its bands (the lead's default: the bands carry the
  first attack's value, and the full attack shows once beside them), and how many bands fit on the line.
- **Item 8, the first number matches.** Codex shows +20 and PCGen's first value is +20. So the attack total is
  right and the later attacks (+15, +10) are not shown. The same check is owed for the other weapons of both
  samples.

Item 9 note (lead, 2026-12-27):

- PCGen's export agrees with the operator: `grep -a -n -E '^(HP|STAT\.2\.)' ~/workspace/outbox/codex/samples/parity/<sample>.txt`
  gives `HP=126` and Constitution 18 (modifier +4).
- By hand count from the file: the hit point rolls of the 11 levels sum to 82
  (`grep -a '^CLASSABILITIESLEVEL' <file> | grep -a -o 'HITPOINTS:[0-9]*' | awk -F: '{s+=$2} END{print s}'`).
  82 + 11 levels x 4 = 126. 82 + 11 x 3 = 115. So Codex has every roll and a Constitution modifier of +3: a
  Constitution of 16 where PCGen has 18.
- **Fortitude +8 against +9 (operator, 2026-12-27) is the same missing Constitution.** One point of Constitution
  modifier is one point of Fortitude. The old accepted list holds this row too (`save.fortitude 9 8 fixable`). One
  fix clears the hit points and the save; the check for both is in the package.
- **Where the 2 points of Constitution go is a guess, not looked up.** The file's own line is `STAT:CON|SCORE:14`.
  It also holds `ABILITY:GM Awards ... KEY:+1 CON Score Bonus|APPLIEDTO:,`: a stock PCGen award, and the comma in
  `APPLIEDTO:,` reads as taken twice, which is +2. If the import keeps that line as text (item 3), the 2 points are
  lost. This would be the first proof that a line "kept as a custom feat" changes a number.
- The same sample holds three more awards of that kind (`grep -a '^ABILITY:GM Awards' <file>`): a bonus feat, three
  skill ranks (Diplomacy, Bluff, Knowledge (Planes)) and three languages. Each can move a total the same way.
- **The check knew, and passed.** This sample has a PCGen export, so the totals check reads it. Its list of
  accepted rows for the operator's sample, kept beside the sample (outside the repo), holds the row
  `hp 126 115 fixable` and `stat.CON 18 16 fixable`, with the reason "a worn item's enhancement the desktop does
  not apply" (`grep -n -E 'hp|stat.CON' ~/workspace/outbox/codex/samples/parity/explained_desktop.tsv`). That reason
  differs from the lead's guess above (the GM award); the package settles which is true.
- **That list holds 20 rows marked `fixable` for this one sample**
  (`awk -F'\t' '$5=="fixable"' ~/workspace/outbox/codex/samples/parity/explained_desktop.tsv | awk 'END{print NR}'`),
  of 28 rows; the import-side list holds 2 of 12. Among them: Armor Class 24 against 19, Fortitude 9 against 8,
  the pepperbox rifle's attack 18 against 13, Diplomacy 21 against 10, and 14 more skills. The file's date is
  2026-11-19 (`ls -la --time-style=long-iso` on that folder), before STC-47 and STC-48, so some rows may be fixed
  since; the package re-runs
  the check first. `fixable` means "a known wrong value in Codex"; a row with that mark passes the check.
- **What follows for ruling 2:** a difference marked `fixable` is an open bug, not an explained one. The package's
  totals check must fail on it, or count it as open work on the board. The accepted rows of the committed
  characters carry no such mark: all 52 and all 232 read `ruled`
  (`awk -F'\t' 'NR>1&&NF{n[$5]++} END{for(k in n) print n[k], k}' scripts/oracle_harness/pcg_import_parity/explained_desktop.tsv`,
  and the same on `explained.tsv`). So the open-bug rows are in the operator's own samples, which is where the
  operator tests.

Item 10 note (lead, 2026-12-27):

- The file: `grep -a '^EQUIPNAME:Mourn' <file>` shows `BASEITEM:Longsword (Base)`, damage set to 2d4 by hand, and the
  note "(Estoc), (Masterwork Longsword) (18-20 x2 critical)". The feats: `Exotic Weapon Proficiency|APPLIEDTO:Estoc`,
  `Slashing Grace|APPLIEDTO:Longsword`, and the award `GM Awards ... +1 Bonus Feat`
  (`grep -a -i -E '^ABILITY:.*(Exotic|Slashing Grace|Bonus Feat)' <file>`).
- **Codex holds the real estoc:** `data/corpus/melee_tactics_toolbox/equipment/estoc.json`: 2d4, critical range 3
  (18 to 20), two-handed, type `Finesseable.OneHanded.TwoHanded`, and the rule as a raw chain: wield category one
  step lower when the character has the estoc's exotic use (`raw_bonus_chains`, `PREVARGTEQ:EstocExoticUse,1`). Its
  text: "Wieldable one-handed with Exotic Weapon Proficiency (Estoc), can be used with Weapon Finesse if also have
  Exotic Weapon Proficiency (Estoc)".
- **Not looked up:** whether the engine applies that chain today (one hand with the feat; Dexterity on the attack),
  or only stores it. That is the work of this item.
- The pinned PCGen data holds the estoc too
  (`grep -rn -a '^Estoc' "$PCGEN_REPO_DIR/data/pathfinder/paizo/player_companion/melee_tactics_toolbox/"`), and the
  operator's file loads that book (`CAMPAIGN:Melee Tactics Toolbox`). So the fault the operator met is in how PCGen
  6.08 handles it, not a missing record. PCGen itself is not ours to change; the fix is in Codex.
- **Ruled (operator, 2026-12-27):** *"I will swap it by hand. We just need to make sure that the estoc gives the
  bonuses of a one-handed finesse weapon because of the exotic weapon specialization. I can handle the rest."* The
  import stays true to the file. The scope of this item is the engine only: an Estoc on a character with the feat
  counts as a one-handed weapon that takes Weapon Finesse, on the attack line the player reads. The swap, the
  name and the workaround feat are the operator's, by hand. The feat in the file and in the estoc's record is
  Exotic Weapon Proficiency (Estoc); the lead reads "specialization" as that feat.
- **The feat asks which weapon (operator, 2026-12-27):** *"The exotic weapon specialization should force you to
  choose which weapon. When the logic is fixed, [the second sample] can choose Estoc."* So the item has three parts: (a) taking
  the feat in Codex makes the player pick one exotic weapon; (b) Estoc is one of the picks; (c) the estoc's
  one-handed finesse rule reads that pick. The engine has a pick for this feat already
  (`choice:exotic_weapon_proficiency_target` in `src/rules_core/feat_effects.rs`). Not looked up: whether the
  screen forces the pick, whether Estoc is in the list, and whether the import carries the file's
  `APPLIEDTO:Estoc` into that pick.
  **Ruled (operator, 2026-12-27):** *"The screen should force you to select from the list. If it's in there
  already, that's fine."*
- **The chain the operator expects (2026-12-27):** *"I believe it is the exotic specialization that gives the one
  hand. And once it's one handed you can apply the slashing grace feat to it."* Step one agrees with the estoc's
  record (one hand with Exotic Weapon Proficiency (Estoc)).
- **Step two meets a rule text.** Slashing Grace, as the operator's own file prints it: "Choose one kind
  of slashing weapon ... you can treat it as a one-handed piercing melee weapon ... and you can add your Dexterity
  modifier instead of your Strength modifier to that weapon's damage" (`grep -a 'KEY:Slashing Grace' <file>`). The
  estoc's record is a piercing weapon (`TYPE:...Piercing` in `data/corpus/melee_tactics_toolbox/equipment/estoc.json`).
  By the text, an estoc is not a pick for Slashing Grace. By the text it also does not need the feat for the
  swashbuckler's abilities: in one hand it is already a one-handed piercing weapon. What the feat would add is
  Dexterity on damage.
- **Ruled (operator, 2026-12-27):** *"Slashing Grace should take the estoc IF you have exotic weapon
  specialization on it."* The lead offered: by the book (no), a table rule, or by the book with the damage set by
  hand. The operator's rule stands as a Codex rule: the pick list of Slashing Grace holds Estoc for a character
  with Exotic Weapon Proficiency (Estoc), and for no other character. With that pick and the estoc in one hand,
  Dexterity goes on the estoc's damage in place of Strength. This departs from the feat's printed text (the estoc
  is piercing), so the package records it as a named Codex rule with this ruling as its source, and the totals
  check holds it as a `codex-rule` row, not as a difference.
- So item 10 in full: (a) the feat Exotic Weapon Proficiency forces a weapon pick from the list, and Estoc is in
  it; (b) with that pick the estoc is a one-handed weapon that takes finesse; (c) with that pick Slashing Grace may
  pick the estoc, and then puts Dexterity on its damage. Each part moves the attack line the player reads.

Item 11 note (lead, 2026-12-27; nothing measured yet):

- The operator calls this the last item of the intake.
- Cards that name the same slowness: CODEX-150 (a gear move takes 4 to 20 s; the sheet reloads after each write and
  the move runs on the main thread), CODEX-412 (1,371 fact-granted rules are read for every character) and
  CODEX-411 (build the held set once per compute). All three join this item.
- A likely cause, not measured: each tab asks the engine for the whole sheet again, and the compute got slower as
  the book count grew in STC-50 (51 books to 179: `ls data/corpus | wc -l` at each head).
- The package's first step is a measure, not a fix: the time of each tab switch on both operator samples and on a
  default character, on the build the operator tests, with the time split between the engine and the screen. The
  target: under 1 second (answer 3 of 2026-12-27).

Items 12 to 14 notes (lead, 2026-12-27; the operator added these three after item 11, as "one more tweak"):

- All three are in the print code under `apps/desktop/src-tauri/src/print/` (the skills table:
  `apps/desktop/src-tauri/src/print/blocks/skills.rs`). Not looked up: which line of the skills table the operator
  means by "a total at the bottom"; the package shows the printed page and names the line before it removes it.
- Item 12 joins items 7 and 8: the weapon lines on both pages carry every attack of a full attack and, for a
  ranged weapon, the range bands. "Equipped" as the lead reads it: in a hand slot, or a natural attack. A weapon
  in a pack or on the mule is "other" and goes to page 2.
- Item 15 (operator, 2026-12-27, after item 14): the case is the second sample's melee box, +11/+6/+1, the same
  values as PCGen's export (`ATTACK.MELEE.TOTAL`). The lead's reading of the size: a base attack of +16 or more gives
  four values (for example +20/+15/+10/+5), so each box that holds an attack set is sized for four values of two
  digits, and the check prints such a character. This holds for the melee and ranged boxes, the combat manoeuvre
  box if it lists a set, and every weapon line of items 8 and 12.
- Item 16 (operator, 2026-12-27, after item 15): Codex holds a description for both feats
  (`data/corpus/core_rulebook/feat/combat_expertise.json` and `data/corpus/advanced_class_guide/feat/slashing_grace.json`,
  field `data.description`), and the operator's file carries one for each too (`DESC:` on the `ABILITY:FEAT` lines). So
  the text exists and the print drops it. The file holds 8 feats (`grep -a -c '^ABILITY:FEAT' <file>`); the other
  six print their text, as the lead reads the report. Guesses, not looked up: Combat Expertise has two records in
  that book (`find data/corpus/core_rulebook/feat -name 'combat_expertise*'`), and Slashing Grace carries a pick
  ("Longsword"); a lookup by name that meets two records, or a name with its pick added, can miss. The package
  finds the cause and then checks every feat of both samples, not these two only.
- Item 14 changes the STC-40 placement on paper (`docs/stc/stc-40-pf-sheet-design/decisions.md`, the amendment that
  puts `languages` on page 1). It does not change item 5: on the screen the languages show in the Skills panel and
  in the Biography. On paper: the Bio section only.

## Open questions

None. The intake list is complete (operator, 2026-12-27: item 11 was named the last item; items 12 to 16 came
after, as tweaks to the print).

## Answers of 2026-12-27 (operator: "yes to all", to the lead's four picks)

3. **A tab switch on a loaded character takes under 1 second on the operator's machine.** The measure is in the
   package's check, so it cannot slip back (item 11).
4. **The operator tests the newest alpha from `develop`** (`gh release list --limit 1`). Each fix is checked on the
   alpha that holds it.
5. **Waiting cards that join STC-51: those a user sees.** CODEX-424 (labels show bare codes), CODEX-143 (gauntlet
   weight), CODEX-135 (pack sheet marks). CODEX-150, CODEX-411 and CODEX-412 are in through item 11. The other
   waiting cards (converter, tools, test time) stay out.
6. **No graph refresh at the end of this package.**

Closed by the lead, not by the operator: the two questions that asked for more numbers (what else differs on the
first sample; the leftover skill points Codex shows for the second sample). The package reads both from the import
itself, in its first step: the totals check on every operator sample (ruling 2).

## Cards already waiting for a next package

Looked up on 2026-12-27. The package build reads the tags again; this list is not the source.

| Card | What | Tag |
|---|---|---|
| CODEX-424 | Equipment, spell and feat screen labels show bare codes | `STC-50-todo` |
| CODEX-150 | A gear move on a fresh app takes 4 to 20 s; the move runs on the main thread | `next-package-intake` |
| CODEX-143 | A spiked gauntlet worn with medium or heavy armour counts 1 lb in the load, not 0 lb | none |
| CODEX-135 | Pack sheet form: marks drawn where the form has no field | `next-package-intake` |
| CODEX-193 | 22 frozen-book class features are `.MOD` rescues of their own book's Internal rows | `next-package-intake` |
| CODEX-101 | Monster, kit and racial-hit-dice classes past the first three | `next-package-intake` |
| CODEX-178 | The Python script tests run in no gate | `STC-49-intake`, `todd-review` |

The other open STC-50 todo cards (converter, import speed, test time, tools): YouTrack query
`project: CODEX tag: STC-50-todo #Unresolved`. The cards marked `todd-review` wait for the operator's read
(`project: CODEX tag: todd-review #Unresolved`).

## Not done at intake

- The tag `STC-51-intake` does not exist yet (`project: CODEX tag: STC-51-intake` returns "isn't used"). The lead
  makes it and shares it with `todd` when the operator files the first card, or at package build.
- The package folder `docs/stc/stc-51-<description>/` and the branch `tranche-51` are made at package build.
