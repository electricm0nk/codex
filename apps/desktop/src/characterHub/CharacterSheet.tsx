import { Fragment, useEffect, useMemo, useReducer, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import type { CharacterHubListRowSurface } from './buildCharacterHubListSurface';
import {
  loadSavedCharacterDetail,
  NO_FEAT_SKILL_BONUSES,
  type ExplanationDto,
  type ConditionalNotesDto,
  type ResistancesDto,
  type FeatSkillBonusesDto,
  type LoadSavedCharacterResponse,
  type SheetLineDto,
  type SpellSelectionDto,
  type WeaponDamageDto,
} from '../boundary/loadSavedCharacterDetail';
import { previewLevelUp as previewLevelUpGrants } from '../boundary/previewLevelUp';
import { buildClassFeatureSurface, unmatchedClassFeatureDescriptions } from './classFeaturesModel';
import {
  loadClassFeatureDescriptions,
  type ClassFeatureDescriptionDto,
} from '../boundary/loadClassFeatureDescriptions';
import { loadClassFeatureFeatBridgeDescriptions } from '../boundary/loadClassFeatureFeatBridgeDescriptions';
import {
  buildRacialTraitsSurface,
  type RacialTraitRow,
  type RacialTraitsSurface,
} from './racialTraitsModel';
import type { RaceSelectionResponse } from '../boundary/loadAlternateRacialTraits';
import { buildWeaponsTabSurface, ABSENT as ABSENT_FACET, type WeaponRow } from './weaponsTabModel';
import type {
  AbilityScoresDto,
  CorpusDerivedDto,
  EncumbranceDto,
  EquipmentEffectsDto,
} from '../boundary/loadCreateCharacter';
import { buildAcBySourceRows, describeEncumbrance, effectiveMaxDexCap } from './encumbranceTabModel';
import { levelUpCharacter } from '../boundary/levelUpCharacter';
import { purchaseEquipment } from '../boundary/purchaseEquipment';
import { MarketButton } from './MarketButton';
import { PrintDialog } from './PrintDialog';
import { PROGRESSION_DRAWER_CLOSED, ProgressionDrawer, ProgressionLedger, progressionDrawerReducer } from './ProgressionDrawer';
import { CustomDialog } from './CustomDialog';
import { MarkdownField } from '../editor/MarkdownField';
import { CustomTab } from './CustomTab';
import { CustomItemsExchangeDialog } from './CustomItemsExchangeDialog';
import { HouseRulesDialog } from './HouseRulesDialog';
import { EMPTY_CUSTOM, customIsEmpty, customOverrides, savedIntelligenceModifier, withCustomSkillPoints, withFavoredSkillRanks, sheetHitPoints, sheetLandSpeed, sheetSwimSpeed, sheetFlySpeed, withOverride, type CharacterCustom, type CustomOverrides, type HpMethod } from './customModel';
import { loadCharacterCustom, saveCharacterCustom } from '../boundary/characterCustom';
import { DEFAULT_PRICE_MODE, type PriceMode } from './priceMode';
import { attachEquipmentModifier } from '../boundary/attachEquipmentModifier';
import { addSpellSelection, type SpellWayInDto } from '../boundary/addSpellSelection';
import { listProgressionLedger } from '../boundary/listProgressionLedger';
import { recordAndPrepareSpellSelection } from '../boundary/recordAndPrepareSpellSelection';
import { addFeatSelection } from '../boundary/addFeatSelection';
import {
  removeEquipmentSelection,
  removeFeatSelection,
  removeSpellSelection,
} from '../boundary/removeSelection';
import { addTraitSelection } from '../boundary/addTraitSelection';
import { addAbilitySelection, removeAbilitySelection, type AbilitySubTabId } from '../boundary/abilities';
import { setEquipmentActiveState } from '../boundary/setEquipmentActiveState';
import { listEquipment } from '../boundary/listEquipment';
import { listSpells } from '../boundary/listSpells';
import { listFeats, listFeatsForCharacter } from '../boundary/listFeats';
import { cloneCharacter } from '../boundary/cloneCharacter';
import { recomputeCharacter, type RecomputedCharacterSnapshotDto } from '../boundary/recomputeCharacter';
import { buildRecomputeCharacterRequest } from './characterHubRuntime';
import { ActionBanner, CAMPAIGN_MANAGER_ART, type RuleSetId } from './LandingScreen';
import {
  blockedMessageFromDiagnostics,
  detailHoldsEngineRecordsFor,
  publishOneRead,
  toCharacterMutationRefresh,
  toEngineRecords,
  type EngineRecords,
} from './characterSheetRefresh';
import { resolveSpellRouting } from './spellRoutingModel';
import { getHideUnmetFeats, setHideUnmetFeats } from '../settings/featPickerPreference';
import {
  HIDE_UNMET_FEATS_LABEL,
  describeFeatCatalogCoverage,
  formatMarketPrice,
  mapEquipmentCatalogEntries,
  mapFeatCatalogEntries,
  mapSpellCatalogEntries,
  marketPlacementWords,
  marketMoneyMoved,
  type MarketRow,
} from './itemPickerFilter';
import { describeFeatTarget, mergeChosenFeatTarget, resolveSelectedFeatEntries } from './featsTabModel';
import {
  itemSpellLines,
  powerLines,
  buildSpellPickerOffering,
  castableSpellLevels,
  castingClassIds,
  copiedSpellKeys,
  describeSpellAcquisition,
  describeSpellSchoolAndLevel,
  resolveSelectedSpellEntries,
  spellLevelSections,
  spellsTabOpening,
  spellSourceClassIds,
  spellbookClass,
  wholeListClassIds,
  withWholeClassLists,
  type SpellTabRow,
} from './spellsTabModel';
import { buildPetsTabView } from './petsTabModel';
import { buildSaveRows } from './defenseSavesModel';
import { describeEligibilityDelta, eligibilityDelta } from './featEligibilityDelta';
import type { FeatCatalogEntryDto } from '../boundary/listFeats';
import { DESKTOP_EXPORT_DEPS, runCharacterExport } from './characterExport';
import { resolveSelectedTraits } from './traitsTabModel';
import { resolveAddSpellAffordance } from './addSpellAffordanceModel';
import { loadCharacterTraits, type CharacterTraitOptionDto } from '../boundary/loadCharacterTraits';
import type { BaseSavesDto, CreateCharacterOutcome, PilotSnapshotDto } from '../boundary/loadCreateCharacter';
import type { SpellCatalogEntryDto } from '../boundary/loadSpellCatalog';
import { loadClassSpellLevels, type ClassSpellLevelsDto } from '../boundary/loadClassSpellLevels';
import { ItemPickerModal, type ItemPickerEntry } from './ItemPickerModal';
import { SpellFilterSelects } from './SpellFilterSelects';
import { filterSpellRows, spellFacets } from './spellDialogModel';
import { describeMarketEntry } from '../boundary/describeMarketEntry';
import { MarketDialog, type MarketDeal, type MarketHeldCopy, type MarketOutcome } from './MarketDialog';
import { mapMarketTableRows } from './marketModel';
import type { CreateItemFields } from './CreateItemDialog';
import { purchaseCustomEquipment, type CustomEquipmentBuild } from '../boundary/purchaseCustomEquipment';
import { createCustomItem } from '../boundary/createCustomItem';
import { moveEquipmentCopy } from '../boundary/moveEquipmentCopy';
import { GearScreen, loadGearCatalog } from './GearScreen';
import { OneTimeMovePending, oneTimeMoveAtOpen } from './gearOneTimeMove';
import type { CustomizeTarget } from './CustomizeCopyDialog';
import { OverrideTag, classLevelsAdmitted, flagsOf } from './OverrideTag';
import { describeHeldEquipment } from '../boundary/describeHeldEquipment';
import { listHeldEquipment, sellableCopies, type CopyKeyDto, type HeldEquipmentCopyDto, type PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { listMarket, type MarketCategory } from '../boundary/listMarket';
import { listWeaponTargetsForFeat } from '../boundary/listWeaponTargets';
import type { AdmittedRecordDto, ChosenFeatTargetsDto } from '../boundary/loadSavedCharacterDetail';
import {
  exoticWeaponPicks,
  featTargetPickerTitle,
  powerTargetOptions,
  skillTargetOptions,
  spellSchoolTargetOptions,
  weaponTargetOptions,
} from './featTargetOptions';
import {
  buildLevelEntries,
  buildNextEntries,
  formatHeldClasses,
  levelGrantsFeat,
  parseHeldClasses,
  previewLevelUp,
  readFeatBudget,
  totalCharacterLevel,
  totalSkillPoints,
  type FeatBudgetView,
  type HeldClass,
  type LevelEntry,
} from './characterProgression';
import { readGrantedFeats, readSenses, visionCell, type GrantedFeatLine } from './grantedLinesModel';
import {
  LOADING_CLASS_FACTS,
  classFactsNotice,
  classFactsQueries,
  failedClassFacts,
  loadedClassFacts,
  summarizeCasterLevel,
  summarizeWeaponProficiency,
  type ClassFactsState,
  type WeaponProficiencySummary,
} from './classFactsModel';
import { listClassFacts } from '../boundary/listClassFacts';
import { AGE_OPTIONS, ALIGNMENT_OPTIONS, deriveRaceTraits, type RaceOption } from './characterHubModel';
import { loadRaceRosterSurface } from './raceRoster';
import { PortraitUpload } from './PortraitUpload';
import { LevelUpDialog } from './LevelUpDialog';
import { SkillAllocationDialog } from './SkillAllocationDialog';
import {
  DEFAULT_PICK_MARKER,
  allocationFromPersisted,
  classSkillLookup,
  featSkillBonusesWithoutARow,
  isClassSkill,
  sheetSkillRanks,
  sheetSkillTotal,
  type ClassSkillLookup,
  persistedFromAllocation,
  skillPointsSpent,
  skillRows,
  totalSkillPointsAvailable,
} from './skillsModel';
import { AbilitiesPanel } from './panels/AbilitiesPanel';
import { furtherAttacks } from './attackPanelModel';
import { ArmorClassPanel, AttackPanel, SavingThrowsPanel, SpeedPanel } from './panels/CombatPanels';
import { ResistancesPanel } from './panels/ResistancesPanel';
import { conditionalBonusLines } from './conditionalBonusesModel';
import { StatBox, StatTile, fmt, fmtOrAbsent, panel } from './panels/StatBox';
import { AppMenu } from '../layout/AppMenu';
import { SquareBlock, initiativeRow } from './panels/SquareBlock';
import { NAME_BOX_STYLE, StatBlockToggle, StatLine, isStatBlockOpen, rememberStatBlockOpen, type StatSources } from './statLine';
import { GEAR_LAYOUT } from './gearLayout';
import { SHEET_LAYOUT, SHEET_REGION_STYLES, boxesInColumn, type SheetBoxId, type SheetStack } from './sheetLayout';
import { SheetFrame } from './SheetFrame';
import { ensureClassRosterLoaded, useClassCatalog } from './classRoster';
import { setSkillAllocations, type SkillAllocationEntryDto } from '../boundary/setSkillAllocations';
import { loadCharacterBio, updateCharacterBio } from '../boundary/characterBio';
import { adjustCharacterMoney, copperToGp, gpToCopper, loadCharacterMoney, type CharacterMoneyDto } from '../boundary/characterMoney';
import type { ActiveStateDto } from '../boundary/addEquipmentSelection';
import type { CampaignMembershipDto } from '../boundary/setCharacterCampaigns';
import { CampaignMembershipDialog } from './CampaignMembershipDialog';
import { RestTextPanel } from './RestText';
import { LanguagesField } from './LanguagesField';
import { AbilitiesTab } from './AbilitiesTab';
import { AbilityOverridesContext, AbilitySubTab, type AbilityOptionInfo } from './AbilitySubTab';
import { activeCampaigns, campaignFieldText, standInCampaigns } from './campaignMembershipModel';

/**
 * Pathfinder 1e character sheet, patterned after Pathbuilder 2e's three-column
 * layout: a left level-progression rail, a center stat column, and a right
 * tabbed content area. Real values (name, level, ability modifiers, AC, saves)
 * come from the loaded snapshot; slots we do not yet compute (feats, per-skill
 * training, weapons) render as "Not Selected" scaffolding.
 *
 * The sheet is game-system specific — this is the Pathfinder 1e variant; other
 * rule sets will supply their own sheet later.
 */

// ---------- shared bits ----------

/**
 * Reads one `ComputationExplanation` magnitude by its stable engine id.
 *
 * `null` — never a defaulted 0 — when the engine emitted no such record: a
 * blocked build has no computed value, and 0 is a real, different answer.
 */
function engineValue(explanations: readonly ExplanationDto[], id: string): number | null {
  const record = explanations.find((explanation) => explanation.id === id);
  return record ? record.value : null;
}


const ZERO_ABILITIES: AbilityScoresDto = {
  strength: 0,
  dexterity: 0,
  constitution: 0,
  intelligence: 0,
  wisdom: 0,
  charisma: 0,
};

/** Shared style for the tab-content affordances (Market / Add Spell / Print). */
const addItemButtonStyle: CSSProperties = {
  backgroundColor: 'var(--color-surface)',
  border: '1px solid var(--color-border)',
  borderRadius: 8,
  color: 'var(--color-text)',
  cursor: 'pointer',
  padding: '0.5rem 1.5rem',
};

/**
 * The per-row undo control on a feat / spell / equipment selection.
 *
 * Deliberately quiet (muted, small, no fill) rather than a destructive red:
 * every one of these removals is reversible by re-adding the selection, and
 * each is refused with a stated reason when it is not safe — a shouting
 * button would imply a danger the guard already handles.
 */
const removeItemButtonStyle: CSSProperties = {
  backgroundColor: 'transparent',
  border: '1px solid var(--color-border)',
  borderRadius: 6,
  color: 'var(--color-text-muted)',
  cursor: 'pointer',
  fontSize: '0.7rem',
  padding: '0.15rem 0.55rem',
};

const EQUIPMODS_CATEGORY = 'Equipmods';
/** Pathfinder's money; Starfinder and Cyberpunk serve their own sheets. */
const MARKET_CURRENCY = 'gp';

/** The class id `list_class_creation_roster` serves for Wizard (`class:wizard`). */
const WIZARD_CLASS_ID = 'class:wizard';

export interface ItemPickerConfig {
  title: string;
  searchPlaceholder: string;
  loadEntries: () => Promise<ItemPickerEntry[]>;
  onSelect: (entry: ItemPickerEntry) => void;
  /** The picker shows the "Hide feats I don't qualify for" checkbox. */
  offersHideUnavailable?: true;
}

/**
 * Pure dispatch table backing the Add Spell / Add Feat / Attach Modifier
 * onClick affordances (criterion 7.4): which title to show, which real
 * corpus query to run (`listEquipment` narrowed to `Equipmods`, the
 * unfiltered `listSpells`, or the unfiltered `listFeats`), and which real
 * mutation handler (`addSpellSelection`-backed, `addFeatSelection`-backed,
 * or `attachEquipmentModifier`-backed) the user's pick gets routed to.
 * Buying equipment is the Market's (`MarketDialog.tsx`). Extracted from the render body so it is
 * unit-testable without a DOM — this repo has no jsdom/testing-library —
 * per the same split already used for `itemPickerFilter.ts` and
 * `characterSheetRefresh.ts`.
 */
export function buildItemPickerConfig(
  kind: 'spell' | 'feat' | 'featTarget' | 'modifier' | null,
  deps: {
    loadEquipment: (category: string) => Promise<ItemPickerEntry[]>;
    loadSpells: () => Promise<ItemPickerEntry[]>;
    loadFeats: () => Promise<ItemPickerEntry[]>;
    loadFeatTargets: () => Promise<ItemPickerEntry[]>;
    onSelectSpell: (entry: ItemPickerEntry) => void;
    onSelectFeat: (entry: ItemPickerEntry) => void;
    onSelectFeatTarget: (entry: ItemPickerEntry) => void;
    onSelectModifier: (entry: ItemPickerEntry) => void;
  }
): ItemPickerConfig | null {
  if (kind === 'spell') {
    return {
      title: 'Add Spell',
      searchPlaceholder: 'Search spells…',
      loadEntries: deps.loadSpells,
      onSelect: deps.onSelectSpell,
    };
  }
  if (kind === 'feat') {
    return {
      title: 'Add Feat',
      searchPlaceholder: 'Search feats…',
      loadEntries: deps.loadFeats,
      onSelect: deps.onSelectFeat,
      offersHideUnavailable: true,
    };
  }
  // Second step of the two-step chooser-feat flow: the feat is picked
  // first, then the thing it names. The title is overridden at the call
  // site with the feat's own name, so the user sees what they are choosing
  // for rather than a bare "Choose a target".
  if (kind === 'featTarget') {
    return {
      title: 'Choose a target',
      searchPlaceholder: 'Search targets…',
      loadEntries: deps.loadFeatTargets,
      onSelect: deps.onSelectFeatTarget,
    };
  }
  if (kind === 'modifier') {
    return {
      title: 'Attach Modifier',
      searchPlaceholder: 'Search equipment modifiers…',
      loadEntries: () => deps.loadEquipment(EQUIPMODS_CATEGORY),
      onSelect: deps.onSelectModifier,
    };
  }
  return null;
}

function NavCard(props: { label: string; value: string }) {
  return (
    <div style={{ ...panel, padding: '0.55rem 0.75rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.68rem', letterSpacing: '0.04em', margin: 0, textTransform: 'uppercase' }}>
        {props.label}
      </p>
      <p style={{ color: 'var(--color-text)', fontWeight: 700, margin: '0.1rem 0 0' }}>{props.value}</p>
    </div>
  );
}

/**
 * One racial trait, with the prose the engine rendered for *this* character.
 *
 * Replaces the name-only `NavCard` this section used to show for each chosen
 * alternate: a card reading "Adaptable Luck" told a player which choice they
 * made and nothing about what it does, while the sentence stating the number —
 * already computed, already carrying their feats — reached no screen at all
 * (`decisions.md §29.1`, the producer-with-no-consumer trap).
 *
 * `row.text` is rendered verbatim. It is corpus prose with the engine's own
 * magnitudes resolved into it, and rewriting any of it here would create a
 * second, unverified source of rules text.
 */
function RacialTraitCard(props: { row: RacialTraitRow }) {
  const { row } = props;
  return (
    <div style={{ ...panel, padding: '0.55rem 0.75rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.68rem', letterSpacing: '0.04em', margin: 0, textTransform: 'uppercase' }}>
        {row.roleLabel}
        <span style={{ letterSpacing: 0, textTransform: 'none' }}> · {row.book}</span>
      </p>
      <p style={{ color: 'var(--color-text)', fontWeight: 700, margin: '0.1rem 0 0' }}>{row.name}</p>
      <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.25rem 0 0' }}>{row.text}</p>
      {row.replaces.length > 0 ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.68rem', margin: '0.25rem 0 0' }}>
          Replaces {row.replaces.join(', ')}.
        </p>
      ) : null}
      {/* The engine's own claim, derived by rendering the record twice — never
          this component inferring a move from the feat list. */}
      {row.movedByFeats ? (
        <p style={{ color: 'var(--color-accent)', fontSize: '0.68rem', margin: '0.2rem 0 0' }}>
          A feat this character holds changed the numbers above.
        </p>
      ) : null}
      {row.droppedArgs.length > 0 ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.68rem', margin: '0.2rem 0 0' }}>
          The engine could not resolve {row.droppedArgs.join(', ')}, so this description is incomplete.
        </p>
      ) : null}
    </div>
  );
}

function LevelBenefitCard(props: { benefit: LevelEntry; skillPoints: number | null; variant: 'current' | 'next' }) {
  const { benefit, variant } = props;
  return (
    <div
      style={{
        ...panel,
        backgroundColor: variant === 'next' ? 'var(--color-surface-2)' : 'var(--color-surface)',
        borderStyle: variant === 'next' ? 'dashed' : 'solid',
        padding: '0.55rem 0.7rem',
      }}
    >
      <p style={{ color: 'var(--color-accent)', fontSize: '0.78rem', fontWeight: 800, letterSpacing: '0.02em', margin: 0 }}>
        Level {benefit.classLevel} {benefit.classLabel}
      </p>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0.15rem 0 0.25rem' }}>
        Skill points: {props.skillPoints === null ? 'Unknown' : props.skillPoints}
      </p>
      <ul style={{ margin: 0, paddingLeft: '1.1rem' }}>
        {benefit.features.map((feature) => (
          <li key={feature} style={{ color: 'var(--color-text-secondary)', fontSize: '0.8rem', marginBottom: '0.1rem' }}>
            {feature}
          </li>
        ))}
      </ul>
    </div>
  );
}

// ---------- center column ----------

