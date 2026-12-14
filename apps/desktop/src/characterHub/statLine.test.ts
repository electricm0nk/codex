import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { readFileSync } from 'node:fs';
import { assert, assertEqual } from '../testSupport/asserts';
import type { EncumbranceDto } from '../boundary/loadCreateCharacter';
import type { ExplanationDto } from '../boundary/loadSavedCharacterDetail';
import { SquareBlock } from './panels/SquareBlock';
import {
  NAME_BOX_STYLE,
  STAT_LINE,
  StatBlockToggle,
  StatLine,
  isStatBlockOpen,
  rememberStatBlockOpen,
  statLineEntries,
  type StatSources,
} from './statLine';

// The sheet's stat block collapses to one line (HP, Initiative, AC, Encumbrance). The line and the
// open block read one set of engine values; rendered to static markup, there is no DOM here.

const INITIATIVE: ExplanationDto = { id: 'initiative.total', value: 6, detail: 'Initiative +6: Dexterity +2; Improved Initiative +4.' } as ExplanationDto;

const LIGHT_LOAD: EncumbranceDto = {
  totalCarriedWeightLbs: 29,
  totalCarriedCostGp: 115,
  lightMaxLbs: 76,
  mediumMaxLbs: 153,
  heavyMaxLbs: 230,
  remainingLbs: 201,
  level: 'Light',
  loadArmorCheckPenalty: 0,
  perItem: [],
  unresolvedItemIds: [],
};

const ONE_CHARACTER: StatSources = { hp: 115, initiative: INITIATIVE, ac: 19, encumbrance: LIGHT_LOAD };

const text = (html: string) => html.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim();
const sheetSource = readFileSync(new URL('./CharacterSheet.tsx', import.meta.url), 'utf8');

function verifiesTheLineAndTheOpenBlockGiveTheSameFourValues() {
  const values = Object.fromEntries(statLineEntries(ONE_CHARACTER).map((entry) => [entry.label, entry.value]));
  assertEqual(JSON.stringify(values), JSON.stringify({ HP: '115', Initiative: '+6', AC: '19', Encumbrance: 'Light' }), 'the four values');
  // The open block, drawn from the same sources, shows each value the line shows.
  const block = text(renderToStaticMarkup(createElement(SquareBlock, { ...ONE_CHARACTER, conditions: [] })));
  assert(/Hit Points 115\b/.test(block), `open block HP: ${block}`);
  assert(block.includes('Initiative +6'), `open block initiative: ${block}`);
  assert(block.includes('Encumbrance Light Load'), `open block encumbrance (the line drops " Load"): ${block}`);
  // One source on the sheet: the open block and the line both read the one `stats` object.
  assert(sheetSource.includes('const stats: StatSources = {'), 'the sheet builds one StatSources');
  for (const prop of ['hp={stats.hp}', 'initiative={stats.initiative}', 'encumbrance={stats.encumbrance}', 'ac={stats.ac}', '<StatLine stats={stats}']) {
    assert(sheetSource.includes(prop), `the sheet passes ${prop}`);
  }
  // Absent engine values read the same way as in the open block: never a made-up number.
  const absent = statLineEntries({ hp: null, initiative: null, ac: 10, encumbrance: undefined }).map((entry) => entry.value);
  assertEqual(absent.join('|'), 'Unknown|—|10|—', 'absent values read Unknown / em dash');
}

function verifiesTheLineLabelsAndNoCondition() {
  assertEqual(STAT_LINE.map((entry) => entry.label).join('|'), 'HP|Initiative|AC|Encumbrance', 'the one list, in order');
  const line = text(renderToStaticMarkup(createElement(StatLine, { stats: ONE_CHARACTER, open: false, onToggle: () => {} })));
  assert(line.endsWith('HP: 115 Initiative: +6 AC: 19 Encumbrance: Light'), `one line, four values: ${line}`);
  for (const word of ['Normal', 'Condition', 'Shaken']) {
    assert(!line.includes(word), `no condition on the line: ${line}`);
  }
}

function verifiesTheTriangleIsAButtonThatSaysItsState() {
  const open = renderToStaticMarkup(createElement(StatBlockToggle, { open: true, onToggle: () => {} }));
  assert(open.includes('<button') && open.includes('aria-expanded="true"') && open.includes('▾'), `open = down: ${open}`);
  const closed = renderToStaticMarkup(createElement(StatBlockToggle, { open: false, onToggle: () => {} }));
  assert(closed.includes('aria-expanded="false"') && closed.includes('◂'), `collapsed = left: ${closed}`);
  // Default open; the choice holds while the app runs (module state above the sheet).
  assertEqual(isStatBlockOpen(), true, 'starts open');
  rememberStatBlockOpen(false);
  assertEqual(isStatBlockOpen(), false, 'collapsed is remembered');
  rememberStatBlockOpen(true);
}

function verifiesTheCollapsedBoxIsTheNameBoxSize() {
  const html = renderToStaticMarkup(createElement(StatLine, { stats: ONE_CHARACTER, open: false, onToggle: () => {} }));
  assert(html.includes(`height:${NAME_BOX_STYLE.height}`), `the line box has the name box height: ${html}`);
  assert(/function IdentityPanel[\s\S]{0,200}NAME_BOX_STYLE/.test(sheetSource), 'the name box uses the same style');
  assert(sheetSource.includes('<StatBlockToggle'), 'the sheet draws the triangle');
}

function verifiesTheCreateScreenHasNoTriangle() {
  const create = readFileSync(new URL('./CreateCharacterForm.tsx', import.meta.url), 'utf8');
  assert(create.includes('<SquareBlock'), 'Create shows the block');
  assert(!create.includes('StatBlockToggle') && !create.includes('StatLine') && !create.includes('aria-expanded'), 'Create has no triangle');
  const block = renderToStaticMarkup(createElement(SquareBlock, { ...ONE_CHARACTER, conditions: [] }));
  assert(!block.includes('aria-expanded'), 'the block itself carries no triangle');
}

verifiesTheLineAndTheOpenBlockGiveTheSameFourValues();
verifiesTheLineLabelsAndNoCondition();
verifiesTheTriangleIsAButtonThatSaysItsState();
verifiesTheCollapsedBoxIsTheNameBoxSize();
verifiesTheCreateScreenHasNoTriangle();
console.log('statLine.test.ts: all assertions passed');
