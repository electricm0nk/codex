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

// A click on the Traits sub-tab, counted: the sheet's real Traits panel mounted in the bar on a small DOM in memory,
// in StrictMode as the dev build runs it, with the engine's answers in place of the app's commands. The counters say
// how often the bar and the panel commit on the click and how many Available rows the click builds.
await (async () => {
  type Listener = (event: unknown) => void;
  class FakeNode {
    nodeType: number; nodeName: string; tagName: string; namespaceURI = 'http://www.w3.org/1999/xhtml';
    ownerDocument: FakeNode | null = null; parentNode: FakeNode | null = null; childNodes: FakeNode[] = [];
    nodeValue: string | null = null; style: Record<string, string> & { setProperty?: (n: string, v: string) => void } = {};
    attributes = new Map<string, string>(); listeners = new Map<string, Listener[]>();
    constructor(nodeType: number, name: string) { this.nodeType = nodeType; this.nodeName = name.toUpperCase(); this.tagName = this.nodeName; this.style.setProperty = (n, v) => { this.style[n] = v; }; }
    get firstChild() { return this.childNodes[0] ?? null; }
    get lastChild() { return this.childNodes[this.childNodes.length - 1] ?? null; }
    appendChild(child: FakeNode) { return this.insertBefore(child, null); }
    insertBefore(child: FakeNode, before: FakeNode | null) {
      child.parentNode?.removeChild(child);
      const at = before === null ? this.childNodes.length : this.childNodes.indexOf(before);
      this.childNodes.splice(at, 0, child); child.parentNode = this; return child;
    }
    removeChild(child: FakeNode) { this.childNodes.splice(this.childNodes.indexOf(child), 1); child.parentNode = null; return child; }
    set textContent(text: string) { this.childNodes = []; if (text) this.appendChild(Object.assign(new FakeNode(3, '#text'), { nodeValue: text })); }
    get textContent(): string { return this.nodeType === 3 ? this.nodeValue ?? '' : this.childNodes.map((child) => child.textContent).join(''); }
    setAttribute(name: string, value: string) { this.attributes.set(name, String(value)); if (name === 'data-qualified') counts.rowsBuilt += 1; }
    removeAttribute(name: string) { this.attributes.delete(name); }
    getAttribute(name: string) { return this.attributes.get(name) ?? null; }
    addEventListener(type: string, listener: Listener) { this.listeners.set(type, [...(this.listeners.get(type) ?? []), listener]); }
    removeEventListener() {}
    all(): FakeNode[] { return [this, ...this.childNodes.flatMap((child) => child.all())]; }
  }
  const counts = { rowsBuilt: 0, bar: 0, traits: 0, listBuilds: 0 };
  const doc = new FakeNode(9, '#document');
  const body = new FakeNode(1, 'body');
  Object.assign(doc, { body, activeElement: body, createElement: (tag: string) => Object.assign(new FakeNode(1, tag), { ownerDocument: doc }), createTextNode: (text: string) => Object.assign(new FakeNode(3, '#text'), { nodeValue: text, ownerDocument: doc }) });
  // The default character's Traits sub-tab lists 1719 engine options; the roster adds prose to a few.
  const options = Array.from({ length: 1719 }, (_, index) => ({ id: `trait:trait_${index}`, label: `Trait ${index}`, pool: 'traits', category: 'Combat', qualified: index % 7 !== 0, unmet: [] }));
  // The sub-tab's model reads each option's category once per build: a getter on the first counts the list's builds.
  Object.defineProperty(options[0], 'category', { get: () => { counts.listBuilds += 1; return 'Combat'; } });
  const scope = globalThis as Record<string, unknown>;
  const saved = { window: scope.window, document: scope.document, IntersectionObserver: scope.IntersectionObserver };
  scope.document = doc;
  scope.window = {
    document: doc, HTMLIFrameElement: class {}, addEventListener() {}, removeEventListener() {},
    __TAURI_INTERNALS__: {
      transformCallback: () => 0,
      invoke: async (cmd: string) => {
        if (cmd === 'list_ability_options') return { budget: [], options, selected: [], heldLabels: {} };
        // The roster answers after the list, as two commands of the app answer apart.
        if (cmd === 'list_available_character_traits') return new Promise((resolve) => setTimeout(() => resolve([]), 5));
        throw new Error(`unexpected command ${cmd}`);
      },
    },
  };
  scope.IntersectionObserver = class { observe() {} disconnect() {} };
  try {
    const { createRoot } = await import('react-dom/client');
    const { Profiler, StrictMode } = await import('react');
    const { TraitsSubTab } = await import('./CharacterSheet');
    const settle = async () => { for (let turn = 0; turn < 20; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0)); };
    const container = Object.assign(new FakeNode(1, 'div'), { ownerDocument: doc });
    body.appendChild(container);
    const none = async () => undefined;
    const traits = createElement(Profiler, { id: 'traits', onRender: () => { counts.traits += 1; } },
      createElement(TraitsSubTab, { characterId: 'default', selectedTraits: [], onAdd: none, onRemove: none }));
    createRoot(container as unknown as Element).render(createElement(StrictMode, null,
      createElement(Profiler, { id: 'bar', onRender: () => { counts.bar += 1; } }, createElement(AbilitiesTab, { panels: { Feats: 'P-Feats', Traits: traits } }))));
    await settle();
    const opened = { ...counts };
    const button = container.all().find((node) => node.getAttribute('role') === 'tab' && node.textContent === 'Traits');
    assert(button !== undefined, 'the bar renders the Traits button');
    for (const listener of container.listeners.get('click') ?? []) {
      listener({ type: 'click', target: button, bubbles: true, cancelable: true, timeStamp: 0, movementX: 0, movementY: 0, defaultPrevented: false, preventDefault() {}, stopPropagation() {} });
    }
    await settle();
    const click = { bar: counts.bar - opened.bar, traits: counts.traits - opened.traits, rowsBuilt: counts.rowsBuilt - opened.rowsBuilt, listBuilds: counts.listBuilds - opened.listBuilds };
    const shownRows = container.all().filter((node) => node.getAttribute('data-qualified') !== null).length;
    console.log(`TRAITS-CLICK commits bar ${click.bar} traits panel ${click.traits}; list model builds ${click.listBuilds}; Available rows built ${click.rowsBuilt}, shown ${shownRows}, of ${options.length} options`);
    assertEqual(opened.traits, 0, 'the Traits panel does not render while Feats is open');
    // The click commits: the bar with the Loading line, the engine's list, the roster's answer.
    assertEqual(click.traits, 3, 'a Traits click commits the panel three times: Loading, the list, the roster');
    assertEqual(click.bar, click.traits, 'every commit of the click is the panel\'s: the bar commits with it, no more');
    // StrictMode calls each render twice in the dev build: two commits with the list, each built twice.
    assertEqual(click.listBuilds, 4, 'the click builds the list model of its 1719 options four times in the dev build');
    assertEqual(click.rowsBuilt, 40, 'a Traits click builds the first batch of 40 Available rows once, over all its commits');
    assertEqual(shownRows, 40, 'the list shows one batch of rows');
  } finally {
    Object.assign(scope, { window: saved.window, document: saved.document, IntersectionObserver: saved.IntersectionObserver });
  }
})();

console.log('AbilitiesTab tests passed');
