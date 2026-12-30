import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../testSupport/asserts';
import { readFeatBudget } from './characterProgression';
import { ABILITY_SUB_TABS, AbilitiesTab } from './AbilitiesTab';
import { FeatsTab, SHEET_TABS } from './CharacterSheet';
import { AbilitySubTabView } from './AbilitySubTab';
import { buildAbilitySubTabModel } from './abilitySubTabModel';

// SD-43 E3.1 (operator ruling Q-22.3, 2026-11-22): the Feats tab is renamed Abilities; Feats is one of
// its seven sub-tabs, in PCGen's order (technical-design.md §3.3).
const PCGEN_ORDER = ['Feats', 'Racial Abilities', 'Traits', 'Archetype', 'Background', 'Class Features', 'Misc'];
assertEqual(ABILITY_SUB_TABS.join(), PCGEN_ORDER.join(), 'seven sub-tabs in PCGen order');

const tabs: readonly string[] = SHEET_TABS;
assert(tabs.includes('Abilities') && !tabs.includes('Feats'), `the top tab is Abilities, not Feats: ${tabs.join(', ')}`);

// The Feats sub-tab is today's FeatsTab: it renders the engine's budget line, read from rows only.
const featBudget = readFeatBudget([
  { id: 'feats.budget.general.granted', value: 2 },
  { id: 'feats.budget.general.spent', value: 1 },
  { id: 'feats.budget.general.remaining', value: 1 },
]);
assert(featBudget.pools.length > 0, 'the fixture rows build a feat pool');
const budgetLine = featBudget.pools.map((pool) => `${pool.label}: ${pool.spent} of ${pool.granted}`).join(' · ');
const feats = createElement(FeatsTab, {
  selectedFeats: [],
  chosenFeatTargets: [],
  featBudget,
  grantedFeats: [{ id: 'feat.granted.improved_critical', name: 'Improved Critical', source: 'granted by the worn Bracers of Falcons Aim' }],
  admitted: [],
  onAddFeat: () => undefined,
  onRemoveFeat: () => undefined,
});
const html = renderToStaticMarkup(
  createElement(AbilitiesTab, {
    panels: { Feats: feats, 'Racial Abilities': null, Traits: null, Archetype: null, Background: null, 'Class Features': null, Misc: null },
  }),
);

// The sub-tab bar lists the seven labels, in order.
const labels = [...html.matchAll(/role="tab"[^>]*>([^<]+)<\/button>/g)].map((match) => match[1]);
assertEqual(labels.join(), PCGEN_ORDER.join(), 'the sub-tab bar renders the seven labels in order');
assert(html.includes('aria-selected="true"') && /aria-selected="true"[^>]*>Feats</.test(html), 'Feats is the sub-tab open by default');
assert(html.includes(budgetLine), `the Feats sub-tab renders the feat budget line "${budgetLine}"`);
assert(html.includes('Add Feat'), 'the Feats sub-tab keeps its Add Feat control');
// A feat a held record grants shows as its own line naming the source, beside the chosen feats.
assert(html.includes('Improved Critical') && html.includes('granted by the worn Bracers'), 'the Feats sub-tab shows a granted feat line naming its item');

// SD-43 E3.9: every sub-tab has its engine (Traits E3.2/E3.3, Class Features E3.4, Racial Abilities E3.6,
// Archetype E3.7, Background and Misc E3.9): none renders a pending-engine notice; each shows its panel.
for (const name of PCGEN_ORDER) {
  const sub = renderToStaticMarkup(
    createElement(AbilitiesTab, {
      initial: name as (typeof ABILITY_SUB_TABS)[number],
      panels: { Feats: 'P-Feats', 'Racial Abilities': 'P-Racial Abilities', Traits: 'P-Traits', Archetype: 'P-Archetype', Background: 'P-Background', 'Class Features': 'P-Class Features', Misc: 'P-Misc' },
    }),
  );
  assert(sub.includes(`P-${name}`) && !sub.includes('engine card'), `${name}: its panel and no pending-engine notice`);
}

