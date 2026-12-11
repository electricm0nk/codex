---
title: STC-49 — epic breakdown
artifact_type: epic-breakdown
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — epic breakdown

## 1. Parallel / serial map

Three lanes run at once after E0.1. Inside a lane, one card after the other.

| Card | YouTrack | Parallel? | Tier | Notes |
|---|---|---|---|---|
| E0.1 Launch preflight | CODEX-54 | no (first) | sonnet | gate for everything |
| **Lane G — gear** | | | | owns the gear files (§2) |
| E1.1 Three tabs and the place rule | CODEX-55 | yes-after-E0.1 | opus | may write `CharacterSheet.tsx` only where the gear screen is mounted |
| E1.2 Item kind and slotless wearable | CODEX-56 | no (after E1.1) | opus | may end in a `needs-todd` question |
| E1.3 Move rules | CODEX-57 | no (after E1.2) | opus | |
| E2.1 Figure and slot table | CODEX-58 | no (after E1.3) | opus | |
| E2.2 Loadout list and sets | CODEX-59 | no (after E2.1) | opus | |
| E2.3 Wear and take off | CODEX-60 | no (after E2.2) | opus | |
| E3.1 Pack tab | CODEX-61 | no (after E2.3) | opus | |
| E3.2 Stash tab | CODEX-62 | no (after E3.1) | sonnet | |
| E3.3 Pack and vault icons | CODEX-63 | no (after E3.2) | opus | |
| E3.4 One-time move | CODEX-64 | no (after E3.3) | opus | |
| **Lane N — sheet and navigation** | | | | |
| E4.2 Menu top left | CODEX-65 | yes-after-E0.1 | sonnet | owns `layout/AppMenu.tsx`, `App.tsx` |
| E4.3 Open then Cancel | CODEX-66 | no (after E4.2) | sonnet | owns `CharacterHubPage.tsx` |
| E4.1 Collapse the stat block | CODEX-67 | no (after E4.3 **and E1.1**) | opus | `CharacterSheet.tsx`: waits for E1.1 |
| E4.4 Rule-pack characters: find and keep | CODEX-81 | no (after E4.1) | opus | `CharacterHubPage.tsx`, `LoadCharacterScreen.tsx`, `packs/build/PackBuildScreen.tsx` |
| **Lane C — campaign** | | | | owns the campaign files (§2) |
| E5.1 Campaign Manager screen | CODEX-68 | yes-after-E0.1 | sonnet | frontend only |
| E5.2 Date column option | CODEX-69 | no (after E5.1) | sonnet | backend exception (`decisions.md` D-22) |
| E5.3 Delete a recap, backend | CODEX-70 | no (after E5.2) | opus | backend exception; `main.rs` |
| E5.4 Adventure Log screen | CODEX-71 | no (after E5.3) | opus | |
| **Join** | | | | |
| E6.1 Independent check | CODEX-72 | no (after E3.4, E4.4, E5.4) | opus | read-only on shipping code; raises cards |
| E6.2 Smoke rows and the full check | CODEX-73 | no (after E6.1 and every card it raised) | sonnet | only writer of the UI smoke spec |
| E7.1 Closure scan | CODEX-74 | no | sonnet | stops the closure if short |
| E7.2 Retrospective | CODEX-75 | no | opus | |
| E7.3 Sweep | CODEX-76 | no | haiku | |
| E7.4 Version, docs, release notes | CODEX-77 | no | sonnet | version surfaces are shared with STC-47 and STC-48 |
| E7.5 PR, merge, alpha | CODEX-78 | no | haiku | |
| E7.6 Graphify, last | CODEX-79 | no | haiku | then CODEX-53 to `Done` |

