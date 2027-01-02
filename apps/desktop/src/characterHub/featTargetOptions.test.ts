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
async function verifiesAWeaponListIsAskedForWithTheCharactersPicks() {
  const globals = globalThis as Record<string, unknown>;
  const windowBefore = globals.window;
  const calls: string[] = [];
  globals.window = {
    __TAURI_INTERNALS__: {
      invoke: async (command: string, args: unknown) => {
        calls.push(JSON.stringify([command, args]));
        return [{ key: 'Estoc', detail: '2d4' }];
      },
    },
  };
  try {
    const chosen = [...CREATION_HELD_FEATS, { featId: 'Weapon Focus', targetKind: 'Weapon', targets: ['Estoc'] }];
    const list = await loadFeatTargetOptions('Weapon Specialization', 'Weapon', chosen);
    assertEqual(list.map((o) => o.key).join(','), 'Estoc', 'the backend\'s list is what is offered');
    assertEqual(
      calls.join('\n'),
      JSON.stringify(['list_weapon_targets_for_feat', { request: { featId: 'Weapon Specialization', chosen } }]),
      'the request carries the picks of the followed feat, the one creation seeds among them'
    );
  } finally {
    globals.window = windowBefore;
  }
}

verifiesAWeaponListIsAskedForWithTheCharactersPicks().catch((cause: unknown) => {
  console.error(cause);
  process.exitCode = 1;
});
