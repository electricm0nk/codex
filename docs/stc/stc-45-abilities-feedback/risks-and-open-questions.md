---
canonical: true
owner: operator
bundle_id: STC-45
slug: abilities-feedback
canonical_branch: tranche-45
artifact_type: risks-and-open-questions
date: 2026-12-03
status: planning
---

# STC-45 Risks and Open Questions

## §1 Risks, ranked

A row marked moved is kept as a record. STC-47 owns it now; this package does not control it.

| ID | Risk | What makes it likely | Control (a mechanism, not a warning) |
|---|---|---|---|
| R-1 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** **The difference table is far larger than planned** and Run C passes 7 days | Aonghus alone has 28 explained rows and 7 seen defects; the set has one character per class | E1.7 groups by mechanism before any fix; E1.MC re-projects Run C; the 1.5 rule stops dispatch (`workflow-instruction.md §12.2`) |
| R-2 | **A passing comparison that is too narrow** ends scrutiny again | Today's harness passes while the sheet is wrong | E1.2: a missing value is a difference; one allowed reason; the count file only goes down; E1.1's receipt names every printed value PCGen cannot export |
| R-3 | **A saved character stops loading** after the switches go | `ledger.json` holds the flag by name | E2.8's test loads a file written before the card; R-3 of the requirements applies to every saved shape |
| R-4 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** **The import loop removes too much** and a character arrives hollow | "leave out what is refused" has no floor | R-8: never a class level; every removal is a line under "Import Errors"; E4.MC counts error lines per committed character and requires 0 |
| R-5 | **Two lanes edit `character_hub.rs` or `CharacterSheet.tsx` at once** | 25,920 and 4,719 lines; four epics touch them | the `hub` and `sheet` tokens in the script; one lane tree per lane |
| R-6 | **Product Identity leaks** when a redacted token keeps a neutral name | E2.1 edits the redaction itself | the three PI guards run in E2.1's acceptance; the 5th audit; no blacklist term in a changed value |
| R-7 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** **The Drizzt exception spreads** to other names | a named precedent in the data | the exception text names one name and says it is not a precedent; the starter seed is the only place the name appears outside the fixture: `git grep -il "do'urden" -- apps src crates data \| awk 'END{print NR}'` is in E4.12's receipt |
| R-8 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** **A new book moves pinned counts** in files nobody listed | about 20 places pin a per-book figure | E4.10's checker exits 1 for every place a book is missing from |
| R-9 | **MDXEditor rewrites a user's Markdown** on open | a rich editor normalises text | E5.1's first test is the byte round trip over the fixtures; a changing shape goes to the operator before E5.3 |
| R-10 | **A fetched character file is committed** | 36 files sit beside the samples | E1.6 reads a directory from an environment variable; at E7.1, `git ls-files '*.pcg' \| awk '!/^tests\/fixtures\/pcg_characters\//'` lists only files that were tracked at `dbf1b52b66` (`git ls-tree -r --name-only dbf1b52b66 \| awk '/\.pcg$/'`) |
| R-11 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** **A report leaks a player's text** | error lines can quote an item name the player wrote | D-6; E4.5's test proves name and notes are absent; a custom item's name is replaced by "your own item" in the body |
| R-12 | **The engine work for weapons is a simulation in disguise** | iteratives, haste, two-weapon | D-16: print the rule; P-6 of the register |
| R-13 | **Starfinder ability code breaks Pathfinder** when it takes a game system | shared functions | E6.2's acceptance: every Pathfinder ability test passes unchanged |
| R-14 | **PCGen itself refuses a build** and the class is left out of the set | hand-made `.pcg` files | E1.4: a refused build is fixed in its row; the count of `.pcg` files equals the count of rows |

## §2 Open questions for the operator

None blocks the launch. Each has a default in `decisions.md §12` that the run uses and logs.

| ID | Question | Default | Latest useful moment |
|---|---|---|---|
| Q-1 | Is this scope approved as a whole? | — | before C0 |
| Q-2 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** Leave out the refused element, or save a character that does not compute? | D-1 | before E4.4 |
| Q-3 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** (E1.5 used D-7; Drizzt as a starter, E4.12, moved.) Which printing of Drizzt? | D-7 | before E1.5 |
| Q-4 | The 8 `codex-rule` rows: is each our rule or PCGen's? | D-5 | at E1.7's report |
| Q-5 | **Moved to STC-47 by the operator, 2026-12-05 (`decisions.md §15`).** The AA2 record under a third-party copyright line: in or out? | D-9 | before E4.11 |

## §3 Not self-healable (the card returns `blocked-escalated`)

- A Product Identity term in a record marked `OGL`.
- A real stub, mock or "Would …" string in shipping code.
- The committed difference count would have to go up.
- A saved character from an earlier version that cannot be made to load.
- A sample file, or text from one, found in the repo or in a receipt.
- A book whose licence the matrix cannot classify.
- An MDXEditor shape that changes a user's file and has no setting that stops it.
- Two live writers on one file; `CLAIM-EXISTS`; RED → GREEN not preserved.
- A projection past 7 days, or a population above 1.5 times its planned figure.
