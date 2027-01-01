import type { WeaponTargetDto } from '../boundary/listWeaponTargets';
import type { ChosenFeatTargetsDto } from '../boundary/loadSavedCharacterDetail';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import type { ItemPickerEntry } from './ItemPickerModal';
import { SKILLS } from './skillsModel';

/**
 * The option lists offered for the "which target?" step of adding a chooser
 * feat, one per `ChooserTargetKind` the engine reports.
 *
 * Each list is the real set the engine can honour, not a convenient subset:
 * a target the player can pick but no producer reads would record a choice
 * that silently computes nothing.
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

/** The weapons of the character's Exotic Weapon Proficiency picks, which a weapon feat's list reads. */
export function exoticWeaponPicks(chosen: readonly ChosenFeatTargetsDto[]): string[] {
  return chosen.filter((entry) => foldFeatId(entry.featId) === 'exoticweaponproficiency').flatMap((entry) => entry.targets);
}

/**
 * The chosen feats that name a weapon and have none yet (creation): the save refuses a weapon feat
 * with no weapon, so the form asks for each. `kindOf` is the engine's target kind for a feat id.
 */
export function missingWeaponTargets(
  featIds: readonly string[],
  targets: Readonly<Record<string, string>>,
  kindOf: (featId: string) => string | null
): string[] {
  return featIds.filter((featId) => kindOf(featId) === 'Weapon' && !targets[featId]);
}

export function skillTargetOptions(): ItemPickerEntry[] {
  return SKILLS.map((skill) => ({
    key: skill.name,
    name: skill.name,
    detail: `Governed by ${skill.ability}`,
  }));
}

export function spellSchoolTargetOptions(): ItemPickerEntry[] {
  return SPELL_SCHOOLS.map((school) => ({ key: school, name: school, detail: 'School of magic' }));
}

/** The powers of the spell catalog (book `UP`), the targets of a feat that adds a power (Expanded Knowledge). */
export function powerTargetOptions(entries: SpellCatalogEntryDto[]): ItemPickerEntry[] {
  return entries
    .filter((entry) => entry.book === 'UP')
    .map((entry) => ({ key: entry.key, name: entry.key, detail: entry.school ?? 'Power' }));
}

/**
 * A human-readable prompt naming both the feat and what it needs, so the
 * second picker step never reads as an unexplained second dialog.
 */
export function featTargetPickerTitle(featName: string, targetKind: string): string {
  switch (targetKind) {
    case 'Weapon':
      return `${featName} — choose a weapon`;
    case 'Skill':
      return `${featName} — choose a skill`;
    case 'SpellSchool':
      return `${featName} — choose a school`;
    case 'Power':
      return `${featName} — choose a power`;
    default:
      return `${featName} — choose a target`;
  }
}
