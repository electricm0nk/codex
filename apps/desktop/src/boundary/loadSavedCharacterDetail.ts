import { invoke } from '@tauri-apps/api/core';
import { formatError, hasTauriRuntime } from './runtime';
import type { CharacterSummaryDto } from './loadListSavedCharacters';
import type { CorpusDerivedDto, DiagnosticDto, PilotSnapshotDto } from './loadCreateCharacter';
import type { AcquisitionModeDto } from './addSpellSelection';
import type { RaceSelectionResponse } from './loadAlternateRacialTraits';
import type { AbilityScoresDto } from './loadCreateCharacter';
import type { SkillAllocationEntryDto } from './setSkillAllocations';
import type { CustomOverrides, CustomRecord } from '../characterHub/customModel';
import type { CopyKeyDto } from './listHeldEquipment';
import type { CampaignMembershipDto } from './setCharacterCampaigns';

/** Mirrors `SpellSelectionImportDto` in `character_hub.rs` — a general-purpose round-trip shape, not import-only despite the name. */
export interface SpellSelectionDto {
  spellId: string;
  sourceClassId: string;
  acquisitionMode: AcquisitionModeDto;
}

/**
 * Read-only desktop boundary over a single saved character's detail.
 *
 * Invokes the `load_saved_character` Tauri command, which re-computes the
 * saved build via the real rules-core engine on every load (the receipt is
 * never itself persisted) and returns the summary, snapshot (when
 * `Computed`), and diagnostics verbatim.
 */

export interface LoadSavedCharacterRequest {
  characterId: string;
}

/** The backend's `OverrideFlag`: one of the `Overrides` keys `custom.json` saves. */
export type OverrideFlagDto = keyof CustomOverrides;

export type AdmittedKindDto = 'feat' | 'spell' | 'equipment' | 'class_level' | 'ability';

/** One thing the character holds that the rules would have refused, and the flag that let it in. */
export interface AdmittedRecordDto {
  kind: AdmittedKindDto;
  /** The id the character holds it by: what `selectedFeats` says, a spell's id, `class:paladin`. */
  id: string;
  bonus?: number;
  override: OverrideFlagDto;
}

