import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../../testSupport/asserts';
import { BuildPieceView, StepScreen } from './BuildPieces';
import { answerToSend, chosenMethod, emptyAnswer, pointsLeft, type BuildPiece, type BuildStep, type StepAnswer } from './buildSteps';

/**
 * The build screens' pieces (technical-design §7.8, docs/packs/build-steps.md): each of the six
 * pieces shows what the pack gives (options, points left by the pack's cost table, the fixed
 * values, the dice and steps printed, the kit and the priced records, the text box), a step with
 * two value methods shows only the chosen one, and the answer sent fills a point buy's untouched
 * targets at the range's low end. A static render: the app's own commands are exercised by the
 * desktop test of `build_steps` and the UI smoke row that makes the example character.
 */

const packsDir = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..', '..', '..', 'docs', 'packs');
type RawStep = Omit<BuildStep, 'pieces'> & { pieces?: (Omit<BuildPiece, 'options'> & { from?: { kind: string }; targets?: { kind: string } })[] };
const raw = JSON.parse(readFileSync(join(packsDir, 'example', 'creation_step.json'), 'utf8')) as RawStep[];
const namesOf: Record<string, string[]> = {
  calling: ['Ferryman', 'Lamplighter'],
  ability: ['Grit', 'Wits', 'Nerve'],
  item: ['Tin Lantern', 'Coil of Rope', 'Bridge Token'],
};
const costs: [number, number][] = [[1, 0], [2, 1], [3, 2], [4, 3], [5, 5], [6, 7]];
// The example pack's steps as `pack_build_steps` gives them: each piece with its offered names.
const exampleSteps: BuildStep[] = raw.map((step) => ({
  ...step,
  pieces: step.pieces?.map((p) => ({
    ...p,
    options: namesOf[(p.from ?? p.targets)?.kind ?? ''] ?? [],
    ...(p.piece === 'point_buy' ? { costs } : {}),
  })) as BuildPiece[],
}));

const html = (piece: BuildPiece, answer: StepAnswer = emptyAnswer()) =>
  renderToStaticMarkup(createElement(BuildPieceView, { piece, answer, onChange: () => undefined }));
const piece = (step: number, n: number) => exampleSteps[step].pieces![n];

function textBoxShowsAnInputWithItsAnswer() {
  const out = html(piece(0, 0), { ...emptyAnswer(), texts: { Name: 'Wren' } });
  assert(out.includes('aria-label="Name"') && out.includes('value="Wren"'), `the text box holds the typed name: ${out}`);
  const tall = html({ piece: 'text_box', name: 'Notes', lines: 3, options: [] });
  assert(tall.includes('<textarea') && tall.includes('rows="3"'), 'a box of 3 lines is a 3-row text area');
}

function pickListOffersEveryOptionAndMarksThePicked() {
  const out = html(piece(0, 1), { ...emptyAnswer(), picks: { Calling: ['Lamplighter'] } });
  assert(out.includes('type="radio"') && out.includes('Ferryman') && out.includes('Lamplighter'), 'a pick-one list is radio buttons over every option');
  assertEqual((out.match(/checked=""/g) ?? []).length, 1, 'one option is checked');
  const gear = html(piece(1, 1));
  assert(gear.includes('type="checkbox"') && gear.includes('Pick 2: fits in your pack frame'), `a pick-two list is checkboxes with its limit printed: ${gear}`);
}

function pointBuyShowsPointsLeftByTheCostTable() {
  const buy = piece(1, 0) as Extract<BuildPiece, { piece: 'point_buy' }>;
  assertEqual(pointsLeft(buy, {}), 8, 'every ability at 1 costs 0 of 8');
  assertEqual(pointsLeft(buy, { Grit: 4, Wits: 3, Nerve: 4 }), 0, 'Grit 4, Wits 3 and Nerve 4 cost 3 + 2 + 3 of 8');
  const out = html(buy, { ...emptyAnswer(), values: { Grit: 4, Wits: 3, Nerve: 3 } });
  assert(out.includes('Points left: 1 of 8'), `3 + 2 + 2 of 8 spent, 1 left: ${out}`);
  assert(out.includes('aria-label="Raise Grit"') && out.includes('aria-label="Lower Nerve"'), 'a raise and a lower button per target');
  assert(/aria-label="Raise Grit" disabled/.test(out), 'Grit 4 to 5 costs 2 more points, over the 1 left: its raise is off');
}

function arrayAssignmentOffersTheFixedValuesPerTarget() {
  const out = html({ piece: 'array_assignment', name: 'Fixed Spread', values: [5, 4, 3, 2], options: ['Grit', 'Wits'] });
  assert(out.includes('Place each of 5, 4, 3, 2 on one target.'), 'the fixed values are printed');
  assertEqual((out.match(/<select/g) ?? []).length, 2, 'one choice per target');
  assert(out.includes('aria-label="Value for Wits"'), 'each choice names its target');
}

