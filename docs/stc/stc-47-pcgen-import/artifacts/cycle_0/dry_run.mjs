// Dry run of the wave script (C0; workflow-instruction.md §2.4 rule 9). From the package folder or the repo root:
//   node artifacts/cycle_0/dry_run.mjs   |   node docs/stc/stc-47-pcgen-import/artifacts/cycle_0/dry_run.mjs
// Runs the generated workflow.js under node with stand-in agent(), pipeline(), parallel(), phase() and log().
// The board agent's answer is `gen_workflow.py --rows` over this tree's kanban.md, with C0 set `complete` (the
// state at the first wave). Every work agent returns a passing answer after a short, fixed delay.
// Run 1: every dispatched card. It must end with all of them complete, every call with a model, at most 5 build
//   slots, 1 merge and 1 holder per lane, token and slot at a time, no unbound value in a prompt, and the lead's
//   RED in every build prompt.
// Run 2: the same wave with E4.7's build answering `partial`: every card that depends on E4.7 (directly or not)
//   gets no build agent, and the last line names it.
// Also: the generator's --rows mode exits non-zero on a tier outside its list, a dependency that is not a row,
//   and a dependency cycle.
// Does not prove a real agent obeys its prompt.
import { execFileSync, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const PKG = path.resolve(HERE, '../..')
const GEN = path.join(HERE, 'gen_workflow.py')
const kanban = fs.readFileSync(path.join(PKG, 'kanban.md'), 'utf8')
const src = fs.readFileSync(path.join(HERE, 'workflow.js'), 'utf8').replace(/^export const meta/m, 'const meta')
const BOUND = ['<card-id>', '<card>', '<epic>', '<lane>', '<tree>', '<switch>', '<stage>', '<run id>', '<base>']
const MODELS = ['fable', 'opus', 'sonnet', 'haiku']
const fails = []
const check = (ok, what) => { if (!ok) fails.push(what) }

const rowsOf = (text) => JSON.parse(execFileSync('python3', ['-I', GEN, '--rows'], { input: text, encoding: 'utf8' }))
const board = rowsOf(kanban)
board.rows.forEach((r) => { if (r.id === 'C0') r.status = 'complete' })
const byId = Object.fromEntries(board.rows.map((r) => [r.id, r]))
const dispatched = board.rows.filter((r) => r.tier !== 'lead').map((r) => r.id)
const reds = Object.fromEntries(dispatched.map((id) => [id, { cmd: 'dry', exit: 1, line: 'dry RED ' + id }]))

const run = async (forcePartial) => {
  const lines = []
  const calls = []
  const busy = { slot: {}, lane: {}, token: {}, merge: 0, build: 0 }
  const peak = { slot: 0, lane: 0, token: 0, merge: 0, build: 0 }
  const up = (m, k, d) => { m[k] = (m[k] || 0) + d; return m[k] }
  const log = (m) => lines.push(String(m))
  const phase = () => {}
  const parallel = (fns) => Promise.all(fns.map((f) => f().catch(() => null)))
  const pipeline = (items, ...stages) => Promise.all(items.map(async (item, i) => {
    let prev = item
    for (const s of stages) { try { prev = await s(prev, item, i) } catch (e) { return null } }
    return prev
  }))
  const agent = async (prompt, opts) => {
    if (!opts || !MODELS.includes(opts.model)) throw new Error('agent() without a known model: ' + (opts && opts.label))
    const [stage, id] = String(opts.label).split(' ')
    calls.push({ stage, id, model: opts.model })
    for (const b of BOUND) check(!prompt.includes(b), `unbound ${b} in the ${opts.label} prompt`)
    if (stage === 'board') return board
    const c = byId[id]
    if (stage === 'build') check(prompt.includes("THE LEAD'S RED") && prompt.includes('dry RED ' + id), `no lead's RED in the build prompt of ${id}`)
    const writer = ['build', 'fix', 'fold', 'close'].includes(stage)
    const slot = (prompt.match(/YOUR BUILD SLOT: (build-\d|none)/) || [])[1]
    const enter = (d) => {
      if (!writer) return
      peak.lane = Math.max(peak.lane, up(busy.lane, c.lane, d))
      for (const t of c.tokens) peak.token = Math.max(peak.token, up(busy.token, t, d))
      if (slot && slot !== 'none') { peak.slot = Math.max(peak.slot, up(busy.slot, slot, d)); peak.build = Math.max(peak.build, (busy.build += d)) }
      if (stage === 'fold' || stage === 'close') peak.merge = Math.max(peak.merge, (busy.merge += d))
    }
    enter(1)
    await new Promise((r) => setTimeout(r, 1 + (calls.length % 4)))
    enter(-1)
    if (stage === 'scout' || stage === 'plan') return { path: '/dry/' + stage + '.md', sha: 'dry', moved: 0 }
    if (stage === 'refute') return { refuted: false, points: 0, path: '/dry/verify.json' }
    if (stage === 'fold') return { declined: false, cardRowsLeft: 0, sha: 'dry' }
    if (stage === 'close') return { status: 'complete', sha: 'dry', onBranch: true }
    if (stage === 'build' && id === forcePartial) return { status: 'partial', declined: [], summary: 'dry partial' }
    return { status: 'complete', declined: [], sha: 'dry', pointsRead: 0, summary: 'dry' }
  }
  const AsyncFunction = (async () => {}).constructor
  const out = await new AsyncFunction('args', 'agent', 'pipeline', 'parallel', 'phase', 'log', src)(
    { runTag: 'dry', only: dispatched, reds, retries: 2 }, agent, pipeline, parallel, phase, log)
  return { out, lines, calls, peak }
}

// Run 1: the whole board.
const a = await run(null)
const last = a.lines[a.lines.length - 1]
check(a.out && a.out.open && a.out.open.length === 0, 'run 1: cards not complete: ' + (a.out && a.out.open))
check(last === `wave dry: ${dispatched.length} of ${dispatched.length} complete; not complete: none`, 'run 1: last line is ' + last)
check(a.peak.build <= 5 && a.peak.slot <= 1, `run 1: ${a.peak.build} build slots at once, ${a.peak.slot} holders of one slot`)
check(a.peak.merge <= 1 && a.peak.lane <= 1 && a.peak.token <= 1, `run 1: merge ${a.peak.merge}, lane ${a.peak.lane}, token ${a.peak.token} holders at once`)
console.log(`run 1: ${a.calls.length} agent() calls, 0 without a model; peaks: build slots ${a.peak.build}, one slot ${a.peak.slot}, merge ${a.peak.merge}, lane ${a.peak.lane}, token ${a.peak.token}`)

// Run 2: E4.7's build answers partial; its dependants are held back.
const FORCED = 'E4.7'
const behind = new Set([FORCED])
for (let grew = true; grew;) {
  grew = false
  for (const r of board.rows) if (!behind.has(r.id) && r.deps.some((d) => behind.has(d))) { behind.add(r.id); grew = true }
}
const b = await run(FORCED)
const held = [...behind].filter((id) => id !== FORCED)
const leaked = b.calls.filter((c) => c.stage === 'build' && held.includes(c.id)).map((c) => c.id)
check(leaked.length === 0, 'run 2: dependants of a partial card got a build agent: ' + leaked)
check([...behind].every((id) => b.out.open.includes(id)) && b.out.open.length === behind.size, 'run 2: open list is ' + b.out.open)
console.log(`run 2: ${FORCED} partial: ${dispatched.length - b.out.open.length} of ${dispatched.length} complete, ${b.out.open.length} stopped (${held.length} dependants held back, 0 got a build agent); ${b.calls.length} agent() calls`)
console.log('run 2 last line: ' + b.lines[b.lines.length - 1])

// The generator refuses a bad board.
const bad = {
  'a tier outside the list': kanban.replace(/(\| E0\.1 \|[^|]*\|) sonnet /, '$1 gpt '),
  'a dependency that is not a row': kanban.replace(/(\| E0\.2 \|[^|]*\|[^|]*\|[^|]*\|) C0 /, '$1 C9 '),
  'a dependency cycle': kanban.replace(/(\| E0\.4 \|[^|]*\|[^|]*\|[^|]*\|) C0 /, '$1 E0.3 '),
}
for (const [what, text] of Object.entries(bad)) {
  check(text !== kanban, `the ${what} board was not made`)
  const p = spawnSync('python3', ['-I', GEN, '--rows'], { input: text, encoding: 'utf8' })
  check(p.status !== 0, `gen_workflow.py --rows accepted ${what}`)
  console.log(`generator, ${what}: exit ${p.status}: ${(p.stderr || '').trim()}`)
}

if (fails.length) { fails.forEach((f) => console.log('FAIL: ' + f)); process.exit(1) }
console.log(last)
