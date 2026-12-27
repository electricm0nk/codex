# Scout record: the import mapping

Cycle 0 of STC-51, 2026-12-27. Read-only pass: no build, no test and no app was run. Each claim has a status
(proven, likely, guess) and its evidence. The operator's samples are outside the repo
(`$HOME/workspace/outbox/codex/samples`): "the first sample (Skald 8 / Shifter 1)" and "the second sample
(Swashbuckler 10 / Gunslinger 1)". `map.rs` is `crates/codex-ingest/src/pcg_import/map.rs`. PCGen data files are named
by file name; they are under `$PCGEN_CORPUS_ROOT` (`scripts/pcgen-oracle-pin.env`).
Scope source: `docs/stc/stc-51-intake.md` (items 3, 4, 9, 10).

## Findings: item 3 (lines kept as custom feats)

1. **Proven.** Every TEMPLATESAPPLIED and TEMPLATE line becomes a custom feat by rule; no branch checks whether the
   template is known. Evidence: `map.rs:116-117`, `:1048`; no arm for it in `read` (`map.rs:720-780`).
2. **Proven.** The two samples hold 23 template lines (17 and 6). Each is one of three kinds:
   (a) the package holds a record and something the engine already holds grants it (the gear gnome subtype, the
   shifter claw and bonus-language features, the skald's masterpiece activation at level 1, the race's own templates,
   the human bonus language, the human ethnicity);
   (b) the package holds a record but no granter (`REACH_5`, two activation templates, and a regional affinity whose
   only effect in PCGen is the region's language offer list);
   (c) the package holds no record: `Creature with Class Levels` (PCGen bookkeeping) and every
   `Race Bonus Language ~ <lang>` or `~ All` (the race's offer list).
   None of the 23 carries a number Codex loses. The right landing for each is no record.
   Evidence: `cd $HOME/workspace/outbox/codex/samples; grep -a -h '^TEMPLATESAPPLIED' *.pcg | awk 'END{print NR}'` -> 23;
   a scan of `data/sheet_rules/*/template/*.json` for label, id and granter; the pinned PCGen files
   `iswg_templates.lst:47`, `iswg_abilities.lst:46`, `ce_templates.lst:1053`.
3. **Proven.** Traits land as custom feats because the key form does not match. Current PCGen data keys a trait
   `Trait ~ <name>`; the importer strips only the older suffix ` ~ Trait`, so the lookup misses. All four traits of the
   two samples have engine records. Numbers lost: +1 trait bonus on the picked skill (Diplomacy), +1 on Knowledge
   (geography) and (nature) with one as a class skill, and two situational +1s.
   Evidence: `map.rs:1251`, `:2503`; `grep -a '^ABILITY:Traits' *.pcg` in the samples folder;
   `data/sheet_rules/advanced_players_guide/trait/trait_charming.json`, `trait_world_traveler.json`;
   `src/rules_core/trait_effects.rs:308`, `:1610`. The committed fixtures hold no trait line:
   `find tests/fixtures/pcg_characters -name '*.pcg' | xargs cat | awk -F'|' '/^ABILITY:/{print $1}' | sort | uniq -c`.
4. **Likely.** The second sample's four `GM Awards` lines fall through to custom feats. Three carry numbers: the
   Constitution award taken twice (+2), `+1 Skill Rank` on three skills (three ranks that are not bought), and
   `+1 Bonus Feat` (one feat slot). `Add Language` loses nothing: its three languages are on the LANGUAGE line. The
   export bears it out: Bluff 16 against 15, Knowledge (planes) 2 against 1, Constitution 18 against 16.
   Evidence: `grep -a '^ABILITY:GM Awards' <second sample>`; the pinned PCGen file `cr_abilities.lst:437`, `:438`,
   `:446`, `:482`; outbox `explained_desktop.tsv` rows for `skill.bluff`, `skill.knowledgeplanes`, `stat.CON`. Codex
   grant targets exist: `apps/desktop/src/characterHub/customModel.ts:174-182`;
   `apps/desktop/src-tauri/src/character_custom.rs:307-309`.
5. **Likely.** Codex's Constitution 16 on the second sample is the file's 14 plus the worn ioun stone's +2; PCGen's 18
   adds the award. The old accepted row's reason is wrong. Not run.
   Evidence: `grep -a -E '^STAT:CON|^RACE' <second sample>`; `grep -a '^EQUIPNAME:Pink Rhomboid' <second sample>`.
6. **Proven.** The `ABILITY:Favored Class|...|KEY:<class>` line is never read as the favored class: the reader acts
   only on the value `Favored Class Bonus`. The favored-class choice is saved only when the file has a race-alternate
   bonus. First sample: no alternate, so Skald is never saved. Second sample: the alternate saves Swashbuckler, so its
   custom feat is only a redundant line. The budget already subtracts the bonuses the import took as custom grants.
   Evidence: `map.rs:1124`, `:1185-1190`; `src/rules_core/ability_budget.rs:1553`, `:1613-1616`;
   `data/sheet_rules/advanced_class_guide/race_trait/human_favored_class_bonus_panache.json`.
7. **Proven.** Other second-sample lines that become custom feats are placeholders or internal lines with no number:
   `Human Ethnicity ~ None`, `Racial Subtype ~ None`, `Region ~ None`, `Add Swashbuckler Feat` (its bonus feats are
   their own lines and land as feats). The first sample's region: PCGen flags the record as product identity, so the
   package holds it only under a neutral name and the importer cannot match it by name; it has no number, and its
   fitting landing is the biography's Region line (`map.rs:114`). The gnome knowledge choice is in neither Codex's data
   nor the pinned PCGen data, so it stays a custom record.
   Evidence: `data/sheet_rules/core_rulebook/race_trait/human_ethnicity_none.json`, `region_none.json`;
   `data/sheet_rules/advanced_race_guide/race_trait/racial_subtype_none.json`;
   `data/sheet_rules/advanced_class_guide/class_feature/add_swashbuckler_feat.json`;
   `grep -rln -a 'Gnome Knowledge Selection\|Gnome Racial Knowledge' $PCGEN_CORPUS_ROOT` -> nothing;
   `grep -rl -i 'gnome_knowledge\|gnome knowledge' data/sheet_rules` -> nothing.
8. **Likely.** The code paths account for the operator's count of 5 ABILITY custom feats on the first sample: of its
   17 ABILITY lines, one is derived, 5 are feats, one is the favored-class rank line, 5 are pool picks, and 5 (favored
   class, gnome knowledge choice, region, 2 traits) are custom feats.
   Evidence: `grep -a -c '^ABILITY' <first sample>` -> 17; `map.rs:1256`, `:1263-1264`, `:819-937`.
9. **Likely.** An eqmod with no custom-build option is a property line plus a "kept as text" note. First-sample
   candidates: the armour's `Enhancement Cost|13100`, the helmet's two eqmods, the potion's spell effect, the clockwork
   parts' weight add. Which 3 the log names was not run. "Custom parts not applied" comes from the desktop: it refuses
   the Disguise Kit's charged-item eqmod when it builds the custom quote.
   Evidence: `map.rs:1535-1583`; `apps/desktop/src-tauri/src/character_hub.rs:9576`, `:9811`;
   `grep -a '^EQUIPNAME' <first sample> | grep -a EQMOD`.
10. **Proven.** No committed test covers any line kind here except an unknown template (`TEMPLATE:Half-Shade`) that a
    test requires to stay a custom feat. The 55 committed characters hold no template, trait, GM award or
    favored-class line. The fixes need inline-text tests.
    Evidence: `find tests/fixtures/pcg_characters -name '*.pcg' | xargs cat | grep -a -c -E '^TEMPLATESAPPLIED|^ABILITY:Traits|^ABILITY:GM'` -> 0;
    `crates/codex-ingest/tests/pcg_import_notes.rs:104-123`; `crates/codex-ingest/src/pcg_import/fixtures_tests.rs:498-510`
    (the doc `docs/architecture/pcg-import.md` must print every mapping row word for word).

## Findings: item 4 (skill points left)

11. **Proven.** Nothing in Codex reads SKILLSREMAINING, SKILLSGAINED or the class line's SKILLPOOL. The importer sums
    each SKILL line's bought ranks; for each favored-class skill rank it adds one rank and one skill-point grant. The
    sheet computes its own budget: per held level max(1, class ranks + saved Int modifier + 1 if Human), plus custom
    skill-point grants, plus the engine's favored-class rank row; spent is the sum of allocation ranks. The panel
    shows "N unallocated" only when the difference is above 0. So neither intake guess can be the cause.
    Evidence: `grep -rn 'SKILLSREMAINING\|SKILLSGAINED\|SKILLPOOL' --include=*.rs --include=*.ts --include=*.tsx --include=*.py .`
    (no reader in the importer or the sheet); `map.rs:124`, `:1403-1431`, `:1914-1949`;
    `apps/desktop/src/characterHub/CharacterSheet.tsx:486-489`, `:518-524`; `skillsModel.ts:235-277`;
    `customModel.ts:333-343`; `characterProgression.ts:412-417`.
12. **Guess.** Fed each sample's own data, the formula gives 0 left on both. First sample: 9 levels x (4 + 1) = 45,
    plus 8 favored grants = 53; spent 45 + 8 = 53. Second sample: 11 levels x 6 = 66, plus 1 = 67; spent 67. So the
    operator's 5 comes from an input this reading did not see. Unordered guesses: a rank line the save or load drops
    or merges (specialty Craft, Perform, Profession); a favored rank capped while its grant stays; another Int
    modifier. The arithmetic was done by hand, not run.
    Evidence: `grep -a '^SKILL:' <file> | awk -F'|' '{n=split($0,p,"RANKS:"); for(i=2;i<=n;i++){split(p[i],b,"|"); s+=b[1]+0}} END{print s}'`
    -> 45 and 66; class ranks per level read from the four class records under `data/sheet_rules`;
    `grep -a '^STAT:INT' *.pcg` -> 12 both.

## Findings: item 10 (the import of the exotic pick)

13. **Proven.** `Exotic Weapon Proficiency|APPLIEDTO:Estoc` becomes the feat plus the choice
    `choice:exotic_weapon_proficiency_target` = `weapon:Estoc`; `Slashing Grace|APPLIEDTO:Longsword` becomes its
    choice the same way. Not checked: whether `weapon:Estoc` matches the named item the file holds (base Longsword).
    Evidence: `map.rs:1236-1239`, `:1376-1382`; `src/rules_core/feat_effects.rs:1704-1709`, `:704`, `:1676-1677`, `:1088-1094`.

## Intake corrections

1. Item 4 note: both guesses are ruled out by the code (nothing reads the per-level fields or SKILLPOOL). The
   leftover the operator sees has another cause, still to be measured.
2. Item 3 note: "no path at all for a template line" is right, but the fix is not a list of names: 14 of the 16
   distinct template names have a package record, most granted by something the engine holds. The other two are PCGen
   bookkeeping.
3. Item 3 note: the traits are not custom because they are unknown; all four have engine records. The key form misses.
4. Item 3 note lists the gnome knowledge choice as stock; the pinned PCGen data does not hold it, and neither does
   Codex's. A custom record is right until a book that holds it is in the data.
5. Item 9 note: the old accepted reason for the Constitution row has it backwards (the stone is applied; the award
   is lost). Likely, not run.
6. Item 3, second sample: its favored class is already saved through the race-alternate path; only the first sample
   lacks one.

## Unknowns

- The cause of the first sample's 5 unallocated points, and the second sample's number. The package's first measured
  run must print the saved allocations, the custom grants and available/spent from a real import.
- Which 3 eqmods the operator's log lists as kept as text.
- Whether Codex's Constitution 16 is the stone's +2 (inferred, not traced on an explanation row).
- Whether the pool-pick step maps the second sample's gunslinger and favored-class-alternate lines as the code
  suggests. Its full "kept as custom feats" list was not given.
- Whether the second sample's feat count is over budget today without the award's slot (8 feat lines against 7), and
  what the Feats tab shows for it.
- How the app saves a converted trait record's skill pick, against a table trait's choice id. The trait work must
  read it before writing the importer side.
