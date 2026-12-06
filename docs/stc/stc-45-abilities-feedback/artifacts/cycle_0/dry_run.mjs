// Dry run of the run script (E0.3 acceptance): a board row added AFTER generation must be dispatched.
//   node docs/stc/stc-45-abilities-feedback/artifacts/cycle_0/dry_run.mjs [workflow.js]   (from the repo root)
// It copies kanban.md and epic-breakdown.md to a scratch folder, adds two probe rows there (E0.98, no dependency;
// E0.99, depends on E0.98) and their sections, so the proof does not hang on any real row's status, and runs the already-generated workflow.js with { dryRun: true }. agent() is a stand-in:
// the board agent's answer is what `gen_workflow.py --board-json --pkg <scratch>` prints (the command the real
// board agent runs against origin/tranche-45); a work agent is never called in a dry run. Exit 0 only when the
// log holds `DRY dispatch E0.99`, and a second (live-path) run in which the stand-in returns `partial` for E0.98
// holds E0.99 back (`waits on E0.98`) and calls no work agent for it. Every agent() call must carry a model.
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'

const PKG = 'docs/stc/stc-45-abilities-feedback'
const HERE = `${PKG}/artifacts/cycle_0`
const WF = process.argv[2] || `${HERE}/workflow.js`
const PROBE = 'E0.99'
const FIRST = 'E0.98'

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'board-'))
fs.writeFileSync(`${dir}/kanban.md`, fs.readFileSync(`${PKG}/kanban.md`, 'utf8') +
  `| ${FIRST} | Dry-run probe row added after generation | sonnet | todo | — | main | no | — | A | |\n` +
  `| ${PROBE} | Dry-run probe row added after generation | sonnet | todo | ${FIRST} | main | no | — | A | |\n`)
fs.writeFileSync(`${dir}/epic-breakdown.md`, fs.readFileSync(`${PKG}/epic-breakdown.md`, 'utf8') +
  `\n### ${FIRST} — dry-run probe row (sonnet; no cargo)\nA row the generator never saw.\n` +
  `\n### ${PROBE} — dry-run probe row (sonnet; no cargo)\nA row the generator never saw.\n`)

const lines = []
const log = (m) => { lines.push(String(m)); console.log(m) }
const parallel = (fns) => Promise.all(fns.map((f) => f()))
const agent = async (prompt, opts) => {
  if (!opts || !opts.model) throw new Error(`agent() without a model: ${opts && opts.label}`)
  log(`agent(model ${opts.model}) ${opts.label}`)
  if (String(opts.label).startsWith('board')) {
    return JSON.parse(execFileSync('python3', ['-I', `${HERE}/gen_workflow.py`, '--board-json', '--pkg', dir], { encoding: 'utf8' }))
  }
  if (String(opts.label).startsWith(`${FIRST} `)) return { status: 'partial', summary: 'stand-in partial' }
  return { status: 'complete', summary: 'stand-in' }
}

const src = fs.readFileSync(WF, 'utf8').replace(/^export const meta/m, 'const meta')
const AsyncFunction = (async () => {}).constructor
const run = (args) => new AsyncFunction('args', 'agent', 'parallel', 'log', src)(args, agent, parallel, log)
const out = await run({ dryRun: true, runTag: 'dry' })
console.log(JSON.stringify({ complete: out.complete && out.complete.length, notDispatched: out.notDispatched }, null, 1))
const hit = lines.some((l) => l.startsWith(`DRY dispatch ${PROBE} `))
console.log(hit ? `PASS: ${PROBE} (added after generation) was dispatched` : `FAIL: ${PROBE} (added after generation) was not dispatched`)

log(`--- live path, ${FIRST} returns partial (only the two probe rows in the run) ---`)
const from = lines.length
const ids = [FIRST, PROBE]
const live = await run({ runTag: 'dry-partial', only: ids, retries: 0 })
fs.rmSync(dir, { recursive: true })
console.log(JSON.stringify({ stopped: live.stopped.map((r) => `${r.id}: ${r.status}`), notDispatched: live.notDispatched }, null, 1))
const held = live.notDispatched.includes(`${PROBE}: waits on ${FIRST}`) &&
  lines.slice(from).some((l) => l.startsWith(`agent(model sonnet) ${FIRST} `)) &&
  !lines.slice(from).some((l) => l.startsWith(`agent(model `) && l.includes(` ${PROBE} `))
console.log(held ? 'PASS: a partial card holds its dependants back' : 'FAIL: a dependant of a partial card was dispatched or not reported')
process.exit(hit && held ? 0 : 1)