function rolledValuePrintsTheDiceAndStepsAndNeverRolls() {
  const out = html({ piece: 'rolled_value', name: 'Roll Each', count: 2, dice: '2d6', steps: ['Roll 2d6.', 'Halve it, rounding up.'], range: { min: 1, max: 6 }, options: ['Grit', 'Wits'] });
  assert(out.includes('Roll 2d6 and type 2 value'), `the dice and the count print: ${out}`);
  assert(out.includes('<li>Roll 2d6.</li>') && out.includes('<li>Halve it, rounding up.</li>'), 'the steps print in order');
  assert(out.includes('type="number"') && !/roll<\/button>/i.test(out), 'a typed box per target and no roll button');
}

function kitOrMoneyOffersTheKitOrThePricedRecords() {
  const kit: BuildPiece = {
    piece: 'kit_or_money',
    name: 'Starting Gear',
    options: [],
    kit: { text: 'The kit your calling lists.' },
    money: { amount: 4, unit: 'pennies', buys: [{ kind: 'item', count: 2 }] },
    shop: [
      { kind: 'item', name: 'Tin Lantern', price: 3 },
      { kind: 'item', name: 'Coil of Rope', price: 1 },
    ],
  };
  const none = html(kit);
  assert(none.includes('Take the kit: The kit your calling lists.') && none.includes('Buy with 4 pennies'), `both options show: ${none}`);
  assert(!none.includes('Tin Lantern'), 'the shop shows only once the money is chosen');
  const buying = html(kit, { ...emptyAnswer(), picks: { 'Starting Gear': ['Tin Lantern'] } });
  assert(buying.includes('Spent 3 of 4') && buying.includes('Coil of Rope'), `the spend and the priced records show: ${buying}`);
  assert(buying.includes('At most 2 item.'), 'the budget\'s limits print');
}

function aStepWithTwoMethodsShowsOnlyTheChosenOne() {
  const step: BuildStep = {
    name: 'Abilities',
    order: 2,
    pieces: [
      piece(1, 0),
      { piece: 'array_assignment', name: 'Fixed Spread', values: [3, 2, 1], options: ['Grit', 'Wits', 'Nerve'] },
    ],
  };
  const unchosen = renderToStaticMarkup(createElement(StepScreen, { step, answer: emptyAnswer(), onChange: () => undefined }));
  assert(unchosen.includes('Use one method') && !unchosen.includes('data-build-piece'), 'no method shown until one is chosen');
  const chosen = { ...emptyAnswer(), method: 'Fixed Spread' };
  assertEqual(chosenMethod(step, chosen)?.name, 'Fixed Spread', 'the chosen method');
  const out = renderToStaticMarkup(createElement(StepScreen, { step, answer: chosen, onChange: () => undefined }));
  assert(out.includes('data-build-piece="array_assignment"') && !out.includes('data-build-piece="point_buy"'), 'only the chosen method shows');
}

function theExampleStepsRenderInOrderWithTheirText() {
  const first = renderToStaticMarkup(createElement(StepScreen, { step: exampleSteps[0], answer: emptyAnswer(), onChange: () => undefined }));
  assert(first.includes('Name your wayfarer and pick a calling.'), 'the step\'s rule text shows at the top');
  assert(first.indexOf('data-build-piece="text_box"') < first.indexOf('data-build-piece="pick_list"'), 'pieces top to bottom in the pack\'s order');
}

function theSentAnswerFillsUntouchedPointBuyTargets() {
  const sent = answerToSend(exampleSteps[1], { ...emptyAnswer(), values: { Grit: 4 }, picks: { Gear: ['Tin Lantern'] } });
  assertEqual(JSON.stringify(sent.values), JSON.stringify({ Grit: 4, Wits: 1, Nerve: 1 }), 'untouched targets go at range.min');
  assertEqual(JSON.stringify(sent.picks), JSON.stringify({ Gear: ['Tin Lantern'] }), 'the picks pass as given');
  const text = { ...emptyAnswer(), texts: { Name: 'Wren' } };
  assert(answerToSend(exampleSteps[0], text) === text, 'a step with no value method sends its answer as it is');
}

textBoxShowsAnInputWithItsAnswer();
pickListOffersEveryOptionAndMarksThePicked();
pointBuyShowsPointsLeftByTheCostTable();
arrayAssignmentOffersTheFixedValuesPerTarget();
rolledValuePrintsTheDiceAndStepsAndNeverRolls();
kitOrMoneyOffersTheKitOrThePricedRecords();
aStepWithTwoMethodsShowsOnlyTheChosenOne();
theExampleStepsRenderInOrderWithTheirText();
theSentAnswerFillsUntouchedPointBuyTargets();
console.log('buildPieces.test.ts: all assertions passed');
