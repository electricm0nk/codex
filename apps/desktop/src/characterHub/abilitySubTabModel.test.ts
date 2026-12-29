import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../testSupport/asserts';
import type { AbilityOptionDto } from '../boundary/abilities';
import { buildAbilitySubTabModel } from './abilitySubTabModel';
import { AbilitySubTabView } from './AbilitySubTab';

// SD-43 E3.3: the generic Abilities sub-tab renders granted/spent/remaining from the engine's
// `abilities.budget.<subtab>.<pool>.*` rows only. The fixture rows are deliberately inconsistent
// (granted 7, spent 2, remaining 0; three picks held): a model that did arithmetic would show 5,
// 3 or 4 somewhere. It must show exactly the row values.
const budget = [
  { id: 'abilities.budget.traits.traits.granted', value: 7, detail: 'Granted by the Traits pool' },
  { id: 'abilities.budget.traits.traits.spent', value: 2, detail: 'Held picks charged to the traits pool' },
  { id: 'abilities.budget.traits.traits.remaining', value: 0, detail: 'Granted minus spent in the traits pool' },
  { id: 'abilities.budget.traits.drawbacks.granted', value: 1, detail: 'Granted by Ultimate Campaign' },
  { id: 'abilities.budget.traits.drawbacks.spent', value: 1, detail: 'Held picks charged to the drawbacks pool' },
  { id: 'abilities.budget.traits.drawbacks.remaining', value: 9, detail: 'Granted minus spent in the drawbacks pool' },
  { id: 'feats.budget.general.granted', value: 42, detail: 'another tab' },
];
const option = (id: string, label: string, pool: string, qualified = true, unmet: string[] = [], category: string | null = null): AbilityOptionDto => ({
  id,
  label,
  pool,
  category,
  qualified,
  unmet,
});
const options = [
  option('trait:trait_acrobat', 'Acrobat', 'traits', true, [], 'Social'),
  option('trait:trait_ambitious', 'Ambitious', 'traits', false, ['one Social trait only: Acrobat is held'], 'Social'),
  option('trait:trait_axe_to_grind', 'Axe to Grind', 'traits', true, [], 'Combat'),
  option('drawback:anxious', 'Anxious', 'drawbacks'),
];
const selectedIds = ['trait:trait_acrobat', 'trait:trait_axe_to_grind', 'trait:trait_unknown'];

const model = buildAbilitySubTabModel({ subtab: 'traits', budget, options, selectedIds, search: '', qualifiedOnly: false });

assertEqual(model.pools.map((pool) => pool.id).join(), 'traits,drawbacks', 'one pool per sub-tab pool, in row order; other tabs ignored');
const traits = model.pools[0];
assertEqual(traits.granted, 7, 'granted is the granted row');
assertEqual(traits.spent, 2, 'spent is the spent row, not the 3 held picks');
assertEqual(traits.remaining, 0, 'remaining is the remaining row, not granted minus spent');
assertEqual(model.pools[1].remaining, 9, 'drawbacks remaining is its row, not 0');

// Every number anywhere in the model is a row value: nothing is computed from anything but rows.
const rowValues = new Set(budget.filter((row) => row.id.startsWith('abilities.budget.traits.')).map((row) => row.value));
const numbers: number[] = [];
const walk = (value: unknown) => {
  if (typeof value === 'number') numbers.push(value);
  else if (Array.isArray(value)) value.forEach(walk);
  else if (value !== null && typeof value === 'object') Object.values(value).forEach(walk);
};
walk(model);
assert(numbers.length >= 6, `the model carries the six pool numbers (found ${numbers.length})`);
for (const n of numbers) {
  assert(rowValues.has(n), `model number ${n} is not a budget row value`);
}
const stringNumbers = JSON.stringify(model).match(/\d+/g) ?? [];
for (const n of stringNumbers) {
  assert(rowValues.has(Number(n)), `model text number ${n} is not a budget row value`);
}