**Cross-bundle parallel.** STC-47 is running and STC-48 is authored. Files this package may **not** write:
`apps/desktop/src-tauri/src/character_hub.rs`, `equipment_catalog.rs`, `spell_catalog.rs` (STC-48's book cards), and
any file under those packages' folders. Files both sides add rows to (keep both on a rebase):
`docs/testing/test-inventory.tsv` and `.md`, `apps/desktop/scripts/ui-smoke/spec.json`. The measured list and its
command: `risks-and-open-questions.md §4`. E0.1 runs that command again.

## 2. Lane territories (file level)

A card writes only its lane's files, its own receipt, `progress.md`, and test-inventory rows for tests it adds. A new
file must sit in the lane's folder and match its pattern. A write outside is a `needs-todd` question.

| Lane | Files |
|---|---|
| G | `apps/desktop/src/characterHub/GearScreen.tsx`, `gearScreenModel.ts`, `GearDetail.tsx`, their tests; new files `apps/desktop/src/characterHub/gear*.ts(x)`, `Loadout*.ts(x)`, `loadout*.ts`, `Pack*.tsx`, `Stash*.tsx` and their tests; `CharacterSheet.tsx` in E1.1 only, at the gear screen's mount |
| N | `apps/desktop/src/layout/AppMenu.tsx`, `AppMenu.test.ts`, `apps/desktop/src/App.tsx`, `apps/desktop/src/characterHub/CharacterHubPage.tsx`, new `characterHub/hubNavigation*.ts`; for E4.1: `CharacterSheet.tsx`, `sheetLayout.ts`, `panels/SquareBlock.tsx`, new `characterHub/statLine*.ts(x)`; for E4.4: `characterHub/LoadCharacterScreen.tsx` and its test, `packs/build/PackBuildScreen.tsx`, new `packs/build/packCharacterList*.ts` and its test; a screen file only to make room for the moved menu (E4.2 names each in its receipt) |
| C | `apps/desktop/src/campaign/**`, `apps/desktop/src/boundary/campaignFolder/**`; for E5.2 and E5.3 also `src/campaign/mod.rs`, `src/campaign/adventure_log.rs`, `apps/desktop/src-tauri/src/campaign_folder.rs`, `apps/desktop/src-tauri/src/main.rs` (one command registration) |
| E6.2 | `apps/desktop/scripts/ui-smoke/spec.json`, `docs/testing/ui-smoke-inventory.md`, `apps/desktop/src/testSupport/uiProbe.ts` only if a row needs a new probe field |

## 3. Rules for every card

- Test first: a failing test, seen to fail for the stated reason, then the smallest change. Each card names its **RED**.
- The card's gate: `cd apps/desktop && npm test` and `npm run typecheck`, through `scripts/run_tests.sh`. Not the full
  check (`decisions.md` D-23).
- Screens show the engine's numbers. A card that needs a number the engine does not give stops and asks.
- Every user-facing control does its work: no empty handler, no "coming soon".
- The receipt has a row **Smoke rows this change breaks:** the ids from `spec.json`, for E6.2.
- Acceptance below says what must be true. The card writes the exact test names in its receipt.

---

## E0 — Launch gate

### E0.1 — Launch preflight (sonnet)
Run `workflow-instruction.md §1`. Run the overlap command of `risks-and-open-questions.md §4` and compare with its
table. Confirm the two per-card gate commands of §3 run from a fresh worktree, and confirm the backend test commands of
E5.2 and E5.3 as written (the lead did not run them). Move this card in YouTrack: it is the first live test that a
dispatched agent can write there.
**Acceptance:** every §1 check printed its expected output, pasted in the receipt; the overlap list equals the table or
the difference is written down and each new shared file has a rule; this card is `Done` in YouTrack by the agent's own
write. **RED:** not a code card; the "red" is any §1 check that does not print its expected output, which stops the
launch.

---

## E1 — Gear foundation (Lane G)

### E1.1 — Three tabs and the place rule (opus)
The gear screen gets a tab row: Loadout, Pack, Stash. A pure function gives every held row one place
(`technical-design.md §2.1`). In this card each tab shows its rows with the screen's existing row component; later
cards replace the insides. The set picker moves to the Loadout tab. The tab row is keyboard-usable (`role="tablist"`).
**Acceptance:** a test builds a character's held list with one row of each `LocationDto` kind, a nested container
under a carried one and under a not-carried one, and checks the place of each; every row has exactly one place; the
existing gear model tests still pass or are changed in the same commit with the reason. **RED:** the place function
does not exist; the test fails to import it.

### E1.2 — Item kind and slotless wearable (opus)
Per `technical-design.md §2.2`. Write the command that lists every catalog category a held item can have, and its
output, in the receipt; map each to a broad kind; name the kind of an item the catalog does not hold. Find the data
rule for "slotless wearable" and write the command that lists the items it selects, with the count and the
denominator. Measure what the catalog join costs (records loaded, when) and say whether it is loaded once.
**Acceptance:** a test gives the kind for one item of each broad kind and for a custom item; a test gives
wearable / not wearable for a backpack, a belt pouch, a bandolier, a rope and a potion, by the data rule and not by a
list of names in the code; the receipt has both commands and their outputs. **If the data cannot tell a slotless
wearable from other slotless items, the card ends `blocked-escalated` with the question on CODEX-56
(`workflow-instruction.md §2.5`): the evidence, at most three options, a pick.** **RED:** the kind function returns
nothing for a held row.

### E1.3 — Move rules (opus)
Per `technical-design.md §2.3`: wear target; swap with the occupant's destination = the incoming row's location; the
ring case; the hands case (the mirror of the engine's conflict rule, pinned by a test to each case the Rust rule has);
most room; the plan for a failed second call. All pure functions that return the list of moves to make, in order.
**Acceptance:** one test per rule of `decisions.md` D-5 to D-9, each failing without its rule: empty slot; swap from a
container (occupant goes into that container); swap from the Stash (occupant goes to the Stash); ring with one place
free; ring with both in use (returns "ask", with the two rings); two-handed weapon over a sword and a shield (both come
off, both named); shield over an off-hand item; most room among three containers; no limit beats a limit; no carried
container (returns "none", with the reason); a failed second call returns the moves that put the occupants back.
**RED:** today's `doubleClickTarget` sends the occupant to Carried; the swap-from-a-container test fails on that.

---

## E2 — Loadout tab (Lane G)

### E2.1 — Figure and slot table (opus)
Per `decisions.md` D-3 and `technical-design.md §2.4`. A new vector figure component and the slot table. The dots come
from one table of slot → position that covers every slot of `WORN_SLOTS` (list them by name in the receipt; the Ring
has two dots). Worn items fill their dots and their table rows. The tab fills the height it has; the page does not
scroll. Both themes: the figure uses the theme's colour variables, no fixed colours.
**Acceptance:** a test checks every slot of `WORN_SLOTS` has a dot and a table row with the same number, the Ring two,
and no dot is without a slot; a test checks an open slot and a slot in use differ in a property that is not colour (the
dot's fill mode and the table's text); the receipt names the smoke rows E6.2 must add: figure fully inside the window
at a normal and at a small window height, no page scroll. **RED:** the dot table does not exist.
**Does not cover (say so in the receipt):** whether the figure looks right. E6.1 looks at it; the operator sees it in
the alpha build.

### E2.2 — Loadout list and sets (opus)
Per `decisions.md` D-13. The list on the Loadout tab: only wearables (E1.2), from every place, sorted by slot in
`WORN_SLOTS` order, slotless wearables last; each row has a where-tag ("Worn", the container's name, "Stash",
"Carried, not worn"). Worn slotless items are extra rows at the end of the slot table, with no dot. The set picker
(pick, new, rename, delete) works on this tab as it did before.
**Acceptance:** a test with a rope, a potion, a worn ring, a ring in a container, a stashed helmet and a worn backpack
checks: rope and potion are not in the list; the order is by slot; each tag is right; the backpack is an extra slot
table row. The existing set tests pass. **RED:** the list function returns the rope.

### E2.3 — Wear and take off (opus)
Wire E1.3 to the screen. A drop on the figure wears the item. The ring question is a small dialog that names both
rings. The hands note names what came off. Each action also runs without a drag: a Wear button on the selected row,
and Enter or a double-click. A blocked move shows the backend's message; nothing fails silently. The recovery of
`technical-design.md §2.3` runs when the second call fails.
**Acceptance:** tests on the screen's action function (the move command replaced by a recorder in the test): a wear
with a swap makes the calls in the order "occupant out, incoming in"; a blocked second call makes the put-back calls
and returns the message; the ring answer takes off the chosen ring; the note text names each pushed-out item. The
receipt lists the smoke rows for E6.2 (wear by button, swap, the ring question). **RED:** the action sends the
occupant to Carried.

---

## E3 — Pack and Stash (Lane G)

### E3.1 — Pack tab (opus)
Per `decisions.md` D-13 and `technical-design.md §2.5`. Carried containers and their contents; no equipped items as
rows; columns weight, type (E1.2), name; a click on a column sorts inside each container and each nested level; a
second click reverses, with an arrow; containers keep their order. The note: the worn-with-slot total and one line per
worn slotless item, from the engine's weights.
**Acceptance:** the operator's own example as a test: Bag A, Bag B, Bag C, sort by name → Bag A first with its
contents in name order, then B, then C; a nested container sorts by itself; an equipped item is not a row; the note's
total equals the sum of the engine's `perItem` weights for the worn-with-slot rows of the test character, and a test
fails if the note uses any other source. **RED:** the sort function sorts across containers.

### E3.2 — Stash tab (sonnet)
The Stash tab shows every row whose place is stash, with the same table component as Pack (containers that are not
carried, with their contents; loose not-carried items in one group).
**Acceptance:** a test with a not-carried chest holding two items and one loose not-carried item shows all three on
Stash and none on Pack. **RED:** the Stash tab still renders E1.1's plain rows; the test checks for the table's
columns.

### E3.3 — Pack icon and vault icon (opus)
Per `decisions.md` D-9. Pack and vault icons on Loadout; vault on Pack; pack on Stash. Each is a drop zone and a
button for the selected row. Pack icon: most room (E1.3); over capacity → the container shows "(over capacity)", read
from the engine's `over` flag after the move; no carried container → greyed out, with a reason a screen reader can
read. Vault icon: to the Stash. Each icon has a text label for assistive tools.
**Acceptance:** tests on the action functions: the pack icon picks the container E1.3 names; with no carried container
the button is disabled and has the reason; the vault action moves to `notCarried`; the over-capacity tag shows when
the model's load says `over` and not otherwise. The receipt lists the smoke rows for E6.2. **RED:** no such action
exists.

### E3.4 — One-time move (opus)
Per `decisions.md` D-10 to D-12 and `technical-design.md §2.6`. When the gear tabs open and any row's place is "to
move", move each (most room, else Stash), then show the note with each item and its new place. Slotless wearables
stay. A failed move is named in the note and the item shows as "Not packed" on Pack until moved. A second open, with
nothing to move, shows nothing.
**Acceptance:** tests: a character with a loose second sword, a loose belt pouch and one carried bag → one move (the
sword into the bag), the pouch untouched, a note naming the sword and the bag; the same character with no bag → the
sword goes to the Stash; running the function on the result returns no moves and no note; a blocked move puts the item
in the note with the message. **RED:** the function does not exist.
**Does not cover:** a real saved or imported character. E6.1 runs it on one imported character and writes what moved.

---

## E4 — Sheet and navigation (Lane N)

### E4.2 — Menu top left (sonnet)
Per `decisions.md` D-15. Move the fixed copy of the menu to the top left; its dropdown opens to the right. List every
screen that shows the fixed copy (the command and its output in the receipt), and for each one say what is under the
menu; give room where a heading or button is under it.
**Acceptance:** the menu test checks the fixed copy's position is left and its dropdown is left-anchored; the receipt
has the screen list and one line per screen; the comment in `App.tsx` and the test's words no longer say "top-right".
**RED:** the test reads `right` in the fixed style.

### E4.3 — Open then Cancel (sonnet)
Per `decisions.md` D-16. A pure function decides where Cancel on the Load screen goes; `CharacterHubPage.tsx` calls it
for all three sheet kinds. The earlier return target is kept while Load is open from a sheet.
**Acceptance:** tests: sheet → Open → Cancel = the sheet; main screen → Load → Cancel = the main screen; a character
opened from a campaign → Open → Cancel → Close = the campaign; the open character deleted on Load → Cancel = the main
screen. **RED:** the first test: Cancel gives the main screen.

### E4.1 — Collapse the stat block (opus)
Per `decisions.md` D-14. Depends on E1.1 (`CharacterSheet.tsx`). One list holds the four values and their sources; the
open block and the collapsed line read it. The triangle is a button with `aria-expanded`; down = open, left =
collapsed; default open; the state holds while the app runs. Collapsed = one box the size of the name box. Not on the
Create screen. Print unchanged.
**Acceptance:** a test checks the collapsed line and the open block give the same four values for one character, from
the same source; a test checks the line's labels are `HP`, `Initiative`, `AC`, `Encumbrance` and that no condition
shows; a test checks the Create screen has no triangle. The receipt lists the smoke row for E6.2. **RED:** the list of
values does not exist.

### E4.4 — Rule-pack characters: find and keep (opus)
Per `decisions.md` D-29. Frontend files only; no backend file changes (the commands `pack_list_characters`,
`pack_load_character` and `pack_save_character` exist). Three parts:
1. **Find.** The Load screen also lists the saved characters of every stored pack (`packListCharacters` per pack),
   each with its pack's name. A pure function builds that list from the packs and their saved characters. Open on one
   shows it on the pack screen's saved view (`PackBuildScreen` gets the character to open; it calls its own `open`).
   A pack whose list fails shows the error lines and does not hide the other characters.
2. **Keep.** Close on the build screen, when at least one step has an answer and the character is not saved, asks
   first: "Close and lose this character?" With no answer given, or after the save, Close closes with no question.
   Use the confirm pattern the app already has; no draft file.
3. **Fresh.** After "Finish and save" the pack screen's own saved list is loaded again, so the new character is in it
   without a remount.
**Acceptance:** tests: the list function gives pack characters with their pack name, newest first inside a pack, and
keeps the good packs when one pack fails; the "must Close ask" function is true only with an answer and no save; the
Load screen test shows a pack character row and its Open target. The receipt lists the smoke row for E6.2: make a
pack character, close, open it again from the Load list. **RED:** the list function does not exist; the Load screen
test finds no pack row. **Not covered by the unit tests:** the real pack files on disk; E6.2's smoke row covers one
pack.

---

## E5 — Campaign screens (Lane C)

### E5.1 — Campaign Manager screen (sonnet)
Per `decisions.md` D-17. The banner becomes a static display with the text "Campaign Manager": same place, same art,
same gradient, same height; no click, no pointer, no disabled look, no hint. Remove the `h2`. Add Open campaign to the
bottom bar, second, disabled with no selection; it opens the selected campaign as the banner did.
**Acceptance:** the screen's test checks the display's text is fixed, it is not a button, and the art and height are
the old ones; a test checks the bar order (New campaign…, Open campaign, Open folder…, Edit, Help, Cancel) and that
Open campaign is disabled with no selection. The receipt lists the smoke rows that break (`campaign-open-button` at
least). **RED:** the test finds the banner is a button.

### E5.2 — Date column option (sonnet; backend exception)
Per `decisions.md` D-19 and `technical-design.md §4`. One boolean on `CampaignFolderSnapshot`, Rust and TypeScript,
default false, no schema version change. A labelled check box in the Edit and the Create dialogs; both save it.
**Acceptance:** a Rust test opens a `campaign.json` without the field and reads `false`, and round-trips `true`
(`cargo test --locked -p codex --lib campaign::`); a frontend test checks both dialogs save the value and Create
starts unchecked; `git diff --name-only` on the card names no file outside Lane C's list. **RED:** the Rust test does
not compile: the field is not there.

### E5.3 — Delete a recap, backend (opus; backend exception)
Per `decisions.md` D-21. A library function deletes one Adventure Log entry file by its path inside the campaign. It
refuses a path that is outside the campaign's Adventure Log folder, a path that climbs out with `..`, and a path that
is not a file. It deletes nothing else. A command, its registration, and the boundary function.
**Acceptance:** Rust tests: delete an entry → it is gone from `list` and every other file of the campaign is
byte-identical; each refused path returns an error and deletes nothing
(`cargo test --locked -p codex --lib campaign::adventure_log` and
`cargo test --locked --manifest-path apps/desktop/src-tauri/Cargo.toml campaign_folder`); the command is in the
handler list of `main.rs`; the wired-integration audit shows the frontend calls it (E5.4 does; until then the receipt
says "caller lands in E5.4"). **RED:** the delete test does not compile.

### E5.4 — Adventure Log screen (opus)
Per `decisions.md` D-18 to D-21. Two columns; the toolbar Add, Edit, Delete in place of "+"; the list with a narrow
date column only when the campaign's option is on; the read-only pane on the right showing the selected entry or the
first row; Edit swaps in the existing editor and reads Done; Delete asks "Are you sure? This will delete for all
users." and on yes calls E5.3's command, then shows the latest entry left. An empty log: Edit and Delete disabled.
**Acceptance:** tests on the tab's model: which entry shows with no selection; the column list with the option off and
on; Edit ↔ Done; Delete is not called when the user says no, is called with the shown entry's path on yes, and the
next shown entry is the first left; the question's text is exact. The receipt lists the smoke rows that break
(`campaign-adventure-log-plus` at least) and the new ones for E6.2. **RED:** the model shows nothing with no
selection.

---

## E6 — Proof

### E6.1 — Independent check (opus)
An agent that built none of it. It reads every intake card (CODEX-39 to CODEX-52) with its comments, and
`decisions.md`, and checks the app on `tranche-49` against each ruling: by reading the code and tests, and by running
the app (`apps/desktop/.claude/skills/run-desktop`) for the things a test cannot show: the figure in both themes and at a small
window; the menu on each screen; one imported character through the one-time move. One line per ruling: holds / does
not hold / cannot tell, with the evidence. Each "does not hold" is a new card (`workflow-instruction.md §2.6`), fixed
by a dispatched agent in the owning lane, never by this card.
**Acceptance:** `artifacts/epic_6/independent-check.md` has one row per ruling; the count of rows and the count of
rulings are stated with how each was counted; every raised card is listed. **Does not cover:** what the operator
thinks of the look; that is the alpha build.

### E6.2 — Smoke rows and the full check (sonnet)
After E6.1 and every card it raised are `Done`. Update `spec.json` for every row the receipts named as broken; add the
rows the receipts asked for; render the inventory (`node apps/desktop/scripts/ui-smoke/render-inventory.mjs`). Run
the UI smoke once. Run the full `scripts/verify.sh` once, at the final commit, through `scripts/run_tests.sh`. A red
stage is attributed to its suite and its cause, each cause fixed by a card in the owning lane, then **one** more full
run (`decisions.md` D-23).
**Acceptance:** the smoke run's result file and the full check's exit code `0`, both with the SHA they ran at; the
four-check wired-integration audit output on `git diff origin/develop...`. Exit code 75 is a slot wait, not a result:
run again.

---

## E7 — Closure

### E7.1 — Closure scan (sonnet)
Check every row of `scope-draft.md §4` with the command of `acceptance-and-verification.md §1`; paste each output.
Check the three YouTrack searches of row 11. Check the retrospective section can be built (retro notes with tag
`youtrack` exist). **If any row is short, stop: the closure does not go on, and the short row becomes a card.**

### E7.2 — Retrospective (opus)
`docs/retro/gear-tabs-and-campaign-screens-retrospective.md`, from `python3 scripts/retro.py summary --since <launch
date> --json`, raw tally first. Required section: "How the YouTrack process worked and did not", from the `youtrack`
notes. Cited from `references/README.md` in the same commit.

### E7.3 — Sweep (haiku)
Delete this package's card branches (`stc49/*`) and worktrees, local and remote, after checking each is merged by
content. `git worktree list` and `git branch -a --list '*stc49*'` in the receipt, before and after.

### E7.4 — Version, architecture docs, release notes (sonnet)
Set `0.49.0` on every version surface (the list is in `../stc-46-rule-packs/epic-breakdown.md`, card C1; re-grep it).
**If `origin/develop` already holds a higher version, the higher one stays and this card says so.** Point
`docs/stc/current-release.json` at this package's `release-notes.md` unless a higher package already holds it. Update
`docs/architecture/desktop-app.md` and `docs/architecture/persistence.md` (the new `campaign.json` field) to the
current state. Write `release-notes.md` and `receipts.md`.
**Acceptance:** `node -p "require('./apps/desktop/package.json').version"` prints `0.49.0` or the higher value with the
reason; `bash scripts/verify.sh --only doc-links` passes; the cross-reference audit of `workflow-instruction.md §11`
prints nothing.

### E7.5 — PR, merge, alpha (haiku)
Open `tranche-49 → develop`; when the checks are green the lead merges it; watch `publish-tester-release.yml` on
`develop` to green. A red pipeline is a blocker. Never `develop → test` or `test → main`.

### E7.6 — Graphify, last (haiku)
Rebuild the graph over the final `develop` (the repo's graphify procedure; an exit 1 on the node-count guard is a
finding, not a retry). Then `CODEX-53` goes to `Done`.
