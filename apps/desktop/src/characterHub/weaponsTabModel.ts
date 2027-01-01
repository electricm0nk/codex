import type { ExplanationDto, WeaponDamageDto } from '../boundary/loadSavedCharacterDetail';
import type { CorpusDerivedDto } from '../boundary/loadCreateCharacter';
import type { ActiveStateDto } from '../boundary/setEquipmentActiveState';

/**
 * Projects the engine's per-weapon damage breakdown
 * (`damage_total::resolve_weapon_damage_breakdown_with_carried`) into the
 * Weapons tab's rows: in hand, then carried, then the Unarmed row last
 * (SD-41 `decisions.md §9, §22`), and 20 ammunition boxes under each weapon
 * that fires ammunition (`decisions.md §23`).
 *
 * Before this model the tab rendered its column headers and then
 * unconditionally printed "No weapons added yet." — there was no
 * row-rendering path at all, while the engine computed a full corpus-cited
 * breakdown for every equipped weapon on every load.
 *
 * **This module sums nothing.** Each facet is formatted into its own
 * column. No summed "damage roll total" formula exists anywhere in the
 * engine, and the wield multiplier needed to build one honestly is unknown
 * — see `contract.rs`'s `PilotReceipt::weapon_damage` boundary note, whose
 * "no fabricated damage total" decision stands. Adding base dice, the
 * Strength modifier, the enhancement bonus and feat bonuses together here
 * would invent a number the engine deliberately refuses to produce.
 *
 * **Absence stays absence.** A facet the engine returned as `null` (no
 * corpus token on that weapon) formats as `ABSENT`, never as `0`, `+0` or
 * a defaulted `x2`.
 */

/** What every column shows when the engine grounded no value for it. */
export const ABSENT = '—';

/** Tick boxes under a weapon that fires ammunition: a write-in, not a count (`decisions.md §23`). */
export const AMMUNITION_BOXES = 20;

export type WeaponGroup = 'inHand' | 'carried' | 'unarmed';

const GROUP_ORDER: readonly WeaponGroup[] = ['inHand', 'carried', 'unarmed'];

export interface WeaponRow {
  /** Stable row key — the character's own `EquipmentSelection.item_id`. */
  itemId: string;
  /**
   * Display name: the corpus record's own name when the item resolved,
   * otherwise the raw `item_id`. Never a prettified guess.
   */
  name: string;
  /** e.g. `'1d8'`; the copy's own die when its file writes one (as written when it is not plain dice). */
  baseDice: string;
  /** The copy's properties, printed under the row as text. */
  properties: string[];
  /** e.g. `'+4'` — the Strength modifier's contribution alone. */
  strDamage: string;
  /** e.g. `'+1'` — weapon enhancement damage. Attack side is separate. */
  enhancementDamage: string;
  enhancementAttack: string;
  /** e.g. `'19-20/x2'`. Shows only the halves the engine grounded. */
  critical: string;
  /** e.g. `'One Handed'`, from the corpus `WIELD:` token. */
  wield: string;
  /** e.g. `'Weapon Specialization +2'`, one entry per feat effect. */
  featEffects: string[];
  /** In hand, carried (stowed) or the Unarmed row; the surface lists them in that order. */
  group: WeaponGroup;
  /** `'(carried)'`, `'(nonlethal)'`, or `null`: the words shown beside the name. */
  mark: string | null;
  /** The ammunition boxes and the engine's count, or `null` for a weapon that fires none. */
  ammunition: { boxes: number; carried: string | null } | null;
  /**
   * The `set_equipment_active_state` request Drop sends: this row's own copy (its `+N`, the state
   * the row shows it in) to Not Carried (`decisions.md §27`); `null` on the Unarmed row and on a
   * class feature's attack (`granted`: an alchemist's Bomb), which no copy holds.
   */
  drop: { itemId: string; bonus: number; fromState: ActiveStateDto; activeState: 'Absent' } | null;
  /** The total to-hit, `combat.weapon_attack_bonus.<weapon>`, signed. */
  attack: string;
  /** Each attack of the full attack (`combat.weapon_iterative_attack.<weapon>.<n>`), `'+18/+13/+8'`. */
  attacks: string;
  /** `'80 ft.'` from `combat.weapon_range_increment.<weapon>`, else its thrown line's (`<weapon>thrown`); the engine's 0 (not thrown or fired) shows as absent. */
  range: string;
  /** What the Attack cell shows: every attack of the full attack (`attacks`), else the to-hit alone (`attack`); then, for a weapon of a two-weapon pair, the pair's attacks (`combat.two_weapon_attack.<weapon>.<n>`), `'+11/+6 (two-weapon +7/+2)'`. */
  attackCell: string;
  /** `combat.weapon_range_band.<weapon>.<n>`, else its thrown line's: the band's far distance and its own first-attack value. */
  /** The thrown line's full attack (`combat.weapon_iterative_attack.<weapon>thrown.<n>`), `'+14/+9/+4'`, shown once beside the bands; absent when the bands are the weapon's own line's or no thrown rows exist. */
  bandAttacks: string;
  bands: { band: number; distance: string; value: string; touch: boolean }[];
  /** A firearm's misfire (as printed, `'1-2'`) and capacity rows; `null` when the engine filed neither. */
  firearm: { misfire: string; capacity: string } | null;
}