function IdentityPanel(props: { name: string; campaign: string; onEditCampaigns: () => void }) {
  return (
    <div style={NAME_BOX_STYLE}>
      <div style={{ minWidth: 0 }}>
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.6rem', margin: 0 }}>Character Name</p>
        <p style={{ fontWeight: 700, margin: '0.1rem 0 0', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{props.name}</p>
      </div>
      <button
        type="button"
        data-testid="sheet-campaign-field"
        title="Add this character to campaigns, or remove it"
        onClick={props.onEditCampaigns}
        style={{ background: 'none', border: 'none', color: 'inherit', cursor: 'pointer', font: 'inherit', minWidth: 0, padding: 0, textAlign: 'right' }}
      >
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.6rem', margin: 0 }}>Campaign</p>
        <p style={{ fontWeight: 700, margin: '0.1rem 0 0', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{props.campaign}</p>
      </button>
    </div>
  );
}

function SkillsPanel(props: {
  abilities: AbilityScoresDto;
  heldClasses: HeldClass[];
  /** SD-36 F6a: the engine's class skills for the held classes (`classSkillLookup`). */
  classSkills: ClassSkillLookup;
  isHuman: boolean;
  /** `list_class_facts` has not answered yet: a loading line shows instead of the Unknown note. */
  classFactsLoading: boolean;
  allocation: Record<string, number>;
  /**
   * SD-36 F6b: the engine's feat skill-bonus fold (`featSkillBonuses` on the sheet response). The
   * totals already hold what it folds; the panel prints what no row adds.
   */
  featSkillBonuses: FeatSkillBonusesDto;
  /**
   * The sheet response's explanations. Each row prints its `skill.total.<skill>` row (E8.7), the one
   * total the printed sheet reads too.
   */
  explanations: readonly ExplanationDto[];
  /** SD-40 E2.8: the sheet response's `languages.known`, printed on the Languages line. */
  knownLanguages: readonly string[];
  /** SD-40 E2.27: saves the Languages field's list with the bio (on blur, only when it changed). */
  onLanguagesCommit: (languages: string[]) => void;
  onOpenDialog: () => void;
  custom: CharacterCustom;
}) {
  const spent = skillPointsSpent(props.allocation);
  const budgetIntelligence = savedIntelligenceModifier(props.abilities.intelligence, props.explanations);
  const available = withFavoredSkillRanks(withCustomSkillPoints(totalSkillPointsAvailable(props.heldClasses, budgetIntelligence, props.isHuman), props.custom), props.explanations);
  const remaining = available === null ? null : available - spent;
  // SD-36 F6a: a held class the engine's class-skill reader cannot answer is named with its
  // reason, not silently scored as all-cross-class.
  const withoutClassSkills = props.classSkills.unanswered;
  // SD-36 F6b: a served feat bonus whose skill has no row here is printed, never dropped.
  const featBonusesWithoutARow = featSkillBonusesWithoutARow(props.featSkillBonuses);
  const featBonusesNotAdded = [...props.featSkillBonuses.situational, ...props.featSkillBonuses.unknown];

  return (
    <StatBox title="Skills">
      <button
        type="button"
        onClick={props.onOpenDialog}
        title="Manage skill allocation"
        style={{
          alignItems: 'center',
          backgroundColor: remaining !== null && remaining > 0 ? 'var(--color-surface-2)' : 'transparent',
          border: `1px solid ${remaining !== null && remaining > 0 ? 'var(--color-accent)' : 'var(--color-border)'}`,
          borderRadius: 6,
          cursor: 'pointer',
          display: 'flex',
          fontSize: '0.75rem',
          justifyContent: 'space-between',
          marginBottom: '0.5rem',
          padding: '0.35rem 0.55rem',
          width: '100%',
        }}
      >
        <span style={{ color: 'var(--color-text-secondary)' }}>Manage skill allocation</span>
        {remaining === null ? (
          <span style={{ color: 'var(--color-warn)' }}>skill points Unknown</span>
        ) : remaining > 0 ? (
          <span style={{ color: 'var(--color-accent)', fontWeight: 800 }}>{remaining} unallocated</span>
        ) : (
          <span style={{ color: 'var(--color-text-muted)' }}>fully allocated</span>
        )}
      </button>
      {props.classFactsLoading ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 0.4rem' }}>Loading class skills…</p>
      ) : withoutClassSkills.length > 0 ? (
        <p role="note" style={{ color: 'var(--color-warn)', fontSize: '0.72rem', margin: '0 0 0.4rem' }}>
          Class skills Unknown for {withoutClassSkills.map((entry) => `${entry.classLabel} (${entry.reason})`).join('; ')}: no
          class-skill bonus is applied for {withoutClassSkills.length === 1 ? 'it' : 'them'}.
        </p>
      ) : null}
      <div className="skill-rows" style={{ display: 'flex', flexDirection: 'column', gap: '0.15rem' }}>
        {skillRows(props.allocation).map((skill) => {
          const classSkill = isClassSkill(props.classSkills, skill.name);
          const ranks = sheetSkillRanks(props.explanations, skill.name);
          const total = sheetSkillTotal(props.explanations, skill.name);
          return (
            <div key={skill.name} style={{ alignItems: 'center', display: 'flex', fontSize: '0.85rem', gap: '0.4rem' }}>
              <span style={{ color: 'var(--color-text-secondary)', width: 34 }}>{total === null ? '—' : fmt(total)}</span>
              <span style={{ color: classSkill ? 'var(--color-text)' : 'var(--color-text-secondary)' }}>{skill.name}</span>
              {ranks !== null && ranks > 0 ? <span style={{ color: 'var(--color-text-muted)', fontSize: '0.7rem' }}>({ranks})</span> : null}
              {classSkill && props.classSkills.isDefaultPick(skill.name) ? (
                <span style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem' }}>({DEFAULT_PICK_MARKER})</span>
              ) : null}
            </div>
          );
        })}
      </div>
      {featBonusesWithoutARow.length > 0 ? (
        <p role="note" style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.4rem 0 0' }}>
          Feat skill bonuses:{' '}
          {featBonusesWithoutARow.map((entry) => `${fmt(entry.value)} ${entry.labels.join(', ')}`).join('; ')}
        </p>
      ) : null}
      {featBonusesNotAdded.length > 0 ? (
        <p role="note" style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0.4rem 0 0' }}>
          Not added to a total: {featBonusesNotAdded.map((entry) => `${entry.label} (${entry.reason})`).join('; ')}
        </p>
      ) : null}
      <hr style={{ border: 'none', borderTop: '1px solid var(--color-border)', margin: '0.6rem 0' }} />
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.03em', margin: '0 0 0.3rem', textTransform: 'uppercase' }}>
        Languages
      </p>
      <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.8rem', margin: 0 }}>
        {props.knownLanguages.join(', ')}
      </p>
      <LanguagesField known={props.knownLanguages} onCommit={props.onLanguagesCommit} />
    </StatBox>
  );
}

// ---------- right column ----------

// 'Details' and 'Bio' are deliberately absent: that content already renders
// unconditionally in the right-column `DetailsPanel` below, regardless of
// which tab is active, so a duplicate tab selector for it would only ever
// have shown a placeholder next to content that's already on screen.
// 'Overrides' was removed for the same reason (v0.8 F-5): it had no panel
// behind it, and a visible affordance with no behavior is a stub. Every
// tab listed here has a real panel in the switch below.
export const SHEET_TABS = ['Weapons', 'Defense', 'Gear', 'Spells', 'Pets', 'Abilities', 'Actions', 'Custom', 'Biography', 'Notes'] as const;
type Tab = (typeof SHEET_TABS)[number];

export interface BioFields {
  /**
   * v0.8 F-14: carried (not yet edited here) so the sheet's blur-save sends
   * back the value the create form persisted instead of blanking it —
   * `update_character_bio` replaces the whole sidecar.
   */
  playerName: string;
  alignment: string;
  deity: string;
  sex: string;
  age: string;
  height: string;
  weight: string;
  hair: string;
  eyes: string;
  /** SD-40 E2.27: carried so a blur-save of another bio field keeps it; edited on the Skills panel. */
  languages: string[];
  /** SD-40 E3.6: the Biography and Notes text, carried so a blur-save of any bio field keeps it. */
  biography: string;
  notes: string;
}

export const BLANK_BIO_FIELDS: BioFields = {
  playerName: '',
  alignment: '',
  deity: '',
  sex: '',
  age: '',
  height: '',
  weight: '',
  hair: '',
  eyes: '',
  languages: [],
  biography: '',
  notes: '',
};

/** SD-40 E3.6: the Biography and Notes tabs: one Markdown field each (decisions §8 of the abilities package), saved with the bio on blur. */
function FreeTextTab(props: { label: 'Biography' | 'Notes'; hint: string; value: string; onChange: (text: string) => void; onBlur: () => void }) {
  return (
    <div>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.8rem', margin: '0 0 0.6rem' }}>{props.hint}</p>
      <MarkdownField key={props.label} label={props.label} value={props.value} onChange={props.onChange} onBlur={props.onBlur} />
    </div>
  );
}

const bioFieldLabelStyle: CSSProperties = {
  color: 'var(--color-text-muted)',
  fontSize: '0.62rem',
  letterSpacing: '0.03em',
  margin: '0 0 0.2rem',
  textTransform: 'uppercase',
};

const bioFieldInputStyle: CSSProperties = {
  backgroundColor: 'var(--color-surface-2)',
  border: '1px solid var(--color-border)',
  borderRadius: 6,
  boxSizing: 'border-box',
  color: 'var(--color-text)',
  fontSize: '0.85rem',
  fontWeight: 600,
  padding: '0.3rem 0.4rem',
  width: '100%',
};

function BioField(props: { label: string; children: ReactNode }) {
  return (
    <div>
      <p style={bioFieldLabelStyle}>{props.label}</p>
      {props.children}
    </div>
  );
}

/** Calculated, non-editable value shown alongside the editable bio fields. */
function CalculatedBioField(props: { label: string; value: string }) {
  return (
    <div>
      <p style={bioFieldLabelStyle}>{props.label}</p>
      <p style={{ fontWeight: 600, margin: 0 }}>{props.value}</p>
    </div>
  );
}

/**
 * Character bio / physical details panel in the left rail, under Class.
 * Alignment/Deity/Sex/Age/Height/Weight/Hair/Eyes are the character's own
 * choices, so they're editable here; Vision and Size are derived from race
 * and rendered read-only. Edits persist to the real `bio.json` sidecar via
 * `onBioBlur` (fired on field blur, not per keystroke, to avoid a Tauri
 * round trip on every character typed) — see `handleBioBlur` in
 * `CharacterSheet`.
 */
function DetailsPanel(props: {
  vision: string;
  size: string;
  bio: BioFields;
  onBioChange: (patch: Partial<BioFields>) => void;
  onBioBlur: () => void;
}) {
  const { bio, onBioChange, onBioBlur } = props;
  return (
    <div style={{ ...panel, marginBottom: '1rem', padding: '0.75rem 1rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.06em', margin: '0 0 0.6rem', textTransform: 'uppercase' }}>
        Character Details
      </p>
      <div style={{ display: 'grid', gap: '0.75rem 1.25rem', gridTemplateColumns: 'repeat(auto-fit, minmax(120px, 1fr))' }}>
        <BioField label="Alignment">
          <select style={bioFieldInputStyle} value={bio.alignment} onChange={(event) => onBioChange({ alignment: event.target.value })} onBlur={onBioBlur}>
            <option value="">—</option>
            {ALIGNMENT_OPTIONS.map((option) => (
              <option key={option} value={option}>
                {option}
              </option>
            ))}
          </select>
        </BioField>
        <BioField label="Deity">
          <input aria-label="Deity" style={bioFieldInputStyle} value={bio.deity} onChange={(event) => onBioChange({ deity: event.target.value })} onBlur={onBioBlur} />
        </BioField>
        <BioField label="Sex">
          <select style={bioFieldInputStyle} value={bio.sex} onChange={(event) => onBioChange({ sex: event.target.value })} onBlur={onBioBlur}>
            <option value="">—</option>
            <option value="male">Male</option>
            <option value="female">Female</option>
          </select>
        </BioField>
        <BioField label="Age">
          <select style={bioFieldInputStyle} value={bio.age} onChange={(event) => onBioChange({ age: event.target.value })} onBlur={onBioBlur}>
            <option value="">—</option>
            {AGE_OPTIONS.map((option) => (
              <option key={option} value={option}>
                {option}
              </option>
            ))}
          </select>
        </BioField>
        <BioField label="Height">
          <input style={bioFieldInputStyle} value={bio.height} onChange={(event) => onBioChange({ height: event.target.value })} onBlur={onBioBlur} />
        </BioField>
        <BioField label="Weight">
          <input style={bioFieldInputStyle} value={bio.weight} onChange={(event) => onBioChange({ weight: event.target.value })} onBlur={onBioBlur} />
        </BioField>
        <BioField label="Hair">
          <input style={bioFieldInputStyle} value={bio.hair} onChange={(event) => onBioChange({ hair: event.target.value })} onBlur={onBioBlur} />
        </BioField>
        <BioField label="Eyes">
          <input style={bioFieldInputStyle} value={bio.eyes} onChange={(event) => onBioChange({ eyes: event.target.value })} onBlur={onBioBlur} />
        </BioField>
        <CalculatedBioField label="Vision" value={props.vision} />
        <CalculatedBioField label="Size" value={props.size} />
      </div>
      <p className="no-print" style={{ color: 'var(--color-text-faint)', fontSize: '0.7rem', margin: '0.6rem 0 0' }}>
        Vision and Size are calculated from race and aren't editable — a race this build has no profile for
        reads "Unknown" rather than a guessed value. The other fields save automatically when you leave the
        field.
      </p>
    </div>
  );
}

/**
 * The columns are exactly the facets `damage_total.rs` grounds per weapon —
 * base dice, the Strength contribution, weapon enhancement (damage and
 * attack kept apart, because they are separate corpus values), critical,
 * and wield category.
 *
 * The previous header set (`Attack / Damage / Type / Range`) promised two
 * things the engine does not compute: a single summed damage number, and
 * per-weapon type/range. It sat above a hardcoded "No weapons added yet."
 * with no row-rendering path at all.
 *
 * **No summed damage column, deliberately.** No summed damage-roll formula
 * exists anywhere in the engine, and the wield multiplier needed to build
 * one honestly is unknown — `contract.rs`'s `PilotReceipt::weapon_damage`
 * boundary note owns that decision and it stands. Each facet is its own
 * column; the player adds them at the table, where they know their own
 * grip.
 */
const WEAPON_COLUMNS = ['Weapon', 'Attack', 'Base Dice', 'STR', 'Enh. Dmg', 'Enh. Atk', 'Critical', 'Range', 'Wield'] as const;

const WEAPON_GRID_COLUMNS = '2fr repeat(8, 1fr)';

function WeaponsTab(props: {
  /** SD-36 F6a: the engine's weapon proficiency folded across held classes. */
  proficiency: WeaponProficiencySummary;
  /** `class facts unavailable: …` when `list_class_facts` failed; `null` otherwise. */
  factsNotice: string | null;
  /** `list_class_facts` has not answered yet: the tiers print `?` and a loading line shows. */
  factsLoading: boolean;
  weaponDamage: readonly WeaponDamageDto[];
  /** The engine rows each weapon's to-hit, attacks, range bands and firearm lines are read from (E3.7). */
  explanations: readonly ExplanationDto[];
  corpusDerived: CorpusDerivedDto | null;
  onOpenMarket: () => void;
  /**
   * Drop: moves the row's own copy to Not Carried, kept with its equipmods and no money moved
   * (`decisions.md §27`); the caption below states it.
   */
  onDropWeapon: (drop: NonNullable<WeaponRow['drop']>) => void;
}) {
  const categories = props.proficiency.tiers;
  const mark = (verdict: 'yes' | 'no' | 'unknown') => (verdict === 'yes' ? '✓' : verdict === 'no' ? '✗' : '?');
  const surface = buildWeaponsTabSurface(props.weaponDamage, props.corpusDerived, props.explanations);
  return (
    <div>
      {/* PF1 weapon proficiency categories */}
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: '1.5rem', justifyContent: 'center', marginBottom: '0.5rem' }}>
        {categories.map((category) => (
          // One inline run per tier ("✓ Martial Weapons"), so the mark and its tier read as one line.
          <span key={category.label} style={{ fontSize: '0.9rem' }}>
            <span
              style={{
                color:
                  category.proficient === 'yes'
                    ? 'var(--color-accent)'
                    : category.proficient === 'unknown'
                      ? 'var(--color-warn)'
                      : 'var(--color-text-faint)',
                fontWeight: 800,
              }}
            >
              {mark(category.proficient)}
            </span>{' '}
            <span style={{ color: category.proficient === 'yes' ? 'var(--color-text)' : 'var(--color-text-muted)' }}>
              {category.label} Weapons{category.proficient === 'unknown' ? ' (Unknown)' : ''}
            </span>
          </span>
        ))}
      </div>
      {props.proficiency.alsoProficientWith.length > 0 ? (
        <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.78rem', margin: '0 0 0.35rem', textAlign: 'center' }}>
          Also proficient with: {props.proficiency.alsoProficientWith.join(', ')}
        </p>
      ) : null}
      {props.proficiency.printed.map((line) => (
        <p key={line} style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0 0 0.35rem', textAlign: 'center' }}>
          {line}
        </p>
      ))}
      {props.factsLoading ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 0.35rem', textAlign: 'center' }}>
          Loading class facts…
        </p>
      ) : props.factsNotice ? (
        <p role="note" style={{ color: 'var(--color-warn)', fontSize: '0.72rem', margin: '0 0 0.35rem', textAlign: 'center' }}>
          {props.factsNotice}
        </p>
      ) : props.proficiency.unknown.length > 0 ? (
        <p role="note" style={{ color: 'var(--color-warn)', fontSize: '0.72rem', margin: '0 0 0.35rem', textAlign: 'center' }}>
          Weapon proficiency Unknown for {props.proficiency.unknown.join('; ')}
        </p>
      ) : null}
      <p style={{ color: 'var(--color-text-faint)', fontSize: '0.72rem', margin: '0 0 1.25rem', textAlign: 'center' }}>
        Proficiency granted by class (read from the engine); exotic weapons require the Exotic Weapon Proficiency feat.
      </p>

      <MarketButton onClick={props.onOpenMarket} testId="pf-weapons-market" />

      {/* PF1 weapon table header */}
      <div
        style={{
          borderBottom: '1px solid var(--color-border)',
          color: 'var(--color-text-muted)',
          display: 'grid',
          fontSize: '0.72rem',
          gridTemplateColumns: WEAPON_GRID_COLUMNS,
          gap: '0.5rem',
          letterSpacing: '0.04em',
          paddingBottom: '0.4rem',
          textTransform: 'uppercase',
        }}
      >
        {WEAPON_COLUMNS.map((column) => (
          <span key={column}>{column}</span>
        ))}
      </div>

      {surface.isEmpty ? (
        <p style={{ color: 'var(--color-text-faint)', margin: '1.25rem 0 0', textAlign: 'center' }}>
          No weapons equipped.
        </p>
      ) : (
        surface.rows.map((row, index) => (
          <div key={`${row.itemId}:${index}`} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.45rem 0' }}>
            {row.group === 'carried' && surface.rows[index - 1]?.group !== 'carried' ? (
              <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', letterSpacing: '0.04em', margin: '0 0 0.3rem', textTransform: 'uppercase' }}>
                Carried
              </p>
            ) : null}
            <div
              style={{
                display: 'grid',
                fontSize: '0.85rem',
                gap: '0.5rem',
                gridTemplateColumns: WEAPON_GRID_COLUMNS,
              }}
            >
              <span style={{ color: 'var(--color-text)', fontWeight: 700 }}>
                {row.name}
                {row.mark ? (
                  <span style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 400 }}> {row.mark}</span>
                ) : null}
              </span>
              <span style={{ color: 'var(--color-text)' }}>{row.attackCell}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.baseDice}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.strDamage}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.enhancementDamage}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.enhancementAttack}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.critical}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.range}</span>
              <span style={{ color: 'var(--color-text)' }}>{row.wield}</span>
            </div>
            {row.bands.length > 0 ? (
              <div aria-label={`${row.name} range bands`} style={{ color: 'var(--color-text-secondary)', display: 'flex', flexWrap: 'wrap', fontSize: '0.72rem', gap: '0.2rem 0.9rem', marginTop: '0.25rem' }}>
                {row.bandAttacks === ABSENT_FACET ? null : <span>Full attack {row.bandAttacks}</span>}
                {row.bands.map((band) => (
                  <span key={band.band}>
                    {band.distance} {band.value}
                    {band.touch ? ' vs touch AC' : ''}
                  </span>
                ))}
              </div>
            ) : null}
            {row.firearm ? (
              <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.25rem 0 0' }}>
                Misfire {row.firearm.misfire} · Capacity {row.firearm.capacity}
              </p>
            ) : null}
            {row.featEffects.length > 0 ? (
              <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.25rem 0 0' }}>
                Feat damage: {row.featEffects.join(', ')}
              </p>
            ) : null}
            {row.properties.map((property) => (
              <p key={property} style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.25rem 0 0' }}>
                {property}
              </p>
            ))}
            {row.ammunition ? (
              <div aria-label={`${row.name} ammunition`} style={{ alignItems: 'center', display: 'flex', flexWrap: 'wrap', gap: '0.2rem', marginTop: '0.3rem' }}>
                {Array.from({ length: row.ammunition.boxes }, (_, box) => (
                  <span key={box} aria-hidden="true" style={{ border: '1px solid var(--color-border)', display: 'inline-block', height: '0.7rem', width: '0.7rem' }} />
                ))}
                {row.ammunition.carried ? (
                  <span style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', marginLeft: '0.4rem' }}>{row.ammunition.carried}</span>
                ) : null}
              </div>
            ) : null}
            {row.drop === null ? null : (
              <div style={{ display: 'flex', justifyContent: 'flex-end', marginTop: '0.25rem' }}>
                <button
                  type="button"
                  aria-label={`Drop ${row.name}`}
                  onClick={() => row.drop && props.onDropWeapon(row.drop)}
                  style={removeItemButtonStyle}
                >
                  Drop
                </button>
              </div>
            )}
          </div>
        ))
      )}
      <p style={{ color: 'var(--color-text-faint)', fontSize: '0.7rem', margin: '0.5rem 0 0', textAlign: 'center' }}>
        Drop keeps the item and marks it Not Carried; sell it from the Market.
      </p>

      {/*
        The one thing this table deliberately does not show. Stating it is
        not an apology for a missing feature — it tells the player which
        arithmetic is theirs, so nobody reads the columns as an incomplete
        total.
      */}
      <p style={{ color: 'var(--color-text-faint)', fontSize: '0.7rem', margin: '0.9rem 0 0', textAlign: 'center' }}>
        Facets are shown separately, not summed: the damage total depends on how you wield the weapon
        this round, which the engine cannot know. {ABSENT_FACET} means the weapon's corpus record carries
        no value for that facet.
      </p>
    </div>
  );
}

/**
 * Honest "not shown" signal for `CorpusDerivedDto.unresolvedSpellIds` /
 * `unresolvedEquipmentItemIds` — real, disk-persisted selections that fall
 * outside the desktop app's tiny bundled demo corpus (`corpus_fixtures.rs`,
 * ~4 records total) and so can't be resolved to a display name, school, or
 * grounded status the way the rest of this tab renders. Shows only the raw
 * ids, which is all that's cleanly available — no fabricated detail about
 * what they are beyond that. This is exactly the mechanism behind the
 * "0 of 3" / "1 of 3" spell-count inconsistency found in the frontend's own
 * live smoke test — not a Wizard/race bug.
 */
function UnresolvedNotice(props: { ids: string[]; kind: 'spell' | 'item' }) {
  const noun = props.ids.length === 1 ? props.kind : `${props.kind}s`;
  return (
    <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 1rem', textAlign: 'center' }}>
      {props.ids.length} {noun} not shown (outside demo corpus): {props.ids.join(', ')}
    </p>
  );
}

/**
 * The character's own spells, each resolved to its real name, school, level
 * and effect text.
 *
 * This tab used to render *only* `corpusDerived.schoolCoverage`. That
 * section is real, but `load_saved_character` builds it via
 * `compute_pilot_with_corpus(&..., corpus_fixture_bundle())`, and
 * `corpus_fixtures.rs`'s `SPELL_FIXTURES` is two files
 * (`spell_abjuration.txt`, `spell_illusion.txt`) — so every other spell a
 * character actually held resolved against nothing, landed in
 * `unresolvedSpellIds`, and reached the player as a bare internal id. The
 * full 652-record catalog, with level and effect text, was in
 * `SPELL_LIST` the whole time and already served by the same `listSpells`
 * command the Add Spell picker calls (see `spellsTabModel.ts` for the full
 * trace). Same defect the Feats tab already fixed: correct in the engine,
 * invisible where it mattered.
 *
 * Per the operator's standing ruling, a spell's real description is a
 * legitimate deliverable in its own right. This tab still computes no slots,
 * DCs or prepared/known posture, and says so rather than implying otherwise.
 *
 * **The level shown is now the level for the row's own source class.** The
 * catalog record's `level` is the minimum across every class on the record,
 * so this tab used to show a Wizard "Level 1" for Hideous Laughter
 * (`CLASSES:Bard=1|Sorcerer,Wizard=2`) — 67 of the 580 Wizard-list spells
 * read wrong that way, always low. Two loads feed the rows: `listSpells`
 * for the record, and `loadClassSpellLevels` for the per-class level of
 * each class this character actually learned spells from. Because every
 * selection persists its own `sourceClassId`, a multiclass sheet needs no
 * arbitration — each row answers for its own class. See `spellsTabModel.ts`.
 */