export interface LoadSavedCharacterResponse {
  /** Left out when the character holds nothing under an override, and by a mutation's response: see `refreshEngineRecords`. */
  admittedUnderOverride?: AdmittedRecordDto[];
  summary: CharacterSummaryDto;
  snapshot: PilotSnapshotDto | null;
  diagnostics: DiagnosticDto[];
  corpusDerived: CorpusDerivedDto;
  /** The character's full persisted `chosen.selected_feats`, verbatim — not just feats added this session. */
  selectedFeats: string[];
  /**
   * The character's full persisted `chosen.spells_selected`, verbatim — not
   * just spells added this session. Lets a Wizard spell add tell whether
   * this is truly "the first spell" (needs the atomic
   * `recordAndPrepareSpellSelection` bootstrap) or whether the deadlock is
   * already broken (the cheaper plain `addSpellSelection` suffices).
   */
  spellsSelected: SpellSelectionDto[];
  /**
   * The resolved target(s) for every chooser feat the character holds.
   *
   * `selectedFeats` alone cannot say *which* weapon a Weapon Focus names,
   * and a repeatable feat taken twice appears there as two identical
   * strings. One entry per chooser feat, not per pick — nothing in the data
   * model pairs pick N with target N, so that pairing is not invented.
   */
  chosenFeatTargets: ChosenFeatTargetsDto[];
  /**
   * Every `ComputationExplanation` the engine emitted for this build.
   *
   * This is the channel the sheet's Class Features section reads. Before it
   * existed the engine's 636+ corpus-cited explanation records — every
   * sneak-attack die, rage bonus, lay-on-hands pool, channel die, ki pool
   * and hex DC — were computed and tested on every load and then dropped
   * right here at the IPC boundary.
   */
  explanations: ExplanationDto[];
  /**
   * One entry per equipped item the engine identifies as a weapon. Drives
   * the Weapons tab's rows.
   *
   * Carries no summed damage total, deliberately — see
   * `WeaponDamageDto`.
   */
  weaponDamage: WeaponDamageDto[];
  /**
   * The ARG alternate racial traits this character actually holds, as corpus
   * record keys ("Dwarf ~ Minesight"), read back out of its persisted
   * `chosen.selected_choices` (SD-27).
   *
   * Same shape of gap, and same fix, as `selectedFeats` and `spellsSelected`:
   * without it nothing in the frontend can tell a loaded character's racial-
   * trait choices, so the sheet would show a Dwarf with 90 ft darkvision and
   * no way to say why.
   */
  selectedAlternateTraitKeys: string[];
  /**
   * **AT-34-E4-002**: the character's full persisted `chosen.selected_traits`,
   * verbatim — not just traits added this session. Same shape of gap, and
   * same fix, as `selectedFeats`: without it a re-opened trait picker would
   * show no checkboxes checked, and a mutation refresh that dropped it would
   * silently clear a saved character's trait choices.
   */
  selectedTraits: string[];
  /**
   * **This character's racial traits, resolved and rendered for *it*.**
   *
   * `selectedAlternateTraitKeys` carries the choice; this carries what the
   * choice *says*. Produced by `character_hub::resolve_racial_traits_for_character`,
   * which calls the same `race_trait_picker` renderer the Race Traits picker
   * screen consumes — one renderer, several consumers (`decisions.md §29.1`).
   *
   * Every `description` / `text` in it is rendered against this character's own
   * persisted `selectedFeats`, so a halfling holding ARG's `Fortunate One`
   * reads "4 times per day" where the book prints three. **Render verbatim** —
   * it is corpus prose with the engine's numbers resolved into it.
   *
   * Project it with `characterHub/racialTraitsModel.ts`; do not read the fields
   * directly in a component.
   *
   * **`load_saved_character` always sends one.** `null` marks a detail object
   * this frontend *built* rather than loaded — a mutation response reshaped by
   * `toCharacterMutationRefresh`, or the browser preview's sample. Those
   * responses genuinely carry no resolution, and a mutation can change one
   * (adding `Fortunate One` moves the halfling luck sentence), so carrying the
   * pre-mutation prose forward would show a stale number as if it were current.
   * The same reasoning, and the same fix, as `explanations` and `weaponDamage`:
   * left absent, and re-read through `refreshEngineRecords`.
   */
  resolvedRacialTraits: RaceSelectionResponse | null;
  /**
   * **SD-35 AT-35-E2-002 -- the "Rules and features" section.** Every held
   * sheet rule's line for this character, grouped by `kind`, as the live
   * evaluator rendered it: one final number, dice in final form, or the
   * rule's words. Rendered verbatim -- `value`, `also`, `prose` and
   * `condition` are the engine's own text, never re-derived here.
   */
  sheetLines: SheetLineDto[];
  /**
   * Why `sheetLines` is empty when the reason is not "this character holds
   * no rule": the sheet-rules package could not be read. `null` when it
   * loaded.
   */
  sheetRulesUnavailableReason: string | null;
  /**
   * SD-36 F6b: the skill bonuses the character's held FEAT records grant, folded per skill by
   * the engine (`feat_skill_bonus_sheet_rules::feat_skill_bonuses`) off the same rendered lines.
   * The Skills panel adds `skills[<id>]`, and `groups[<family>]` to every member of the family.
   */
  featSkillBonuses: FeatSkillBonusesDto;
  /**
   * SD-40 E2.6: the conditional bonuses on Hit Points, Initiative, the three saves, Armor Class
   * and (E2.19) CMB and CMD that the engine prints with their condition and never adds to the total
   * (`conditional_notes::conditional_notes`). The print lists them; the screen does not read them
   * yet. Absent on a mutation refresh (`toCharacterMutationRefresh`) until the sheet re-reads.
   */
  conditionalNotes?: ConditionalNotesDto;
  /**
   * SD-40 E2.8: the languages the character knows (`known_languages`), what the Skills panel's
   * Languages line lists. Absent on a mutation refresh until the sheet re-reads.
   */
  languages?: LanguagesDto;
  /**
   * SD-40 E2.17: the fly maneuverability the character's flight trait states, in its words
   * (`"average"`), beside the `speed.fly` explanations row; absent with no fly speed or no word.
   */
  flyManeuverability?: string;
  /**
   * SD-40 E2.21: energy resistances, damage reduction, spell resistance and immunities the
   * character holds (`resistances::resistances`); four empty lists when none. The print's
   * Resistances block and the Defense tab read it. Absent on a mutation refresh until the re-read.
   */
  resistances?: ResistancesDto;
  /**
   * SD-41 E2.1: the active equipment set and every set's name (`equipment_sets.json`). Absent for a
   * system with no sets, and on a mutation refresh until the sheet re-reads.
   */
  equipmentSets?: EquipmentSetsSummaryDto;
  /** SD-41 E2.1: each container copy's load in the active set; absent when none is held. */
  containerLoads?: ContainerLoadDto[];
  /** SD-41 E2.3: the character's "Ignore container capacity limits" override; absent when off. */
  ignoreContainerCapacity?: boolean;
  /** SD-41 E2.7: the campaigns the character belongs to; absent when none. */
  campaigns?: CampaignMembershipDto[];
  /** SD-41 E2.7: each campaign copy the latest write could not make ("<dir>: <reason>"); absent when all were written. */
  mirrorWarnings?: string[];
  /**
   * Q-E1.7-7 (D-35): a Starfinder character's player-made items (`custom.json` equipment, as an import
   * writes it), each name whole; absent when there is none and on a Pathfinder load (its Gear tab reads them).
   */
  playerMadeItems?: CustomRecord[];
  /**
   * SD-36 F7a: the engine's effective ability scores (`effective_ability_scores_dto`: the stored
   * score with the Human +2 applied) -- what the Abilities panel prints. Absent on a mutation
   * refresh (`toCharacterMutationRefresh`) until the sheet re-reads the character.
   */
  abilityScores?: AbilityScoresDto;
  /**
   * SD-36 F7a: the persisted `chosen.skill_allocations`, verbatim -- what the Skills panel and the
   * allocation dialog read. Absent on a mutation refresh until the re-read.
   */
  skillAllocations?: SkillAllocationEntryDto[];
}

