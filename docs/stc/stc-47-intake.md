# STC-47 intake (Pathfinder 1e books)

Items for the requirements intake of the STC-47 package. The operator opens the package.

Moved here from `stc-46-intake.md` (its items 3 and 4) on 2026-12-03, by the operator's ruling relayed from
session codex-a5: *"I want to bump all pathfinder related content to STC-47. STC-46 should be pure Solaris
Arcanum."* (`stc-45-abilities-feedback/decisions.md §11d`). Where a quote below says "stc-46", it is the
operator's earlier wording; the work is STC-47's.

1. **Every Paizo Pathfinder 1e book the pinned PCGen data holds is in our data.** Operator ruling of 2026-12-03
   (`stc-45-abilities-feedback/intake.md` item 7, Q-7.1: *"We should already have all of them in, anything missing
   is a huge bug"*; Q-7.3: the split). STC-45 brings in the books its test characters need and runs the equipment
   census; this package brings in the rest. First measures, by folder name only (the commands and the cautions are
   in that item): we hold 36 Paizo folders and lack 263; by data lines we hold about 72%. The Player Companion line
   (118 folders, none held) and the Adventure Path line (46, none held) are the bulk. The scope is set from
   STC-45's census, not from these estimates. Pathfinder 1e only: no Starfinder, no D&D 3.0 or 3.5. The other
   publishers in PCGen's Pathfinder data are a separate question (`stc-45` Q-7.2).

2. **The other publishers' Pathfinder 1e books.** Operator ruling of 2026-12-03 (`stc-45-abilities-feedback/intake.md`
   Q-7.2: *"put the extra publishers in stc-46"*). The pinned PCGen data has 16 folders next to `paizo`
   (`ls "$PCGEN_REPO_DIR/data/pathfinder" | grep -v paizo`): 4 Winds Fantasy Gaming, Alluria Publishing, Ascension
   Games, Dreamscarred Press, Everyman Gaming, homebrew, Kobold Press, Legendary Games, Minotaur Games, pcgen,
   PFSRD Publishing, Rite Publishing, Storm Bunny Studios, Super Genius Games, Total Party Kill Games, Tripod
   Machine. To settle when the package is scoped: which of these our data already holds; whether `homebrew` and
   `pcgen` are books at all; and each publisher's licence, which is not Paizo's (the Dreamscarred Press licence
   gate and `docs/governance/third-party-tier-licensing-survey.md` apply before any of them ships).
