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

## Items found in UI testing

The operator adds items here, or files a YouTrack card (project `CODEX`, type `Feature` or `Bug`) with the tag
`STC-51-intake`. One row per item: what the operator saw, where (screen, character, book), and what is expected.

| # | Screen | What was seen | What is expected | Card |
|---|---|---|---|---|
| 1 | Load character (`apps/desktop/src/characterHub/LoadCharacterScreen.tsx`) | Rule-pack characters are below a line, apart from the default characters and the imported character. They have their own Open button. They cannot be selected for load, delete, preview or the other actions. | *"That is wrong. There should be no difference."* A rule-pack character is one row like every other character: same list, same selection, same actions. | none yet |
| 2 | PCGen import, then the character in Codex | The operator imported "a couple" of characters and sees "obvious differences" from PCGen. Which characters and which values: **OPEN Q5**. | *"After the import they look the same in codex unless there is an obvious bug in the pcgen code."* | none yet |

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

## Open questions

- **OPEN Q2. Which build does the operator test?** Lead's pick: the newest alpha from `develop`
  (`gh release list --limit 3`). Each item then names the build it was seen on.
- **OPEN Q3. Do the waiting cards below join STC-51?** Lead's pick: only those a user sees on a screen or on the
  printed sheet (CODEX-424, CODEX-150, CODEX-143, CODEX-135). The converter and tool cards wait for a later package.
- **OPEN Q5. Item 2: which characters, and what differs?** The lead needs the `.pcg` files the operator imported
  (and their PCGen output sheet, if at hand) and one or two examples of a wrong value.
- **OPEN Q6. Ruling 1: how deep is "no difference" for packs?** (1) same list and same actions; (2) also one save
  store and one set of commands; (3) also one build screen and one print path. Lead's pick: 2. First rough measure
  (name searches, not a size): `find apps/desktop/src/packs -type f | grep -v -E 'test|fixture' | xargs wc -l | tail -1`
  -> 1219 lines in 7 files; `wc -l apps/desktop/src-tauri/src/packs/character.rs` -> 1234.
- **OPEN Q4. Refresh the graph at the end of this package?** The default is no.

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
