import {
  CREATION_HELD_FEATS,
  SPELL_SCHOOLS,
  featTargetPickerTitle,
  loadFeatTargetOptions,
  missingFeatTargets,
  powerTargetOptions,
  skillTargetOptions,
  spellSchoolTargetOptions,
} from './featTargetOptions';
import { readFileSync } from 'node:fs';
import ts from 'typescript';
import { toCharacterMutationRefresh } from './characterSheetRefresh';
import { mergeChosenFeatTarget } from './featsTabModel';
import type { ChosenFeatTargetsDto } from '../boundary/loadSavedCharacterDetail';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import { assertEqual } from '../testSupport/asserts';

const entry = (key: string, book: string, school: string | null): SpellCatalogEntryDto =>
  ({ key, book, school, level: 1, description: '', duration: null, range: null }) as SpellCatalogEntryDto;

// A power target (Expanded Knowledge) offers the catalog's powers, never its spells.
const options = powerTargetOptions([
  entry('Adapt Body', 'UP', 'Psychometabolism'),
  entry('Magic Missile', 'CRB', 'Evocation'),
  entry('Astral Traveler', 'UP', null),
]);
assertEqual(options.map((o) => o.key).join(','), 'Adapt Body,Astral Traveler', 'only the powers are offered');
assertEqual(options[0].detail, 'Psychometabolism', 'a power shows its discipline');
assertEqual(options[1].detail, 'Power', 'a power with no discipline line says it is a power');
assertEqual(featTargetPickerTitle('Expanded Knowledge', 'Power'), 'Expanded Knowledge — choose a power', 'the picker names what it asks for');

// Creation names each feat's target from its list: the pick is missing until each one has a target.
assertEqual(
  missingFeatTargets(
    ['Weapon Focus', 'Toughness', 'Exotic Weapon Proficiency', 'Skill Focus', 'Spell Focus'],
    { 'Exotic Weapon Proficiency': 'Estoc', 'Spell Focus': '' },
    (id) => (id === 'Toughness' ? null : id === 'Skill Focus' ? 'Skill' : id === 'Spell Focus' ? 'SpellSchool' : 'Weapon')
  ).join(','),
  'Weapon Focus,Skill Focus,Spell Focus',
  'a feat with no target is missing its pick, whatever it names; a feat that takes none is not'
);

// A skill feat names a real skill: a Craft, Perform or Profession specialty, never the bare family.
const specialties = ['Craft (Alchemy)', 'Perform (Dance)', 'Profession (Sailor)'];
const skills = skillTargetOptions('Skill Focus', specialties);
assertEqual(skills.length, 35, 'the 32 plain skills and the 3 specialties');
assertEqual(skills.some((o) => ['Craft', 'Perform', 'Profession'].includes(o.key)), false, 'no bare family');
assertEqual(skills.find((o) => o.key === 'Perform (Dance)')?.detail, 'Governed by charisma', 'a specialty has its family\'s ability');
assertEqual(
  skillTargetOptions('feat:master_craftsman', specialties).map((o) => o.key).join(','),
  'Craft (Alchemy),Profession (Sailor)',
  'Master Craftsman takes a Craft or a Profession'
);

// Greater Spell Focus takes only a school of the character's Spell Focus.
const schoolPicks = [{ featId: 'feat:spell_focus', targetKind: 'SpellSchool', targets: ['Evocation'] }];
assertEqual(spellSchoolTargetOptions('Spell Focus', schoolPicks).length, SPELL_SCHOOLS.length, 'Spell Focus takes every school');
assertEqual(spellSchoolTargetOptions('Greater Spell Focus', schoolPicks).map((o) => o.key).join(','), 'Evocation', 'Greater Spell Focus takes the focused school');
assertEqual(spellSchoolTargetOptions('Greater Spell Focus', []).length, 0, 'and none without one');

// A weapon list is asked for with every pick the character's chooser feats name, each under its feat:
// the backend reads the one the feat follows (Weapon Specialization: Weapon Focus).
const globals = globalThis as Record<string, unknown>;
const calls: string[] = [];
globals.window = {
  __TAURI_INTERNALS__: {
    invoke: async (command: string, args: unknown) => {
      calls.push(JSON.stringify([command, args]));
      return [{ key: 'Estoc', detail: '2d4' }];
    },
  },
};
const chosen = [...CREATION_HELD_FEATS, { featId: 'Weapon Focus', targetKind: 'Weapon', targets: ['Estoc'] }];
const followed = await loadFeatTargetOptions('Weapon Specialization', 'Weapon', chosen);
assertEqual(followed.map((o) => o.key).join(','), 'Estoc', "the backend's list is what is offered");
assertEqual(
  calls.join('\n'),
  JSON.stringify(['list_weapon_targets_for_feat', { request: { featId: 'Weapon Specialization', chosen } }]),
  'the request carries the picks of the followed feat, the one creation seeds among them'
);