// Selected: held picks, labelled from the options; an id the engine does not list says so.
assertEqual(model.selected.map((row) => row.label).join(), 'Acrobat,Axe to Grind,trait:trait_unknown (no longer in the loaded rules)', 'selected rows in held order');
// Available: not held; Add disabled with the engine's reason.
assertEqual(model.available.map((row) => row.id).join(), 'trait:trait_ambitious,drawback:anxious', 'held picks are not offered again');
const ambitious = model.available[0];
assertEqual(ambitious.qualified, false, 'Ambitious is unqualified');
assertEqual(ambitious.addBlockedBy, 'one Social trait only: Acrobat is held', 'an unqualified option names the engine unmet reason');
assertEqual(model.available[1].addBlockedBy, null, 'drawbacks: the remaining row says 9, so Add is live');

// A full pool (remaining row 0) disables Add for a qualified option, naming the pool and its rows.
const roomless = buildAbilitySubTabModel({
  subtab: 'traits',
  budget,
  options: [option('trait:trait_bastard', 'Bastard', 'traits')],
  selectedIds: [],
  search: '',
  qualifiedOnly: false,
});
assertEqual(roomless.available[0].addBlockedBy, 'No room in the traits pool: 2 of 7 spent, 0 remaining.', 'a full pool names its rows');
// A Custom tab grant (the engine's `custom` pool row with room) keeps Add live on a full pool.
const granted = buildAbilitySubTabModel({
  subtab: 'traits',
  budget: [...budget, { id: 'abilities.budget.traits.custom.remaining', value: 1, detail: 'Granted minus spent in the custom pool' }],
  options: [option('trait:trait_bastard', 'Bastard', 'traits')],
  selectedIds: [],
  search: '',
  qualifiedOnly: false,
});
assertEqual(granted.available[0].addBlockedBy, null, 'a custom grant with room lets a pick past the full pool');
// An option the engine says replaces the held pick (E3.13: another bloodline renames the creation choice) is live in a full pool.
const swap = buildAbilitySubTabModel({
  subtab: 'traits',
  budget,
  options: [{ ...option('trait:trait_bastard', 'Bastard', 'traits'), replaces: 'trait:trait_acrobat' }],
  selectedIds: [],
  search: '',
  qualifiedOnly: false,
});
assertEqual(swap.available[0].addBlockedBy, null, 'a replacing option is not blocked for room');

// Search and the Qualified filter.
const searched = buildAbilitySubTabModel({ subtab: 'traits', budget, options, selectedIds: [], search: 'AXE', qualifiedOnly: false });
assertEqual(searched.available.map((row) => row.label).join(), 'Axe to Grind', 'search matches labels, ignoring case');
const qualifiedOnly = buildAbilitySubTabModel({ subtab: 'traits', budget, options, selectedIds: [], search: '', qualifiedOnly: true });
assert(!qualifiedOnly.available.some((row) => !row.qualified), 'Qualified hides unqualified options');
assertEqual(qualifiedOnly.available.length, 3, 'Qualified keeps the three qualified options');

// The view: the pool line, unqualified drawn differently, Add disabled with the reason as its title.
const html = renderToStaticMarkup(
  createElement(AbilitySubTabView, {
    title: 'Traits',
    model,
    search: '',
    qualifiedOnly: false,
    focusedId: 'trait:trait_ambitious',
    info: () => ({ description: 'You are ambitious.', grants: null, choices: [] }),
    busy: false,
    error: null,
    onSearch: () => undefined,
    onQualifiedOnly: () => undefined,
    onFocus: () => undefined,
    onAdd: () => undefined,
    onRemove: () => undefined,
  }),
);
assert(html.includes('Traits: 2 of 7 spent, 0 remaining'), 'the view prints the traits pool line from rows');
assert(html.includes('Drawbacks: 1 of 1 spent, 9 remaining'), 'the view prints the drawbacks pool line from rows');
assert(/data-qualified="false"[^>]*>[\s\S]*?Ambitious/.test(html), 'an unqualified option is drawn differently (data-qualified="false")');
assert(html.includes('title="one Social trait only: Acrobat is held"'), 'the disabled Add carries the engine reason');
assert(html.includes('You are ambitious.'), 'the Info pane shows the focused option');
assert(html.includes('Remove'), 'Selected rows have Remove');