/** Mirrors `FeatSkillContribution` (engine): one feat line's contribution to a skill. */
export interface FeatSkillContributionDto {
  /** Package skill id (`perception`), or the family (`knowledge`) when `group`. */
  skill: string;
  group: boolean;
  value: number;
  ruleId: string;
  label: string;
  bonusType: string | null;
}

/** Mirrors `FeatSkillNotFolded` (engine): a skill-targeting feat line not added, and why. */
export interface FeatSkillNotFoldedDto {
  skill: string;
  ruleId: string;
  label: string;
  reason: string;
}

/** Mirrors `FeatSkillBonuses` (engine). */
export interface FeatSkillBonusesDto {
  skills: Record<string, number>;
  groups: Record<string, number>;
  contributions: FeatSkillContributionDto[];
  situational: FeatSkillNotFoldedDto[];
  unknown: FeatSkillNotFoldedDto[];
}

/** Mirrors `ConditionalNote` (engine): one bonus a record states for a total but does not add. */
export interface ConditionalNoteDto {
  /** The record's line label (`Hardy`). */
  label: string;
  /** The line's printed value (`+2`), or `""` when the words carry it. */
  value: string;
  /** When it applies, in the engine's words. */
  condition: string;
  ruleId: string;
}

/** Mirrors `LanguagesDto` in `character_hub.rs`: the languages the character knows. */
export interface LanguagesDto {
  known: string[];
}

