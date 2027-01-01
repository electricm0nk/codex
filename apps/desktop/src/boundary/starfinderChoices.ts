import { invoke } from '@tauri-apps/api/core';
import { formatError, hasTauriRuntime } from './runtime';
import type { DiagnosticDto } from './loadCreateCharacter';
import type { ExplanationDto } from './loadSavedCharacterDetail';
import type { SfCreateResponse, SfCreationSlotDto, SfOptionDto, SfPickDto } from './starfinderCreation';
import type { SfSkillRanksDto } from './starfinderLevelUp';

/**
 * Desktop boundary over a Starfinder 1e character's feats, spells known and gear (SD-37 E6.5a):
 * `preview_starfinder_choices`, `save_starfinder_choices` and
 * `list_starfinder_equipment_options` (`apps/desktop/src-tauri/src/sf_choices.rs`). The same
 * `SfChoicesDto` rides on the creation and level-up requests. Every list, prerequisite verdict,
 * spells-known total and sheet total is the engine's, so no surface carries a Starfinder table
 * of its own. Mirrors the Rust DTOs field for field (`serde(rename_all = "camelCase")`).
 */

export interface SfSpellPickDto {
  classId: string;
  spellId: string;
}

export interface SfGearDto {
  itemId: string;
  /** Worn armour, a wielded weapon, an installed augmentation; otherwise carried. */
  equipped: boolean;
  /** Upgrades, fusions and special materials applied to this item. */
  modifiers: string[];
}

export interface SfChoicesDto {
  feats: string[];
  featPicks: SfPickDto[];
  spells: SfSpellPickDto[];
  gear: SfGearDto[];
  /**
   * Every pick the class, race and theme gave, the sheet dialog's whole set; absent (the
   * creation form, the level-up) keeps the saved picks.
   */
  classPicks?: SfPickDto[] | null;
  /**
   * The ranks in every skill, the creation form's ranks step and the sheet's "Skill ranks" dialog;
   * absent (the level-up, which adds its own) keeps the saved ranks.
   */
  skillRanks?: SfSkillRanksDto[] | null;
  /**
   * The four abilities each ability increase raised, by character level, the sheet dialog's
   * "Ability increases"; absent (the creation form, the level-up) keeps the saved ones. A changed
   * level is undone with every later level's and replayed by the engine.
   */
  abilityIncreases?: SfIncreaseDto[] | null;
}

/** The four different abilities (`STR`) the increase at character level `level` raises. */
export interface SfIncreaseDto {
  level: number;
  abilities: string[];
}

/** One increase the character has reached; `recorded: false` is a file saved before the record. */
export interface SfIncreaseRowDto {
  level: number;
  recorded: boolean;
}

/** One skill: the ranks held, the most one skill may hold (the character level), the engine's class-skill verdict. */
export interface SfSkillRowDto {
  skill: string;
  label: string;
  ranks: number;
  maxRanks: number;
  classSkill: boolean;
}

export interface SfFeatOptionDto {
  id: string;
  label: string;
  /** The engine's verdict on the feat's prerequisite for this character. */
  eligible: boolean;
  repeatable: boolean;
}

export interface SfSpellLevelChoiceDto {
  classId: string;
  classLabel: string;
  level: number;
  /** The engine's spells-known total at this level. */
  known: number;
  knownTerms: string[];
  chosen: SfOptionDto[];
  options: SfOptionDto[];
}

export interface SfGearLineDto {
  position: number;
  itemId: string;
  label: string;
  equipped: boolean;
  modifiers: SfOptionDto[];
  modifierOptions: SfOptionDto[];
}

export interface SfEquipmentOptionDto {
  id: string;
  label: string;
  /** The record's own `Price` row (credits), or `null`. */
  price: string | null;
}

export interface SfChoicesPreviewDto {
  chosen: SfChoicesDto;
  featRules: string[];
  feats: SfOptionDto[];
  featOptions: SfFeatOptionDto[];
  featSlots: SfCreationSlotDto[];
  /** The class, race and theme picks the sheet dialog changes (empty in creation and level-up). */
  classSlots: SfCreationSlotDto[];
  spellLevels: SfSpellLevelChoiceDto[];
  gear: SfGearLineDto[];
  totals: ExplanationDto[];
  problems: DiagnosticDto[];
  /** Every skill with its ranks; the backend refuses ranks above `maxRanks`. */
  skills: SfSkillRowDto[];
  /** Each class's printed `Skill ranks per level` row and the per-skill maximum. */
  skillLines: string[];
  /** Every ability increase the character level has reached, and whether it is recorded. */
  increases: SfIncreaseRowDto[];
  /** The six final ability scores, the engine's rows. */
  abilityScores: ExplanationDto[];
}

export interface SfChoicesRequest {
  characterId: string;
  savedAt: string;
  /** `null`: the saved character's own choices. */
  choices: SfChoicesDto | null;
}

export async function previewStarfinderChoices(request: SfChoicesRequest): Promise<SfChoicesPreviewDto> {
  if (!hasTauriRuntime()) {
    throw new Error('Tauri runtime not available for Starfinder feats, spells and gear');
  }
  try {
    return await invoke<SfChoicesPreviewDto>('preview_starfinder_choices', { request });
  } catch (cause: unknown) {
    throw new Error(`Failed to preview the Starfinder feats, spells and gear: ${formatError(cause)}`);
  }
}

export async function saveStarfinderChoices(request: SfChoicesRequest): Promise<SfCreateResponse> {
  if (!hasTauriRuntime()) {
    throw new Error('Tauri runtime not available for Starfinder feats, spells and gear');
  }
  try {
    return await invoke<SfCreateResponse>('save_starfinder_choices', { request });
  } catch (cause: unknown) {
    throw new Error(`Failed to save the Starfinder feats, spells and gear: ${formatError(cause)}`);
  }
}

export async function listStarfinderEquipmentOptions(): Promise<SfEquipmentOptionDto[]> {
  if (!hasTauriRuntime()) {
    throw new Error('Tauri runtime not available for the Starfinder equipment list');
  }
  try {
    return await invoke<SfEquipmentOptionDto[]>('list_starfinder_equipment_options');
  } catch (cause: unknown) {
    throw new Error(`Failed to list the Starfinder equipment: ${formatError(cause)}`);
  }
}
