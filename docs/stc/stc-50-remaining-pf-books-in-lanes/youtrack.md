---
title: STC-50 — YouTrack card map
artifact_type: board-map
bundle_id: STC-50
date: 2026-12-22
---

# STC-50 — YouTrack card map

YouTrack holds the status; this file holds the map. Server `https://trantor.youtrack.cloud`, project `CODEX`, board
`Codex STC-50` (agile `218-16`, sprint `233-15` "STC-50"; columns Open, In Progress, Done, Verified; swimlanes off;
shared with `todd`, read and update). Made by REST on 2026-12-22; it worked.

## 1. Epic and intake

| Card | What |
|---|---|
| CODEX-201 | Epic: STC-50, the remaining PF books, one lane per book |
| CODEX-202 | Intake (`Feature`, tag `STC-50-intake`): points at `docs/stc/stc-50-intake.md`; closed `Done` with a comment naming the epic |

Tags made at build, both shared with `todd`: `STC-50-intake`, `STC-50-todo`.

## 2. Work cards (subtasks of CODEX-201, on the sprint, `relates to` CODEX-202)

| Card | YouTrack | Tier | Depends on |
|---|---|---|---|
| P0 Pilot, 2 lanes | CODEX-203 | sonnet | — |
| B1 Lane tool | CODEX-204 | opus | — |
| B2 Generated registration lists | CODEX-205 | opus | B1 |
| B3 Count command | CODEX-206 | opus | B2 |
| B4 PR workflows | CODEX-207 | opus | — |
| B5 Quick-stage list | CODEX-208 | opus | — |
| J1 … J13 Batch joins | CODEX-209 … CODEX-221 | opus | J1: B2, B3, B4, B5 and its book cards; J(n): J(n-1) and its book cards |
| Z1 Closure | CODEX-222 | opus | J13 (or the last started batch) |
| 129 book lanes | CODEX-223 … CODEX-352 (not CODEX-345); per book: `content-unit-inventory.md §2` | sonnet | B1 and P0 (the 2 pilot books: `relates to` P0 instead) |

Check: `subtask of: CODEX-201` returns 149 cards (20 + 129); the sprint holds 151 (149 + epic + intake). Both read
back on 2026-12-22.

## 3. The book-card loop (re-runnable)

Reads the book table; makes a missing card, links it, puts it on the sprint; prints `id card`. A card whose exact
summary exists is not made again. Run from the repo root. Never print the key.

```bash
# Book cards from the book table. Re-runnable: a card whose exact summary exists is not made again.
yt(){ curl -sS -m 30 -H "$(jq -r '"Authorization: "+.mcpServers.youtrack.headers.Authorization' ~/.claude.json)" -H 'Content-Type: application/json' "$@"; }
B=https://trantor.youtrack.cloud/api
P=docs/stc/stc-50-remaining-pf-books-in-lanes
cmd(){ yt "$B/commands" -d "$(jq -n --arg q "$2" --arg i "$1" '{query:$q,issues:[{idReadable:$i}]}')" >/dev/null; }
J=(- CODEX-209 CODEX-210 CODEX-211 CODEX-212 CODEX-213 CODEX-214 CODEX-215 CODEX-216 CODEX-217 CODEX-218 CODEX-219 CODEX-220 CODEX-221)
awk -F' *\\| *' '/^\| [0-9]+ \|/{print $3, $4, $8}' "$P/content-unit-inventory.md" | while read -r id path batch; do
  s="Book lane: $id"
  c=$(yt -G "$B/issues" --data-urlencode "query=project: CODEX subtask of: CODEX-201 \"$s\"" --data-urlencode 'fields=idReadable,summary' \
      | jq -r --arg s "$s" '.[]|select(.summary==$s)|.idReadable' | head -1)
  if [ -z "$c" ]; then
    d="STC-50 book lane. PCGen path \`${path//\`/}\`, batch $batch. Criterion: \`$P/epic-breakdown.md\` §3 (L1-L6). Row: \`$P/content-unit-inventory.md\` §2."
    c=$(yt "$B/issues?fields=idReadable" -d "$(jq -n --arg s "$s" --arg d "$d" '{project:{id:"0-2"},summary:$s,description:$d}')" | jq -r .idReadable)
    cmd "$c" "Type Task State Open subtask of CODEX-201 relates to CODEX-202"
    case "$id" in dragon_empires_gazetteer|pathfinder_society_field_guide) cmd "$c" "relates to CODEX-203";;
      *) cmd "$c" "depends on CODEX-203"; cmd "$c" "depends on CODEX-204";; esac
    cmd "${J[$batch]}" "depends on $c"
    iid=$(yt "$B/issues/$c?fields=id" | jq -r .id)
    yt "$B/agiles/218-16/sprints/233-15/issues?fields=idReadable" -d "{\"id\":\"$iid\",\"\$type\":\"Issue\"}" >/dev/null
  fi
  echo "$id $c"
done
```

On 2026-12-22 one call of 130×7 timed out (`curl: (28)`): `CODEX-265` missed `depends on CODEX-203`; added by hand and
read back. After a run, read back the inward `Depend` count of every book card (2, or 0 for the pilot books).

## 4. Todo cards

A todo entry (`todo.md`, decisions D-2) gets one `Task` with tag `STC-50-todo`, `relates to CODEX-201`, summary
`Todo T-<n>: <what>`. It is **not** a subtask and not on the board, so the board can close with only `Done` and
`Verified`. T-1 = CODEX-345.

## 5. States

`Open` → `In Progress` (agent starts) → `Done` (check passes). `Verified` is the operator's. A book card of an
unstarted batch leaves the Epic and the board by the operator's word after 2026-12-25.