// SD-43 E3.4: a Class Features option carries the engine's rule text; the Info pane prints it when the sub-tab
// has no roster of its own (info() answers null).
const talent: AbilityOptionDto = { ...option('rogue_talent:core_rulebook:class_feature:rogue_talent_fast_stealth', 'Fast Stealth', 'rogue_talent'), description: 'Move at full speed using Stealth.' };
const talentModel = buildAbilitySubTabModel({ subtab: 'class_features', budget: [], options: [talent], selectedIds: [], search: '', qualifiedOnly: false });
assertEqual(talentModel.available[0]?.description ?? '', 'Move at full speed using Stealth.', 'the option row carries the engine description');
const talentHtml = renderToStaticMarkup(
  createElement(AbilitySubTabView, {
    title: 'Class Features',
    model: talentModel,
    search: '',
    qualifiedOnly: false,
    focusedId: talent.id,
    info: () => null,
    busy: false,
    error: null,
    onSearch: () => undefined,
    onQualifiedOnly: () => undefined,
    onFocus: () => undefined,
    onAdd: () => undefined,
    onRemove: () => undefined,
  }),
);
assert(talentHtml.includes('Move at full speed using Stealth.') && !talentHtml.includes('bundled roster'), 'the Info pane prints the engine description');

// SD-43 E3.26: a class feature's parameter choice: the Info pane asks for one of the engine's values before Add, and a
// held pick naming one (`<id>|<value>`) is listed under its option's label with the value.
const minorMagic: AbilityOptionDto = {
  ...option('rogue_talent_minor_magic_choice:core_rulebook:class_feature:rogue_talent_minor_magic', 'Minor Magic', 'rogue_talent_minor_magic_choice'),
  parameter: { words: 'wizard spells of levels 0 to 0', values: ['Acid Splash', 'Light'] },
};
const minorHeld = `${minorMagic.id}|Light`;
const minorModel = buildAbilitySubTabModel({ subtab: 'class_features', budget: [], options: [minorMagic], selectedIds: [minorHeld], heldLabels: { [minorHeld]: 'Minor Magic (Light)' }, search: '', qualifiedOnly: false });
assertEqual(minorModel.selected[0]?.label ?? '', 'Minor Magic (Light)', 'a held parameter pick reads the label the engine serves');
assertEqual(minorModel.selected[0]?.pool ?? '', minorMagic.pool, 'a held parameter pick keeps its option\'s pool');

// A held GM award that names a skill reads the engine's words (`+1 Skill Rank (Bluff)`), never the saved target id.
{
  const award: AbilityOptionDto = { ...option('gm_awards:core_rulebook:ability:1_skill_rank__40f367562f28f03e', '+1 Skill Rank', 'gm_awards'), parameter: { words: 'a skill', values: ['Bluff'] } };
  const held = `${award.id}|skill:bluff`;
  const served = buildAbilitySubTabModel({ subtab: 'misc', budget: [], options: [award], selectedIds: [held], heldLabels: { [held]: '+1 Skill Rank (Bluff)' }, search: '', qualifiedOnly: false });
  assertEqual(served.selected[0]?.label ?? '', '+1 Skill Rank (Bluff)', 'the Selected row reads the served label');
  const unserved = buildAbilitySubTabModel({ subtab: 'misc', budget: [], options: [award], selectedIds: [held], search: '', qualifiedOnly: false });
  assert(!(unserved.selected[0]?.label ?? '').includes('(skill:bluff)'), 'the model builds no words from the saved target');
}
assertEqual(minorModel.available[0]?.parameter?.values.length ?? 0, 2, 'the available row carries the engine values');
const minorHtml = renderToStaticMarkup(
  createElement(AbilitySubTabView, {
    title: 'Class Features',
    model: minorModel,
    search: '',
    qualifiedOnly: false,
    focusedId: minorMagic.id,
    info: () => null,
    busy: false,
    error: null,
    onSearch: () => undefined,
    onQualifiedOnly: () => undefined,
    onFocus: () => undefined,
    onAdd: () => undefined,
    onRemove: () => undefined,
  }),
);
assert(minorHtml.includes('aria-label="Choice for Minor Magic"') && minorHtml.includes('<option value="Acid Splash">'), 'the Info pane offers the values');
assert(minorHtml.includes('title="Choose wizard spells of levels 0 to 0 first."'), 'Add waits for a value');

console.log('abilitySubTabModel tests passed');

