# STC-46 intake (version 0.46)

Items for the requirements intake of the 0.46 package. The operator opens the package.

1. **Retire the `release_notes_path` label in the update file.** Operator ruling of 2026-12-02
   (`stc-44-test-and-package-hygiene/decisions.md §20`, `forward-scope-register.md` DEF-5). Since 0.44 the app does
   not need the label. The update files of 0.44 and 0.45 still carry it in the old form
   (`docs/release/<folder>/release-notes.md`) so that installed apps of 0.43 and older accept them. In 0.46: the
   release tool stops writing the label, the field leaves the schema, and the legacy string leaves the package-name
   guard's list. Precondition (operator): the test community is on 0.45.

2. **Retire the other legacy wire values kept for installed apps** (lead defaults D-16 and D-20,
   `stc-44-test-and-package-hygiene/decisions.md §21`, DEF-5b): the `tranche_id` value `STC-CODEX-SD-16` in the update
   and channel files, the `codex-tranche-2-5` promotion-evidence id, and the GitHub labels `tranche-2.5` and
   `sd-16-e8` (new labels by function; the old ones stay on closed issues). Same precondition as item 1.

3. **Every Paizo Pathfinder 1e book the pinned PCGen data holds is in our data.** Operator ruling of 2026-12-03
   (`stc-45-abilities-feedback/intake.md` item 7, Q-7.1: *"We should already have all of them in, anything missing
   is a huge bug"*; Q-7.3: the split). STC-45 brings in the books its test characters need and runs the equipment
   census; this package brings in the rest. First measures, by folder name only (the commands and the cautions are
   in that item): we hold 36 Paizo folders and lack 263; by data lines we hold about 72%. The Player Companion line
   (118 folders, none held) and the Adventure Path line (46, none held) are the bulk. The scope is set from
   STC-45's census, not from these estimates. Pathfinder 1e only: no Starfinder, no D&D 3.0 or 3.5. The other
   publishers in PCGen's Pathfinder data are a separate question (`stc-45` Q-7.2).

4. **The other publishers' Pathfinder 1e books.** Operator ruling of 2026-12-03 (`stc-45-abilities-feedback/intake.md`
   Q-7.2: *"put the extra publishers in stc-46"*). The pinned PCGen data has 16 folders next to `paizo`
   (`ls "$PCGEN_REPO_DIR/data/pathfinder" | grep -v paizo`): 4 Winds Fantasy Gaming, Alluria Publishing, Ascension
   Games, Dreamscarred Press, Everyman Gaming, homebrew, Kobold Press, Legendary Games, Minotaur Games, pcgen,
   PFSRD Publishing, Rite Publishing, Storm Bunny Studios, Super Genius Games, Total Party Kill Games, Tripod
   Machine. To settle when the package is scoped: which of these our data already holds; whether `homebrew` and
   `pcgen` are books at all; and each publisher's licence, which is not Paizo's (the Dreamscarred Press licence
   gate and `docs/governance/third-party-tier-licensing-survey.md` apply before any of them ships).