// The sheet keeps the recorded targets across its own writes, so the next feat's list still has them. The
// sheet's real handlers run here, taken from its source, over a backend that saves everything.
const sheetSource = ts.createSourceFile(
  'CharacterSheet.tsx',
  readFileSync(new URL('./CharacterSheet.tsx', import.meta.url), 'utf8'),
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TSX
);
const handlers = new Map<string, string>();
const callsWithoutTargets: string[] = [];
(function visit(node: ts.Node): void {
  if (ts.isFunctionDeclaration(node) && node.name) {
    handlers.set(node.name.text, node.getText());
  }
  if (ts.isCallExpression(node) && node.expression.getText() === 'toCharacterMutationRefresh' && node.arguments.length < 4) {
    callsWithoutTargets.push(`line ${sheetSource.getLineAndCharacterOfPosition(node.getStart()).line + 1}`);
  }
  ts.forEachChild(node, visit);
})(sheetSource);

const estocFocus: ChosenFeatTargetsDto[] = [{ featId: 'Weapon Focus', targetKind: 'Weapon', targets: ['Estoc'] }];

/** Runs one handler of the sheet; returns the feat targets of each detail it published, as JSON. */
async function targetsPublishedBy(handler: string, args: unknown[], held: ChosenFeatTargetsDto[], state: object = {}): Promise<string[]> {
  const published: string[] = [];
  const saved = async () => ({ kind: 'Saved', summary: {}, snapshot: {}, corpusDerived: null, mirrorWarnings: [] });
  const nothing = () => undefined;
  const scope = {
    props: {
      row: { characterId: 'fighter' },
      detail: { selectedFeats: ['Weapon Focus'], spellsSelected: [], chosenFeatTargets: held },
      onDetailRefreshed: (detail: { chosenFeatTargets: ChosenFeatTargetsDto[] }) => published.push(JSON.stringify(detail.chosenFeatTargets)),
    },
    toCharacterMutationRefresh,
    mergeChosenFeatTarget,
    levelUpCharacter: saved,
    addFeatSelection: saved,
    addSpellSelection: saved,
    setSkillAllocations: saved,
    previewLevelUp: () => ({ classLevel: 2, features: [] }),
    previewLevelUpGrants: async () => ({ automaticFeatures: [], pickFromLists: [] }),
    levelGrantsFeat: () => false,
    resolveSpellRouting: () => ({ primaryClassId: 'class:wizard', useAtomicBootstrap: false }),
    customOverrides: () => ({ spellsOutsideClassList: false }),
    persistedFromAllocation: () => ({}),
    refreshEngineRecords: nothing,
    setMutationError: (message: string | null) => {
      if (message) throw new Error(`${handler}: ${message}`);
    },
    setPendingFeatTarget: nothing,
    setSkillAllocation: nothing,
    WIZARD_CLASS_ID: 'class:wizard',
    heldClasses: [],
    custom: {},
    spellWayIn: null,
    pendingFeatTarget: null,
    ...state,
  };
  const source = [...new Set([handler, 'completeLevelUpFeatPick'])].map((name) => handlers.get(name)).join('\n');
  const { outputText } = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022 } });
  await new Function('scope', 'args', `with (scope) { ${outputText}\nreturn ${handler}(...args); }`)(scope, args);
  await new Promise((resolve) => setTimeout(resolve, 0)); // the level-up's feat pick is started, not awaited
  return published;
}

const problems: string[] = [];
async function keeps(what: string, run: Promise<string[]>, expected: ChosenFeatTargetsDto[]): Promise<void> {
  const last = (await run).at(-1);
  if (last !== JSON.stringify(expected)) problems.push(`${what}: ${last}`);
}
await keeps('a level-up', targetsPublishedBy('handleLevelUpAccept', ['class:fighter'], estocFocus), estocFocus);
await keeps('a spell add', targetsPublishedBy('handleAddSpell', [{ key: 'Shield' }], estocFocus), estocFocus);
await keeps('a skill save', targetsPublishedBy('handleSkillAllocationAccept', [{}], estocFocus), estocFocus);
await keeps('a level-up with a plain feat', targetsPublishedBy('completeLevelUpFeatPick', [{}, 'Toughness', null, null], estocFocus), estocFocus);
await keeps(
  "a level-up's Weapon Focus (Estoc)",
  targetsPublishedBy('handleFeatTargetPicked', [{ key: 'Estoc' }], [], {
    pendingFeatTarget: { featKey: 'Weapon Focus', targetKind: 'Weapon', levelUp: {} },
  }),
  estocFocus
);
assertEqual(problems.join('\n'), '', 'each write leaves the sheet the recorded feat targets');
assertEqual(callsWithoutTargets.join(', '), '', 'every refresh the sheet builds from a write names the feat targets');