// The prerequisites override lifts Add's block, and only when on; a full pool blocks Add either way (decisions.md §3).
{
  const full = buildAbilitySubTabModel({ subtab: 'traits', budget, options, selectedIds: [], search: '', qualifiedOnly: false });
  const lifted = buildAbilitySubTabModel({ subtab: 'traits', budget, options, selectedIds: [], search: '', qualifiedOnly: false, allowUnqualified: true });
  const row = (m: typeof full, id: string) => m.available.find((r) => r.id === id)?.addBlockedBy ?? null;
  assert(row(full, 'trait:trait_ambitious') !== null, 'off: an unqualified option blocks Add');
  assert(row(full, 'trait:trait_axe_to_grind') !== null, 'off: a full pool blocks Add');
  assert(row(full, 'trait:trait_ambitious') !== row(lifted, 'trait:trait_ambitious') && (row(lifted, 'trait:trait_ambitious') ?? '').startsWith('No room in the traits pool'), 'on: the prerequisite no longer blocks it; the full pool does');
  assert(row(lifted, 'trait:trait_axe_to_grind') !== null, 'on: a full pool still blocks Add');
}

// A repeatable pick (PCGen `MULT:YES`, the engine's `repeatable`) held twice is one Selected row reading `x2`, with an
// Add that takes one more copy and a Remove that takes one away; a pick the engine does not mark repeatable has no Add.
{
  const twice: AbilityOptionDto = { ...option('rogue_talent:core_rulebook:class_feature:rogue_talent_minor_magic', 'Minor Magic', 'rogue_talent'), repeatable: true };
  const once = option('rogue_talent:core_rulebook:class_feature:rogue_talent_fast_stealth', 'Fast Stealth', 'rogue_talent');
  const talentBudget = [
    { id: 'abilities.budget.class_features.rogue_talent.granted', value: 3 },
    { id: 'abilities.budget.class_features.rogue_talent.spent', value: 3 },
    { id: 'abilities.budget.class_features.rogue_talent.remaining', value: 0 },
  ];
  const repeated = buildAbilitySubTabModel({ subtab: 'class_features', budget: talentBudget, options: [twice, once], selectedIds: [twice.id, once.id, twice.id], search: '', qualifiedOnly: false });
  assertEqual(repeated.selected.map((row) => `${row.label}:${row.copies}`).join(), 'Minor Magic:2,Fast Stealth:1', 'one row per held pick, its copies counted');
  assertEqual(repeated.selected[0].addBlockedBy, 'No room in the rogue_talent pool: 3 of 3 spent, 0 remaining.', 'a full pool blocks the copy Add, naming its rows');
  assertEqual(repeated.selected[1].addBlockedBy, 'The engine does not mark Fast Stealth repeatable.', 'a pick that is not repeatable has no copy Add');
  const roomy = buildAbilitySubTabModel({ subtab: 'class_features', budget: [], options: [twice], selectedIds: [twice.id, twice.id], search: '', qualifiedOnly: false });
  assertEqual(roomy.selected[0].addBlockedBy, null, 'with room, the copy Add is live');
  const view = createElement(AbilitySubTabView, {
    title: 'Class Features',
    model: roomy,
    search: '',
    qualifiedOnly: false,
    focusedId: null,
    info: () => null,
    busy: false,
    error: null,
    onSearch: () => undefined,
    onQualifiedOnly: () => undefined,
    onFocus: () => undefined,
    onAdd: () => undefined,
    onRemove: () => undefined,
  });
  const repeatedHtml = renderToStaticMarkup(view);
  assert(repeatedHtml.includes('Minor Magic x2'), `the held row reads x2: ${repeatedHtml}`);
  assert(repeatedHtml.includes('aria-label="Add another Minor Magic"'), 'the held row carries an Add');
  assert(repeatedHtml.includes('aria-label="Remove one Minor Magic"'), 'the held row carries a Remove');
  const onceHtml = renderToStaticMarkup(
    createElement(AbilitySubTabView, { title: 'Class Features', model: repeated, search: '', qualifiedOnly: false, focusedId: null, info: () => null, busy: false, error: null, onSearch: () => undefined, onQualifiedOnly: () => undefined, onFocus: () => undefined, onAdd: () => undefined, onRemove: () => undefined }),
  );
  assert(!onceHtml.includes('Fast Stealth x1') && !onceHtml.includes('aria-label="Add another Fast Stealth"'), 'a single, non-repeatable pick shows no count and no copy Add');
}
