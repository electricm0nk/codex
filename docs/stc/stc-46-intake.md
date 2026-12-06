# STC-46 intake (version 0.46)

Notes for the requirements intake of a new STC-46 package. The operator opens the package. These are first notes:
the operator said *"Let's write up notes for us to refine later."* Nothing here is scoped or accepted.

The number is used again. The first STC-46 of this repo (Solaris Arcanum) moved to its own private repo on
2026-12-03 (`stc-45-abilities-feedback/decisions.md §11d`); this repo has no `tranche-46` branch.

## The operator's words (2026-12-05, in the STC-45 session)

> "while we are working on STC-45, I want to make some notes for our next run.  We move STC-46 to a different repo,
> so I'd like to make a new STC-46.  The objective here is the concept of allowing the import of 3rd party game
> systems.  Let's write up notes for us to refine later.  I'd also like to get our repo situated so that the engine
> is very much distinct from the game system data.  We should be able to be in a place where there is no problem
> working on additional game systems at the same time.  We already have cyberpunk and Astra Arcanum as 3rd party
> rules libraries that finished their initial runs, so we need to develop the front end engine so that it can
> connect to them."

"Astra Arcanum" is the Solaris Arcanum pack (`electricm0nk/codex-solaris-arcanum`). Operator, 2026-12-05: *"you were
correct about solaris - they changed the name during development."* Which name the pack uses now is to be read
from that repo.

## Objective

1. **The app imports a game system that does not ship with it.** A third party builds the rules as a pack; the app
   loads the pack and makes characters with it.
2. **The engine is separate from the game system data.** A change to one game system does not touch the engine or
   another game system.
3. **Two or more game systems can be worked on at the same time** with no file conflicts.
4. **The app connects to the two packs that exist:** Cyberpunk RED and Solaris Arcanum.

## Items

1. **The app imports third-party rule packs.** Moved here from `stc-47-intake.md` item 6 (operator ruling of
   2026-12-03, relayed). A pack is one file of data, formulas, screen steps and sheet layout, with no program code.
   Two import methods were ruled then: (1) upload one pack file; (2) name a GitHub repo whose release files the app
   checks at each start. The pack format was a draft in the Solaris Arcanum repo; this package settles the format
   when it builds the app side. Source: that repo, `docs/stc/stc-01-solaris-arcanum/intake.md` rulings 6, 9, 11, 12
   and `scope-draft.md` (not re-read for this note).

2. **One folder line for each game system; the engine has none of their names.** Moved here from
   `stc-47-intake.md` item 5 (Pathfinder behind its own folder line), and made wider by the operator's words above.
   Today Pathfinder data sits directly under `data/` beside `data/starfinder-1e` and `data/cyberpunk-red`
   (`ls data`). First measures on `tranche-45` at `150ff60947`, files that hold a game system's name in any letter
   case, of all `.rs`, `.ts` and `.tsx` files in the folder
   (`grep -rli <name> <folder> --include=*.rs --include=*.ts --include=*.tsx | wc -l`; the total is
   `find <folder> -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) | wc -l`):

   | Folder | Files | pathfinder | starfinder | cyberpunk |
   |---|---|---|---|---|
   | `src` | 434 | 88 | 27 | 22 |
   | `apps/desktop/src-tauri/src` | 95 | 41 | 30 | 19 |
   | `apps/desktop/src` | 584 | 51 | 48 | 47 |
   | `crates` | 284 | 122 | 48 | 4 |

   This counts a name in a comment or a test the same as a name in a rule. It is a first size, not a work list.
   The older measure (literal path hits: `data/corpus` 182 code files, `data/sheet_rules` 56, `data/rules_tables`
   15) is the Solaris Arcanum session's and was not re-run. Runs after STC-45 merges, because STC-45 edits the same
   files.

3. **The front end connects to a pack.** New, from the operator's words above. The app's screens (make a
   character, pick choices, the sheet, print) read their steps and layout from the loaded game system, not from
   screens written for one game. Not measured: how many screens are written for one game today
   (`apps/desktop/src/cyberpunkCatalog/` is one such folder).

4. **Connect the two packs that exist.** Cyberpunk RED and Solaris Arcanum. The operator says both finished their
   first runs. The lead did not check either repo for this note. The Cyberpunk RED code that is in this app today
   (the adapter and catalog screens) is being moved out by another session
   (`stc-47-intake.md` item 7); what stays in the app and what comes from the pack is to be settled.

## To settle when the package is scoped (not answered here)

- **The pack format.** Who owns it: this repo (the app sets the contract) or each pack repo. Its version rule: what
  the app does with a pack made for an older or newer format.
- **Formulas with no program code.** What a pack can express. Pathfinder today uses Rust tables
  (`data/rules_tables` is consumed as Rust). Can a pack say all that Cyberpunk RED and Solaris Arcanum need?
- **Are the games that ship with the app (Pathfinder 1e, Starfinder 1e) also packs?** If yes, there is one path and
  the engine is proven clean. If no, there are two paths to keep. This is the largest size question.
- **Where the line is.** Which crate or folder is "engine", and the check that fails the build when engine code
  names a game system (a control, not a warning: AGENTS.md rule 8).
- **Order against STC-47.** STC-47 brings in the other Pathfinder books and edits Pathfinder data files. The folder
  move (item 2) and that work touch the same files. One must go first.
- **Licence.** A pack from a third party carries its own licence. What the app shows, and what it refuses.
- **Trust.** A pack is data from outside. The app must check it before it loads it (size, shape, no code).
- **Saved characters.** A saved character names its game system and pack version. What happens when the pack is
  gone or newer.
- **Work at the same time.** What proves it: two game systems changed on two branches merge with no conflict.

## Not in this note

No scope, no cards, no sizes, no Definition of Done. Those come with the package.
