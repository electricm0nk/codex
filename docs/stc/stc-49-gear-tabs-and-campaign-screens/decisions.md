---
title: STC-49 — decisions
artifact_type: decisions
bundle_id: STC-49
date: 2026-12-10
---

# STC-49 — decisions

Operator rulings name their intake card; the full words are in that card's comments. Lead choices are marked **(lead)**
and the operator may overturn any of them. `§6` of `risks-and-open-questions.md` lists every lead choice in one table.

## Process

**D-1. The board is YouTrack, not `kanban.md`.** Operator, 2026-12-07 (STC-48) and 2026-12-10 (this package: *"create
the youtrack cards and reference them in the stc package. Ensure that the run will move cards to In progress and done"*).
Card status lives only in YouTrack; the repo keeps the proof. Consequence: this package has `youtrack.md` and no
`kanban.md`.

**D-2. Intake cards become work cards at package build.** Operator, 2026-12-07. The 15 intake cards (type `Feature` or
`Bug`, tag `STC-49-intake`) keep their history. The 27 work cards (type `Task`, subtask of `CODEX-53`) are what runs. A
work card links `relates to` each intake card it serves. An intake card is closed (`Done`) when its work cards are
made, with a comment that names them.

## Gear: figure and tabs

**D-3. The figure (CODEX-39, CODEX-41).** One gender-neutral line figure for all game systems, drawn as vector art in
the app; not photorealistic; no copied artwork; the reference pictures never enter the repo. **Layout C:** a numbered
dot on each slot of the figure, matched to a row of a slot table beside it (number, slot name, the item or "Open"); no
leader lines. An open slot and a slot in use look different without colour alone (hollow or filled dot; "Open" in the
table). **The whole figure is always visible:** the page does not scroll; only lists scroll, inside their own boxes. In
a small window the figure shrinks to fit; no minimum window size. Light and dark themes both work.

**D-4. Three tabs, three places (CODEX-43).** Tabs: **Loadout**, **Pack**, **Stash**. An item is in one of three
places: equipped (worn, or in hand), in a carried container, or stashed. *"You either put it in a container or you drop
it on the ground."* Loadout = what is worn or held. Pack = the carried containers and what is in them. Stash =
everything else.

**D-5. The dropped item picks its own slot (CODEX-40).** The user does not aim at a slot. Slot empty: wear it.

**D-6. Slot in use: swap, no question (CODEX-40, CODEX-47).** The item that was there comes off and the new one goes
on. **A swapped-out item goes where the incoming item came from** (the same container, or the Stash). If it does not
fit there, it goes there anyway and the container is tagged **(over capacity)**.

**D-7. Ring (CODEX-40).** The only slot with two places on this screen. Use the first empty place. If both are in use,
ask the user which ring to take off. This is the only question the screen ever asks on a wear.

**D-8. Hands (CODEX-40).** When the new item needs places that are in use (a two-handed weapon; a shield and the off
hand), every item in the way comes off, no question asked. A short note names what came off. Each pushed-out item
follows D-6 **(lead, from the lead's addition on CODEX-47)**.

**D-9. Pack icon and vault icon (CODEX-47).** Both icons are on all three tabs where they make sense: pack and vault on
Loadout, vault on Pack, pack on Stash. Pack icon: the item goes into the carried container with the **most room =
most weight left**. If it fits nowhere, it goes into that container anyway, tagged **(over capacity)**. No carried
container: the pack icon is greyed out, with a short reason **(lead: the reason text)**. Vault icon: the item goes to
the Stash. Taking a worn item off is a move to one of the two icons. **(lead)** A container with no weight limit counts
as the most room. **(lead)** Each icon is also a button that acts on the selected item, so nothing needs a drag.

**D-10. Items that are "carried, in no container" today (CODEX-43, CODEX-47).** This state breaks D-4. Slotless
wearables (a belt pouch, a backpack, a bandolier) stay as they are. Everything else moves: to the carried container
with the most room, or to the Stash if the character has no carried container.

**D-11. The move happens once, with a note (CODEX-47).** The first time the gear tabs open for that character. The
note lists each item that moved and where. Not silently at load; not at import only. If the user closes the note, the
items stay moved. **(lead)** "Once" is held by the data, not by a stored mark: the move runs when the gear tabs open
and the character holds such an item, and after it has run the character holds none. A stored per-character mark would
need a backend field; the data gives the same result and cannot go stale. Consequence the operator should know: if a
later import lands such items again, the move runs again, with a new note.

**D-12. The import is not changed (lead).** CODEX-47 asks the builder to decide whether the import keeps writing the
loose state. It does: the import belongs to STC-47, which is running. D-11 catches what it lands.

**D-13. Lists (CODEX-44, CODEX-45, CODEX-46).**
- Loadout list: **only wearable items**, wherever they are, sorted by slot; no Carried / Not carried break; a small
  tag on each row says where the item is. Worn slotless items are extra rows at the end of the slot table, with no dot
  on the figure **(lead's pick on CODEX-44, not overturned)**. Sets (pick, new, rename, delete) live on this tab.
- Pack table: equipped items are not shown. Two columns before the name: weight, then type. A click on a column name
  (weight, type, name) sorts by it, **inside each container only**; the containers keep their order. **Type = the
  broad kind** (weapon, armor, gear, magic item); the exact list is derived from the data by E1.2. **(lead)** A second
  click on the same column reverses the order, with an arrow; a container inside a container sorts each level by itself.
- Pack note: one figure, the total weight of the equipped wearable items that use slots; and one line for each
  equipped slotless item. **(lead; the operator did not answer the question on CODEX-45)** Each slotless line shows
  that item's own weight, and for a container also what it holds, both as the engine gives them.

## Sheet and navigation

**D-14. The stat block collapses (CODEX-48).** The block between the name box and the tab row. A triangle: down =
open, left = collapsed; default open. Collapsed = one box, same height and width as the name box, one line: `HP`,
`Initiative`, `AC`, `Encumbrance`, with this character's real values, read from the same engine source as the open
block. No conditions on the line. No triangle on the Create screen. More values may come later, after user feedback:
keep the list in one place, build nothing for it. **(lead, on the card, not overturned)** The app remembers open or
collapsed while it runs and starts open at each app start; the encumbrance word is the short form ("Light").

**D-15. The menu is always at the top left (CODEX-50).** On every screen. This replaces the "top-right" part of
`../stc-40-pf-sheet-design/decisions.md §24.10`. **(lead)** The dropdown of the moved menu opens to the right; the menu
covers no heading and no button on any screen.

**D-16. Cancel goes back to the open character (CODEX-52).** Menu → Open → Cancel shows the character that was open,
not the main screen. **(lead)** The way back to a campaign is kept: a character opened from a campaign, after Open and
Cancel, still closes back to the campaign. If the open character was deleted on the Load screen, Cancel goes to the
main screen.

## Campaign screens

**D-17. Campaign Manager screen (CODEX-51).** The big open button becomes a static display. It stays where the button
is now. Only the text changes: it reads "Campaign Manager". The gradient and the art stay. The "Campaign Manager"
heading above the list goes away. An **Open campaign** button goes in the bottom bar between New campaign and Open
folder. **(lead)** That button is disabled when no campaign is selected; no double-click to open.

**D-18. Adventure Log view pane (CODEX-49).** A pane to the right of the list of recaps. A click on an entry shows
that recap in the pane. The pane is **read-only**. With no entry selected it shows the **latest recap** (the first row
of the list as it is ordered today). **(lead)** In a narrow window the pane goes below the list.

**D-19. The In-game date column (CODEX-49).** Much smaller. A **per-campaign** option, saved in `campaign.json`, shows
or hides it; the option is in the Edit Campaign and the Create Campaign dialogs. **Hidden by default, for a new
campaign and for a campaign made before this change.** **(lead)** The option hides the column only; the date stays in
each recap file.

**D-20. Add, Edit, Delete (CODEX-49).** The "+" button goes away. In its place: three buttons, Add, Edit, Delete.
Edit opens the editor **in the pane**, in place of the read-only view. **(lead)** While the editor is open the Edit
button reads Done, and Done goes back to the read-only view. Edit and Delete act on the shown entry and are disabled
when the log is empty. Add keeps what "+" does today.

**D-21. Delete asks first (CODEX-49).** The question is: "Are you sure? This will delete for all users." **(lead)**
Delete removes the recap file only; attached pictures stay, because another page can use them. After a delete the pane
shows the latest recap that is left.

## Scope and method

**D-22. Frontend files, with one named exception (CODEX-42; lead).** The operator's rule: this package must be able to
run beside STC-48, so it keeps to frontend files. The gear work, the sheet work and the Campaign Manager screen write
only under `apps/desktop/src/`. **The exception is two cards, E5.2 and E5.3**, which the operator's own later rulings
need (a saved campaign option; a delete). They write four backend files, none of which STC-48 writes
(`risks-and-open-questions.md §4` has the measured partition). No card writes
`apps/desktop/src-tauri/src/character_hub.rs`, `equipment_catalog.rs` or `spell_catalog.rs`. A swap is two calls of
the existing move command from the frontend, not a new backend command.

**D-23. Unit tests per card; one full check (operator, standing, 2026-12-10).** *Unit tests per cause, ONE full suite
at the end.* Each card runs the frontend unit tests and the type check, and its own backend tests where it has any.
The full `scripts/verify.sh` and the UI smoke run once, in E6.2. E6.2 is the only card that writes the UI smoke
spec file.

**D-24. Model tiers (lead).** Per the operator's global rule of 2026-09-29: Opus 5.5 is the standard workhorse; Sonnet
5.5 for well-specified mechanical work; Haiku 4.5 for narrow housekeeping. The tier of each card is in
`epic-breakdown.md §1`. Every `agent()` call sets its `model` on the same line.

**D-25. `needs-todd` stops what depends on the card, not the whole run (lead; same reading as STC-48 D-11).** A
question stops every card that depends on the blocked card and the closure; a card in another lane continues. It
authorises no cycle to go past the blocked card.

**D-26. The YouTrack process is itself a result of this run (operator, 2026-12-09).** Every agent logs a retro `note`
with tag `youtrack` each time a YouTrack step works, fails, needs a workaround or costs time; E7.2 has a required
section built from those events; E7.1 fails if the section is missing.

**D-27. Names (lead).** The repo is public. No third-party game name in work this package makes, except PF and SF. No
package or tranche name in code, tests or file names. `scripts/name_term_guard.py --scan-stdin` runs on each diff.

**D-28. Closed bundles are not reopened.** STC-40, STC-41 and STC-42 built the screens this package changes. A fault
found in their work becomes a card here (`stc-lifecycle-routing`).

**D-29. Rule-pack characters: find and keep (CODEX-80).** Operator, 2026-12-11: this defect goes into STC-49. A
character made from a rule pack was lost on Close before the last step, and a saved one showed only on the pack's own
build screen. **(lead)** Saved pack characters show in the home screen Load list, each with its pack's name, and open
from there. **(lead)** Close before the save asks first ("Close and lose this character?"); no draft is kept. The
operator was asked both points and answered only the package; these two are the lead's picks. Frontend files only: the
list, load and save commands exist. The cause was read from the code at `2d30b76c08`; the app was not run.

**D-30. The first step of a go is a pull from `develop` (operator, 2026-12-11).** *"let's make step 1 of a go command
to do a pull from the develop branch to the worktree."* Before any other launch check and before any card, the lead
brings `origin/develop` into the `tranche-49` worktree. **(lead)** By merge, not rebase: the same command is then safe
at a resume, when the branch is already on origin and a rebase would need a forced push, which is never allowed. A
conflict stops the launch.

**D-31. Unattended run; a merge conflict at go is the lead's to solve (operator, 2026-12-11).** *"if there is a merge
conflict, you should address it autonomously, and then start the run. i'm on the road and can't answer questions.
Even if i were able to, all my answers would be - go figure it out."* This replaces the last sentence of D-30 (a
conflict no longer stops the launch) and D-25 for this run: a `needs-todd` question no longer waits; the lead or the
card's agent decides, flags the decision on the card with the tag, and continues. The limits that stay are listed in
`workflow-instruction.md §2` (the unattended-mode note). The operator reads the flagged decisions after the run:
YouTrack search `tag: todd-review` (D-32).

**D-32. Two tags, two meanings (operator, 2026-12-14; passed on by the STC-48 lead session).** `needs-todd` = the
card **waits** for the operator's answer; the comment holds a question. `todd-review` = an agent **decided without
the operator**; the comment starts with `Decided without the operator, may be overturned:`; work goes on. Never use
`needs-todd` for a decision already made. Same text: `docs/stc/stc-48-paizo-books-first-ten/workflow-instruction.md`
§2.5 on `tranche-48`. On 2026-12-14 the lead moved the 9 cards of this package that carried `needs-todd`
(CODEX-56, 58, 64, 69, 72, 73, 106, 107, 108; each one a decision already made) to `todd-review`; read back with
`project: CODEX tag: needs-todd` (0 cards). An agent already running may still set `needs-todd`; the lead sorts it
at the reconcile.

**The decision is the first thing on the card (operator, 2026-12-14, second message through the STC-48 lead:
*"that only works when it's clear what decision was made without me."*).** Whoever sets `todd-review` also puts
this block at the **top of the card's description**, in short plain sentences (the operator reads on a phone):

```
> **TODD REVIEW: decided without you (<date>). Work goes on.**
> **Decision:** ...
> **Other options:** ...
> **If you overturn it:** ...
> **To agree:** remove the tag `todd-review`. **To overturn:** write a comment.
```

One block per card; a later decision on the same card goes into the same block. A `needs-todd` card gets the same
block with the title `TODD: this card waits for your answer` and the lines Question, Options, My pick. Done on the
9 cards above on 2026-12-14 (each description read back). For a card that an agent tags without the block, the lead
writes the block at the reconcile.