function SpellsTab(props: {
  characterId: string;
  spellsSelected: SpellSelectionDto[];
  /** What the character holds under an override; a spell saved under the override's source shows its flag. */
  admitted: AdmittedRecordDto[];
  corpusDerived: CorpusDerivedDto | undefined;
  /** Drives each section's per-day, known and spellbook lines — see `spellLevelSections`. */
  explanations: readonly ExplanationDto[];
  /**
   * Carries `snapshot.spellbook` — the real spell save DCs and slot
   * total/used from `spellbook::compute_spellbook_coverage`
   * (epic-31-spell-wiring). `undefined` when the sheet is not yet
   * `Computed`; `snapshot.spellbook` itself is `undefined` for a
   * non-caster or a build with no spell yet resolved against the corpus.
   */
  snapshot: PilotSnapshotDto | null | undefined;
  /**
   * The held class `handleAddSpell` would attribute a pick to (the same
   * `resolveSpellRouting` answer), or `null` with no held class. Drives
   * whether "Add Spell" is offered at all — see `addSpellAffordanceModel.ts`.
   */
  routedClass: { classId: string; classLabel: string } | null;
  /** The spell override is on: a class that does not cast can still be offered "Add Spell". */
  admitsAnySpell: boolean;
  /** Opens the spell picker: `null` is "Add Spell"; a spellbook class has "add" and "copy". */
  onAddSpell: (wayIn: SpellWayInDto | null) => void;
  /**
   * Forgets the spell for that row's own source class, in every
   * acquisition mode it was recorded in — a spell known and prepared is
   * one spell, and leaving the prepared half behind would prepare a spell
   * the character no longer knows.
   */
  onRemoveSpell: (spellId: string, sourceClassId: string) => void;
}) {
  const [catalog, setCatalog] = useState<SpellCatalogEntryDto[] | null>(null);
  useEffect(() => {
    let cancelled = false;
    listSpells({ nameContains: null, school: null })
      .then((response) => {
        if (!cancelled) {
          setCatalog(response.entries);
        }
      })
      .catch(() => {
        // Falls back to the raw-id rendering below (via an empty catalog, so
        // every spell resolves to `resolved: false`) rather than an alarming
        // error — the raw ids are still real, honest data.
        if (!cancelled) {
          setCatalog([]);
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  // Only the classes this character learned spells from or casts from, so a
  // multiclass sheet pulls each of its lists and nothing else. Joined into
  // a string so the effect re-runs when the set changes, not on every
  // render of an equal array.
  // v0.8 F-10: the routed class is fetched alongside the source classes so
  // the "Add Spell" decision can read its `known` flag.
  const routedClassId = props.routedClass?.classId ?? null;
  const sourceClassIds = [
    ...new Set([...spellSourceClassIds(props.spellsSelected), ...castingClassIds(props.explanations), ...(routedClassId ? [routedClassId] : [])]),
  ].sort();
  const sourceClassKey = sourceClassIds.join('|');
  const [classSpellLevels, setClassSpellLevels] = useState<ClassSpellLevelsDto[]>([]);
  useEffect(() => {
    let cancelled = false;
    if (sourceClassIds.length === 0) {
      setClassSpellLevels([]);
      return;
    }
    loadClassSpellLevels(sourceClassIds)
      .then((response) => {
        if (!cancelled) {
          setClassSpellLevels(response.classes);
        }
      })
      .catch(() => {
        // An empty list leaves every row `class-list-unknown`, which reads
        // as a labelled "lowest class level" rather than claiming a
        // per-class level this load never delivered.
        if (!cancelled) {
          setClassSpellLevels([]);
        }
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [sourceClassKey]);

  // Each spellbook spell's way in is in the level history; re-read whenever the held spells change.
  const [copied, setCopied] = useState<ReadonlySet<string> | null>(null);
  const spellsKey = props.spellsSelected.map((spell) => `${spell.sourceClassId}|${spell.spellId}|${spell.acquisitionMode}`).join(';');
  useEffect(() => {
    let cancelled = false;
    // The old answer is stale once the spells change: claim nothing until the new one is read.
    setCopied(null);
    listProgressionLedger(props.characterId)
      .then((ledger) => {
        if (!cancelled) setCopied(copiedSpellKeys(ledger));
      })
      .catch(() => {
        // No way in and no book room is claimed without the history that states them.
        if (!cancelled) setCopied(null);
      });
    return () => {
      cancelled = true;
    };
  }, [props.characterId, spellsKey]);

  // A class that knows its whole list reads that list here, derived for the view and never saved.
  // Until the catalog has loaded there is no spell text to list it with.
  const { rows, sections } = useMemo(() => {
    const shown = catalog === null ? props.spellsSelected : withWholeClassLists(props.spellsSelected, classSpellLevels, props.explanations);
    const resolved = resolveSelectedSpellEntries(shown, catalog ?? [], classSpellLevels);
    return { rows: resolved, sections: spellLevelSections(resolved, props.explanations, copied) };
  }, [props.spellsSelected, props.explanations, catalog, classSpellLevels, copied]);
  const listsWholeClass = rows.some((row) => row.acquisitionMode === null);
  const [filters, setFilters] = useState<Record<string, string | null>>({});
  const withFacets = (spells: SpellTabRow[]) => spells.map((row) => ({ ...row, facets: spellFacets(row.classLevel, row.school) }));
  const filtering = listsWholeClass && Object.values(filters).some((value) => value !== null);
  const shownSections = filtering
    ? sections.map((section) => ({ ...section, rows: filterSpellRows(withFacets(section.rows), filters) })).filter((section) => section.rows.length > 0)
    : sections;
  const keepsSpellbook = routedClassId !== null && spellbookClass(props.explanations, routedClassId);
  const addSpell = resolveAddSpellAffordance(props.routedClass, classSpellLevels, props.admitsAnySpell);
  // Every spell a whole-list class could add is listed already, so only the override leaves one to add.
  const nothingToAdd =
    !props.admitsAnySpell && ((routedClassId !== null && wholeListClassIds(classSpellLevels).includes(routedClassId)) || (listsWholeClass && addSpell.kind === 'Withheld'));
  const schools = props.corpusDerived?.schoolCoverage ?? [];
  const spellbook = props.snapshot?.spellbook;

  return (
    <div>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 0.4rem', textAlign: 'center' }}>
        {spellsTabOpening(sections, spellbook !== undefined)}
      </p>

      {spellbook === undefined ? null : (
        <div style={{ borderBottom: '1px solid var(--color-border)', margin: '0 0 1rem', paddingBottom: '0.75rem' }}>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
            Spell save DC
          </p>
          {spellbook.spellSaveDc.length === 0 ? (
            <p style={{ color: 'var(--color-text-faint)', fontSize: '0.78rem', margin: 0 }}>
              No spell save DC grounded yet for this build.
            </p>
          ) : (
            spellbook.spellSaveDc.map((entry) => (
              <div key={entry.classId} style={{ padding: '0.2rem 0' }}>
                <span style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', marginRight: '0.5rem', textTransform: 'capitalize' }}>
                  {entry.classId.replace(/^class:/, '')}
                </span>
                <span style={{ color: 'var(--color-accent)', fontSize: '0.85rem', fontWeight: 800 }}>
                  DC {entry.dc}
                </span>
              </div>
            ))
          )}
        </div>
      )}

      {/* Each row's level now comes from the per-class spell list for that
          row's own `sourceClassId`, via `list_class_spell_levels` — so a
          Wizard reads Hideous Laughter (`CLASSES:Bard=1|Sorcerer,Wizard=2`)
          as "Wizard level 2", not the record's minimum-across-classes 1
          this tab used to show every class. Where no per-class list exists
          for a source class (Magus, Summoner, Oracle — real casters whose
          lists are not ingested), the row falls back to the record's own
          number under an explicit "Lowest class level" label rather than
          attributing it to a class. See `spellsTabModel.ts`. */}
      <p style={{ color: 'var(--color-text-faint)', fontSize: '0.68rem', margin: '0 0 1rem', textAlign: 'center' }}>
        Each level is the level for that spell&rsquo;s own source class. Rows reading
        &ldquo;Lowest class level&rdquo; are classes with no spell list ingested yet &mdash; that
        number is the spell&rsquo;s lowest level across all classes, not this one&rsquo;s.
      </p>
      {nothingToAdd ? null : addSpell.kind === 'Withheld' ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0 0 1.25rem', textAlign: 'center' }}>
          {addSpell.message}
        </p>
      ) : (
        <div style={{ alignItems: 'center', display: 'flex', flexDirection: 'column', gap: '0.4rem', marginBottom: '1.25rem' }}>
          {keepsSpellbook ? (
            <div style={{ display: 'flex', gap: '0.5rem' }}>
              <button type="button" onClick={() => props.onAddSpell('add')} style={addItemButtonStyle}>
                Add to spellbook
              </button>
              <button type="button" onClick={() => props.onAddSpell('copy')} style={addItemButtonStyle}>
                Copy from a spellbook
              </button>
            </div>
          ) : (
            <button type="button" onClick={() => props.onAddSpell(null)} style={addItemButtonStyle}>
              Add Spell
            </button>
          )}
          {addSpell.kind === 'OfferedUningested' ? (
            <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: 0, textAlign: 'center' }}>{addSpell.note}</p>
          ) : null}
        </div>
      )}
      {powerLines(rows, props.explanations).length === 0 ? null : (
        <section aria-label="Powers" style={{ marginBottom: '1rem' }}>
          <h4 style={{ borderBottom: '1px solid var(--color-border)', margin: '0 0 0.25rem', paddingBottom: '0.2rem' }}>
            <span style={{ fontSize: '0.85rem', fontWeight: 800 }}>Powers</span>
          </h4>
          {powerLines(rows, props.explanations).map((line) => (
            <div key={line} style={{ fontSize: '0.78rem', padding: '0.2rem 0' }}>
              {line}
            </div>
          ))}
        </section>
      )}
      {listsWholeClass ? (
        <div style={{ display: 'flex', flexWrap: 'wrap', gap: '1rem', justifyContent: 'center', marginBottom: '1rem' }}>
          <SpellFilterSelects rows={sections.flatMap((section) => withFacets(section.rows))} chosen={filters} onChange={(label, value) => setFilters((current) => ({ ...current, [label]: value }))} />
        </div>
      ) : null}
      {listsWholeClass && catalog?.length === 0 ? (
        <p role="alert" style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0 0 1rem', textAlign: 'center' }}>The spell descriptions could not be loaded.</p>
      ) : null}
      {shownSections.length === 0 ? (
        <p style={{ color: 'var(--color-text-faint)', margin: 0, textAlign: 'center' }}>
          {filtering ? 'No spell matches these filters.' : nothingToAdd ? 'No spells to cast at this level yet.' : 'No spells selected yet.'}
        </p>
      ) : (
        shownSections.map((section) => {
          const heading = (
            <h4 style={{ alignItems: 'baseline', borderBottom: '1px solid var(--color-border)', display: listsWholeClass ? 'inline-flex' : 'flex', gap: '0.6rem', margin: '0 0 0.25rem', paddingBottom: '0.2rem', width: listsWholeClass ? 'calc(100% - 1.5rem)' : undefined }}>
              <span style={{ fontSize: '0.85rem', fontWeight: 800 }}>{section.heading}</span>
              {[...section.perDay, ...section.known, ...section.spellbook].map((line) => (
                <span key={line} style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 400 }}>{line}</span>
              ))}
            </h4>
          );
          const spells = section.rows.map((row, index) => (
          <div key={`${row.raw}-${row.sourceClassId}-${index}`} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.5rem 0' }}>
            <div style={{ alignItems: 'center', display: 'flex', gap: '0.6rem', justifyContent: 'space-between' }}>
              <span>
                <span style={{ fontWeight: 700 }}>{row.name}</span>
                {describeSpellSchoolAndLevel(row) === null ? null : (
                  <span style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', marginLeft: '0.5rem' }}>
                    {describeSpellSchoolAndLevel(row)}
                  </span>
                )}
                {row.sourceClassId.startsWith('override:')
                  ? flagsOf(props.admitted, 'spell', row.raw).map((flag) => <OverrideTag key={flag} flag={flag} />)
                  : null}
                {row.notCastableYet ? (
                  <span style={{ color: 'var(--color-warning, var(--color-accent))', fontSize: '0.7rem', fontWeight: 700, marginLeft: '0.5rem' }}>not castable yet</span>
                ) : null}
              </span>
              {row.acquisitionMode === null ? null : (
                <button
                  type="button"
                  aria-label={`Forget ${row.name}`}
                  onClick={() => props.onRemoveSpell(row.raw, row.sourceClassId)}
                  style={removeItemButtonStyle}
                >
                  Forget
                </button>
              )}
            </div>
            {row.acquisitionMode === null ? null : (
              <p style={{ color: 'var(--color-text-faint)', fontSize: '0.72rem', margin: '0.15rem 0 0' }}>
                {describeSpellAcquisition(row)}
              </p>
            )}
            {row.components === null ? null : (
              <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0.15rem 0 0' }}>
                Components: {row.components}
              </p>
            )}
            {row.acquisitionMode === null && catalog?.length !== 0 && !row.effectText?.trim() ? (
              <p style={{ color: 'var(--color-text-faint)', fontSize: '0.78rem', margin: '0.25rem 0 0' }}>No description in the app&rsquo;s data</p>
            ) : row.effectText === null ? null : (
              <p style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0.25rem 0 0' }}>
                {row.effectText}
              </p>
            )}
          </div>
          ));
          // A whole class list is long, so its sections fold; they start open.
          return listsWholeClass ? (
            <details key={section.heading} open aria-label={section.heading} style={{ marginBottom: '1rem' }}>
              <summary style={{ cursor: 'pointer' }}>{heading}</summary>
              {spells}
            </details>
          ) : (
            <section key={section.heading} aria-label={section.heading} style={{ marginBottom: '1rem' }}>
              {heading}
              {spells}
            </section>
          );
        })
      )}
      {itemSpellLines(props.explanations).length === 0 ? null : (
        <section aria-label="Items" style={{ marginBottom: '1rem' }}>
          <h4 style={{ borderBottom: '1px solid var(--color-border)', margin: '0 0 0.25rem', paddingBottom: '0.2rem' }}>
            <span style={{ fontSize: '0.85rem', fontWeight: 800 }}>Items</span>
          </h4>
          {itemSpellLines(props.explanations).map((line) => (
            <div key={line} style={{ borderBottom: '1px solid var(--color-border)', fontSize: '0.78rem', padding: '0.4rem 0' }}>
              {line}
            </div>
          ))}
        </section>
      )}
      {schools.length === 0 ? null : (
        <div style={{ marginTop: '1.5rem' }}>
          <p style={{ color: 'var(--color-text-faint)', fontSize: '0.7rem', margin: '0 0 0.4rem', textAlign: 'center' }}>
            Engine corpus-resolution receipt — which selected spells the rules engine resolved
            against its bundled demo corpus. Separate from the catalog lookup above.
          </p>
          {schools.map((school) => (
            <div key={school.school} style={{ borderTop: '1px solid var(--color-border)', padding: '0.4rem 0' }}>
              <span style={{ fontWeight: 700, fontSize: '0.78rem' }}>{school.school}</span>
              <span style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', marginLeft: '0.5rem' }}>
                {school.spells.join(', ')}
              </span>
              {school.grounded ? (
                <span style={{ color: 'var(--color-accent)', fontSize: '0.7rem', marginLeft: '0.5rem' }}>✓ grounded</span>
              ) : null}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

/**
 * View-and-spend money panel, wired to the real `load_character_money` /
 * `adjust_character_money` commands. The gp input converts to the wire's
 * canonical copper delta via `gpToCopper` (positive to add funds, negative
 * to spend) — the backend rejects a spend that would go negative rather
 * than silently allowing it, surfaced here as a real error message.
 */
function MoneyPanel(props: {
  money: CharacterMoneyDto;
  busy: boolean;
  error: string | null;
  onAdjust: (gpAmount: number) => void;
}) {
  const [gpInput, setGpInput] = useState('');
  const parsedGp = Number(gpInput);
  const validAmount = gpInput.trim() !== '' && Number.isFinite(parsedGp) && parsedGp > 0;

  return (
    <div style={{ ...panel, marginBottom: '1rem', padding: '0.75rem 1rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.06em', margin: '0 0 0.6rem', textTransform: 'uppercase' }}>
        Money
      </p>
      <div style={{ display: 'flex', gap: '0.5rem', marginBottom: '0.6rem' }}>
        <StatTile label="PP" value={props.money.platinum} />
        <StatTile label="GP" value={props.money.gold} />
        <StatTile label="SP" value={props.money.silver} />
        <StatTile label="CP" value={props.money.copper} />
      </div>
      <div style={{ alignItems: 'center', display: 'flex', gap: '0.5rem' }}>
        <input
          type="number"
          min="0"
          step="0.01"
          placeholder="gp amount"
          value={gpInput}
          onChange={(event) => setGpInput(event.target.value)}
          style={{ ...bioFieldInputStyle, width: 110 }}
        />
        <button
          type="button"
          disabled={!validAmount || props.busy}
          onClick={() => {
            props.onAdjust(parsedGp);
            setGpInput('');
          }}
          style={{ ...addItemButtonStyle, cursor: validAmount && !props.busy ? 'pointer' : 'not-allowed', opacity: validAmount && !props.busy ? 1 : 0.5, padding: '0.4rem 0.9rem' }}
        >
          Add
        </button>
        <button
          type="button"
          disabled={!validAmount || props.busy}
          onClick={() => {
            props.onAdjust(-parsedGp);
            setGpInput('');
          }}
          style={{ ...addItemButtonStyle, cursor: validAmount && !props.busy ? 'pointer' : 'not-allowed', opacity: validAmount && !props.busy ? 1 : 0.5, padding: '0.4rem 0.9rem' }}
        >
          Spend
        </button>
      </div>
      {props.error ? (
        <p role="alert" style={{ color: 'var(--color-danger, #c0392b)', fontSize: '0.72rem', margin: '0.5rem 0 0' }}>
          {props.error}
        </p>
      ) : null}
    </div>
  );
}

/**
 * Real, corpus-resolved equipment-effect totals (v0.6 alpha swarm item 1,
 * shape (c)) — not claim-gated, reflects whatever gear is actually
 * equipped regardless of whether the build reaches `Computed`.
 * `armorClassDelta`/`armorCheckPenaltyTotal` are always real (a real `0`
 * when nothing equipped grants either, not "absent"). `maxDexCap`/
 * `spellFailureChance`/`attackBonusDelta` only render when genuinely
 * present — most builds today only produce non-trivial values from the
 * fixed starting loadout, and a missing tile here is the honest state for
 * everything else, not a bug.
 */
function EquipmentEffectsPanel(props: { effects: EquipmentEffectsDto | undefined }) {
  if (!props.effects) {
    return null;
  }
  const { armorClassDelta, armorCheckPenaltyTotal, maxDexCap, spellFailureChance, attackBonusDelta, spellResistanceTotal } =
    props.effects;
  return (
    <div style={{ ...panel, marginBottom: '1rem', padding: '0.75rem 1rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.06em', margin: '0 0 0.6rem', textTransform: 'uppercase' }}>
        Equipment Effects
      </p>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.5rem' }}>
        <StatTile label="AC Bonus" value={fmt(armorClassDelta)} />
        <StatTile label="Armor Check Penalty" value={fmt(armorCheckPenaltyTotal)} />
        {maxDexCap !== undefined ? <StatTile label="Max Dex" value={maxDexCap} /> : null}
        {spellFailureChance !== undefined ? <StatTile label="Spell Failure" value={`${spellFailureChance}%`} /> : null}
        {attackBonusDelta !== undefined ? <StatTile label="Attack Bonus" value={fmt(attackBonusDelta)} /> : null}
        {spellResistanceTotal !== undefined ? <StatTile label="Spell Resistance" value={spellResistanceTotal} /> : null}
      </div>
    </div>
  );
}

/**
 * Real, bounded: equipment effects (above) are real for whatever this build actually has equipped. Resistances (energy,
 * Damage Reduction, Spell Resistance, Immunities) render the load
 * response's `resistances` as the printed Resistances block does (SD-40
 * E2.26). Saving throws render base (class progression) beside total, both
 * verbatim from the engine (`baseSaves` / `totalSaves`); a per-source
 * breakdown of what sits between them has no backend computation yet, so
 * none is fabricated here.
 */
function DefenseTab(props: {
  baseSaves: BaseSavesDto | undefined;
  totalSaves: BaseSavesDto | undefined;
  resistances: ResistancesDto | undefined;
  equipmentEffects: EquipmentEffectsDto | undefined;
  encumbrance: EncumbranceDto | undefined;
  onOpenMarket: () => void;
}) {
  return (
    <div>
      <MarketButton onClick={props.onOpenMarket} testId="pf-defense-market" />
      <EquipmentEffectsPanel effects={props.equipmentEffects} />
      <AcBySourcePanel effects={props.equipmentEffects} encumbrance={props.encumbrance} />
      <ResistancesPanel resistances={props.resistances} />
      <SavesPanel baseSaves={props.baseSaves} totalSaves={props.totalSaves} />
    </div>
  );
}

/**
 * Base vs. total saving throws, both straight from the engine snapshot.
 * Renders nothing when the snapshot is absent (blocked build) rather than
 * printing zeros the app has not established.
 */
function SavesPanel(props: { baseSaves: BaseSavesDto | undefined; totalSaves: BaseSavesDto | undefined }) {
  if (props.baseSaves === undefined || props.totalSaves === undefined) {
    return null;
  }
  const rows = buildSaveRows(props.baseSaves, props.totalSaves);
  return (
    <div style={{ ...panel, marginBottom: '1rem', padding: '0.75rem 1rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.06em', margin: '0 0 0.6rem', textTransform: 'uppercase' }}>
        Saving Throws
      </p>
      <div style={{ display: 'grid', gridTemplateColumns: '1fr auto auto', columnGap: '1.25rem', rowGap: '0.3rem', fontSize: '0.85rem' }}>
        <span style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem' }} />
        <span style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', textAlign: 'right' }}>Base</span>
        <span style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', textAlign: 'right' }}>Total</span>
        {rows.map((row) => (
          <Fragment key={row.label}>
            <span>{row.label}</span>
            <span style={{ fontVariantNumeric: 'tabular-nums', textAlign: 'right' }}>{row.renderedBase}</span>
            <span style={{ fontVariantNumeric: 'tabular-nums', fontWeight: 700, textAlign: 'right' }}>{row.renderedTotal}</span>
          </Fragment>
        ))}
      </div>
    </div>
  );
}

/**
 * AC breakdown by source: which equipped item contributed what.
 *
 * This replaced a "coming soon" placeholder, but the data behind it is not
 * new — `equipment_effects::compute_equipment_effects` has always populated
 * `EquipmentEffects.per_item` with each item's real corpus-derived armor
 * bonus, max Dex, check penalty and spell failure. Only the aggregate
 * totals crossed the IPC boundary, so the per-source detail the engine
 * already knew was invisible. Exposing `EquipmentEffectsDto.perItem` is
 * what made this renderable.
 *
 * The load row is a genuinely separate source: an encumbered character
 * takes a max-Dex cap and check penalty from the *weight carried*, not from
 * any worn item. It only appears when the current load actually imposes
 * one.
 */
function AcBySourcePanel(props: {
  effects: EquipmentEffectsDto | undefined;
  encumbrance: EncumbranceDto | undefined;
}) {
  const rows = buildAcBySourceRows(props.effects?.perItem ?? []);
  const loadMaxDex = props.encumbrance?.loadMaxDexCap;
  const loadCheckPenalty = props.encumbrance?.loadArmorCheckPenalty ?? 0;
  const loadContributes = loadMaxDex !== undefined || loadCheckPenalty !== 0;
  if (rows.length === 0 && !loadContributes) {
    return null;
  }
  const effectiveMaxDex = effectiveMaxDexCap(props.effects?.maxDexCap, loadMaxDex);
  return (
    <div style={{ ...panel, marginBottom: '1rem', padding: '0.75rem 1rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.06em', margin: '0 0 0.6rem', textTransform: 'uppercase' }}>
        AC by Source
      </p>
      {rows.map((row) => (
        <div
          key={row.itemId}
          style={{ alignItems: 'baseline', borderBottom: '1px solid var(--color-border)', display: 'flex', gap: '0.5rem', justifyContent: 'space-between', padding: '0.3rem 0' }}
        >
          <span style={{ fontWeight: 700 }}>{row.label}</span>
          <span style={{ color: 'var(--color-text-secondary)', fontSize: '0.74rem' }}>
            {[
              `AC ${fmt(row.armorClassBonus)}`,
              row.maxDex !== undefined ? `Max Dex +${row.maxDex}` : null,
              row.armorCheckPenalty !== undefined && row.armorCheckPenalty !== 0
                ? `Check ${row.armorCheckPenalty}`
                : null,
              row.spellFailure !== undefined ? `Spell Fail ${row.spellFailure}%` : null,
            ]
              .filter(Boolean)
              .join(' · ')}
          </span>
        </div>
      ))}
      {loadContributes ? (
        <div style={{ alignItems: 'baseline', borderBottom: '1px solid var(--color-border)', display: 'flex', gap: '0.5rem', justifyContent: 'space-between', padding: '0.3rem 0' }}>
          <span style={{ fontWeight: 700 }}>Encumbrance</span>
          <span style={{ color: 'var(--color-text-secondary)', fontSize: '0.74rem' }}>
            {[
              loadMaxDex !== undefined ? `Max Dex +${loadMaxDex}` : null,
              loadCheckPenalty !== 0 ? `Check ${loadCheckPenalty}` : null,
            ]
              .filter(Boolean)
              .join(' · ')}
          </span>
        </div>
      ) : null}
      <div style={{ display: 'flex', gap: '0.5rem', justifyContent: 'space-between', paddingTop: '0.45rem' }}>
        <span style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem' }}>
          Total AC bonus from equipment
        </span>
        <span style={{ fontWeight: 800 }}>{fmt(props.effects?.armorClassDelta ?? 0)}</span>
      </div>
      {effectiveMaxDex !== undefined ? (
        <p style={{ color: 'var(--color-text-faint)', fontSize: '0.7rem', margin: '0.4rem 0 0' }}>
          Effective max Dex bonus to AC: +{effectiveMaxDex} — the tighter of worn armor and current
          load, which never sum.
        </p>
      ) : null}
    </div>
  );
}

/**
 * Real carried weight against PF1's Strength-derived carrying capacity,
 * with the current load tier and the penalties that tier imposes.
 *
 * Every number here is computed by `rules_core::encumbrance` from the
 * corpus's own `WT:`/`COST:` tokens and the real PCGen Pathfinder
 * `load.lst` capacity table — none of it is derived in the frontend. The
 * engine has computed all of it since the v0.6 alpha swarm; it simply had
 * no path across the IPC boundary until `CorpusDerivedDto.encumbrance`
 * existed, so none of it was ever visible to a player.
 */
function EncumbrancePanel(props: { encumbrance: EncumbranceDto | undefined }) {
  if (!props.encumbrance) {
    return null;
  }
  const described = describeEncumbrance(props.encumbrance);
  const barColor = described.overCapacity
    ? 'var(--color-danger, #c0392b)'
    : described.penalties.length > 0
      ? 'var(--color-warning, #d68910)'
      : 'var(--color-accent)';
  return (
    <div style={{ ...panel, marginBottom: '1rem', padding: '0.75rem 1rem' }}>
      <div style={{ alignItems: 'baseline', display: 'flex', justifyContent: 'space-between', marginBottom: '0.6rem' }}>
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.66rem', letterSpacing: '0.06em', margin: 0, textTransform: 'uppercase' }}>
          Carried Weight
        </p>
        <span style={{ color: barColor, fontSize: '0.72rem', fontWeight: 800 }}>{described.levelLabel}</span>
      </div>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.5rem', marginBottom: '0.6rem' }}>
        <StatTile label="Total Weight" value={described.totalWeightLabel} emphasize />
        <StatTile label="Light / Med / Heavy" value={described.capacityLabel} />
        <StatTile label="Remaining" value={`${described.remainingLbs} lb`} />
        <StatTile label="Gear Value" value={described.totalCostLabel} />
      </div>
      {/* Proportion of the heavy maximum currently carried. */}
      <div
        aria-hidden
        style={{ backgroundColor: 'var(--color-surface-2)', borderRadius: '999px', height: '0.35rem', overflow: 'hidden' }}
      >
        <div style={{ backgroundColor: barColor, height: '100%', width: `${described.fractionOfCapacity * 100}%` }} />
      </div>
      {described.penalties.length > 0 ? (
        <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.6rem 0 0' }}>
          <span style={{ fontWeight: 700 }}>This load imposes:</span>{' '}
          {described.penalties.map((penalty) => `${penalty.label} ${penalty.value}`).join(' · ')}
        </p>
      ) : null}
      {described.overCapacity ? (
        <p role="alert" style={{ color: 'var(--color-danger, #c0392b)', fontSize: '0.72rem', margin: '0.6rem 0 0' }}>
          Carrying more than this character's heavy maximum.
        </p>
      ) : null}
      {described.unresolvedCount > 0 ? (
        <p style={{ color: 'var(--color-text-faint)', fontSize: '0.7rem', margin: '0.5rem 0 0' }}>
          {described.unresolvedCount} carried item(s) have no corpus weight and are excluded from this total.
        </p>
      ) : null}
    </div>
  );
}

/**
 * The Gear tab: money, the engine's load, the price mode, the Market, and the gear screen, whose
 * Customize dialog renames a held copy and attaches modifiers to it (SD-42 `decisions.md §27.3`).
 */
function GearTab(props: {
  corpusDerived: CorpusDerivedDto | undefined;
  onOpenMarket: () => void;
  /** Customize's Attach modifier: the Equipmods picker for this copy. */
  onPickModifier: (target: CustomizeTarget) => void;
  characterId: string;
  loadHeldEquipment: () => Promise<PlacedEquipmentCopyDto[]>;
  /** A new value re-reads the gear screen: any saved change arrives as a new detail. */
  detail: LoadSavedCharacterResponse | null;
  /** The Armor Class the Defense block shows. */
  armorClass: number;
  onGearChange: (write: (savedAt: string) => Promise<unknown>, reload?: boolean) => Promise<string | null>;
  /** The one-time move's note from the open (`oneTimeMoveAtOpen`); Close hides it. */
  moveNote: ReadonlyArray<string>;
  onCloseMoveNote: () => void;
  onGearSell: (held: PlacedEquipmentCopyDto, quantity?: number, negotiatedGp?: number) => Promise<string | null>;
  money: CharacterMoneyDto;
  moneyBusy: boolean;
  moneyError: string | null;
  onAdjustMoney: (gpAmount: number) => void;
  /** The Custom tab's "Ignore body slot limits": Move to and drag offer a full slot. */
  ignoreSlotLimits: boolean;
}) {
  const unresolved = props.corpusDerived?.unresolvedEquipmentItemIds ?? [];
  const encumbrance = props.corpusDerived?.encumbrance;
  return (
    <div style={GEAR_LAYOUT.link}>
      <div style={GEAR_LAYOUT.topRow}>
        <MoneyPanel money={props.money} busy={props.moneyBusy} error={props.moneyError} onAdjust={props.onAdjustMoney} />
        <EncumbrancePanel encumbrance={encumbrance} />
        <MarketButton onClick={props.onOpenMarket} testId="pf-gear-market" />
      </div>
      <div style={GEAR_LAYOUT.link}>
      <GearScreen
        characterId={props.characterId}
        load={props.loadHeldEquipment}
        refreshKey={props.detail}
        context={{
          perItem: encumbrance?.perItem ?? [],
          containerLoads: props.detail?.containerLoads ?? [],
          ignoreContainerCapacity: props.detail?.ignoreContainerCapacity,
          ignoreSlotLimits: props.ignoreSlotLimits,
        }}
        armorClass={props.armorClass}
        carriedLbs={encumbrance?.totalCarriedWeightLbs ?? null}
        sets={props.detail?.equipmentSets}
        onChange={props.onGearChange}
        moveNote={props.moveNote}
        onCloseMoveNote={props.onCloseMoveNote}
        onSell={props.onGearSell}
        onPickModifier={props.onPickModifier}
        describe={(copy) => describeHeldEquipment({ characterId: props.characterId, copy })}
      />
      </div>
      {unresolved.length > 0 ? <UnresolvedNotice ids={unresolved} kind="item" /> : null}
    </div>
  );
}

/**
 * "Class Features & Special Abilities" — the engine's own
 * `class_feature.*` / `class_chassis.*` records for this exact build:
 * every magnitude it computed, each under the corpus-cited derivation it
 * wrote.
 *
 * This tab used to render a hand-authored client-side table of bare labels
 * (`'Bravery +1'`, `'Bonus combat feat'`) covering two classes, with no
 * magnitudes and no provenance — a second, uncited source of rules truth
 * sitting on top of 411 records the engine already computed, tested and
 * cited on every load and then dropped at the IPC boundary. The table is
 * deleted; these rows are the engine's.
 *
 * `notComputed` is rendered as its own section, without numbers: those
 * records are the engine saying a facet is not grounded, and their `value`
 * is a filler zero. Showing them as "0" would flatten `Blocked` into a
 * magnitude, which is exactly what this sheet must not do.
 *
 * The universal per-level benefits (a feat at every odd character level,
 * an ability score increase every 4th) stay alongside, because they are
 * PF1 general rules keyed to character level, not entries from any class
 * table.
 */
/**
 * Width of the class-attribution gutter on every Class Features row, and the
 * indent its derivation paragraph hangs from. One constant because the two must
 * agree — they were separate literals, and widening one to fit a real class
 * label ("Unchained Summoner", not "rogue") would otherwise leave the paragraph
 * indented to the old column.
 */
const CLASS_FEATURE_GUTTER = '9.5rem';
/** How many Class Features reference rows are made at once (`ClassFeatureDescriptionReferenceSection`). */
const REFERENCE_ROWS_PER_BATCH = 40;

/**
 * The character's racial traits, in the engine's own words.
 *
 * The sibling of the class-feature list above it, and deliberately the same
 * shape: a label gutter, the trait, and the engine's own text beneath. Where
 * a class-feature row shows `ComputationExplanation.detail`, a racial-trait row
 * shows `race_trait_picker::render_trait_description`'s output — corpus description
 * prose re-rendered against this character's display values, so the magnitudes
 * in it are this character's and not the book's printed defaults.
 *
 * Before this section existed the sheet carried the chosen trait *keys* and
 * nothing else, and the standard traits a race keeps appeared nowhere at all.
 */
function RacialTraitsSection(props: { surface: RacialTraitsSurface; raceLabel: string }) {
  const { surface } = props;

  if (surface.unavailableReason !== null) {
    return (
      <div style={{ marginTop: '1.25rem' }}>
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
          Racial traits
        </p>
        <p style={{ color: 'var(--color-text-faint)', fontSize: '0.75rem', margin: 0 }}>
          {surface.unavailableReason}
        </p>
      </div>
    );
  }

  if (surface.rows.length === 0) {
    return null;
  }

  return (
    <div style={{ marginTop: '1.25rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
        Racial traits — {props.raceLabel}
      </p>
      {/* Stated only when the engine reported at least one feat that really
          moved a display value, derived feat by feat rather than assumed from
          the character's feat list. */}
      {surface.displayValueFeats.length > 0 ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 0.6rem' }}>
          Numbers below include {surface.displayValueFeats.join(', ')}.
        </p>
      ) : null}
      {surface.rows.map((row) => (
        <div key={row.key} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.5rem 0' }}>
          <div style={{ alignItems: 'baseline', display: 'flex', gap: '0.6rem' }}>
            <span
              style={{
                color: 'var(--color-text-muted)',
                flexShrink: 0,
                fontSize: '0.72rem',
                width: CLASS_FEATURE_GUTTER,
              }}
            >
              {row.roleLabel}
            </span>
            <span style={{ color: 'var(--color-text)', fontSize: '0.85rem', fontWeight: 700 }}>{row.name}</span>
            <span style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem' }}>{row.book}</span>
            {row.movedByFeats ? (
              <span style={{ color: 'var(--color-accent)', fontSize: '0.72rem', fontWeight: 700 }}>
                raised by a feat
              </span>
            ) : null}
          </div>
          {/* Rendered verbatim: corpus prose with this character's numbers
              resolved into it, never paraphrased here. */}
          <p
            style={{
              color: 'var(--color-text-secondary)',
              fontSize: '0.72rem',
              margin: `0.2rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
            }}
          >
            {row.text}
          </p>
          {row.replaces.length > 0 ? (
            <p
              style={{
                color: 'var(--color-text-muted)',
                fontSize: '0.7rem',
                margin: `0.15rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
              }}
            >
              Replaces {row.replaces.join(', ')}.
            </p>
          ) : null}
          {row.droppedArgs.length > 0 ? (
            <p
              style={{
                color: 'var(--color-text-muted)',
                fontSize: '0.7rem',
                margin: `0.15rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
              }}
            >
              Incomplete: the engine could not resolve {row.droppedArgs.join(', ')}.
            </p>
          ) : null}
        </div>
      ))}
      {/* What the chosen alternates took away. Shown so a swap reads as a
          swap rather than as a trait that quietly stopped existing. */}
      {surface.replaced.length > 0 ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0.6rem 0 0' }}>
          No longer applies:{' '}
          {surface.replaced.map((entry) => `${entry.name} (replaced by ${entry.byName})`).join(', ')}.
        </p>
      ) : null}
    </div>
  );
}

/**
 * T4 closure (`epic-breakdown.md` Epic 2 "built-but-unreachable render
 * surface" / `classFeaturesModel.ts`'s `unmatchedClassFeatureDescriptions`).
 *
 * Every real corpus `class_feature` description for a held class that no
 * engine explanation currently claims — content `class_feature_descriptions.rs`
 * and `class_feature_feat_bridge.rs` already transcribe, PI-screen, and
 * leak-check, but that `buildClassFeatureSurface` only ever attaches as
 * enrichment on a row an `ExplanationDto` already created. Before this
 * section existed, such a record reached no code path a player's screen
 * renders, no matter how many of them the catalog held — this is the fix
 * site the module's own doc comment (`class_feature_descriptions.rs`) names.
 *
 * Modelled directly on the former `ClassFeaturePoolReferenceSection`'s browsable-
 * reference shape (shown whenever the character holds the owning class,
 * independent of whether an engine explanation exists) — but data-driven off
 * `props.heldClasses` rather than a hand-maintained per-pool list, so it
 * covers every class corpus-wide without a new entry per class.
 */
function ClassFeatureDescriptionReferenceSection(props: {
  explanations: readonly ExplanationDto[];
  heldClasses: readonly HeldClass[];
  descriptions: readonly ClassFeatureDescriptionDto[];
  selectedFeats: readonly string[];
}) {
  const heldLabels = new Map(
    props.heldClasses.map((held) => [held.classId.split(':').pop() ?? held.classId, held.classLabel])
  );
  const unmatched = unmatchedClassFeatureDescriptions(
    props.explanations,
    props.heldClasses,
    props.descriptions,
    props.selectedFeats
  );
  // A held multiclass caster has over a thousand of these rows, and making them all costs a Class Features click
  // more than a second: the rows are made as the list scrolls near them, a batch at a time.
  const [shown, setShown] = useState(() => (typeof IntersectionObserver === 'undefined' ? Infinity : REFERENCE_ROWS_PER_BATCH));
  const more = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const sentinel = more.current;
    if (sentinel === null) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) setShown((count) => count + REFERENCE_ROWS_PER_BATCH);
      },
      { rootMargin: '800px' }
    );
    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [shown, unmatched.length]);
  if (unmatched.length === 0) {
    return null;
  }

  return (
    <div style={{ marginTop: '1.25rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
        Additional class features (reference)
      </p>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 0.6rem' }}>
        Real rulebook text for this build's classes that the rules engine has not computed a
        derivation for yet. Shown so this content is never lost, only unwired.
      </p>
      {unmatched.slice(0, shown).map((description) => (
        <div key={`${description.book}:${description.key}`} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.4rem 0' }}>
          <div style={{ alignItems: 'baseline', display: 'flex', gap: '0.6rem' }}>
            <span style={{ color: 'var(--color-text-muted)', flexShrink: 0, fontSize: '0.72rem', width: CLASS_FEATURE_GUTTER }}>
              {heldLabels.get(description.classSlug) ?? description.classSlug}
            </span>
            <span style={{ color: 'var(--color-text)', fontSize: '0.82rem', fontWeight: 700 }}>{description.name}</span>
          </div>
          <p
            style={{
              color: 'var(--color-text-secondary)',
              fontSize: '0.72rem',
              margin: `0.15rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
            }}
          >
            {description.description}
          </p>
        </div>
      ))}
      {shown < unmatched.length ? <div ref={more} aria-hidden="true" style={{ height: 1 }} /> : null}
    </div>
  );
}

/**
 * SD-35 AT-35-E2-002 -- the generic "Rules and features" section.
 *
 * One section for every held sheet rule's line, grouped by kind, on the
 * existing sheet IPC (`LoadSavedCharacterResponse.sheetLines`). Each line is
 * what the player writes on paper (`decisions.md §1`): one final number
 * (`DC 15`, `+2`), dice in final form (`1d8+2`), or the rule's words. The
 * engine evaluated every term against this character; nothing is re-derived
 * here, and a `words` line renders no number at all -- absence is rendered as
 * absence, never as `0`.
 */
export const RULES_AND_FEATURES_ID = 'rules-and-features';

/** Kind -> the heading the section groups under. A kind this table does not name is humanised. */
const SHEET_LINE_KIND_LABELS: Readonly<Record<string, string>> = {
  ability: 'Abilities',
  class: 'Classes',
  class_feature: 'Class features',
  companion: 'Companions',
  deity: 'Deities',
  domain: 'Domains',
  equipment: 'Equipment',
  equipment_modifier: 'Equipment modifiers',
  feat: 'Feats',
  language: 'Languages',
  monster: 'Monsters',
  monster_ability: 'Monster abilities',
  power: 'Powers',
  race: 'Races',
  race_trait: 'Racial traits',
  skill: 'Skills',
  spell: 'Spells',
  template: 'Templates',
  trait: 'Traits',
};

export function sheetLineKindLabel(kind: string): string {
  const named = SHEET_LINE_KIND_LABELS[kind];
  if (named !== undefined) {
    return named;
  }
  const words = kind.split('_').filter((word) => word.length > 0);
  return words.map((word, index) => (index === 0 ? word.charAt(0).toUpperCase() + word.slice(1) : word)).join(' ');
}

/** Lines grouped by kind, in the order the engine emitted them (kind, then label). */
export function groupSheetLinesByKind(lines: readonly SheetLineDto[]): Array<{ kind: string; lines: SheetLineDto[] }> {
  const groups: Array<{ kind: string; lines: SheetLineDto[] }> = [];
  for (const line of lines) {
    const last = groups[groups.length - 1];
    if (last !== undefined && last.kind === line.kind) {
      last.lines.push(line);
    } else {
      groups.push({ kind: line.kind, lines: [line] });
    }
  }
  return groups;
}

export function RulesAndFeaturesSection(props: { lines: readonly SheetLineDto[]; unavailableReason: string | null }) {
  const heading = (
    <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
      Rules and features
    </p>
  );
  if (props.unavailableReason !== null) {
    return (
      <div id={RULES_AND_FEATURES_ID} style={{ marginTop: '1.25rem' }}>
        {heading}
        <p style={{ color: 'var(--color-text-faint)', fontSize: '0.75rem', margin: 0 }}>{props.unavailableReason}</p>
      </div>
    );
  }
  if (props.lines.length === 0) {
    return null;
  }
  return (
    <div id={RULES_AND_FEATURES_ID} style={{ marginTop: '1.25rem' }}>
      {heading}
      {groupSheetLinesByKind(props.lines).map((group) => (
        <section key={group.kind} data-kind={group.kind} style={{ marginBottom: '0.75rem' }}>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, margin: '0.5rem 0 0.2rem' }}>
            {sheetLineKindLabel(group.kind)}
          </p>
          {group.lines.map((line) => (
            <div key={line.id} data-rule-id={line.id} data-form={line.form} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.4rem 0' }}>
              <div style={{ alignItems: 'baseline', display: 'flex', flexWrap: 'wrap', gap: '0.6rem' }}>
                <span style={{ color: 'var(--color-text)', fontSize: '0.85rem', fontWeight: 700 }}>{line.label}</span>
                {line.form === 'words' ? null : (
                  <span data-sheet-value style={{ color: 'var(--color-accent)', fontSize: '0.85rem', fontWeight: 800 }}>{line.value}</span>
                )}
                {line.also.map((also) => (
                  <span key={also} data-sheet-also style={{ color: 'var(--color-text-secondary)', fontSize: '0.8rem' }}>
                    {also}
                  </span>
                ))}
                {line.condition === null ? null : (
                  <span data-sheet-condition style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', fontStyle: 'italic' }}>
                    {line.condition}
                  </span>
                )}
              </div>
              {line.prose.length === 0 ? null : (
                <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.72rem', margin: '0.2rem 0 0', whiteSpace: 'pre-line' }}>
                  {line.prose}
                </p>
              )}
            </div>
          ))}
        </section>
      ))}
    </div>
  );
}

/**
 * The Abilities tab's Class Features sub-tab: every class-feature pool the engine grants this character
 * (SD-43 E3.4: `abilities.budget.class_features.<pool>.*` rows, sized by the rules the character holds, each
 * pick charged to the level that granted it) on the generic sub-tab, then the class features no engine
 * row claims (SD-43 E3.1, moved from the Actions tab). The favored class and its per-level bonuses are a
 * section of it (SD-43 E3.8, `decisions.md §19`, §30 Q-22.7 default placement).
 */
function ClassFeatureReferencesPanel(props: {
  characterId: string;
  onAdd: (optionId: string) => Promise<void>;
  onRemove: (optionId: string) => Promise<void>;
  onAddFavored: (optionId: string) => Promise<void>;
  onRemoveFavored: (optionId: string) => Promise<void>;
  explanations: readonly ExplanationDto[];
  heldClasses: HeldClass[];
  /** T4-L9 (`decisions.md §13`): the feat-held reachability arm needs the
   * character's own selection list to check against — see
   * `unmatchedClassFeatureDescriptions`'s own doc comment. */
  selectedFeats: readonly string[];
}) {
  const classFeatureDescriptions = useClassFeatureDescriptions();
  return (
    <div>
      <AbilitySubTab
        characterId={props.characterId}
        subtab="class_features"
        title="Class Features"
        info={() => null}
        onAdd={(id) => props.onAdd(id)}
        onRemove={props.onRemove}
      />
      <AbilitySubTab
        characterId={props.characterId}
        subtab="favored_class"
        title="Favored Class Bonus"
        info={() => null}
        onAdd={(id) => props.onAddFavored(id)}
        onRemove={props.onRemoveFavored}
      />
      <ClassFeatureDescriptionReferenceSection
        explanations={props.explanations}
        heldClasses={props.heldClasses}
        descriptions={classFeatureDescriptions}
        selectedFeats={props.selectedFeats}
      />
    </div>
  );
}

function ActionsTab(props: {
  levelEntries: LevelEntry[];
  explanations: readonly ExplanationDto[];
  heldClasses: HeldClass[];
  /** SD-35 AT-35-E2-002: the "Rules and features" lines the engine rendered. */
  sheetLines: readonly SheetLineDto[];
  sheetRulesUnavailableReason: string | null;
}) {
  const classFeatureDescriptions = useClassFeatureDescriptions();
  const surface = buildClassFeatureSurface(
    props.explanations,
    props.heldClasses,
    classFeatureDescriptions,
    props.sheetLines
  );
  const generalBenefits = props.levelEntries.flatMap((entry) =>
    entry.features.map((feature) => ({ characterLevel: entry.characterLevel, feature }))
  );

  if (
    surface.features.length === 0 &&
    surface.notComputed.length === 0 &&
    generalBenefits.length === 0 &&
    props.sheetLines.length === 0 &&
    props.sheetRulesUnavailableReason === null
  ) {
    return (
      <p style={{ color: 'var(--color-text-faint)', margin: 0, textAlign: 'center' }}>
        No class features granted yet.
      </p>
    );
  }

  return (
    <div>
      {surface.features.length > 0 ? (
        <>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 1rem', textAlign: 'center' }}>
            Every class feature the rules engine computed for this build, with its own derivation.
          </p>
          {surface.features.map((row) => (
            <div key={row.id} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.5rem 0' }}>
              <div style={{ alignItems: 'baseline', display: 'flex', gap: '0.6rem' }}>
                {/*
                  The held class's own label, never the raw id token: an
                  Unchained Summoner's rows read "Unchained Summoner", not
                  "unchained_summoner". `Chassis` stays the honest fallback for
                  the pre-namespacing `class_chassis.base_attack_bonus` family,
                  which names no class at all.
                */}
                <span
                  style={{
                    color: 'var(--color-text-muted)',
                    flexShrink: 0,
                    fontSize: '0.72rem',
                    width: CLASS_FEATURE_GUTTER,
                  }}
                >
                  {row.classLabel ?? 'Chassis'}
                </span>
                <span style={{ color: 'var(--color-text)', fontSize: '0.85rem', fontWeight: 700 }}>{row.label}</span>
                <span style={{ color: 'var(--color-accent)', fontSize: '0.85rem', fontWeight: 800 }}>{row.value}</span>
              </div>
              {/*
                The engine's own corpus-cited derivation, verbatim. Never
                paraphrased here: it is the rules citation, and for records
                whose magnitude alone is incomplete (a sneak-attack die
                *count* of 6 means 6d6) it is the only place the full
                expression appears.
              */}
              <p
                style={{
                  color: 'var(--color-text-secondary)',
                  fontSize: '0.72rem',
                  margin: `0.2rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
                }}
              >
                {row.detail}
              </p>
              {/*
                SD31-D7-PROSE-003: the real rulebook description text, when the
                corpus row carries one and it joins to this record. A
                SEPARATE paragraph from `row.detail` above: `detail` is the
                engine's own computed derivation (sometimes just a bare
                magnitude with no prose at all), this is the actual printed
                rules text — never rewritten, never merged with `detail`.
                Absent entirely (no extra paragraph, no stand-in text) when
                `corpusDescription` is `null`, matching this file's own
                "absence is rendered as absence" rule.
              */}
              {row.corpusDescription !== null ? (
                <p
                  style={{
                    color: 'var(--color-text-secondary)',
                    fontSize: '0.72rem',
                    fontStyle: 'italic',
                    margin: `0.3rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
                  }}
                >
                  {row.corpusDescription}
                </p>
              ) : null}
            </div>
          ))}
        </>
      ) : (
        <p style={{ color: 'var(--color-text-faint)', fontSize: '0.8rem', margin: '0 0 1rem', textAlign: 'center' }}>
          The rules engine grounded no class-feature records for this build.
        </p>
      )}

      {surface.notComputed.length > 0 ? (
        <div style={{ marginTop: '1.25rem' }}>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
            Not computed
          </p>
          {surface.notComputed.map((notice) => (
            <div key={notice.id} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.4rem 0' }}>
              <div style={{ alignItems: 'baseline', display: 'flex', gap: '0.6rem' }}>
                <span
                  style={{
                    color: 'var(--color-text-muted)',
                    flexShrink: 0,
                    fontSize: '0.72rem',
                    width: CLASS_FEATURE_GUTTER,
                  }}
                >
                  {notice.classLabel ?? 'Chassis'}
                </span>
                <span style={{ color: 'var(--color-text)', fontSize: '0.82rem', fontWeight: 700 }}>{notice.label}</span>
              </div>
              <p
                style={{
                  color: 'var(--color-text-secondary)',
                  fontSize: '0.72rem',
                  margin: `0.15rem 0 0 calc(${CLASS_FEATURE_GUTTER} + 0.6rem)`,
                }}
              >
                {notice.detail}
              </p>
            </div>
          ))}
        </div>
      ) : null}

      <RulesAndFeaturesSection lines={props.sheetLines} unavailableReason={props.sheetRulesUnavailableReason} />

      {generalBenefits.length > 0 ? (
        <div style={{ marginTop: '1.25rem' }}>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.4rem', textTransform: 'uppercase' }}>
            Universal level benefits
          </p>
          {generalBenefits.map((row, index) => (
            <div
              key={`${row.characterLevel}-${row.feature}-${index}`}
              style={{ alignItems: 'baseline', borderBottom: '1px solid var(--color-border)', display: 'flex', gap: '0.6rem', padding: '0.35rem 0' }}
            >
              <span style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', minWidth: 80 }}>
                Level {row.characterLevel}
              </span>
              <span style={{ color: 'var(--color-text)', fontSize: '0.82rem' }}>{row.feature}</span>
            </div>
          ))}
        </div>
      ) : null}

    </div>
  );
}

function useClassFeatureDescriptions(): ClassFeatureDescriptionDto[] {
  // SD31-D7-PROSE-003: the real corpus description text, fetched once and joined
  // in `buildClassFeatureSurface` -- a SECOND, additive data source
  // alongside `props.explanations`, never a replacement for the engine's own
  // computed `detail`. Self-contained (fetched here rather than threaded
  // through more prop layers) so a caller with no Tauri runtime (the browser
  // preview) simply renders with `corpusDescription: null` everywhere,
  // exactly as `loadClassFeatureDescriptions`'s own empty-array fallback
  // intends.
  const [classFeatureDescriptions, setClassFeatureDescriptions] = useState<
    ClassFeatureDescriptionDto[]
  >([]);
  useEffect(() => {
    let cancelled = false;
    // SD31-W29-CLASSFEATURE-FEATBRIDGE-001 (THE-BOX §2.1 F2): a SECOND,
    // disjoint source of the same DTO shape -- records with no local
    // description whose entire content is a grant of an already-modelled
    // feat. Fetched alongside and concatenated, exactly the way
    // `buildClassFeatureSurface`'s own `descriptions` param already
    // expects a flat list; `findCorpusDescription` picks the first match
    // by `(classSlug, featureSlug)`, and the two Rust-side populations
    // never name the same record (see `class_feature_feat_bridge.rs`'s own
    // doc comment), so concatenation order does not matter here.
    Promise.all([loadClassFeatureDescriptions(), loadClassFeatureFeatBridgeDescriptions()])
      .then(([descriptions, bridged]) => {
        if (!cancelled) {
          setClassFeatureDescriptions([...descriptions, ...bridged]);
        }
      })
      .catch(() => {
        // Real corpus prose is a player-visible enhancement, not a
        // load-bearing dependency of the Class Features section: the
        // engine's own `detail` still renders either way. Swallowed rather
        // than surfaced as an error banner, matching `loadClassFeatureDescriptions`'s
        // own no-Tauri-runtime fallback.
      });
    return () => {
      cancelled = true;
    };
  }, []);
  return classFeatureDescriptions;
}

/**
 * Add Feat picker + the character's full persisted feat list, sourced from
 * `load_saved_character`'s `selectedFeats` field (backend commit `1509124`)
 * — real, complete, not just feats added this session.
 *
 * Each entry in `selectedFeats` is a raw internal selection string, not
 * display text — and not even a single consistent shape: it may be the
 * catalog's own human-readable `key` (e.g. `"Deflect Arrows"`, what the
 * "Add Feat" picker itself pushes) or the rules engine's lowercase
 * `feat:snake_case` selection token (e.g. `"feat:deflect_arrows"`, what
 * character creation seeds and `pilot_compute.rs`'s gates match against —
 * see `featsTabModel.ts`'s doc comment for the full trace). This tab loads
 * the same real `listFeats` catalog the picker loads (unfiltered, once per
 * mount) and resolves each selected feat to its catalog name + description
 * via `resolveSelectedFeatEntries`. This is not cosmetic: some feats (e.g.
 * Deflect Arrows — see `pilot_compute.rs` around line 24487) carry no
 * numeric magnitude anywhere in the rules engine at all; the description
 * text rendered here is their complete, correct mechanical representation.
 * A selected feat that resolves to no catalog entry falls back to the raw
 * string rather than being hidden or shown blank.
 *
 * The catalog is **not** CRB-only, and this doc comment used to say it was.
 * `feat_catalog.rs` serves 690 feats across 5 books (CRB 185, APG 172, ACG
 * 129, ARG 187, PU 17); the tab's own caption now derives that sentence from
 * the response via `describeFeatCatalogCoverage` rather than asserting a book
 * list that goes stale the next time a book lands.
 */
export function FeatsTab(props: {
  selectedFeats: string[];
  chosenFeatTargets: ChosenFeatTargetsDto[];
  /** The engine's `feats.budget.*` rows, read: the badge and the Add control follow them. */
  featBudget: FeatBudgetView;
  /** The feats a held record grants (`feat.granted.*`): shown, each naming its source; never chosen feats. */
  grantedFeats: GrantedFeatLine[];
  /** What the character holds under an override; a feat's row shows its flags. */
  admitted: AdmittedRecordDto[];
  onAddFeat: () => void;
  /**
   * Removes one held copy of the feat, optionally taking the one recorded
   * target named. `featId` is the row's `raw` string verbatim — the backend
   * matches by feat identity, so whichever of the two id shapes this
   * character recorded is the one that unmatches.
   */
  onRemoveFeat: (featId: string, target: string | null) => void;
}) {
  const [catalog, setCatalog] = useState<ItemPickerEntry[] | null>(null);
  // Derived from the same response the picker rows come from, so the caption
  // and the rows can never disagree about which books are in the catalog.
  const [catalogCoverage, setCatalogCoverage] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    listFeats({ nameContains: null, category: null })
      .then((response) => {
        if (!cancelled) {
          setCatalog(mapFeatCatalogEntries(response.entries));
          setCatalogCoverage(describeFeatCatalogCoverage(response.entries));
        }
      })
      .catch(() => {
        // Falls back to the raw-string rendering below (via an empty
        // catalog, so every feat resolves to `entry: null`) rather than
        // an alarming error — the raw strings are still real, honest data.
        if (!cancelled) {
          setCatalog([]);
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const resolvedFeats = resolveSelectedFeatEntries(
    props.selectedFeats,
    catalog ?? [],
    props.chosenFeatTargets
  );

  return (
    <div>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0 0 1rem', textAlign: 'center' }}>
        {catalogCoverage ?? 'Add feats from the real feat catalog.'}
      </p>
      {props.featBudget.overBy > 0 ? (
        <p role="status" style={{ color: 'var(--color-error)', fontSize: '0.82rem', fontWeight: 800, margin: '0 0 0.4rem', textAlign: 'center' }}>
          over budget by {props.featBudget.overBy}
        </p>
      ) : null}
      {props.featBudget.pools.length > 0 ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.75rem', margin: '0 0 0.75rem', textAlign: 'center' }}>
          {props.featBudget.pools.map((pool) => `${pool.label}: ${pool.spent} of ${pool.granted}`).join(' · ')}
        </p>
      ) : null}
      <div style={{ display: 'flex', gap: '0.6rem', justifyContent: 'center', marginBottom: '1.25rem' }}>
        <button
          type="button"
          onClick={props.onAddFeat}
          disabled={!props.featBudget.canAdd}
          title={props.featBudget.addBlockedReason ?? undefined}
          style={{ ...addItemButtonStyle, ...(props.featBudget.canAdd ? {} : { cursor: 'default', opacity: 0.5 }) }}
        >
          Add Feat
        </button>
      </div>
      {props.featBudget.addBlockedReason !== null ? (
        <p style={{ color: 'var(--color-text-muted)', fontSize: '0.75rem', margin: '-0.75rem 0 1rem', textAlign: 'center' }}>
          {props.featBudget.addBlockedReason}
        </p>
      ) : null}
      {resolvedFeats.length === 0 ? (
        <p style={{ color: 'var(--color-text-faint)', margin: 0, textAlign: 'center' }}>
          No feats selected yet.
        </p>
      ) : (
        resolvedFeats.map((row, index) => (
          <div key={`${row.raw}-${index}`} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.5rem 0' }}>
            <div style={{ alignItems: 'center', display: 'flex', gap: '0.6rem', justifyContent: 'space-between' }}>
              <span>
                <span style={{ fontWeight: 700 }}>{row.entry ? row.entry.name : row.raw}</span>
                {flagsOf(props.admitted, 'feat', row.raw).map((flag) => (
                  <OverrideTag key={flag} flag={flag} />
                ))}
              </span>
              {/*
                A chooser feat's targets are removed one at a time (below,
                beside each target), because one row can stand for two
                separate picks — Weapon Focus in a longsword and in a
                dagger. Everything else removes as a whole.
              */}
              {row.targets.length > 0 ? null : (
                <button
                  type="button"
                  aria-label={`Remove ${row.entry ? row.entry.name : row.raw}`}
                  onClick={() => props.onRemoveFeat(row.raw, null)}
                  style={removeItemButtonStyle}
                >
                  Remove
                </button>
              )}
            </div>
            {row.targets.length === 0
              ? null
              : row.targets.map((target) => (
                  <div
                    key={target}
                    style={{
                      alignItems: 'center',
                      display: 'flex',
                      gap: '0.6rem',
                      justifyContent: 'space-between',
                      padding: '0.15rem 0',
                    }}
                  >
                    <span style={{ color: 'var(--color-text)', fontSize: '0.78rem' }}>{target}</span>
                    <button
                      type="button"
                      aria-label={`Remove ${row.entry ? row.entry.name : row.raw} (${target})`}
                      onClick={() => props.onRemoveFeat(row.raw, target)}
                      style={removeItemButtonStyle}
                    >
                      Remove
                    </button>
                  </div>
                ))}
            {describeFeatTarget(row) === null || row.targets.length > 0 ? null : (
              <p
                style={{
                  color: row.targets.length === 0 ? 'var(--color-text-faint)' : 'var(--color-text)',
                  fontSize: '0.78rem',
                  fontStyle: row.targets.length === 0 ? 'italic' : 'normal',
                  margin: '0.25rem 0 0',
                }}
              >
                {describeFeatTarget(row)}
              </p>
            )}
            {row.entry ? (
              <p style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0.25rem 0 0' }}>
                {row.entry.detail}
              </p>
            ) : null}
          </div>
        ))
      )}
      {props.grantedFeats.map((granted) => (
        <div key={granted.id} style={{ borderBottom: '1px solid var(--color-border)', padding: '0.5rem 0' }}>
          <span style={{ fontWeight: 700 }}>{granted.name}</span>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0.25rem 0 0' }}>{granted.source}</p>
        </div>
      ))}
    </div>
  );
}

/**
 * The Traits sub-tab (SD-43 E3.3) on the generic {@link AbilitySubTab}: the engine lists the
 * options, their qualification and the `abilities.budget.traits.*` rows; the trait roster
 * (`list_available_character_traits`, see `traitsTabModel.ts`) adds each computed trait's prose,
 * its grants line and, for an open-choice trait, the skills Add asks for.
 */
export function TraitsSubTab(props: {
  characterId: string;
  selectedTraits: string[];
  onAdd: (traitId: string, skillChoice: string | null) => Promise<void>;
  onRemove: (traitId: string) => Promise<void>;
}) {
  const [catalog, setCatalog] = useState<CharacterTraitOptionDto[]>([]);
  useEffect(() => {
    let cancelled = false;
    loadCharacterTraits()
      .then((options) => {
        if (!cancelled) setCatalog(options);
      })
      // Without the roster the engine's names and reasons still render; only prose is missing.
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, []);
  const info = (id: string): AbilityOptionInfo | null => {
    const option = catalog.find((candidate) => candidate.id === id);
    if (!option) return null;
    const [row] = resolveSelectedTraits([id], catalog);
    const choices = option.choiceSetId ? option.skillOptions.map((skill) => ({ id: skill.skillId, name: skill.name })) : [];
    return { description: row.description, grants: row.grants, choices };
  };
  return (
    <AbilitySubTab
      characterId={props.characterId}
      subtab="traits"
      title="Traits"
      selectedIds={props.selectedTraits}
      info={info}
      onAdd={props.onAdd}
      onRemove={props.onRemove}
    />
  );
}

/**
 * The character's animal companion or mount, rendered from the real
 * computed stat block.
 *
 * This replaced the sheet's generic `"{tab} — coming soon."` placeholder,
 * but nothing about the data is new: `pilot_compute.rs`'s
 * `ground_wolf_companion_stat_block` / `ground_horse_companion_stat_block`
 * have grounded Hit Dice, base attack bonus, all three base saves, hit
 * points, armor class, the natural-armor and Strength advances and the
 * natural attack across all twenty master levels — for Druid, Hunter and
 * the Cavalier's Mount. The values simply had no field to travel in:
 * `PilotSnapshotDto` carried no companion, the same way
 * `EquipmentEffects.per_item` was fully populated and uncarried while the
 * AC-by-source panel sat as a placeholder over it.
 *
 * Nothing here is fabricated. The tab renders exactly the statistics the
 * engine emitted, each beside the engine's own corpus-cited derivation.
 * The columns the grounding deliberately left unbuilt — bonus tricks, the
 * companion's own skills and feats, the player-chosen stat increase at
 * master levels 4/9/14/20, the size advance, and the named abilities
 * Evasion / Devotion / Multiattack — are shown as the engine's own honest
 * `advancement_absent` note, never as invented values
 * (`docs/governance/no-stub-mvp-doctrine.md`).
 */
function PetsTab(props: { snapshot: PilotSnapshotDto | null }) {
  const view = buildPetsTabView(props.snapshot);

  if (view.kind !== 'Companion') {
    return (
      <p style={{ color: 'var(--color-text-faint)', margin: 0, textAlign: 'center' }}>
        {view.message}
      </p>
    );
  }

  return (
    <div>
      <div style={{ marginBottom: '1rem', textAlign: 'center' }}>
        <div style={{ fontSize: '1.05rem', fontWeight: 700 }}>{view.heading}</div>
        <div style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem' }}>{view.subheading}</div>
      </div>

      {view.stats.map((stat) => (
        <div
          key={stat.label}
          style={{ borderBottom: '1px solid var(--color-border)', padding: '0.5rem 0' }}
        >
          <div style={{ display: 'flex', gap: '0.6rem', justifyContent: 'space-between' }}>
            <span style={{ fontSize: '0.85rem' }}>{stat.label}</span>
            <span style={{ fontWeight: 700 }}>{stat.rendered}</span>
          </div>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0.25rem 0 0' }}>
            {stat.detail}
          </p>
        </div>
      ))}

      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '1rem 0 0' }}>
        {view.summaryDetail}
      </p>

      {view.notes.map((note) => (
        <p key={note} style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', margin: '0.5rem 0 0' }}>
          {note}
        </p>
      ))}

      {view.advancementNote === null ? null : (
        <p style={{ color: 'var(--color-text-faint)', fontSize: '0.72rem', margin: '1rem 0 0' }}>
          <span style={{ fontWeight: 700 }}>Not modelled: </span>
          {view.advancementNote}
        </p>
      )}
    </div>
  );
}

// ---------- root ----------

export function CharacterSheet(props: {
  row: CharacterHubListRowSurface;
  detail: LoadSavedCharacterResponse | null;
  onClose: () => void;
  /**
   * Called with the fresh detail after a saved-character mutation (level-up,
   * add-equipment, or add-spell) succeeds. `CharacterSheet` is a controlled/
   * presentational component — it does not own a copy of `detail` — so the
   * parent is responsible for updating whatever state it passed in as
   * `detail` (and, since the Level box/class panel/Progression rail derive
   * from `row.classSummary` rather than `detail`, for rebuilding `row` from
   * the refreshed `detail.summary` too).
   */
  onDetailRefreshed: (detail: LoadSavedCharacterResponse) => void;
  /**
   * The panel's active rule-system adapter (SD-25 Criterion 3.5) — the
   * landing screen's rule-set picker (`LandingScreen.tsx`), threaded down
   * through `CharacterHubPage.tsx`. Every mutation call site this sheet
   * routes through the 3.4 adapter-dispatch seam resolves this via
   * `characterHubRuntime.ts`'s `resolveRuleSystemId` rather than hardcoding
   * `"pf1"` — see the "Recompute" menu action below.
   */
  ruleSet: RuleSetId;
  /** Top-menu "Open": returns to the Load Character screen so the operator can pick a different saved character without losing this one's on-disk state. */
  onOpen: () => void;
  /** Top-menu "Clone": called after a successful clone so the parent can refresh its saved-character list; the sheet stays open on the original (un-cloned) character. */
  onCloned: () => void;
  /** SD-41 E3.5: an "Open <name>" banner under Skills opens that campaign's sheet; the argument is the campaign folder. */
  onOpenCampaign: (campaignDir: string) => void;
  /** Shown in the sheet's alert when it opens: what was not saved with a new character. */
  openingWarning?: string;
}) {
  // SD-36 F4c: class labels, hit dice and skill ranks read the engine's served class roster;
  // re-render when it (or the announced fallback) is installed.
  useClassCatalog();
  useEffect(() => {
    void ensureClassRosterLoaded();
  }, []);
  const [tab, setTab] = useState<Tab>('Weapons');
  // SD-36 F6a: weapon proficiency, caster level and class skills per held class, from the engine
  // (`list_class_facts`). A failure prints Unknown with the notice; nothing falls back to a table.
  const [classFacts, setClassFacts] = useState<ClassFactsState>(LOADING_CLASS_FACTS);
  useEffect(() => {
    let cancelled = false;
    setClassFacts(LOADING_CLASS_FACTS);
    listClassFacts(classFactsQueries(parseHeldClasses(props.row.classSummary)))
      .then((response) => {
        if (!cancelled) {
          setClassFacts(loadedClassFacts(response));
        }
      })
      .catch((cause: unknown) => {
        if (!cancelled) {
          setClassFacts(failedClassFacts(cause));
        }
      });
    return () => {
      cancelled = true;
    };
  }, [props.row.classSummary]);
  const [leftCollapsed, setLeftCollapsed] = useState(false);
  const [statBlockOpen, setStatBlockOpen] = useState(isStatBlockOpen);
  function toggleStatBlock() {
    rememberStatBlockOpen(!statBlockOpen);
    setStatBlockOpen(!statBlockOpen);
  }
  // Show Progression: the level history in a drawer, closed until asked for.
  const [progressionDrawer, dispatchProgressionDrawer] = useReducer(progressionDrawerReducer, PROGRESSION_DRAWER_CLOSED);
  const progressionButtonRef = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (progressionDrawer.returnFocus) {
      progressionButtonRef.current?.focus();
    }
  }, [progressionDrawer]);
  // Print (SD-39 E8.4): the Print dialog renders the sheet with the Rust print pipeline (R1).
  const [printOpen, setPrintOpen] = useState(false);
  const railCollapsed = leftCollapsed;
  function handlePrint() {
    setPrintOpen(true);
  }
  const [levelUpOpen, setLevelUpOpen] = useState(false);
  // Covers every saved-character mutation this sheet can trigger (level-up,
  // add-equipment, add-spell) — one error slot, not three near-duplicates,
  // since only one mutation can be in flight from this sheet at a time.
  const [mutationError, setMutationError] = useState<string | null>(props.openingWarning ?? null);
  // Which way the open spell picker puts a spell into a spellbook; `null` for a class with no book.
  const [spellWayIn, setSpellWayIn] = useState<SpellWayInDto | null>(null);
  const [itemPickerOpen, setItemPickerOpen] = useState<
    'spell' | 'feat' | 'featTarget' | 'modifier' | null
  >(null);
  // The category the Market is open on; null while it is closed.
  const [marketCategory, setMarketCategory] = useState<MarketCategory | null>(null);
  const [hideUnmetFeats, setHideUnmetFeatsState] = useState(() => getHideUnmetFeats());
  // Set between the two steps of adding a chooser feat: the feat has been
  // picked, and the picker has reopened for the thing it names.
  // `levelUp` is set when the feat is a level-up's pick: the level-up waits for the target too.
  const [pendingFeatTarget, setPendingFeatTarget] = useState<{
    featKey: string;
    featName: string;
    targetKind: string;
    levelUp?: { classId: string; newClassLevel: number; hitPointEntry?: number };
  } | null>(null);
  // Set only while a level-up that grants a feat is waiting on the user to
  // pick one via the reused feat `ItemPickerModal` (see `handleLevelUpAccept`/
  // `handleLevelUpFeatPick`) — null the rest of the time, including for a
  // plain Feats-tab "Add Feat" pick, which stays routed to `handleAddFeat`.
  const [pendingFeatLevelUp, setPendingFeatLevelUp] = useState<{ classId: string; newClassLevel: number; hitPointEntry?: number } | null>(null);
  // Set only while the gear screen's Customize dialog waits on a pick from the reused Equipmods
  // `ItemPickerModal`: the held copy the pick attaches to (SD-42 `decisions.md §27.3`).
  const [pendingModifierAttachment, setPendingModifierAttachment] = useState<CustomizeTarget | null>(null);
  const [bio, setBio] = useState<BioFields>({ ...BLANK_BIO_FIELDS });
  const sheetDeity = useRef('');
  // Loads the real persisted bio (or the all-empty default for a character
  // that has never saved one) whenever the sheet opens on a different
  // character. A load failure just leaves the blank default up rather than
  // breaking the sheet — bio is pure flavor text, not load-bearing.
  /**
   * The corpus-derived race roster, for the Details panel's Size/Vision and
   * the Speed panel's Land.
   *
   * The panel captions those as "calculated from race", so they must be the
   * race's real values or an honest `Unknown` — never a default. Before the
   * roster arrives (and if the backend cannot serve it) this stays empty and
   * `deriveRaceTraits` reports `Unknown`, which is true at that moment.
   */
  const [raceRoster, setRaceRoster] = useState<RaceOption[]>([]);
  useEffect(() => {
    let cancelled = false;
    loadRaceRosterSurface()
      .then((surface) => {
        if (!cancelled) {
          setRaceRoster(surface.options);
        }
      })
      .catch(() => {
        // Leaving the roster empty makes every race-derived field read
        // `Unknown`, which is the honest reading when the roster could not
        // be loaded. Nothing here is worth blocking the sheet over.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    loadCharacterBio(props.row.characterId)
      .then((loaded) => {
        if (!cancelled) {
          sheetDeity.current = loaded.deity;
          setBio(loaded);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setBio({ ...BLANK_BIO_FIELDS });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [props.row.characterId]);

  // Custom: the GM's grants and house-rule records (`custom.json`).
  const [custom, setCustom] = useState<CharacterCustom>(EMPTY_CUSTOM);
  const [customLoading, setCustomLoading] = useState(true);
  const [customError, setCustomError] = useState<string | null>(null);
  const [customDialogOpen, setCustomDialogOpen] = useState(false);
  const [exchangeOpen, setExchangeOpen] = useState(false);
  const [houseRulesOpen, setHouseRulesOpen] = useState(false);
  // SD-41 E3.5: the character's campaigns (from the load response, then the dialog's save) and the
  // campaign copies the latest write could not make. A refresh without them keeps what the sheet has.
  const [campaignDialogOpen, setCampaignDialogOpen] = useState(false);
  const [campaignMemberships, setCampaignMemberships] = useState<CampaignMembershipDto[]>(() => props.detail?.campaigns ?? []);
  const [mirrorWarnings, setMirrorWarnings] = useState<string[]>(() => props.detail?.mirrorWarnings ?? []);
  useEffect(() => {
    if (props.detail?.campaigns) setCampaignMemberships(props.detail.campaigns);
  }, [props.detail?.campaigns]);
  useEffect(() => {
    if (props.detail?.mirrorWarnings?.length) setMirrorWarnings(props.detail.mirrorWarnings);
  }, [props.detail?.mirrorWarnings]);
  const [customSaving, setCustomSaving] = useState(false);
  const [customSaveError, setCustomSaveError] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    setCustomLoading(true);
    setCustomError(null);
    loadCharacterCustom(props.row.characterId)
      .then((loaded) => {
        if (!cancelled) {
          setCustom(loaded);
          setCustomLoading(false);
        }
      })
      .catch((cause: unknown) => {
        if (!cancelled) {
          setCustom(EMPTY_CUSTOM);
          setCustomError(cause instanceof Error ? cause.message : String(cause));
          setCustomLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [props.row.characterId]);

  const [money, setMoney] = useState<CharacterMoneyDto>({ totalCopper: 0, platinum: 0, gold: 0, silver: 0, copper: 0 });
  // Session-only pricing choice for the equipment screens; never saved on the character.
  const [priceMode, setPriceMode] = useState<PriceMode>(DEFAULT_PRICE_MODE);
  const [moneyBusy, setMoneyBusy] = useState(false);
  const [moneyError, setMoneyError] = useState<string | null>(null);
  // Loads the real persisted balance (or zero for a character that has
  // never saved one) whenever the sheet opens on a different character.
  useEffect(() => {
    let cancelled = false;
    loadCharacterMoney(props.row.characterId)
      .then((loaded) => {
        if (!cancelled) {
          setMoney(loaded);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setMoney({ totalCopper: 0, platinum: 0, gold: 0, silver: 0, copper: 0 });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [props.row.characterId]);
  /**
   * The engine's computed records for this build: every
   * `ComputationExplanation` it emitted, the per-weapon damage breakdown, and
   * this character's racial traits resolved and rendered against its own
   * feats. All three arrive on `load_saved_character` and on nothing else, so
   * they are held here and re-read after mutations (`refreshEngineRecords`)
   * rather than threaded through the mutation responses, which do not carry
   * them.
   *
   * `resolvedRacialTraits` belongs here for the sharpest version of that
   * reason: adding ARG's `Fortunate One` changes what the halfling luck row
   * *says* ("three times per day" → "4 times per day"), so a stale copy of it
   * is a wrong number on a player's sheet, not merely an out-of-date one.
   *
   * Seeded from `props.detail` so the browser preview (no Tauri runtime)
   * still renders its sample records.
   */
  const [engineRecords, setEngineRecords] = useState<EngineRecords>(() => toEngineRecords(props.detail));
  useEffect(() => {
    // The load screen already read this character with its engine records; reading it again doubles the open.
    if (detailHoldsEngineRecordsFor(props.detail, props.row.characterId)) {
      setEngineRecords(toEngineRecords(props.detail));
      return;
    }
    let cancelled = false;
    setEngineRecords(toEngineRecords(props.detail));
    loadSavedCharacterDetail({ characterId: props.row.characterId })
      .then((loaded) => {
        if (!cancelled) {
          setEngineRecords(toEngineRecords(loaded));
        }
      })
      .catch(() => {
        // Keeps whatever `props.detail` seeded — the browser preview path.
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.row.characterId]);

  // The one-time move (`decisions.md` D-10, D-11) runs at the open, inside the load: the sheet
  // shows its loading note in place of the tabs until the move's writes and its reload end, so no tab click waits for
  // them. A load whose move is saved reads the held list and plans, and writes nothing. A failed read leaves the move
  // for the next open; the Gear tab shows its own read errors.
  const [moveNote, setMoveNote] = useState<string[]>([]);
  const [moveDoneFor, setMoveDoneFor] = useState<string | null>(null);
  const moveStartedFor = useRef<string | null>(null);
  // Set on close: the move stops before its next write; what it saved stays, and the next open goes on from the data.
  const sheetClosed = useRef(false);
  useEffect(() => {
    sheetClosed.current = false;
    return () => {
      sheetClosed.current = true;
    };
  }, []);
  useEffect(() => {
    const characterId = props.row.characterId;
    if (props.detail === null || customLoading || moveStartedFor.current === characterId) {
      return;
    }
    moveStartedFor.current = characterId;
    const encumbrance = props.detail.corpusDerived?.encumbrance;
    const context = {
      perItem: encumbrance?.perItem ?? [],
      containerLoads: props.detail.containerLoads ?? [],
      ignoreContainerCapacity: props.detail.ignoreContainerCapacity,
      ignoreSlotLimits: customOverrides(custom).ignoreSlotLimits,
    };
    void oneTimeMoveAtOpen({ held: () => listHeldEquipment(characterId), catalog: loadGearCatalog }, context, {
      move: (copy, location, quantity) => handleGearChange((savedAt) => moveEquipmentCopy({ characterId, copy, location, quantity, savedAt }), false),
      reread: () => listHeldEquipment(characterId),
      refresh: handleGearRefresh,
      stopped: () => sheetClosed.current,
    })
      .then((result) => setMoveNote(result.lines))
      .catch((cause: unknown) => setMoveNote([`Loose items may not have been moved: ${cause instanceof Error ? cause.message : String(cause)}. They move the next time the sheet opens.`]))
      .finally(() => setMoveDoneFor(characterId));
    // The detail, the custom record and the character are what can start the move; it starts once per character.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.detail, customLoading, props.row.characterId]);
  const movePending = props.detail !== null && moveDoneFor !== props.row.characterId;

  // The catalogs the Spells tab, the Class Features sub-tab and the Gear tab read, asked at the open: each loads once
  // per app run (`catalogOnce`), so a tab's first click finds it loaded. A failure is the tab's to show when it asks.
  useEffect(() => {
    void listSpells({ nameContains: null, school: null }).catch(() => undefined);
    void loadGearCatalog().catch(() => undefined);
    void loadClassFeatureDescriptions().catch(() => undefined);
    void loadClassFeatureFeatBridgeDescriptions().catch(() => undefined);
  }, []);

  // SD-36 F7a: the persisted allocation, re-read with the engine records -- never a constant.
  const [skillAllocation, setSkillAllocation] = useState<Record<string, number>>(() =>
    allocationFromPersisted(props.detail?.skillAllocations ?? [])
  );
  useEffect(() => {
    if (engineRecords.skillAllocations) {
      setSkillAllocation(allocationFromPersisted(engineRecords.skillAllocations));
    }
  }, [engineRecords.skillAllocations]);
  const [skillDialogOpen, setSkillDialogOpen] = useState(false);
  // Freshly recomputed derived stats from the "Recompute" menu action —
  // null until the operator explicitly triggers a recompute, so display
  // stays byte-for-byte the pre-existing `snapshot`-derived values until
  // then (PF1 behavior unchanged, per `cycles/3_5.md`'s GREEN text).
  const [recomputed, setRecomputed] = useState<RecomputedCharacterSnapshotDto | null>(null);
  // A saved change makes what Recompute read stale, and these tiles prefer it over the load.
  useEffect(() => {
    setRecomputed(null);
  }, [props.detail]);
  const [recomputing, setRecomputing] = useState(false);
  const [cloning, setCloning] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);

  /**
   * Persists the level-up via `level_up_character`'s extended v0.6 request
   * shape (class-level increment plus `additionalChoices`). Records the new
   * class level's hit-die roll as `hp:average` — deterministic and
   * consistent with `maxHitPoints`'s own average-based math above, rather
   * than fabricating a dice-roll UI for a choice the compute engine doesn't
   * yet consume differently either way (backend's own test: "nothing reads
   * these choice_set_ids as a gate"). Skill points stay on the existing,
   * already-wired "Manage skill allocation" dialog rather than duplicating
   * that UI here — `skillAllocations` is deliberately omitted so a level-up
   * never overwrites an allocation the player set separately.
   *
   * v0.6 alpha swarm, item 23: a feat-gaining level (the universal odd-level
   * feat, Fighter's bonus combat feat, Wizard's periodic bonus feat — see
   * `levelGrantsFeat`) no longer levels up immediately. It instead defers to
   * `pendingFeatLevelUp` and opens the same feat `ItemPickerModal` the
   * Feats-tab "Add Feat" affordance already uses (real `list_feats` catalog,
   * not a second bespoke picker) — `handleLevelUpFeatPick` below persists
   * both the level-up and the real feat grant once the user picks one. A
   * level that grants no feat still goes straight through, unchanged.
   */
  async function handleLevelUpAccept(classId: string, hitPointEntry?: number) {
    setMutationError(null);
    const preview = previewLevelUp(heldClasses, classId);
    // The feat gate now reads the engine's real grants for this exact
    // transition alongside the universal odd-level feat, instead of a
    // hand-authored class-feature table. A failed preview is treated as
    // "no engine-reported grants" rather than blocking the level-up: the
    // universal rule still applies and is decided locally.
    let engineGrantNames: string[] = [];
    try {
      const plan = await previewLevelUpGrants({ characterId: props.row.characterId, classId });
      engineGrantNames = plan.automaticFeatures
        .map((grant) => grant.name)
        .concat(plan.pickFromLists.filter((list) => list.category === 'Feat').map(() => 'feat'));
    } catch {
      engineGrantNames = [];
    }
    if (levelGrantsFeat(preview.features, engineGrantNames)) {
      setPendingFeatLevelUp({ classId, newClassLevel: preview.classLevel, hitPointEntry });
      setItemPickerOpen('feat');
      return;
    }
    try {
      const outcome = await levelUpCharacter({
        characterId: props.row.characterId,
        classId,
        additionalChoices: [
          { choiceSetId: `choice:level_${preview.classLevel}_hit_points`, selectionId: 'hp:average' },
        ],
        hitPointEntry,
        savedAt: new Date().toISOString(),
      });
      const refresh = toCharacterMutationRefresh(
        outcome,
        props.detail?.selectedFeats ?? [],
        props.detail?.spellsSelected ?? []
      );
      if (refresh.kind === 'blocked') {
        setMutationError(refresh.message);
        return;
      }
      props.onDetailRefreshed(refresh.detail);
      // A level-up moves nearly every class-feature magnitude, and the
      // level-up response carries none of the engine's records.
      await refreshEngineRecords();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * Completes a feat-gaining level-up once the user picks a feat from the
   * reused picker (see `handleLevelUpAccept`). Two real, sequential
   * mutations, not one fabricated atomic call — no backend command grants a
   * feat as part of `level_up_character` itself. The level-up's own
   * `additionalChoices` only ever lands in the inert `chosen.selected_choices`
   * provenance bag (nothing reads it as a gate or a grant) — and unlike the
   * hit-die record's fixed `hp:average` selection id, a real feat catalog
   * key (e.g. `"Cleave"`) has no colon segments, so it fails
   * `local_store.rs`'s "at least two colon-segments to round-trip through
   * the fixture grammar" persistence check (confirmed live: the backend
   * rejected the level-up outright with exactly that message). So the feat
   * pick is deliberately NOT also recorded via `additionalChoices` — only
   * the hit-die choice is, same as the no-feat path — and the real grant
   * comes solely from calling the exact same `addFeatSelection` the
   * Feats-tab picker uses, into `chosen.selected_feats`. Refreshes after the
   * level-up succeeds, before the feat call even starts, so the sheet is
   * never stale relative to the already-persisted level increment if the
   * follow-on feat grant fails — that failure is surfaced as its own honest
   * error rather than silently dropped or rolled back (there is nothing to
   * roll back; the level-up already happened).
   */
  function handleLevelUpFeatPick(entry: ItemPickerEntry) {
    const pending = pendingFeatLevelUp;
    setPendingFeatLevelUp(null);
    if (!pending) {
      return;
    }
    // A chooser feat names its target first (a weapon feat's save refuses it without one), and the
    // level-up waits for that pick, so a cancelled target step levels nothing.
    if (entry.chooserTargetKind) {
      setPendingFeatTarget({ featKey: entry.key, featName: entry.name, targetKind: entry.chooserTargetKind, levelUp: pending });
      setItemPickerOpen('featTarget');
      return;
    }
    void completeLevelUpFeatPick(pending, entry.key, null);
  }

  /** The level-up, then its feat (with the target a chooser feat named). */
  async function completeLevelUpFeatPick(
    pending: { classId: string; newClassLevel: number; hitPointEntry?: number },
    featId: string,
    target: string | null
  ) {
    setMutationError(null);
    try {
      const outcome = await levelUpCharacter({
        characterId: props.row.characterId,
        classId: pending.classId,
        additionalChoices: [
          { choiceSetId: `choice:level_${pending.newClassLevel}_hit_points`, selectionId: 'hp:average' },
        ],
        hitPointEntry: pending.hitPointEntry,
        savedAt: new Date().toISOString(),
      });
      const refresh = toCharacterMutationRefresh(
        outcome,
        props.detail?.selectedFeats ?? [],
        props.detail?.spellsSelected ?? []
      );
      if (refresh.kind === 'blocked') {
        setMutationError(refresh.message);
        return;
      }
      props.onDetailRefreshed(refresh.detail);

      const featOutcome = await addFeatSelection({
        characterId: props.row.characterId,
        featId,
        target,
        savedAt: new Date().toISOString(),
      });
      const featRefresh = toCharacterMutationRefresh(
        featOutcome,
        [...(props.detail?.selectedFeats ?? []), featId],
        refresh.detail.spellsSelected
      );
      if (featRefresh.kind === 'blocked') {
        setMutationError(`Leveled up, but the picked feat could not be added: ${featRefresh.message}`);
        return;
      }
      props.onDetailRefreshed(featRefresh.detail);
      // Neither this call's response nor the level-up's own carries the engine's records.
      await refreshEngineRecords();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * Routes through `purchase_equipment` (v0.6 alpha swarm, risks-and-
   * open-questions.md item 9), not the plain `addEquipmentSelection` —
   * the Market only ever offers real catalog items with a real gold cost,
   * so every buy here should atomically charge that cost against the
   * persisted money balance rather than being a free grant. A `Blocked`
   * purchase (insufficient funds, or an item with no known `cost_gp`) leaves
   * both the equipment and the money balance untouched, same honest-Blocked
   * invariant as every other mutation. Resolves to the new balance, or null
   * when nothing was bought and `mutationError` says why.
   */
  async function handleAddEquipment(
    itemId: string,
    bonus: number,
    deal?: MarketDeal,
  ): Promise<{ money: CharacterMoneyDto; activeState: ActiveStateDto; carriedReason: string | null } | null> {
    setMutationError(null);
    try {
      const outcome = await purchaseEquipment({
        characterId: props.row.characterId,
        itemId,
        // Carried (SD-41 `decisions.md §10`): wearing it is a move on the gear screen.
        activeState: 'SelectedInactive',
        savedAt: new Date().toISOString(),
        priceMode,
        ...(bonus > 0 ? { bonus } : {}),
        ...(deal && deal.quantity > 1 ? { quantity: deal.quantity } : {}),
        ...(deal?.negotiatedGp === undefined ? {} : { negotiatedPriceCopper: gpToCopper(deal.negotiatedGp) }),
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return null;
      }
      setMoney(outcome.money);
      // The outcome carries no sets, container loads, overrides or campaigns, and weighs a stack as one bundle.
      await republishFromDisk();
      return { money: outcome.money, activeState: outcome.activeState, carriedReason: outcome.carriedReason };
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
      return null;
    }
  }

  /** Opens the reused Equipmods `ItemPickerModal`, remembering which held copy the pick will attach to. */
  function handlePickModifier(target: CustomizeTarget) {
    setPendingModifierAttachment(target);
    setItemPickerOpen('modifier');
  }

  /**
   * `attach_equipment_modifier` mirrors `purchase_equipment`'s atomic
   * resolve-cost/charge sequencing, so the refresh shape here matches
   * `handleAddEquipment`'s exactly — the one difference is `copy` names
   * the *target* held copy to attach to (from `pendingModifierAttachment`),
   * not a new top-level selection.
   */
  async function handleModifierPicked(entry: ItemPickerEntry) {
    const target = pendingModifierAttachment;
    setPendingModifierAttachment(null);
    if (!target) {
      return;
    }
    setMutationError(null);
    try {
      const outcome = await attachEquipmentModifier({
        characterId: props.row.characterId,
        itemId: target.copy.itemId,
        copy: target.copy,
        modifierItemId: entry.key,
        savedAt: new Date().toISOString(),
        priceMode,
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      setMoney(outcome.money);
      // Attaching a +1 enhancement changes that weapon's Enh. columns; re-read as a buy does.
      await republishFromDisk();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * The Add Spell picker's rows, narrowed to the spell list of the exact
   * class `handleAddSpell` will attribute the pick to.
   *
   * Before this, the picker called `listSpells` unfiltered and offered all
   * 1185 catalog records to every character. 543 of them are on no wizard
   * list in any ingested book, and the Known path had no membership check,
   * so a Wizard 1 could pick a Druid-only spell and it persisted. The
   * engine now refuses that (`class_spell_membership_refusal` in
   * `pilot_compute.rs`); this stops the picker offering the pick in the
   * first place, so the player meets the rule as a shorter list rather
   * than as an error after the fact.
   *
   * The routing decision is deliberately the same call `handleAddSpell`
   * makes — one function decides which class both the browse and the
   * mutation answer to, so the two cannot drift into offering from one
   * class's list and saving against another's. Spell LEVEL is not
   * filtered; see `buildSpellPickerOffering` for the PF1 reasoning.
   */
  async function loadSpellPickerEntries(): Promise<ItemPickerEntry[]> {
    const routing = resolveSpellRouting(
      heldClasses,
      props.detail?.spellsSelected ?? [],
      WIZARD_CLASS_ID
    );
    const catalog = await listSpells({ nameContains: null, school: null });
    if (customOverrides(custom).spellsOutsideClassList) {
      return mapSpellCatalogEntries(catalog.entries);
    }
    if (!routing) {
      // No held class to attribute a pick to. `handleAddSpell` refuses the
      // pick anyway with its own message; narrowing against a class that
      // does not exist would be inventing one.
      return mapSpellCatalogEntries(catalog.entries);
    }
    const levels = await loadClassSpellLevels([routing.primaryClassId]);
    // "Add to spellbook" offers only the levels the class casts now; a copy, any level on its list.
    const onlyLevels = spellWayIn === 'add' ? castableSpellLevels(engineRecords.explanations, routing.primaryClassId) : undefined;
    return buildSpellPickerOffering(catalog.entries, levels.classes, routing.primaryClassId, onlyLevels);
  }

  async function handleAddSpell(entry: ItemPickerEntry) {
    setMutationError(null);
    // `add_spell_selection`/`record_and_prepare_spell_selection` require a
    // `sourceClassId`; the picker's scope is "search, filter, pick a spell"
    // (no class chooser) — `resolveSpellRouting` decides both which held
    // class to attribute the pick to (preferring Wizard over
    // `heldClasses[0]`, so a Fighter/Wizard multiclass build doesn't
    // misattribute the pick to Fighter) and which command that resolves to.
    const existingSpells = props.detail?.spellsSelected ?? [];
    const routing = resolveSpellRouting(heldClasses, existingSpells, WIZARD_CLASS_ID);
    if (!routing) {
      setMutationError('This character has no class to learn the spell from yet.');
      return;
    }
    const { primaryClassId, useAtomicBootstrap } = routing;
    try {
      // Wizard's `unmet_wizard_spellbook_conditions` requires a non-empty
      // Known set AND a non-empty Prepared set simultaneously — no sequence
      // of single-mode `add_spell_selection` calls can ever satisfy that
      // from zero (each call is independently gated on reaching `Computed`
      // before persisting, and neither mode alone gets there), so only the
      // genuine bootstrap — this character's first-ever Wizard spell —
      // needs the atomic record-and-prepare command. Once that first spell
      // exists, both sets are already non-empty, so a plain
      // `add_spell_selection` (Known) is enough to keep reaching `Computed`
      // for every spell after (risks-and-open-questions.md item 9a) — the
      // gate only checks the sets are non-empty overall, not that this
      // specific spell is in both, and the existing SpellsTab doesn't model
      // Known-vs-Prepared posture for any class either, so this isn't a
      // visible behavior change from always taking the atomic path.
      const outcome = useAtomicBootstrap
        ? await recordAndPrepareSpellSelection({
            characterId: props.row.characterId,
            spellId: entry.key,
            sourceClassId: primaryClassId,
            wayIn: spellWayIn ?? 'add',
            savedAt: new Date().toISOString(),
          })
        : await addSpellSelection({
            characterId: props.row.characterId,
            spellId: entry.key,
            sourceClassId: primaryClassId,
            // "Known" is the closest default to "the character now has
            // access to this spell" without picking a prepared-caster's
            // daily list — out of scope for a search-and-select picker.
            acquisitionMode: 'Known',
            wayIn: spellWayIn ?? 'add',
            savedAt: new Date().toISOString(),
          });
      // Mirrors exactly what the mutation itself appended — never
      // fabricated. The bootstrap path appends both a Known and a Prepared
      // entry for the same spell in one call; every other path appends one.
      const newSpells: SpellSelectionDto[] = useAtomicBootstrap
        ? [
            { spellId: entry.key, sourceClassId: primaryClassId, acquisitionMode: 'Known' },
            { spellId: entry.key, sourceClassId: primaryClassId, acquisitionMode: 'Prepared' },
          ]
        : [{ spellId: entry.key, sourceClassId: primaryClassId, acquisitionMode: 'Known' }];
      const refresh = toCharacterMutationRefresh(outcome, props.detail?.selectedFeats ?? [], [
        ...existingSpells,
        ...newSpells,
      ]);
      if (refresh.kind === 'blocked') {
        setMutationError(refresh.message);
        return;
      }
      // Under the override the backend may save the spell under its own source, which `newSpells`
      // above cannot know, so the saved character is read back.
      props.onDetailRefreshed(
        customOverrides(custom).spellsOutsideClassList ? await loadSavedCharacterDetail({ characterId: props.row.characterId }) : refresh.detail
      );
      // A spell add changes the caster's own `class_spell.*` records.
      await refreshEngineRecords();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  function handleAddFeat(entry: ItemPickerEntry) {
    setMutationError(null);
    // A chooser feat is meaningless without its target -- Weapon Focus with
    // no weapon grounds nothing -- so route to the second picker step
    // instead of silently saving a feat that computes nothing.
    if (entry.chooserTargetKind) {
      setPendingFeatTarget({
        featKey: entry.key,
        featName: entry.name,
        targetKind: entry.chooserTargetKind,
      });
      setItemPickerOpen('featTarget');
      return;
    }
    void commitFeatSelection(entry.key, null, null);
  }

  /** Second step: the target was picked, so save feat + target together. */
  function handleFeatTargetPicked(entry: ItemPickerEntry) {
    const pending = pendingFeatTarget;
    if (!pending) {
      return;
    }
    setPendingFeatTarget(null);
    if (pending.levelUp) {
      void completeLevelUpFeatPick(pending.levelUp, pending.featKey, entry.key);
      return;
    }
    void commitFeatSelection(pending.featKey, entry.key, pending.targetKind);
  }

  /**
   * v0.8 G-3: the engine's eligibility verdicts for this character, or
   * `null` when they cannot be fetched — in which case no delta is shown,
   * rather than one guessed from a partial answer.
   */
  async function featVerdictsForCharacter(): Promise<FeatCatalogEntryDto[] | null> {
    try {
      const response = await listFeatsForCharacter(props.row.characterId, { nameContains: null, category: null });
      return response.entries;
    } catch {
      return null;
    }
  }

  /** Diffs two engine answers and shows the result as the status line. Decides nothing itself. */
  function announceEligibilityDelta(before: FeatCatalogEntryDto[] | null, after: FeatCatalogEntryDto[] | null, featId: string) {
    if (!before || !after) {
      return;
    }
    const line = describeEligibilityDelta(eligibilityDelta(before, after, featId));
    if (line) {
      setStatusMessage(line);
    }
  }

  async function commitFeatSelection(
    featId: string,
    target: string | null,
    targetKind: string | null
  ) {
    setMutationError(null);
    try {
      // G-3: the engine's verdicts BEFORE this feat lands, to diff against after.
      const verdictsBefore = await featVerdictsForCharacter();
      const outcome = await addFeatSelection({
        characterId: props.row.characterId,
        featId,
        target,
        savedAt: new Date().toISOString(),
      });
      // The feat was just appended to chosen.selected_feats by this exact
      // mutation, so appending it here mirrors the real backend change —
      // not fabricated, the same append `add_feat_selection` itself made.
      const refresh = toCharacterMutationRefresh(
        outcome,
        [...(props.detail?.selectedFeats ?? []), featId],
        props.detail?.spellsSelected ?? [],
        // Mirrors exactly what the backend just recorded: the target is
        // appended to this feat's existing entry, or a new entry is added.
        // Nothing is invented -- a null target adds no target.
        mergeChosenFeatTarget(
          props.detail?.chosenFeatTargets ?? [],
          featId,
          target,
          targetKind
        )
      );
      if (refresh.kind === 'blocked') {
        setMutationError(refresh.message);
        return;
      }
      props.onDetailRefreshed(refresh.detail);
      // A feat can change a weapon's damage (Weapon Specialization)
      // and gate class-feature records.
      await refreshEngineRecords();
      announceEligibilityDelta(verdictsBefore, await featVerdictsForCharacter(), featId);
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * The shared tail of the removals, the Market's buys, a modifier attach,
   * an override toggle and the gear screen's writes: re-read the character
   * straight off disk and publish that.
   *
   * Deliberately NOT a detail rebuilt from a mutation's outcome, which lacks
   * the sets, container loads and campaigns the load carries. A
   * removal's consequences are not local — dropping a weapon changes the
   * Weapons table, the encumbrance totals and the AC-by-source rows, and
   * removing a feat can move max HP, weapon damage and class-feature
   * records at once. Re-reading is the only way to be sure the sheet shows
   * what was actually persisted rather than a hand-maintained guess at it,
   * and it is the same read a reload of the app would do — which is exactly
   * the property a removal has to survive.
   */
  async function republishFromDisk() {
    await publishOneRead(
      () => loadSavedCharacterDetail({ characterId: props.row.characterId }),
      props.onDetailRefreshed,
      (loaded) => setEngineRecords(toEngineRecords(loaded)),
    );
  }

  /**
   * Removes one held copy of a feat.
   *
   * A refusal — the character does not hold the feat, or another held feat
   * still depends on it (`feat_removal_dependency_refusal` in
   * `character_hub.rs`, which reuses `rules_core::feat_prereqs` rather than
   * restating any rule) — arrives as a thrown error carrying the backend's
   * own reason, and is shown verbatim. A `Blocked` outcome means the
   * removal computed to an invalid build, so nothing was written; that
   * message is the engine's own diagnostics.
   */
  async function handleRemoveFeat(featId: string, target: string | null) {
    setMutationError(null);
    try {
      const verdictsBefore = await featVerdictsForCharacter();
      const outcome = await removeFeatSelection({
        characterId: props.row.characterId,
        featId,
        target,
        savedAt: new Date().toISOString(),
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await republishFromDisk();
      // G-3 inverse: a removal can make other held-able feats ineligible.
      announceEligibilityDelta(verdictsBefore, await featVerdictsForCharacter(), featId);
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * SD-36 Epic E desktop-P2-01: adds a character trait/drawback. `traitId` is one of
   * `loadCharacterTraits()`'s own ids; `skillChoice` is required only for an open-choice trait
   * (one whose picker option carries a `choiceSetId`) and ignored otherwise.
   */
  async function handleAddTrait(traitId: string, skillChoice: string | null) {
    setMutationError(null);
    try {
      const outcome = await addTraitSelection({
        characterId: props.row.characterId,
        traitId,
        skillChoice,
        savedAt: new Date().toISOString(),
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await republishFromDisk();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * SD-43 E3.3: an Abilities sub-tab's Add. A pick with a choice (a trait's skill) goes through
   * {@link handleAddTrait}, which records the choice; any other goes through the engine's generic
   * `add_ability_selection`, which refuses with the budget's or the prerequisites' reason.
   */
  async function handleAddAbility(optionId: string, choice: string | null, subtab: AbilitySubTabId = 'traits') {
    if (choice !== null) {
      await handleAddTrait(optionId, choice);
      return;
    }
    setMutationError(null);
    try {
      const outcome = await addAbilitySelection({ characterId: props.row.characterId, subtab, optionId, savedAt: new Date().toISOString() });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await republishFromDisk();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /** The inverse of {@link handleAddAbility} -- removes a held pick (a trait with its skill choice). */
  async function handleRemoveAbility(optionId: string, subtab: AbilitySubTabId = 'traits') {
    setMutationError(null);
    try {
      const outcome = await removeAbilitySelection({
        characterId: props.row.characterId,
        subtab,
        optionId,
        savedAt: new Date().toISOString(),
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await republishFromDisk();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * The gear screen's writes (a move, Drop, Discard, a set change): runs one with its `savedAt`,
   * re-reads the sheet (unless `reload` is false: the one-time move reloads once, after its last write),
   * and resolves to the refusal, word for word, or null when it saved.
   */
  async function handleGearChange(write: (savedAt: string) => Promise<unknown>, reload = true): Promise<string | null> {
    try {
      const outcome = (await write(new Date().toISOString())) as CreateCharacterOutcome | { kind?: undefined };
      if (outcome.kind === 'Blocked') {
        return blockedMessageFromDiagnostics(outcome.diagnostics);
      }
      if (reload) {
        await handleGearRefresh();
      }
      return null;
    } catch (cause: unknown) {
      return cause instanceof Error ? cause.message : String(cause);
    }
  }

  /** The sheet's reload after gear writes. */
  async function handleGearRefresh(): Promise<void> {
    await republishFromDisk();
    // The Custom tab and dialog read a custom record's `worn`; a stale one would save it back.
    setCustom(await loadCharacterCustom(props.row.characterId));
  }

  /** The gear screen's Sell: pieces of a stack at the pricing above, or the negotiated total (`decisions.md §26–§28`). */
  async function handleGearSell(held: PlacedEquipmentCopyDto, quantity?: number, negotiatedGp?: number): Promise<string | null> {
    try {
      const outcome = await removeEquipmentSelection({
        characterId: props.row.characterId,
        itemId: held.itemId,
        savedAt: new Date().toISOString(),
        // Q-9.1: the window's own total pays even in a Cashless session (Cashless would ignore it).
        priceMode: negotiatedGp === undefined ? priceMode : 'standard',
        bonus: held.bonus,
        fromState: held.activeState,
        copy: held.copies[0],
        ...(quantity === undefined ? {} : { quantity }),
        ...(negotiatedGp === undefined ? {} : { negotiatedPriceCopper: gpToCopper(negotiatedGp) }),
      });
      if (outcome.kind === 'Blocked') {
        return blockedMessageFromDiagnostics(outcome.diagnostics);
      }
      await republishFromDisk();
      setMoney(await loadCharacterMoney(props.row.characterId));
      return null;
    } catch (cause: unknown) {
      return cause instanceof Error ? cause.message : String(cause);
    }
  }

  /** Forgets a spell for its own source class, in every acquisition mode. */
  async function handleRemoveSpell(spellId: string, sourceClassId: string) {
    setMutationError(null);
    try {
      const outcome = await removeSpellSelection({
        characterId: props.row.characterId,
        spellId,
        sourceClassId,
        savedAt: new Date().toISOString(),
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await republishFromDisk();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /**
   * Drops one carried copy of an item, with its equipmods, and sells it back under the current
   * price mode (50% by default, 100% in character-build mode, nothing when cashless). The balance
   * is reloaded afterwards because a sale can change it. `bonus` names the copy when there are
   * several. Resolves to the new balance, or null when nothing was sold and `mutationError` says why.
   */
  async function handleRemoveEquipment(itemId: string, bonus?: number, fromState?: ActiveStateDto, deal?: MarketDeal, copy?: CopyKeyDto): Promise<CharacterMoneyDto | null> {
    setMutationError(null);
    try {
      const outcome = await removeEquipmentSelection({
        characterId: props.row.characterId,
        itemId,
        savedAt: new Date().toISOString(),
        priceMode,
        ...(bonus === undefined ? {} : { bonus }),
        ...(fromState === undefined ? {} : { fromState }),
        ...(copy === undefined ? {} : { copy }),
        ...(deal === undefined ? {} : { quantity: deal.quantity }),
        ...(deal?.negotiatedGp === undefined ? {} : { negotiatedPriceCopper: gpToCopper(deal.negotiatedGp) }),
      });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return null;
      }
      await republishFromDisk();
      // Selling an item back can return money (50% or 100% by price mode), so show the new balance.
      const balance = await loadCharacterMoney(props.row.characterId);
      setMoney(balance);
      return balance;
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
      return null;
    }
  }

  /** The Weapons tab's Drop: that copy to Not Carried in the active set, kept, no money (`decisions.md §27`). */
  async function handleDropWeapon(drop: NonNullable<WeaponRow['drop']>) {
    setMutationError(null);
    try {
      const outcome = await setEquipmentActiveState({ characterId: props.row.characterId, ...drop, savedAt: new Date().toISOString() });
      if (outcome.kind === 'Blocked') {
        setMutationError(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await republishFromDisk();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  /** A Market buy, and what to tell the player about it. */
  async function handleMarketBuy(row: MarketRow, bonus: number, deal?: MarketDeal): Promise<string | null> {
    const before = money.totalCopper;
    const bought = await handleAddEquipment(row.key, bonus, deal);
    if (!bought) {
      return null;
    }
    const one = bonus > 0 ? (row.variants.find((variant) => variant.bonus === bonus)?.name ?? row.name) : row.name;
    const name = deal && deal.quantity > 1 ? `${deal.quantity} × ${one}` : one;
    const paid = marketMoneyMoved(before, bought.money.totalCopper);
    const where = marketPlacementWords(bought.activeState, bought.carriedReason);
    return paid > 0 ? `Bought ${name} for ${formatMarketPrice(paid, MARKET_CURRENCY)} (${where}).` : `Added ${name}; no money moved (${where}).`;
  }

  /** A Market sale, and what to tell the player about it. */
  async function handleMarketSell(copy: MarketHeldCopy, deal?: MarketDeal): Promise<string | null> {
    const before = money.totalCopper;
    const after = await handleRemoveEquipment(copy.itemId, copy.bonus, copy.activeState, deal, copy.copies?.[0]);
    if (!after) {
      return null;
    }
    const name = deal && deal.quantity > 1 ? `${deal.quantity} × ${copy.name}` : copy.name;
    const returned = marketMoneyMoved(before, after.totalCopper);
    return returned > 0 ? `Sold ${name} for ${formatMarketPrice(returned, MARKET_CURRENCY)}.` : `Removed ${name}; no money moved.`;
  }

  /** The Market's Buy Custom (`decisions.md §24`): the rules price it, or the negotiated total; copies land Carried. */
  async function handleMarketBuyCustom(build: CustomEquipmentBuild, quantity: number, negotiatedGp?: number): Promise<MarketOutcome> {
    const before = money.totalCopper;
    try {
      const outcome = await purchaseCustomEquipment({
        characterId: props.row.characterId,
        ...build,
        quantity,
        ...(negotiatedGp === undefined ? {} : { negotiatedPriceCopper: gpToCopper(negotiatedGp) }),
        savedAt: new Date().toISOString(),
        priceMode,
      });
      if (outcome.kind === 'Blocked') {
        return { error: blockedMessageFromDiagnostics(outcome.diagnostics) };
      }
      setMoney(outcome.money);
      await republishFromDisk();
      const name = `${quantity > 1 ? `${quantity} × ` : ''}${build.name ?? 'custom item'}`;
      const paid = marketMoneyMoved(before, outcome.money.totalCopper);
      return { line: paid > 0 ? `Bought ${name} for ${formatMarketPrice(paid, MARKET_CURRENCY)} (carried).` : `Added ${name}; no money moved (carried).` };
    } catch (cause: unknown) {
      return { error: cause instanceof Error ? cause.message : String(cause) };
    }
  }

  /** The Market's Create (`decisions.md §25`): a custom record with no corpus base, Carried; a price above 0 is paid. */
  async function handleMarketCreate(fields: CreateItemFields): Promise<MarketOutcome> {
    const before = money.totalCopper;
    try {
      const outcome = await createCustomItem({ characterId: props.row.characterId, ...fields, savedAt: new Date().toISOString(), priceMode });
      if (outcome.kind === 'Blocked') {
        return { error: blockedMessageFromDiagnostics(outcome.diagnostics) };
      }
      setMoney(outcome.money);
      setCustom(outcome.custom);
      await republishFromDisk();
      const paid = marketMoneyMoved(before, outcome.money.totalCopper);
      return { line: paid > 0 ? `Created ${fields.name} for ${formatMarketPrice(paid, MARKET_CURRENCY)} (carried).` : `Created ${fields.name} (carried).` };
    } catch (cause: unknown) {
      return { error: cause instanceof Error ? cause.message : String(cause) };
    }
  }

  /**
   * SD-25 Criterion 3.5 register A3: the real UI affordance wired to one of
   * `append_to_character` / `recompute_character` / `re_save_character`
   * (matching SD-24 Criterion 7.4's Add-Weapon/Add-Armor/Add-Spell
   * precedent — a menu action that calls a real boundary wrapper's
   * `invoke()`, not refactored-but-unused plumbing). Routes through the
   * panel's active adapter via `buildRecomputeCharacterRequest`/
   * `resolveRuleSystemId` rather than hardcoding `"pf1"` — the seam
   * criterion 3.5's own RED/GREEN targets. `recompute_character` never
   * mutates the on-disk character, so this is safe to call as often as the
   * operator likes; it simply pulls fresh derived stats straight from the
   * real compute engine instead of whatever `snapshot` was loaded with.
   */
  async function handleRecompute() {
    setMutationError(null);
    setStatusMessage(null);
    setRecomputing(true);
    try {
      const request = buildRecomputeCharacterRequest(props.row.characterId, props.ruleSet);
      const response = await recomputeCharacter(request);
      if (!response.success || !response.character) {
        setMutationError(response.error ?? 'Recompute did not return a usable result.');
        return;
      }
      setRecomputed(response.character);
      // `recompute_character` returns AC and the melee attack bonus but no
      // explanation records, and since SD-27 (`decisions.md §28`) touch AC, CMB
      // and CMD are read off explanations. Without this, Recompute would move
      // the AC tile while the Touch tile beside it kept the pre-recompute
      // number — reintroducing, on one panel, exactly the self-contradiction
      // this cycle removed.
      await refreshEngineRecords();
      setStatusMessage('Recomputed derived stats from the current on-disk build.');
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setRecomputing(false);
    }
  }

  /** Top-menu "Clone": duplicates the currently open character under a new id, mirroring `LoadCharacterScreen.tsx`'s own `handleClone`. */
  async function handleClone() {
    setMutationError(null);
    setStatusMessage(null);
    setCloning(true);
    try {
      const outcome = await cloneCharacter({
        characterId: props.row.characterId,
        newCharacterId: crypto.randomUUID(),
        newDisplayLabel: `${props.row.displayLabel} (Copy)`,
        savedAt: new Date().toISOString(),
      });
      if (outcome.kind === 'Saved') {
        setStatusMessage(`Cloned as "${outcome.summary.displayLabel}".`);
        props.onCloned();
      } else {
        setMutationError('Clone failed: the copy no longer computes cleanly, so nothing was saved.');
      }
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : 'Could not clone the character.');
    } finally {
      setCloning(false);
    }
  }

  function updateBio(patch: Partial<BioFields>) {
    setBio((prev) => ({ ...prev, ...patch }));
  }

  /**
   * Persists the current bio field set via `update_character_bio` on field
   * blur (not per keystroke — bio has 8 free-text/select fields and firing
   * a Tauri round trip on every character typed would be wasteful). Pure
   * passthrough persistence with no rules-engine involvement, so a failure
   * here is a real I/O problem, not a Blocked/diagnostics outcome — surfaced
   * through the same `mutationError` banner as every other mutation.
   */
  async function handleBioBlur() {
    try {
      await updateCharacterBio(props.row.characterId, bio);
      // The one bio field the rules read: a Cleric's deity decides a favored weapon's attack row.
      if (bio.deity !== sheetDeity.current) {
        sheetDeity.current = bio.deity;
        await publishOneRead(
          () => loadSavedCharacterDetail({ characterId: props.row.characterId }),
          props.onDetailRefreshed,
          (loaded) => void refreshEngineRecords(loaded),
        );
      }
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : 'Could not save the bio fields.');
    }
  }

  /** SD-40 E2.27: stores the Languages field with the bio, then re-reads the sheet so `languages.known` shows it. */
  async function handleLanguagesCommit(languages: string[]) {
    const next = { ...bio, languages };
    setBio(next);
    try {
      await updateCharacterBio(props.row.characterId, next);
      await publishOneRead(
        () => loadSavedCharacterDetail({ characterId: props.row.characterId }),
        props.onDetailRefreshed,
        (loaded) => void refreshEngineRecords(loaded),
      );
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : 'Could not save the languages.');
    }
  }

  /**
   * Applies a gp-denominated add/spend to the persisted money balance via
   * `adjust_character_money`. `gpAmount` is positive to add funds, negative
   * to spend — converted to the wire's canonical copper delta via
   * `gpToCopper`. A spend that would drive the balance negative comes back
   * as a real error from the backend, surfaced here rather than assumed to
   * always succeed (there is no Blocked/diagnostics concept for this pure
   * passthrough command — just success or a real error, same as bio).
   */
  async function handleAdjustMoney(gpAmount: number) {
    setMoneyError(null);
    setMoneyBusy(true);
    try {
      const updated = await adjustCharacterMoney(props.row.characterId, gpToCopper(gpAmount));
      setMoney(updated);
    } catch (cause: unknown) {
      setMoneyError(cause instanceof Error ? cause.message : 'Could not update the money balance.');
    } finally {
      setMoneyBusy(false);
    }
  }

  /**
   * Re-reads the engine's computed records (class-feature explanations and
   * the per-weapon damage breakdown) after a mutation.
   *
   * The mutation commands return a `CreateCharacterResponse`, which carries
   * neither — only `load_saved_character` does. Carrying the pre-mutation
   * records forward instead would be worse than re-reading: a level-up
   * moves nearly every class-feature magnitude, so the sheet would show
   * last level's numbers as if they were current.
   *
   * A failure leaves whatever is already on screen rather than blanking
   * the section — the browser preview (no Tauri runtime) takes this path
   * on mount and keeps its seeded sample records.
   */
  async function refreshEngineRecords(read?: LoadSavedCharacterResponse) {
    try {
      const loaded = read ?? (await loadSavedCharacterDetail({ characterId: props.row.characterId }));
      setEngineRecords(toEngineRecords(loaded));
    } catch {
      // Intentionally keeps the current records.
    }
  }

  /**
   * Persists the dialog's full draft allocation via `set_skill_allocations`
   * (a wholesale replace, not a delta — see `setSkillAllocations`'s doc
   * comment). On `Blocked` the on-disk character (and this panel's
   * `skillAllocation` state) is left exactly as it was. A rank is never the
   * reason: the engine reads each skill at its own rank, and one with no rank
   * untrained. A build the engine refuses for something else comes back blocked
   * with its real diagnostics.
   */
  /**
   * Saves the Custom dialog. An ability grant changes the saved ability score (a new revision), so
   * the character is reloaded afterwards and every number on the sheet follows the engine.
   */
  async function handleCustomSave(next: CharacterCustom) {
    setCustomSaving(true);
    setCustomSaveError(null);
    try {
      const saved = await saveCharacterCustom(props.row.characterId, next, new Date().toISOString());
      setCustom(saved);
      setCustomDialogOpen(false);
      try {
        props.onDetailRefreshed(await loadSavedCharacterDetail({ characterId: props.row.characterId }));
        await refreshEngineRecords();
      } catch (cause: unknown) {
        setMutationError(`Custom was saved, but the sheet could not be refreshed: ${cause instanceof Error ? cause.message : String(cause)}`);
      }
    } catch (cause: unknown) {
      setCustomSaveError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setCustomSaving(false);
    }
  }

  /** One Overrides checkbox: saved at once, and every number follows, as a dialog save does. */
  async function handleOverrideChange(key: keyof CustomOverrides, on: boolean) {
    setCustomError(null);
    try {
      setCustom(await saveCharacterCustom(props.row.characterId, withOverride(custom, key, on), new Date().toISOString()));
      // The detail carries `ignoreContainerCapacity` and the loads it changes, not only the engine records.
      await republishFromDisk();
    } catch (cause: unknown) {
      setCustomError(`The override was not saved: ${cause instanceof Error ? cause.message : String(cause)}`);
    }
  }

  async function handleHpMethodChange(hpMethod: HpMethod | undefined) {
    setCustomError(null);
    try {
      setCustom(await saveCharacterCustom(props.row.characterId, { ...custom, hpMethod }, new Date().toISOString()));
    } catch (cause: unknown) {
      setCustomError(`The hit point method was not saved: ${cause instanceof Error ? cause.message : String(cause)}`);
    }
  }

  async function handleSkillAllocationAccept(draft: Record<string, number>) {
    setMutationError(null);
    try {
      const outcome = await setSkillAllocations({
        characterId: props.row.characterId,
        skillAllocations: persistedFromAllocation(draft),
        savedAt: new Date().toISOString(),
      });
      const refresh = toCharacterMutationRefresh(
        outcome,
        props.detail?.selectedFeats ?? [],
        props.detail?.spellsSelected ?? []
      );
      if (refresh.kind === 'blocked') {
        setMutationError(refresh.message);
        return;
      }
      setSkillAllocation(draft);
      props.onDetailRefreshed(refresh.detail);
      await refreshEngineRecords();
    } catch (cause: unknown) {
      setMutationError(cause instanceof Error ? cause.message : String(cause));
    }
  }

  const snapshot = props.detail?.snapshot ?? null;
  const abilities = snapshot?.abilityModifiers ?? ZERO_ABILITIES;
  // `recomputed` (set by the "Recompute" menu action) takes precedence over
  // the originally loaded `snapshot` when present — it is always at least
  // as fresh, since it comes from the same real compute engine reading
  // whatever is currently on disk. Ability modifiers/skills aren't part of
  // `recompute_character`'s response surface, so those keep reading from
  // `snapshot` regardless.
  const ac = recomputed?.baselineArmorClass ?? snapshot?.baselineArmorClass ?? 10;
  const saves = recomputed?.totalSaves ?? snapshot?.totalSaves ?? { fortitude: 0, reflex: 0, will: 0 };
  // SD-27 `decisions.md §28` defect 1: touch AC comes from the engine
  // (`defense.touch_armor_class`), which derives it by removing the
  // contributors a touch attack ignores from the very Armor Class shown beside
  // it. It used to be `10 + dexMod` right here — size-blind, and free to
  // contradict `ac` on the same panel.
  const touch = engineValue(engineRecords.explanations, 'defense.touch_armor_class');
  // SD-27 `decisions.md §28`, flat-footed defect: this was the last defense
  // cell still computed here, and the one that was also *wrong*. It read
  // `ac - Math.max(0, dexMod)` — the Dexterity half of PF1's rule and nothing
  // else — so every character holding a dodge-typed bonus displayed a
  // flat-footed AC too high by that bonus. Measured on screen: a Tiefling took
  // Dodge and went AC 19 → 20, touch 13 → 14 (both correct) and flat-footed
  // 16 → 17, which PF1 forbids: "any situation that denies you your Dexterity
  // bonus to Armor Class also denies you dodge bonuses."
  //
  // It is `defense.flat_footed_armor_class` now — derived by both compute
  // paths from the very Armor Class shown beside it, with the real inventory
  // of dodge-typed terms subtracted. See `pilot_compute::flat_footed_armor_class`.
  const flatFooted = engineValue(engineRecords.explanations, 'defense.flat_footed_armor_class');

  const heldClasses = parseHeldClasses(props.row.classSummary);
  const classLabel = formatHeldClasses(props.row.classSummary); // e.g. "Fighter 3 / Wizard 1"
  const level = totalCharacterLevel(props.row.classSummary);
  const casterLevelSummary = summarizeCasterLevel(heldClasses, classFacts);
  const classSkills = classSkillLookup(heldClasses, classFacts);
  const isHuman = props.row.raceLabel.toLowerCase() === 'human';
  const budgetIntelligence = savedIntelligenceModifier(abilities.intelligence, engineRecords.explanations);
  const skillPointsFor = (benefit: LevelEntry) => totalSkillPoints(benefit.skillPointsBase, budgetIntelligence, isHuman);

  // Every character level already taken (numbered by character level), then the
  // next level available for each held class.
  const currentBenefits = buildLevelEntries(heldClasses);
  const nextBenefits = buildNextEntries(heldClasses);

  // A race this build carries no profile for reports `Unknown` for both,
  // rather than the old `?? 'Medium'` / `?? 'Normal'` defaults — the panel
  // captions these as calculated from race, so a guess reads as a rules
  // fact. See `deriveRaceTraits`.
  const { size, vision: standardVision } = deriveRaceTraits(props.detail?.summary.raceId, raceRoster);
  // SD-27: `deriveRaceTraits` reads the race *roster*, which describes the
  // unmodified race and knows nothing about a chosen alternate racial trait. A
  // Dwarf who took ARG's Minesight has 90 ft darkvision, and this cell used to
  // keep saying 60 while the engine's own record said 90 — the sheet
  // contradicting itself on the same page. The engine's record wins where it
  // has one, exactly as touch AC / CMB / CMD already do; `??` falls through to
  // the roster for every character who replaced no vision trait.
  const alternateVisionFt = engineValue(
    engineRecords.explanations,
    'race.dwarf.alternate_trait.minesight.senses'
  );
  // The engine's senses rows (every sense held, from the race, a worn item or a class) come next.
  const vision = visionCell(alternateVisionFt, readSenses(engineRecords.explanations), standardVision);
  const baseAttackBonus = recomputed?.baseAttackBonus ?? snapshot?.baseAttackBonus ?? 0;
  const meleeAttackBonus = recomputed?.baselineMeleeAttackBonus ?? snapshot?.baselineMeleeAttackBonus ?? 0;
  // v0.8 F-10: the same routing `handleAddSpell` / `loadSpellPickerEntries`
  // use, so the tab withholds "Add Spell" for exactly the class a pick
  // would be attributed to.
  const spellRoutedClassId = resolveSpellRouting(heldClasses, props.detail?.spellsSelected ?? [], WIZARD_CLASS_ID)?.primaryClassId ?? null;
  const spellRoutedClass = (() => {
    const held = heldClasses.find((candidate) => candidate.classId === spellRoutedClassId);
    return held ? { classId: held.classId, classLabel: held.classLabel } : null;
  })();
  // E8.6: the engine's `hit_points.max` and `speed.land` rows, computed in Rust from the saved rolls,
  // the GM's grants and worn items; the printed sheet carries the same two values.
  const hp = sheetHitPoints(engineRecords.explanations);
  // The open stat block and its collapsed line read these, and only these.
  const stats: StatSources = { hp, initiative: initiativeRow(engineRecords.explanations), ac, encumbrance: props.detail?.corpusDerived?.encumbrance };
  // SD-27 `decisions.md §28` defect 1: CMB/CMD are engine values now
  // (`pilot_compute::combat_maneuver_bonus` / `combat_maneuver_defense`, called
  // by both compute paths). They were `baseAttackBonus + abilities.strength`
  // and `10 + baseAttackBonus + abilities.strength + dexMod` here, with no
  // special size modifier, so every Small character read a point high on both.
  const cmb = engineValue(engineRecords.explanations, 'combat.combat_maneuver_bonus');
  const cmd = engineValue(engineRecords.explanations, 'defense.combat_maneuver_defense');
  // SD-42 E4.20: the engine's ranged attack row (E4.17 (d)), beside Melee.
  const rangedAttackBonus = engineValue(engineRecords.explanations, 'combat.baseline_ranged_attack_bonus');
  const meleeFurther = furtherAttacks(engineRecords.explanations, 'melee');
  const rangedFurther = furtherAttacks(engineRecords.explanations, 'ranged');

  /**
   * This character's racial traits, resolved by `RaceCorpus::resolve` and
   * rendered by `race_trait_picker::render_trait_description` against the feats
   * it actually holds. Nothing on this screen decides which traits apply or
   * what any of them says.
   */
  const racialTraits = buildRacialTraitsSurface(engineRecords.resolvedRacialTraits);
  /** The chosen swaps, for the left rail's digest. */
  const alternateTraitCards = racialTraits.rows.filter((row) => row.role === 'alternate');
  /**
   * Chosen keys with no resolved row — a resolution that has not arrived yet,
   * or one the engine could not produce. Named rather than dropped: a player's
   * own selection disappearing from the sheet is worse than showing it bare.
   */
  const unresolvedAlternateTraitKeys = (props.detail?.selectedAlternateTraitKeys ?? []).filter(
    (traitKey) => !alternateTraitCards.some((row) => row.key === traitKey)
  );

  // Weapon proficiency is the union across all held classes (PF1), each class answered by the engine.
  const weaponProficiency = summarizeWeaponProficiency(heldClasses, classFacts);

  /** Top-menu "Export" (v0.8 F-8): same real `export_character` flow as the Load screen, from the open sheet. */
  async function handleExport() {
    setMutationError(null);
    setStatusMessage(null);
    setExporting(true);
    try {
      const outcome = await runCharacterExport(
        { characterId: props.row.characterId, displayLabel: props.row.displayLabel },
        DESKTOP_EXPORT_DEPS,
      );
      if (outcome.kind === 'Exported') {
        setStatusMessage(outcome.message);
      } else if (outcome.kind === 'Failed') {
        setMutationError(outcome.message);
      }
    } finally {
      setExporting(false);
    }
  }

  // SD-25 Criterion 3.5 register A4: `Open`/`Save`/`Clone` were bare
  // `() => {}` no-op handlers — a no-stub-doctrine violation on a
  // user-facing affordance. `Open` and `Clone` are wired to real behavior
  // below. `Save` is replaced with `Recompute`: every mutation this sheet
  // can trigger (level-up, add-equipment, add-spell, clone) already
  // persists immediately on selection — there is no session-local "unsaved
  // edit" state for an explicit Save to commit (the Bio fields are the one
  // exception, and they have no persisted schema slot to save into yet; see
  // `DetailsPanel`'s own doc comment). Labeling a real action "Save" when it
  // does not persist anything would itself be dishonest UI, so this cycle
  // wires the menu to the real capability that IS available from the panel
  // today — `recompute_character` (register A3) — rather than fabricating a
  // Save that has nothing new to write.
  const menuItems: ReadonlyArray<{ label: string; onSelect: () => void; dividerBefore?: boolean }> = [
    { label: 'Open', onSelect: props.onOpen },
    { label: recomputing ? 'Recomputing…' : 'Recompute', onSelect: () => void handleRecompute() },
    { label: cloning ? 'Cloning…' : 'Clone', onSelect: () => void handleClone() },
    { label: exporting ? 'Exporting…' : 'Export', onSelect: () => void handleExport() },
    { label: 'Custom…', onSelect: () => setCustomDialogOpen(true) },
    { label: 'House Rules…', onSelect: () => setHouseRulesOpen(true) },
    { label: 'Print', onSelect: handlePrint },
  ];

  // One generic `ItemPickerModal` backs the "Add …" and modifier affordances — see
  // `buildItemPickerConfig`'s doc comment for the dispatch shape (title /
  // corpus query / mutate-handler per `itemPickerOpen` kind). When a
  // feat-gaining level-up is waiting on a pick (`pendingFeatLevelUp`), the
  // same 'feat' picker instance routes to `handleLevelUpFeatPick` instead of
  // the plain `handleAddFeat` — same catalog and UI, different mutation.
  const itemPickerConfig = buildItemPickerConfig(itemPickerOpen, {
    loadEquipment: (category) =>
      listEquipment({ nameContains: null, category }).then((response) =>
        mapEquipmentCatalogEntries(response.entries, response.typesError)
      ),
    loadSpells: loadSpellPickerEntries,
    // SD-27: the Add Feat picker reads the catalog *for this character*, so
    // every row carries its real prerequisite verdict. All 690 records are
    // still returned: the picker's "Hide feats I don't qualify for" box leaves
    // the unavailable ones out, and unticked they render greyed with the
    // reason, never offered-then-refused.
    loadFeats: () =>
      listFeatsForCharacter(props.row.characterId, { nameContains: null, category: null }).then((response) =>
        mapFeatCatalogEntries(response.entries, customOverrides(custom).featsWithoutPrerequisites)
      ),
    loadFeatTargets: () => {
      const kind = pendingFeatTarget?.targetKind ?? null;
      if (kind === 'Weapon' && pendingFeatTarget) {
        // The feat's own list: Slashing Grace's reads the character's Exotic Weapon Proficiency picks.
        return listWeaponTargetsForFeat(pendingFeatTarget.featKey, exoticWeaponPicks(props.detail?.chosenFeatTargets ?? [])).then(weaponTargetOptions);
      }
      if (kind === 'Skill') {
        return Promise.resolve(skillTargetOptions());
      }
      if (kind === 'SpellSchool') {
        return Promise.resolve(spellSchoolTargetOptions());
      }
      if (kind === 'Power') {
        return listSpells({ nameContains: null, school: null }).then((response) => powerTargetOptions(response.entries));
      }
      return Promise.resolve([]);
    },
    onSelectSpell: handleAddSpell,
    onSelectFeat: pendingFeatLevelUp ? (entry) => void handleLevelUpFeatPick(entry) : handleAddFeat,
    onSelectFeatTarget: handleFeatTargetPicked,
    onSelectModifier: (entry) => void handleModifierPicked(entry),
  });
  const itemPickerTitle = pendingFeatTarget
    ? featTargetPickerTitle(pendingFeatTarget.featName, pendingFeatTarget.targetKind)
    : pendingFeatLevelUp
    ? `Pick a feat — level ${pendingFeatLevelUp.newClassLevel}`
    : pendingModifierAttachment
      ? `Attach modifier — ${pendingModifierAttachment.title}`
      : itemPickerOpen === 'spell' && spellWayIn !== null
        ? spellWayIn === 'add' ? 'Add to spellbook' : 'Copy from a spellbook'
        : itemPickerConfig?.title ?? '';

  /** The content of one sheet tab; used by the on-screen tab panel and by every printed tab section. */
  /** One registered sheet box (`SHEET_LAYOUT`). Moving a box is an edit to its entry there. */
  function renderSheetBox(id: SheetBoxId, boxStyle: CSSProperties): ReactNode {
    switch (id) {
      case 'portrait':
        return (
          <div style={boxStyle}>
            <PortraitUpload characterId={props.row.characterId} />
          </div>
        );
      case 'levelXp':
        return (
          <div style={boxStyle}>
            {/* Level / XP */}
            <div style={{ ...panel, display: 'flex', gap: '0.5rem', padding: '0.4rem' }}>
              <div style={{ ...panel, backgroundColor: 'var(--color-surface-2)', flex: 1, padding: '0.3rem 0.5rem', position: 'relative', textAlign: 'center' }}>
                <p style={{ color: 'var(--color-text-muted)', fontSize: '0.6rem', margin: 0 }}>Level</p>
                <p style={{ fontWeight: 800, margin: 0 }}>{level}</p>
                <button
                  type="button"
                  onClick={() => setLevelUpOpen(true)}
                  title="Level up"
                  aria-label="Level up"
                  style={{
                    alignItems: 'center',
                    background: 'var(--color-accent)',
                    border: 'none',
                    borderRadius: '50%',
                    color: 'var(--color-on-accent)',
                    cursor: 'pointer',
                    display: 'flex',
                    fontSize: '0.7rem',
                    fontWeight: 800,
                    height: 16,
                    justifyContent: 'center',
                    lineHeight: 1,
                    padding: 0,
                    position: 'absolute',
                    right: 4,
                    top: 4,
                    width: 16,
                  }}
                >
                  +
                </button>
              </div>
              <div style={{ ...panel, backgroundColor: 'var(--color-surface-2)', flex: 1, padding: '0.3rem 0.5rem', textAlign: 'center' }}>
                <p style={{ color: 'var(--color-text-muted)', fontSize: '0.6rem', margin: 0 }}>Caster Level</p>
                <p style={{ fontWeight: 800, margin: 0 }} title={casterLevelSummary.unknown.join('; ') || undefined}>
                  {casterLevelSummary.display}
                </p>
              </div>
            </div>

            {mutationError ? (
              <p
                role="alert"
                style={{
                  backgroundColor: 'var(--color-surface-2)',
                  border: '1px solid var(--color-danger, #c0392b)',
                  borderRadius: 6,
                  color: 'var(--color-danger, #c0392b)',
                  fontSize: '0.75rem',
                  margin: 0,
                  padding: '0.4rem 0.55rem',
                }}
              >
                {mutationError}
              </p>
            ) : null}

            {statusMessage ? (
              <p
                role="status"
                style={{
                  backgroundColor: 'var(--color-surface-2)',
                  border: '1px solid var(--color-border)',
                  borderRadius: 6,
                  color: 'var(--color-text-secondary)',
                  fontSize: '0.75rem',
                  margin: 0,
                  padding: '0.4rem 0.55rem',
                }}
              >
                {statusMessage}
              </p>
            ) : null}

            <LevelUpDialog
              open={levelUpOpen}
              onClose={() => setLevelUpOpen(false)}
              characterId={props.row.characterId}
              heldClasses={heldClasses}
              intelligenceModifier={budgetIntelligence}
              isHuman={isHuman}
              hpMethod={custom.hpMethod}
              onAccept={handleLevelUpAccept}
            />
          </div>
        );
      case 'classPanel':
        return (
          <div style={boxStyle}>
            <NavCard label="Race" value={props.row.raceLabel} />
            {/* SD-27: the ARG alternate racial traits this character
                actually holds — now with the prose the engine rendered for
                *this* character, not the bare name the key happens to
                contain.

                The card used to read "Adaptable Luck" and stop there, so
                the sentence stating the number (already computed, already
                carrying this character's feats) reached no screen at all.
                Everything else about the section is unchanged: nothing at
                all when no alternate was taken, because an empty
                "Alternate Racial Traits" heading would imply the race has
                none to offer, which is a different claim.

                The full racial-trait list, standard rows included, is in
                the Actions tab; this column stays the chosen-swaps digest
                the left rail has always been. */}
            {alternateTraitCards.map((row) => (
              <RacialTraitCard key={row.key} row={row} />
            ))}
            {/* A chosen key whose resolution has not arrived (or could not
                be produced) still names the choice, rather than vanishing
                and leaving the player's own selection invisible. */}
            {unresolvedAlternateTraitKeys.map((traitKey) => (
              <NavCard
                key={traitKey}
                label="Alternate Racial Trait"
                value={traitKey.split(' ~ ').slice(1).join(' ~ ') || traitKey}
              />
            ))}
            <NavCard label="Class" value={classLabel} />
          </div>
        );
      case 'characterDetails':
        return (
          <div className="print-details" style={boxStyle}>
            <DetailsPanel vision={vision} size={size} bio={bio} onBioChange={updateBio} onBioBlur={() => void handleBioBlur()} />
          </div>
        );
      case 'showProgression': {
        const progressionNext = (
          <>
            {/* Next — the next level available for each held class */}
            <div style={{ alignItems: 'center', display: 'flex', gap: '0.5rem', margin: '1rem 0 0.6rem' }}>
              <span style={{ borderTop: '1px solid var(--color-border)', flex: 1 }} />
              <span style={{ color: 'var(--color-accent)', fontSize: '0.8rem', fontWeight: 800, letterSpacing: '0.08em', textTransform: 'uppercase' }}>
                Next
              </span>
              <span style={{ borderTop: '1px solid var(--color-border)', flex: 1 }} />
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
              {nextBenefits.map((benefit) => (
                <LevelBenefitCard
                  key={`next-${benefit.classId}-${benefit.characterLevel}`}
                  benefit={benefit}
                  skillPoints={skillPointsFor(benefit)}
                  variant="next"
                />
              ))}
            </div>
          </>
        );
        return (
          <div style={boxStyle}>
            <button
              ref={progressionButtonRef}
              type="button"
              aria-haspopup="dialog"
              aria-expanded={progressionDrawer.open}
              onClick={() => dispatchProgressionDrawer({ type: 'open' })}
              style={{ background: 'none', border: '1px solid var(--color-border)', borderRadius: 6, color: 'var(--color-text-secondary)', cursor: 'pointer', fontWeight: 600, padding: '0.4rem 0.6rem' }}
            >
              Show Progression
            </button>
            {progressionDrawer.open ? (
              <ProgressionDrawer onAction={dispatchProgressionDrawer}>
                <ProgressionLedger characterId={props.row.characterId} heldClasses={heldClasses} />
                {progressionNext}
              </ProgressionDrawer>
            ) : null}
          </div>
        );
      }
      case 'squareBlock':
        return (
          <div style={boxStyle}>
            <SquareBlock
              hp={stats.hp}
              initiative={stats.initiative}
              encumbrance={stats.encumbrance}
              conditions={custom.conditions}
            />
          </div>
        );
      case 'combatStrip':
        return <div style={boxStyle}>{renderSheetRegion('combatStrip')}</div>;
      case 'skills':
        return (
          <div className="print-skills" style={boxStyle}>
            <SkillsPanel
              abilities={abilities}
              heldClasses={heldClasses}
              classSkills={classSkills}
              classFactsLoading={classFacts.kind === 'loading'}
              isHuman={isHuman}
              allocation={skillAllocation}
              featSkillBonuses={engineRecords.featSkillBonuses}
              explanations={engineRecords.explanations}
              knownLanguages={engineRecords.knownLanguages}
              onLanguagesCommit={(languages) => void handleLanguagesCommit(languages)}
              onOpenDialog={() => setSkillDialogOpen(true)}
              custom={custom}
            />
            {SheetCampaignBanners({ memberships: campaignMemberships, onOpen: props.onOpenCampaign })}
          </div>
        );
      case 'abilities':
        return <AbilitiesPanel scores={engineRecords.abilityScores} abilities={abilities} boxStyle={boxStyle} />;
      case 'armorClass':
        return <ArmorClassPanel ac={stats.ac} touch={touch} flatFooted={flatFooted} boxStyle={boxStyle} />;
      case 'attack':
        return <AttackPanel baseAttackBonus={baseAttackBonus} melee={meleeAttackBonus} ranged={rangedAttackBonus} meleeFurther={meleeFurther} rangedFurther={rangedFurther} cmb={cmb} cmd={cmd} boxStyle={boxStyle} />;
      case 'speed':
        return (
          <SpeedPanel
            land={sheetLandSpeed(engineRecords.explanations)}
            swim={sheetSwimSpeed(engineRecords.explanations)}
            fly={sheetFlySpeed(engineRecords.explanations, engineRecords.flyManeuverability)}
            boxStyle={boxStyle}
          />
        );
      case 'saves':
        return <SavingThrowsPanel saves={saves} conditionalBonuses={conditionalBonusLines(engineRecords.conditionalNotes, engineRecords.featSkillBonuses)} boxStyle={boxStyle} />;
    }
  }

  /** The boxes of one stack, in registry order, as fragments. */
  function renderSheetRegion(stack: SheetStack): ReactNode {
    return boxesInColumn(SHEET_LAYOUT, stack).map((box) => <Fragment key={box.id}>{renderSheetBox(box.id, box.boxStyle)}</Fragment>);
  }

  function renderTabContent(name: Tab): ReactNode {
    return (
                name === 'Weapons' ? (
                  <WeaponsTab
                    proficiency={weaponProficiency}
                    factsNotice={classFactsNotice(classFacts)}
                    factsLoading={classFacts.kind === 'loading'}
                    weaponDamage={engineRecords.weaponDamage}
                    explanations={engineRecords.explanations}
                    corpusDerived={props.detail?.corpusDerived ?? null}
                    onOpenMarket={() => setMarketCategory('weapon')}
                    onDropWeapon={(drop) => void handleDropWeapon(drop)}
                  />
                ) : name === 'Defense' ? (
                  <DefenseTab
                    baseSaves={recomputed?.baseSaves ?? snapshot?.baseSaves}
                    totalSaves={recomputed?.totalSaves ?? snapshot?.totalSaves}
                    resistances={engineRecords.resistances}
                    equipmentEffects={props.detail?.corpusDerived?.equipmentEffects}
                    encumbrance={props.detail?.corpusDerived?.encumbrance}
                    onOpenMarket={() => setMarketCategory('armor')}
                  />
                ) : name === 'Spells' ? (
                  <SpellsTab
                    characterId={props.row.characterId}
                    spellsSelected={props.detail?.spellsSelected ?? []}
                    admitted={engineRecords.admittedUnderOverride}
                    admitsAnySpell={customOverrides(custom).spellsOutsideClassList}
                    corpusDerived={props.detail?.corpusDerived}
                    snapshot={props.detail?.snapshot}
                    explanations={engineRecords.explanations}
                    routedClass={spellRoutedClass}
                    onAddSpell={(wayIn) => {
                      setSpellWayIn(wayIn);
                      setItemPickerOpen('spell');
                    }}
                    onRemoveSpell={(spellId, sourceClassId) =>
                      void handleRemoveSpell(spellId, sourceClassId)
                    }
                  />
                ) : name === 'Gear' ? (
                  <GearTab
                    corpusDerived={props.detail?.corpusDerived}
                    onOpenMarket={() => setMarketCategory('gear')}
                    onPickModifier={handlePickModifier}
                    characterId={props.row.characterId}
                    loadHeldEquipment={() => listHeldEquipment(props.row.characterId)}
                    detail={props.detail}
                    armorClass={ac}
                    onGearChange={handleGearChange}
                    moveNote={moveNote}
                    onCloseMoveNote={() => setMoveNote([])}
                    onGearSell={handleGearSell}
                    money={money}
                    moneyBusy={moneyBusy}
                    moneyError={moneyError}
                    onAdjustMoney={(gpAmount) => void handleAdjustMoney(gpAmount)}
                    ignoreSlotLimits={customOverrides(custom).ignoreSlotLimits}
                  />
                ) : name === 'Abilities' ? (
                  <AbilityOverridesContext.Provider
                    value={{
                      abilitiesWithoutPrerequisites: customOverrides(custom).abilitiesWithoutPrerequisites,
                      admitted: engineRecords.admittedUnderOverride,
                    }}
                  >
                  <AbilitiesTab
                    panels={{
                      Feats: (
                        <FeatsTab
                          selectedFeats={props.detail?.selectedFeats ?? []}
                          chosenFeatTargets={props.detail?.chosenFeatTargets ?? []}
                          featBudget={readFeatBudget(engineRecords.explanations)}
                          grantedFeats={readGrantedFeats(engineRecords.explanations)}
                          admitted={engineRecords.admittedUnderOverride}
                          onAddFeat={() => setItemPickerOpen('feat')}
                          onRemoveFeat={(featId, target) => void handleRemoveFeat(featId, target)}
                        />
                      ),
                      'Racial Abilities': (
                        <div>
                          <AbilitySubTab
                            characterId={props.row.characterId}
                            subtab="racial_abilities"
                            title="Alternate Racial Traits"
                            info={() => null}
                            onAdd={(id) => handleAddAbility(id, null, 'racial_abilities')}
                            onRemove={(id) => handleRemoveAbility(id, 'racial_abilities')}
                          />
                          <RacialTraitsSection surface={racialTraits} raceLabel={props.row.raceLabel} />
                        </div>
                      ),
                      Traits: (
                        <TraitsSubTab
                          characterId={props.row.characterId}
                          selectedTraits={props.detail?.selectedTraits ?? []}
                          onAdd={handleAddAbility}
                          onRemove={(traitId) => handleRemoveAbility(traitId)}
                        />
                      ),
                      Archetype: (
                        <AbilitySubTab
                          characterId={props.row.characterId}
                          subtab="archetype"
                          title="Archetypes"
                          info={() => null}
                          onAdd={(id) => handleAddAbility(id, null, 'archetype')}
                          onRemove={(id) => handleRemoveAbility(id, 'archetype')}
                        />
                      ),
                      Background: (
                        <AbilitySubTab
                          characterId={props.row.characterId}
                          subtab="background"
                          title="Background"
                          info={() => null}
                          onAdd={(id) => handleAddAbility(id, null, 'background')}
                          onRemove={(id) => handleRemoveAbility(id, 'background')}
                        />
                      ),
                      'Class Features': (
                        <ClassFeatureReferencesPanel
                          characterId={props.row.characterId}
                          onAdd={(optionId) => handleAddAbility(optionId, null, 'class_features')}
                          onRemove={(optionId) => handleRemoveAbility(optionId, 'class_features')}
                          onAddFavored={(optionId) => handleAddAbility(optionId, null, 'favored_class')}
                          onRemoveFavored={(optionId) => handleRemoveAbility(optionId, 'favored_class')}
                          explanations={engineRecords.explanations}
                          heldClasses={heldClasses}
                          selectedFeats={props.detail?.selectedFeats ?? []}
                        />
                      ),
                      Misc: (
                        <AbilitySubTab
                          characterId={props.row.characterId}
                          subtab="misc"
                          title="Misc"
                          info={() => null}
                          onAdd={(id) => handleAddAbility(id, null, 'misc')}
                          onRemove={(id) => handleRemoveAbility(id, 'misc')}
                        />
                      ),
                    }}
                  />
                  </AbilityOverridesContext.Provider>
                ) : name === 'Pets' ? (
                  <PetsTab snapshot={snapshot} />
                ) : name === 'Biography' ? (
                  <>
                    <FreeTextTab label="Biography" hint="Your character's story: who they are and the events of their life." value={bio.biography} onChange={(biography) => updateBio({ biography })} onBlur={() => void handleBioBlur()} />
                    <div style={{ marginTop: '0.75rem' }}>
                      <p style={bioFieldLabelStyle}>Languages</p>
                      <LanguagesField known={engineRecords.knownLanguages} onCommit={(languages) => void handleLanguagesCommit(languages)} />
                    </div>
                    <RestTextPanel characterId={props.row.characterId} overrideText={custom.restText} />
                  </>
                ) : name === 'Notes' ? (
                  <FreeTextTab label="Notes" hint="Notes to yourself: plans, reminders, rulings from the table." value={bio.notes} onChange={(notes) => updateBio({ notes })} onBlur={() => void handleBioBlur()} />
                ) : name === 'Custom' ? (
                  <CustomTab custom={custom} loading={customLoading} error={customError} onEdit={() => setCustomDialogOpen(true)} onExchange={() => setExchangeOpen(true)} onOverrideChange={(key, on) => void handleOverrideChange(key, on)} admittedLevels={classLevelsAdmitted(engineRecords.admittedUnderOverride, heldClasses)} />
                ) : (
                  <ActionsTab
                    levelEntries={currentBenefits}
                    explanations={engineRecords.explanations}
                    heldClasses={heldClasses}
                    sheetLines={engineRecords.sheetLines}
                    sheetRulesUnavailableReason={engineRecords.sheetRulesUnavailableReason}
                  />
    )
    );
  }

  if (movePending) {
    return <OneTimeMovePending onClose={props.onClose} />;
  }

  return (
    <SheetFrame
      bar={
        <>
        {/* Menu dropdown: the shared ☰ menu, Options last (decisions.md §24.10). */}
        <AppMenu items={menuItems} />
        <button
          type="button"
          onClick={props.onClose}
          title="Close character"
          style={{ background: 'none', border: 'none', color: 'var(--color-text-muted)', cursor: 'pointer', fontSize: '1rem' }}
        >
          ✕
        </button>
        <span style={{ fontWeight: 600 }}>
          {props.row.displayLabel} — {classLabel}
        </span>
        </>
      }
      // Body: collapsible left rail | identity + combat + tabs | abilities + skills. Only these scroll (E2.1).
      leftWidth={railCollapsed ? '34px' : '240px'}
      left={
        <>
          <div style={{ alignItems: 'center', display: 'flex', justifyContent: railCollapsed ? 'center' : 'space-between', marginBottom: '0.6rem' }}>
            {!railCollapsed ? (
              <span style={{ color: 'var(--color-text-muted)', fontSize: '0.7rem', fontWeight: 700, letterSpacing: '0.06em', textTransform: 'uppercase' }}>
                Character Details
              </span>
            ) : null}
            <button
              type="button"
              onClick={() => setLeftCollapsed((collapsed) => !collapsed)}
              title={railCollapsed ? 'Expand character details' : 'Collapse character details'}
              style={{ background: 'none', border: '1px solid var(--color-border)', borderRadius: 6, color: 'var(--color-text-secondary)', cursor: 'pointer', padding: '0.1rem 0.4rem' }}
            >
              {railCollapsed ? '»' : '«'}
            </button>
          </div>

          {!railCollapsed ? <div style={SHEET_REGION_STYLES.leftRail}>{renderSheetRegion('leftRail')}</div> : null}
        </>
      }
      // MIDDLE: stat panels on top, weapons/defense/gear at the bottom
      centre={
        <>
          <IdentityPanel name={props.row.displayLabel} campaign={campaignFieldText(campaignMemberships)} onEditCampaigns={() => setCampaignDialogOpen(true)} />
          {standInCampaigns(campaignMemberships).length > 0 ? (
            <div role="status" data-testid="sheet-stand-in-banner" className="no-print" style={{ ...panel, backgroundColor: 'var(--color-surface-2)', fontSize: '0.8rem', padding: '0.5rem 0.75rem' }}>
              Stand-in copy — your saves stay local ({standInCampaigns(campaignMemberships).join(', ')}).
            </div>
          ) : null}
          {mirrorWarnings.length > 0 ? (
            <div role="alert" data-testid="sheet-mirror-warnings" className="no-print" style={{ ...panel, alignItems: 'flex-start', backgroundColor: 'var(--color-warn-bg)', border: '1px solid var(--color-warn-border)', color: 'var(--color-warn)', display: 'flex', fontSize: '0.8rem', gap: '0.75rem', justifyContent: 'space-between', padding: '0.5rem 0.75rem' }}>
              <ul style={{ margin: 0, paddingLeft: '1.1rem' }}>
                {mirrorWarnings.map((warning) => (
                  <li key={warning}>Campaign copy failed: {warning}</li>
                ))}
              </ul>
              <button type="button" aria-label="Dismiss" onClick={() => setMirrorWarnings([])} style={{ background: 'none', border: 'none', color: 'inherit', cursor: 'pointer', fontWeight: 700 }}>
                ×
              </button>
            </div>
          ) : null}
          {/* Under the name, one row: the 2x2 beside the 1x4, which wraps under it when narrow. Placed by SHEET_LAYOUT. */}
          {/* The triangle collapses the block to one line the size of the name box. */}
          {/* On the Gear tab the line stands in for the block, so the figure has the column (D-3, CODEX-116). */}
          {statBlockOpen && tab !== 'Gear' ? (
            <>
              <div style={{ display: 'flex' }}>
                <StatBlockToggle open onToggle={toggleStatBlock} />
              </div>
              <div style={SHEET_REGION_STYLES.combatRow}>{renderSheetRegion('combatRow')}</div>
            </>
          ) : (
            <StatLine stats={stats} open={false} onToggle={tab === 'Gear' ? undefined : toggleStatBlock} />
          )}

          {/* Weapons / Defense / Gear — bottom, spanning the middle. The Gear tab takes the rest of the column (D-3). */}
          <div style={tab === 'Gear' ? GEAR_LAYOUT.area : { marginTop: '0.4rem' }}>
            <div style={{ borderBottom: '1px solid var(--color-border)', display: 'flex', flexWrap: 'wrap', gap: '1.25rem', marginBottom: '1rem' }}>
              {SHEET_TABS.map((name) => {
                const active = name === tab;
                return (
                  <button
                    key={name}
                    type="button"
                    onClick={() => setTab(name)}
                    style={{
                      background: 'none',
                      border: 'none',
                      borderBottom: `2px solid ${active ? 'var(--color-accent)' : 'transparent'}`,
                      color: active ? 'var(--color-text)' : 'var(--color-text-muted)',
                      cursor: 'pointer',
                      fontSize: '0.95rem',
                      fontWeight: active ? 700 : 500,
                      padding: '0.3rem 0.1rem 0.6rem',
                    }}
                  >
                    {name}
                  </button>
                );
              })}
            </div>

            <div style={tab === 'Gear' ? { ...panel, ...GEAR_LAYOUT.tabBox } : { ...panel, minHeight: 200, padding: '1.25rem' }}>
              {renderTabContent(tab)}
            </div>
          </div>
        </>
      }
      // RIGHT: Abilities, then Skills
      rightWidth="300px"
      right={renderSheetRegion('rightColumn')}
    >
      {campaignDialogOpen ? (
        <CampaignMembershipDialog
          characterId={props.row.characterId}
          memberships={campaignMemberships}
          onSaved={(memberships, warnings) => {
            setCampaignMemberships(memberships);
            setMirrorWarnings(warnings);
            setCampaignDialogOpen(false);
          }}
          onClose={() => setCampaignDialogOpen(false)}
        />
      ) : null}
      {printOpen ? (
        <PrintDialog characterId={props.row.characterId} displayLabel={props.row.displayLabel} onClose={() => setPrintOpen(false)} />
      ) : null}

      {houseRulesOpen ? (
        <HouseRulesDialog
          gameSystem={props.detail?.summary.gameSystem ?? 'pathfinder-1e'}
          custom={custom}
          error={customError}
          onChange={(key, on) => void handleOverrideChange(key, on)}
          onHpMethodChange={(method) => void handleHpMethodChange(method)}
          onClose={() => setHouseRulesOpen(false)}
        />
      ) : null}
      {exchangeOpen ? (
        <CustomItemsExchangeDialog
          characterId={props.row.characterId}
          displayLabel={props.row.displayLabel}
          items={custom.equipment}
          memberships={campaignMemberships}
          onImported={(next) => {
            setCustom(next);
            // An edited item may be worn: every number follows the engine, as a dialog save does.
            republishFromDisk().catch((cause: unknown) => setMutationError(`The items were imported, but the sheet could not be refreshed: ${cause instanceof Error ? cause.message : String(cause)}`));
          }}
          onClose={() => setExchangeOpen(false)}
        />
      ) : null}
      <CustomDialog
        open={customDialogOpen}
        value={custom}
        saving={customSaving}
        saveError={customSaveError}
        onSave={(next) => void handleCustomSave(next)}
        onCancel={() => {
          setCustomSaveError(null);
          setCustomDialogOpen(false);
        }}
      />
      <SkillAllocationDialog
        open={skillDialogOpen}
        onClose={() => setSkillDialogOpen(false)}
        heldClasses={heldClasses}
        classSkills={classSkills}
        characterLevel={level}
        totalPoints={withFavoredSkillRanks(withCustomSkillPoints(totalSkillPointsAvailable(heldClasses, budgetIntelligence, isHuman), custom), engineRecords.explanations)}
        allocation={skillAllocation}
        explanations={engineRecords.explanations}
        onAccept={(draft) => void handleSkillAllocationAccept(draft)}
      />

      {marketCategory ? (
        <MarketDialog
          initialCategory={marketCategory}
          loadRows={(category) =>
            listMarket({ category }).then((response) => {
              if (response.typesError) {
                throw new Error(`Categories unavailable: ${response.typesError}`);
              }
              return mapMarketTableRows(response.entries);
            })
          }
          currency={MARKET_CURRENCY}
          balance={copperToGp(money.totalCopper)}
          loadInventory={() => listHeldEquipment(props.row.characterId).then(sellableCopies)}
          onBuy={handleMarketBuy}
          onSell={handleMarketSell}
          takesDeals
          onBuyCustom={handleMarketBuyCustom}
          onCreate={handleMarketCreate}
          describeEntry={(row, bonus) => describeMarketEntry({ characterId: props.row.characterId, itemId: row.key, bonus })}
          priceMode={priceMode}
          onPriceModeChange={setPriceMode}
          error={mutationError}
          onClose={() => setMarketCategory(null)}
        />
      ) : null}
      <ItemPickerModal
        // A new kind (a feat's weapon step) mounts a fresh picker, which loads that kind's rows.
        key={itemPickerOpen ?? 'closed'}
        open={itemPickerConfig !== null}
        title={itemPickerTitle}
        searchPlaceholder={itemPickerConfig?.searchPlaceholder ?? ''}
        loadEntries={itemPickerConfig?.loadEntries ?? (() => Promise.resolve([]))}
        hideUnavailable={
          itemPickerConfig?.offersHideUnavailable
            ? {
                label: HIDE_UNMET_FEATS_LABEL,
                checked: hideUnmetFeats,
                onChange: (checked) => {
                  setHideUnmetFeats(checked);
                  setHideUnmetFeatsState(checked);
                },
              }
            : undefined
        }
        onClose={() => {
          // The picker closes after every pick; a pick that opened the next step (a feat's target)
          // has already moved `itemPickerOpen` on, so only the picker that is closing is cleared.
          const closing = itemPickerOpen;
          setItemPickerOpen((open) => (open === closing ? null : open));
          if (closing === 'featTarget') {
            setPendingFeatTarget(null);
          }
          setPendingFeatLevelUp(null);
          setPendingModifierAttachment(null);
        }}
        onSelect={(entry) => itemPickerConfig?.onSelect(entry)}
      />
    </SheetFrame>
  );
}

/** One full-width "Open <name>" banner per active campaign, stacked under Skills; each opens that campaign's folder. */
export function SheetCampaignBanners(props: { memberships: readonly CampaignMembershipDto[]; onOpen: (campaignDir: string) => void }) {
  const active = activeCampaigns(props.memberships);
  if (active.length === 0) return null;
  return (
    <div className="no-print" style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem', marginTop: '0.5rem' }}>
      {active.map((membership) => (
        <ActionBanner
          key={membership.campaignDir}
          title={`Open ${membership.campaignName}`}
          art={CAMPAIGN_MANAGER_ART}
          minHeight={100}
          onClick={() => props.onOpen(membership.campaignDir)}
        />
      ))}
    </div>
  );
}
