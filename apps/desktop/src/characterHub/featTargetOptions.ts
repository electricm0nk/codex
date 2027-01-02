import { listSkillSpecialties } from '../boundary/listSkillSpecialties';
import { listSpells } from '../boundary/listSpells';
import { listWeaponTargetsForFeat, type WeaponTargetDto } from '../boundary/listWeaponTargets';
import type { ChosenFeatTargetsDto } from '../boundary/loadSavedCharacterDetail';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import type { ItemPickerEntry } from './ItemPickerModal';
import { SKILLS, SPECIALTY_FAMILIES } from './skillsModel';

/**
 * The option lists offered for the "which target?" step of adding a chooser
 * feat, one per `ChooserTargetKind` the engine reports.
 *
 * Each list is the real set the engine can honour, not a convenient subset:
 * a target the player can pick but no producer reads would record a choice
 * that silently computes nothing. The save checks the same lists
 * (`feat_catalog::feat_target_refusal`, whose test holds both sides equal).
 */

/**
 * The eight PF1 schools of magic.
 *
 * Universal is deliberately absent. Spell Focus's corpus token is
 * `CHOOSE:SCHOOLS|ABILITY=FEAT[Spell Focus]` over the eight real schools;
 * Universal is not a school a spell can be focused in, so offering it would
 * let a player record a target that grounds nothing.
 */
export const SPELL_SCHOOLS: readonly string[] = [
  'Abjuration',
  'Conjuration',
  'Divination',
  'Enchantment',
  'Evocation',
  'Illusion',
  'Necromancy',
  'Transmutation',
];

export function weaponTargetOptions(weapons: WeaponTargetDto[]): ItemPickerEntry[] {
  return weapons.map((weapon) => ({ key: weapon.key, name: weapon.key, detail: weapon.detail }));
}

/** The feat id folded the way the engine folds it: `feat:exotic_weapon_proficiency` = `Exotic Weapon Proficiency`. */
function foldFeatId(featId: string): string {
  return featId.replace(/^feat:/, '').toLowerCase().replace(/[^a-z0-9]/g, '');
}

/** The targets the character's picks of one feat name, in either feat id shape. */
function picksOf(chosen: readonly ChosenFeatTargetsDto[], foldedFeatId: string): string[] {
  return chosen.filter((entry) => foldFeatId(entry.featId) === foldedFeatId).flatMap((entry) => entry.targets);
}

/**
 * The chooser feat every new character holds and the create form does not show (the backend seeds it, and
 * a Rust test holds this equal to the seed): the form sends it beside the player's picks.
 */
export const CREATION_HELD_FEATS: readonly ChosenFeatTargetsDto[] = [
  { featId: 'feat:weapon_focus', targetKind: 'Weapon', targets: ['longsword'] },
];

/**
 * The chosen feats that need a target and have none yet (creation): the save refuses such a feat,
 * so the form asks for each. `kindOf` is the engine's target kind for a feat id.
 */
export function missingFeatTargets(
  featIds: readonly string[],
  targets: Readonly<Record<string, string>>,
  kindOf: (featId: string) => string | null
): string[] {
  return featIds.filter((featId) => kindOf(featId) !== null && !targets[featId]);
}

/**
 * The skills a skill feat may name. Craft, Perform and Profession are one skill per specialty
 * (`specialties`, from `listSkillSpecialties`), so the bare family is not offered. Master Craftsman
 * takes a Craft or a Profession only.
 */
export function skillTargetOptions(featId: string, specialties: readonly string[]): ItemPickerEntry[] {
  const abilityOf = new Map(SKILLS.map((skill) => [skill.name, skill.ability]));
  const familyOf = (name: string) => name.split(' (')[0];
  const names = [...SKILLS.map((skill) => skill.name).filter((name) => !SPECIALTY_FAMILIES.includes(name)), ...specialties].sort();
  return names
    .filter((name) => foldFeatId(featId) !== 'mastercraftsman' || ['Craft', 'Profession'].includes(familyOf(name)))
    .map((name) => ({ key: name, name, detail: `Governed by ${abilityOf.get(name) ?? abilityOf.get(familyOf(name))}` }));
}

/** The schools a school feat may name: Greater Spell Focus takes only those of the character's Spell Focus. */
export function spellSchoolTargetOptions(featId: string, chosen: readonly ChosenFeatTargetsDto[]): ItemPickerEntry[] {
  const schools = foldFeatId(featId) === 'greaterspellfocus' ? picksOf(chosen, 'spellfocus') : SPELL_SCHOOLS;
  return schools.map((school) => ({ key: school, name: school, detail: 'School of magic' }));
}

/** The powers of the spell catalog (book `UP`), the targets of a feat that adds a power (Expanded Knowledge). */
export function powerTargetOptions(entries: SpellCatalogEntryDto[]): ItemPickerEntry[] {
  return entries
    .filter((entry) => entry.book === 'UP')
    .map((entry) => ({ key: entry.key, name: entry.key, detail: entry.school ?? 'Power' }));
}

/**
 * The targets one chooser feat may name, for a character whose chooser feats name `chosen`. The
 * create form, the sheet and the level-up read this one list.
 */
export async function loadFeatTargetOptions(featId: string, targetKind: string, chosen: readonly ChosenFeatTargetsDto[]): Promise<ItemPickerEntry[]> {
  switch (targetKind) {
    case 'Weapon':
      return weaponTargetOptions(await listWeaponTargetsForFeat(featId, chosen));
    case 'Skill':
      return skillTargetOptions(featId, await listSkillSpecialties());
    case 'SpellSchool':
      return spellSchoolTargetOptions(featId, chosen);
    case 'Power':
      return powerTargetOptions((await listSpells({ nameContains: null, school: null })).entries);
    default:
      return [];
  }
}

/** What a target kind names, in a player's words. */
export function featTargetNoun(targetKind: string | null): string {
  switch (targetKind) {
    case 'Weapon':
      return 'weapon';
    case 'Skill':
      return 'skill';
    case 'SpellSchool':
      return 'school';
    case 'Power':
      return 'power';
    default:
      return 'target';
  }
}

/**
 * A human-readable prompt naming both the feat and what it needs, so the
 * second picker step never reads as an unexplained second dialog.
 */
export function featTargetPickerTitle(featName: string, targetKind: string): string {
  return `${featName} — choose a ${featTargetNoun(targetKind)}`;
}
