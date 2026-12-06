# STC-48 intake (version 0.48)

Items for the requirements intake of the STC-48 package. The operator opens the package.

1. **Retire the `release_notes_path` label in the update file.** Moved here from `stc-47-intake.md` item 3 on
   2026-12-06 (operator, answering where item 3 goes: *"Only item 3 to STC-48"*; item 4 followed, see item 3
   below). Operator ruling of 2026-12-02 (`stc-44-test-and-package-hygiene/decisions.md §20`,
   `forward-scope-register.md` DEF-5). Since 0.44 the app does not need the label. The update files still carry it
   in the old form (`docs/release/<folder>/release-notes.md`) so that installed apps of 0.43 and older accept them.
   In 0.48: the release tool stops writing the label, the field leaves the schema, and the legacy string leaves the
   package-name guard's list. Precondition (operator): the test community is on 0.45.

   The code still says "retire in 0.47" for this label: `grep -n 'release-notes.md": "retire\|Retire in 0.47 (DEF-5): then'
   scripts/package_name_guard.py scripts/release/write_release_manifest.py` (2 lines, 2026-12-06). STC-47 retargets
   every "retire in 0.47" string to 0.48 (items 1 and 3 of this file), the way STC-45 card C2 retargeted 0.46 to 0.47.

2. **Every Paizo Pathfinder 1e book the pinned PCGen data holds is in our data.** Moved here from `stc-47-intake.md`
   item 1 on 2026-12-06 (operator chose "Import now, books to 48": STC-47 does the PCGen import, STC-48 the books).
   Operator ruling of 2026-12-03 (`stc-45-abilities-feedback/intake.md` item 7, Q-7.1: *"We should already have all
   of them in, anything missing is a huge bug"*). Pathfinder 1e only: no Starfinder, no D&D 3.0 or 3.5. The other
   publishers' books are not here: they go to their own private repo as add-on packs (`stc-47-intake.md` item 2).

   Size, from STC-45's book census (card E0.5, `stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv`): 158
   Paizo book rows, 121 of them held by none of our data. Command:
   `awk -F'\t' 'NR>1 && $1=="paizo"{p++; if($4=="none")u++} END{print p,u}' docs/stc/stc-45-abilities-feedback/artifacts/epic_0/book-census.tsv`
   → `158 121`. This replaces the first estimate of 263 missing folders (the census corrected it; E0.5 receipt,
   "Retro events emitted"). The census does not cover: kinds other than its six, `.pcc` includes, or monsters in
   bestiary books (E0.5 receipt, "Does not cover").

3. **Retire the other legacy wire values kept for installed apps.** Moved here from `stc-47-intake.md` item 4 on
   2026-12-06 (operator: *"My testers are not upgraded yet. I don't want to break the upgrade thing yet. That is what
   I wanted to bump"*). Lead defaults D-16 and D-20 (`stc-44-test-and-package-hygiene/decisions.md §21`, DEF-5b): the
   `tranche_id` value `STC-CODEX-SD-16` in the update and channel files, the `codex-tranche-2-5` promotion-evidence id,
   and the GitHub labels `tranche-2.5` and `sd-16-e8` (new labels by function; the old ones stay on closed issues).
   Same precondition as item 1: the testers are on 0.45 or newer. **Not met on 2026-12-06** (operator: *"My testers
   are not upgraded yet."*). The package checks it again before this item's card runs.