// The Starfinder sheet mounts the same bar with only the sub-tabs its engine serves (Class Features):
// the bar lists just those, opens on the first, and renders its panel.
const starfinder = renderToStaticMarkup(createElement(AbilitiesTab, { names: ['Class Features'], panels: { 'Class Features': 'P-SF-Class Features' } }));
const starfinderLabels = [...starfinder.matchAll(/role="tab"[^>]*>([^<]+)<\/button>/g)].map((match) => match[1]);
assertEqual(starfinderLabels.join(), 'Class Features', 'a named sub-tab list renders only those sub-tabs');
assert(/aria-selected="true"[^>]*>Class Features</.test(starfinder) && starfinder.includes('P-SF-Class Features'), 'the first named sub-tab is open, with its panel');

// A GM award that takes a target, on the Misc sub-tab: its Info pane lists the engine's values (the skills for
// `+1 Skill Rank`) and Add waits for one; a held pick of it reads its target.
{
  const award = {
    id: 'gm_awards:core_rulebook:ability:1_skill_rank__40f367562f28f03e',
    label: '+1 Skill Rank',
    pool: 'gm_awards',
    category: 'GM Awards',
    qualified: true,
    unmet: [],
    parameter: { words: 'a skill', values: ['Bluff', 'Diplomacy'] },
  };
  const held = `${award.id}|skill:bluff`;
  const model = buildAbilitySubTabModel({ subtab: 'misc', budget: [], options: [award], selectedIds: [held], heldLabels: { [held]: '+1 Skill Rank (Bluff)' }, search: '', qualifiedOnly: false });
  const none = () => undefined;
  const misc = createElement(AbilitySubTabView, {
    title: 'Misc', model, search: '', qualifiedOnly: false, focusedId: award.id, info: () => null, busy: false, error: null,
    onSearch: none, onQualifiedOnly: none, onFocus: none, onAdd: none, onRemove: none,
  });
  const miscHtml = renderToStaticMarkup(createElement(AbilitiesTab, { initial: 'Misc', panels: { Misc: misc } }));
  assert(miscHtml.includes('aria-label="Choice for +1 Skill Rank"') && miscHtml.includes('<option value="Bluff">') && miscHtml.includes('<option value="Diplomacy">'), 'the Misc award lists the skills');
  assert(miscHtml.includes('title="Choose a skill first."'), 'Add waits for a skill');
  assert(miscHtml.includes('+1 Skill Rank (Bluff)') && !miscHtml.includes('skill:bluff)'), 'the held pick reads its skill by name');
}

// A long Available list (the default character's Traits sub-tab lists every trait record) makes its rows a part at a
// time: a click builds the first batch, not one row per option, and a marker at the end asks for the next batch.
{
  const options = Array.from({ length: 1000 }, (_, index) => ({
    id: `trait:trait_${index}`, label: `Trait ${index}`, pool: 'traits', category: 'Combat', qualified: true, unmet: [],
  }));
  const model = buildAbilitySubTabModel({ subtab: 'traits', budget: [], options, selectedIds: [], search: '', qualifiedOnly: false });
  const none = () => undefined;
  const view = (title: string) => createElement(AbilitySubTabView, {
    title, model, search: '', qualifiedOnly: false, focusedId: null, info: () => null, busy: false, error: null,
    onSearch: none, onQualifiedOnly: none, onFocus: none, onAdd: none, onRemove: none,
  });
  const scope = globalThis as { IntersectionObserver?: unknown };
  const before = scope.IntersectionObserver;
  scope.IntersectionObserver = class { observe() {} disconnect() {} };
  try {
    const traitsHtml = renderToStaticMarkup(view('Traits'));
    const rows = traitsHtml.split('data-qualified=').length - 1;
    assert(rows > 0 && rows <= 40, `a Traits click builds one batch of its 1000 Available rows, not all of them: ${rows} built`);
    assert(traitsHtml.includes('data-more-rows'), 'the list ends in the marker that asks for the next batch');
  } finally {
    scope.IntersectionObserver = before;
  }
}

console.log('AbilitiesTab tests passed');