export interface WeaponsTabSurface {
  rows: WeaponRow[];
  /**
   * True when the character has no equipped item the engine identifies as
   * a weapon. The tab's honest empty state — distinct from "the engine
   * failed", which surfaces as diagnostics elsewhere.
   */
  isEmpty: boolean;
}

function signed(value: number | null): string {
  return value === null ? ABSENT : `${value >= 0 ? '+' : ''}${value}`;
}

/** `'OneHanded'` -> `'One Handed'`. Spacing only; no vocabulary invented. */
function spaceCamelCase(raw: string): string {
  return raw.replace(/([a-z])([A-Z])/g, '$1 $2');
}

/**
 * `19-20/x2`. Each half is independent: a weapon whose corpus record
 * carries `CRITRANGE:` but no `CRITMULT:` shows the range and omits the
 * multiplier rather than defaulting it to the PF1-common `x2`.
 */
function formatCritical(weapon: WeaponDamageDto): string {
  const range =
    weapon.criticalThreatRange === null
      ? null
      : weapon.criticalThreatRange[0] === weapon.criticalThreatRange[1]
      ? `${weapon.criticalThreatRange[0]}`
      : `${weapon.criticalThreatRange[0]}-${weapon.criticalThreatRange[1]}`;
  const multiplier = weapon.criticalMultiplier === null ? null : `x${weapon.criticalMultiplier}`;
  if (range === null && multiplier === null) {
    return ABSENT;
  }
  if (range === null) {
    return multiplier as string;
  }
  if (multiplier === null) {
    return range;
  }
  return `${range}/${multiplier}`;
}

/**
 * Resolves a weapon's display name: the engine's own name for the row (a
 * copy's custom name, SD-42 E4.21), else the
 * corpus-resolved equipment the same response already carries, falling back to the engine's own record
 * key and then to the raw item id. Nothing here fabricates a name.
 */
function displayName(weapon: WeaponDamageDto, corpusDerived: CorpusDerivedDto | null): string {
  if (weapon.name) {
    return weapon.name;
  }
  const resolved = corpusDerived?.equippedItems?.find((item) => item.itemId === weapon.weaponItemId);
  return resolved?.equipmentRecordName ?? weapon.weaponRecordKey ?? weapon.weaponItemId;
}

function groupOf(weapon: WeaponDamageDto): WeaponGroup {
  return weapon.unarmed ? 'unarmed' : weapon.inHand ? 'inHand' : 'carried';
}

function markOf(weapon: WeaponDamageDto): string | null {
  if (!weapon.inHand) {
    return '(carried)';
  }
  return weapon.nonlethal ? '(nonlethal)' : null;
}

/** `'Arrow: 20 carried'` when the engine counts any; the record's own family word, never a guess. */
function ammunitionOf(weapon: WeaponDamageDto): WeaponRow['ammunition'] {
  if (!weapon.usesAmmunition) {
    return null;
  }
  const carried =
    weapon.ammunitionCarried > 0 ? `${weapon.ammunitionFamily ?? 'Ammunition'}: ${weapon.ammunitionCarried} carried` : null;
  return { boxes: AMMUNITION_BOXES, carried };
}

/** The weapon's row key, as the engine files it: `normalize_weapon_identity` (and the print's `weapon_row_key`). */
function rowKey(weapon: WeaponDamageDto, corpusDerived: CorpusDerivedDto | null): string {
  const record = weapon.weaponRecordKey ?? displayName({ ...weapon, name: undefined }, corpusDerived);
  const bare = record.replace(/^item:/, '').replace(/ \(Base\)$/, '');
  return bare.replace(/[^A-Za-z0-9]/g, '').toLowerCase();
}

/** The text an engine detail opens with, before its first `:` (`'+16/+11/+6'`, `'1-2'`). */
function printed(row: ExplanationDto): string {
  const colon = row.detail.indexOf(':');
  return colon < 0 ? row.detail : row.detail.slice(0, colon);
}

/** `<prefix><key>.<n>` rows in `n` order. */
function numbered(explanations: readonly ExplanationDto[], prefix: string, key: string): [number, ExplanationDto][] {
  const head = `${prefix}${key}.`;
  return explanations
    .filter((row) => row.id.startsWith(head) && /^\d+$/.test(row.id.slice(head.length)))
    .map((row): [number, ExplanationDto] => [Number(row.id.slice(head.length)), row])
    .sort(([a], [b]) => a - b);
}

/** A line's thrown line: `dagger` -> `daggerthrown`, `dagger.1` -> `daggerthrown.1` (the copy's ordinal kept). */
function thrownLineOf(line: string): string {
  const dot = line.indexOf('.');
  return dot < 0 ? `${line}thrown` : `${line.slice(0, dot)}thrown${line.slice(dot)}`;
}