/** Mirrors `ConditionalNotes` (engine): the notes per total, in sheet-line order. */
export interface ConditionalNotesDto {
  hitPoints: ConditionalNoteDto[];
  initiative: ConditionalNoteDto[];
  fortitude: ConditionalNoteDto[];
  reflex: ConditionalNoteDto[];
  will: ConditionalNoteDto[];
  armorClass: ConditionalNoteDto[];
  /** SD-40 E2.19: CMB and CMD notes (combat maneuver words; "against" a maneuver is CMD). */
  combatManeuverBonus: ConditionalNoteDto[];
  combatManeuverDefense: ConditionalNoteDto[];
}

/** The active equipment set and every set's name, in file order. */
export interface EquipmentSetsSummaryDto {
  active: string;
  names: string[];
}

/** What a container holds: stated pounds, unlimited, or unstated (contents weigh in full). */
export type ContainerCapacityDto = { kind: 'pounds'; lbs: number } | { kind: 'unlimited' } | { kind: 'unstated' };

/** One container copy's load (`containers::container_loads`): `over` only against stated pounds. */
export interface ContainerLoadDto {
  copy: CopyKeyDto;
  contentsLbs: number;
  capacity: ContainerCapacityDto;
  over: boolean;
  /** What the contents weigh toward the carried total, in percent (SD-42 E4.7): 0 for a Bag of Holding; absent means 100. */
  contentsWeightPct?: number;
}

/** Mirrors `Resistances` (engine `pilot_compute::resistances`). */
export interface ResistancesDto {
  /** One per energy (`Acid`, `Cold`, `Electricity`, `Fire`, `Sonic`): the highest, every source named (`; `). */
  energy: { energy: string; amount: number; source: string }[];
  /** `amount`/`bypass` (`—` when nothing overcomes it), or the record's `words` and no number. */
  damageReduction: { amount: number | null; bypass: string; words: string | null; source: string }[];
  spellResistance: { value: number | null; words: string | null; source: string }[];
  immunities: { name: string; source: string }[];
}

/** No feat skill bonus: the value a response carries before the engine has answered. */
export const NO_FEAT_SKILL_BONUSES: FeatSkillBonusesDto = { skills: {}, groups: {}, contributions: [], situational: [], unknown: [] };

/** Mirrors `SheetLineDto` in `character_hub.rs` -- one line of the "Rules and features" section. */
export interface SheetLineDto {
  /** `<book>:<kind>:<slug>` -- the rule id, verbatim. */
  id: string;
  /** The record kind (`feat`, `class_feature`, ...); the section groups by it. */
  kind: string;
  label: string;
  /** `'number'`, `'dice'` or `'words'`. */
  form: 'number' | 'dice' | 'words';
  /** The value as the player writes it: `"+2"`, `"15"`, `"1d8+2"`; `""` for words. */
  value: string;
  /** Second/third numbers on the line, already printed: `"6/day"`, `"CL 5"`, `"DC 15"`. */
  also: string[];
  /** The rule's words with every slot filled. */
  prose: string;
  /** The situational condition, when the rule has one: `"when jumping"`. */
  condition: string | null;
}

/** Mirrors `ExplanationDto` in `character_hub.rs`. */
export interface ExplanationDto {
  /** Stable engine id, e.g. `class_chassis.rogue.sneak_attack`. */
  id: string;
  /** The computed magnitude this record explains. */
  value: number;
  /**
   * The engine's own corpus-cited derivation text.
   *
   * **Render verbatim.** Never paraphrase, summarise, or regenerate it:
   * it is the rules citation, and rewriting it here would create a second,
   * unverified source of rules prose — the hand-authored-rules-data debt
   * `docs/governance/no-stub-mvp-doctrine.md` forbids, and the same
   * discipline the Pets tab established.
   */
  detail: string;
}

/** Mirrors `DiceExpressionDto` in `character_hub.rs`. */
export interface DiceExpressionDto {
  count: number;
  dieSize: number;
}

/** Mirrors `WeaponFeatEffectDto` in `character_hub.rs`. */
export interface WeaponFeatEffectDto {
  featKey: string;
  damageBonus: number;
}

