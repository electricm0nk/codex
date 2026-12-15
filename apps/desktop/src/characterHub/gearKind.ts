import type { EquipmentCatalogEntryDto } from '../boundary/loadEquipmentCatalog';
import type { GearRow } from './gearScreenModel';

/**
 * The broad kind of a held item (the Pack tab's "type" column), and whether a slotless item is worn, both read
 * from the equipment catalog the frontend loads (`list_equipment_catalog`), joined by the row's `itemId`.
 * - `weapon`, `armor` (shields too), `gear`, `magicItem`: the Market's lists, by the Market's rule
 *   (`market_category_of` in `equipment_catalog.rs`), shield and armor taken together.
 * - `custom`: a created item (`custom:` id); the catalog never holds one.
 * - `unknown`: any other id the catalog does not hold; said so, never guessed.
 */
export type GearKind = 'weapon' | 'armor' | 'gear' | 'magicItem' | 'custom' | 'unknown';

const LABELS: Record<GearKind, string> = { weapon: 'Weapon', armor: 'Armor', gear: 'Gear', magicItem: 'Magic item', custom: 'Custom', unknown: 'Unknown' };

export function gearKindLabel(kind: GearKind): string {
  return LABELS[kind];
}

// The engine's tag lists; the test reads the Rust source and fails when these drift from it.
/** `MAGIC_MARKER_TAGS` in `body_slots.rs`: a record already magic. */
export const MAGIC_MARKER_TAGS = ['Magic', 'LeastMinor', 'LesserMinor', 'GreaterMinor', 'Minor', 'LesserMedium', 'GreaterMedium', 'LesserMajor', 'GreaterMajor', 'Major', 'Specific', 'Artifact', 'Cursed', 'Legendary', 'Psionic'];
/** `MAGIC_KIND_TAGS` in `equipment_catalog.rs`: a magic item even when also tagged `Weapon` (a rod, a staff). */
export const MAGIC_KIND_TAGS = ['Rod', 'Staff', 'Wand', 'Scroll', 'Potion', 'Wondrous'];
/** `AMMUNITION_TAGS` in `equipment_catalog.rs`: fired rather than wielded; on the weapon list. */
export const AMMUNITION_TAGS = ['Ammunition', 'Ammo', 'Stack'];
/** The tags of the places `data/equipment_types.json` lists with no body slot (Torso = `Clothing`, the tattoos). */
export const SLOTLESS_WEAR_TAGS = ['Clothing', 'Tattoo Head', 'Tattoo Shoulders', 'Tattoo Neck', 'Tattoo Chest', 'Tattoo Body', 'Tattoo Belt', 'Tattoo Wrist', 'Tattoo Hands', 'Tattoo Ring', 'Tattoo Feet'];

const CUSTOM_PREFIX = 'custom:';

/** The catalog by key, for the join. Built once per catalog load. */
export type GearCatalog = Map<string, EquipmentCatalogEntryDto>;

export function gearCatalog(entries: ReadonlyArray<EquipmentCatalogEntryDto>): GearCatalog {
  const byKey: GearCatalog = new Map();
  for (const entry of entries) {
    if (!byKey.has(entry.key)) {
      byKey.set(entry.key, entry);
    }
    // A legacy `item:longsword` id names `Longsword (Base)`, as `rowOfHeldCopy` in `MarketDialog.tsx` reads it.
    const legacy = legacyName(entry.key);
    if (!byKey.has(legacy)) {
      byKey.set(legacy, entry);
    }
  }
  return byKey;
}

const legacyName = (id: string) => `item:${id.replace(/^item:/, '').replace(/ \(base\)$/i, '').replace(/[_\s]+/g, ' ').toLowerCase()}`;

/** The held item's catalog row: by key, else by its legacy `item:` name; undefined for an item the catalog does not hold. */
export function catalogEntryOf(itemId: string, catalog: GearCatalog): EquipmentCatalogEntryDto | undefined {
  return catalog.get(itemId) ?? (itemId.startsWith('item:') ? catalog.get(legacyName(itemId)) : undefined);
}

export function gearKind(itemId: string, catalog: GearCatalog): GearKind {
  if (itemId.startsWith(CUSTOM_PREFIX)) {
    return 'custom';
  }
  const entry = catalogEntryOf(itemId, catalog);
  if (!entry) {
    return 'unknown';
  }
  const has = (wanted: string[]) => entry.types.some((tag) => wanted.includes(tag));
  // First hit wins, in the Market's order: magic first, so a magic sword is a magic item.
  if (entry.category === 'MagicItems' || has(MAGIC_MARKER_TAGS) || has(MAGIC_KIND_TAGS)) return 'magicItem';
  if (has(['Barding'])) return 'gear';
  if (has(AMMUNITION_TAGS)) return 'weapon';
  if (has(['Shield', 'Armor'])) return 'armor';
  if (has(['Weapon'])) return 'weapon';
  return 'gear';
}

/**
 * A row that takes no slot but is worn: a container (the engine weighs it as one, or the catalog tags it
 * `Container`: a backpack, a belt pouch, a bandolier), or a record tagged with a slotless body place of the data
 * (clothing, a tattoo). A rope or a potion is none of these.
 * shortcut: every `Container` record counts, so a chest, a barrel or a mount is worn too; the data marks no
 * difference (CODEX-56, needs-todd); narrow it when the data or a ruling gives one.
 */
export function isSlotlessWearable(row: GearRow, catalog: GearCatalog): boolean {
  if (row.held.slot !== 'none') {
    return false;
  }
  if (row.isContainer) {
    return true;
  }
  const tags = catalogEntryOf(row.held.itemId, catalog)?.types ?? [];
  return tags.includes('Container') || tags.some((tag) => SLOTLESS_WEAR_TAGS.includes(tag));
}
