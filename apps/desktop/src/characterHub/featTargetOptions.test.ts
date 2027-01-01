import { exoticWeaponPicks, featTargetPickerTitle, missingWeaponTargets, powerTargetOptions } from './featTargetOptions';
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

// The Exotic Weapon Proficiency picks a weapon list reads (Slashing Grace takes the estoc only beside one).
const picks = exoticWeaponPicks([
  { featId: 'Exotic Weapon Proficiency', targetKind: 'Weapon', targets: ['Estoc'] },
  { featId: 'feat:exotic_weapon_proficiency', targetKind: 'Weapon', targets: ['Katana'] },
  { featId: 'Weapon Focus', targetKind: 'Weapon', targets: ['Longsword'] },
]);
assertEqual(picks.join(','), 'Estoc,Katana', 'only the exotic picks, in either feat id shape');

// Creation names a weapon feat's weapon from its list: the pick is missing until each one has a weapon.
assertEqual(
  missingWeaponTargets(['Weapon Focus', 'Toughness', 'Exotic Weapon Proficiency'], { 'Exotic Weapon Proficiency': 'Estoc' }, (id) => (id === 'Toughness' ? null : 'Weapon')).join(','),
  'Weapon Focus',
  'a weapon feat with no weapon is missing its pick; a skill-free feat is not'
);
assertEqual(
  missingWeaponTargets(['Skill Focus'], {}, () => 'Skill').length,
  0,
  'a skill feat is not forced (the guard is for weapon feats only)'
);