/**
 * Mirrors `WeaponDamageDto` in `character_hub.rs` — one equipped weapon's
 * corpus-cited damage facets.
 *
 * Every facet is nullable, and `null` means the engine found no corpus
 * token for it on this weapon. That is honest absence, not zero: a null
 * critical multiplier is not `x0` and not a defaulted `x2`, and the sheet
 * must render it as absent.
 *
 * There is deliberately no summed damage total. No such formula exists
 * anywhere in the engine, and the wield multiplier needed to build one
 * honestly is unknown — see `contract.rs`'s `PilotReceipt::weapon_damage`
 * boundary note. The sheet shows the breakdown as separate columns.
 */
export interface WeaponDamageDto {
  weaponItemId: string;
  /** The resolved corpus record key, e.g. `Longsword (Base)`. */
  weaponRecordKey: string | null;
  baseDice: DiceExpressionDto | null;
  /**
   * The Strength modifier's contribution to this weapon's damage. Bounded
   * to the primary hand — `EquipmentSelection` carries no hand-slot field
   * yet, so a genuine off-hand weapon currently shows its primary-hand
   * fraction.
   */
  strDamageModifier: number | null;
  /** `OneHanded` / `TwoHanded` / `Light`, from the corpus `WIELD:` token. */
  wieldCategory: string | null;
  enhancementAttackBonus: number | null;
  enhancementDamageBonus: number | null;
  /** Inclusive `[low, high]` threat bounds, e.g. `[19, 20]`. */
  criticalThreatRange: [number, number] | null;
  criticalMultiplier: number | null;
  /** Range increment in feet the weapon's record states (a Dagger's 10); null for a melee weapon (SD-40 E2.14). */
  rangeIncrement?: number | null;
  /** Constant feat damage bonuses; gathered per character, not per weapon. */
  featEffects: WeaponFeatEffectDto[];
  /** False for a carried (stowed) weapon: its row is the engine's as if wielded (SD-41 `decisions.md §9`). */
  inHand: boolean;
  /** The Unarmed strike row every character ends with (`decisions.md §22`). */
  unarmed: boolean;
  /** An attack a class feature gives (an alchemist's Bomb), no copy behind it: nothing to drop. Absent when false. */
  granted?: boolean;
  /** The strike deals nonlethal damage (Unarmed without Improved Unarmed Strike). */
  nonlethal: boolean;
  /** The weapon fires ammunition (`decisions.md §23`). */
  usesAmmunition: boolean;
  /** Pieces of matching ammunition carried, as the engine counts them; 0 when it uses none. */
  ammunitionCarried: number;
  /** The ammunition family the weapon's record names (`Arrow`); absent when it names none. */
  ammunitionFamily?: string;
  /** The die this copy deals instead of its record's, as its file writes it (`2d4`); `baseDice` holds it when it reads as dice. */
  damageOverride?: string;
  /** The copy's properties (a `.pcg` line's `SPROP`), printed as text; absent when it has none. */
  properties?: string[];
  /** The name the row prints under: the copy's custom name, else an alias's base record name (`Heavy Flail`); absent when the record's own name serves. */
  name?: string;
  /** The key of this copy's own `combat.weapon_*` rows (`longsword.1`) when they differ from its kind's; absent when it reads its kind's. */
  copyRow?: string;
}

export interface ChosenFeatTargetsDto {
  /** Verbatim as it appears in `selectedFeats`. */
  featId: string;
  /** `'Weapon'`, `'Skill'` or `'SpellSchool'`. */
  targetKind: string;
  /**
   * Prefix-stripped targets. Empty when the feat is held but no target was
   * ever recorded — a real state to display, not an error.
   */
  targets: string[];
}

export async function loadSavedCharacterDetail(
  request: LoadSavedCharacterRequest
): Promise<LoadSavedCharacterResponse> {
  if (!hasTauriRuntime()) {
    throw new Error('Tauri runtime not available for loading a saved character');
  }

  try {
    return await invoke<LoadSavedCharacterResponse>('load_saved_character', { request });
  } catch (cause: unknown) {
    throw new Error(`Failed to load saved character: ${formatError(cause)}`);
  }
}