/**
 * The engine rows behind the to-hit, attacks, range and firearm cells: the weapon's own line's
 * (`<copy_row>`: every copy is a line), else its kind's when the wire names no line.
 */
function attackFacets(weapon: WeaponDamageDto, key: string, explanations: readonly ExplanationDto[]) {
  const line = weapon.copyRow ?? key;
  const one = (prefix: string) => explanations.find((row) => row.id === `${prefix}${line}`) ?? null;
  const many = (prefix: string) => numbered(explanations, prefix, line);
  const attackRow = one('combat.weapon_attack_bonus.');
  const iterative = many('combat.weapon_iterative_attack.');
  // A weapon swung reads range 0; thrown, its range and bands are its thrown line's (`<weapon>thrown`, E3.14).
  const thrownLine = thrownLineOf(line);
  const thrown = (prefix: string) => explanations.find((row) => row.id === `${prefix}${thrownLine}`) ?? null;
  const own = one('combat.weapon_range_increment.');
  const increment = own && own.value > 0 ? own : thrown('combat.weapon_range_increment.') ?? own;
  const bandRows = many('combat.weapon_range_band.');
  const misfire = one('combat.weapon_misfire.');
  const capacity = one('combat.weapon_capacity.');
  const bandsFromThrown = bandRows.length === 0;
  const thrownIterative = bandsFromThrown ? numbered(explanations, 'combat.weapon_iterative_attack.', thrownLine) : [];
  const attacks = iterative.length === 0 ? ABSENT : iterative.map(([, row]) => signed(row.value)).join('/');
  // A weapon of a two-weapon pair: the engine's pair attacks on its line, shown beside the single attack.
  const pair = many('combat.two_weapon_attack.');
  const single = attacks === ABSENT ? signed(attackRow?.value ?? null) : attacks;
  return {
    attack: signed(attackRow?.value ?? null),
    attacks,
    attackCell: pair.length === 0 ? single : `${single} (two-weapon ${pair.map(([, row]) => signed(row.value)).join('/')})`,
    bandAttacks: thrownIterative.length === 0 ? ABSENT : thrownIterative.map(([, row]) => signed(row.value)).join('/'),
    range: increment && increment.value > 0 ? `${increment.value} ft.` : ABSENT,
    bands: (bandRows.length > 0 ? bandRows : numbered(explanations, 'combat.weapon_range_band.', thrownLine)).map(([band, row]) => ({
      band,
      // The band's far end, as the engine's words give it: `up to 80 ft.` -> `80 ft.`, `81-160 ft.` -> `160 ft.`.
      distance: /\((?:[^)]*?)(\d+ ft\.)\)/.exec(row.detail)?.[1] ?? ABSENT,
      value: signed(row.value),
      touch: row.detail.includes('Against touch AC.'),
    })),
    firearm:
      misfire || capacity
        ? { misfire: misfire ? printed(misfire) : ABSENT, capacity: capacity ? `${capacity.value}` : ABSENT }
        : null,
  };
}

export function buildWeaponsTabSurface(
  weaponDamage: readonly WeaponDamageDto[],
  corpusDerived: CorpusDerivedDto | null,
  explanations: readonly ExplanationDto[] = []
): WeaponsTabSurface {
  const ordered = GROUP_ORDER.flatMap((group) => weaponDamage.filter((weapon) => groupOf(weapon) === group));
  const rows = ordered.map((weapon) => ({
    itemId: weapon.weaponItemId,
    name: displayName(weapon, corpusDerived),
    baseDice:
      weapon.baseDice === null ? weapon.damageOverride ?? ABSENT : `${weapon.baseDice.count}d${weapon.baseDice.dieSize}`,
    properties: weapon.properties ?? [],
    strDamage: signed(weapon.strDamageModifier),
    enhancementDamage: signed(weapon.enhancementDamageBonus),
    enhancementAttack: signed(weapon.enhancementAttackBonus),
    critical: formatCritical(weapon),
    wield: weapon.wieldCategory === null ? ABSENT : spaceCamelCase(weapon.wieldCategory),
    featEffects: weapon.featEffects.map(
      (effect) => `${effect.featKey} ${effect.damageBonus >= 0 ? '+' : ''}${effect.damageBonus}`
    ),
    group: groupOf(weapon),
    mark: markOf(weapon),
    ammunition: ammunitionOf(weapon),
    drop: weapon.unarmed || weapon.granted
      ? null
      : {
          itemId: weapon.weaponItemId,
          // The copy's `+N` is its enhancement to damage; masterwork adds to attack only, so it never reads as a `+1`.
          bonus: weapon.enhancementDamageBonus ?? 0,
          fromState: (weapon.inHand ? 'EquippedActive' : 'SelectedInactive') as ActiveStateDto,
          activeState: 'Absent' as const,
        },
    ...attackFacets(weapon, rowKey(weapon, corpusDerived), explanations),
  }));

  return { rows, isEmpty: rows.length === 0 };
}
