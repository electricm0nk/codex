import type { CopyKeyDto } from '../boundary/listHeldEquipment';
import type { GearRow } from './gearScreenModel';

/**
 * Where a held row lives on the gear screen: one place per row, and the three tabs render from it.
 * - `worn`: in a slot, or equipped, and not a container.
 * - `pack`: a worn or carried container (a header on Pack), or inside one, at any depth.
 * - `stash`: not carried, or inside a container whose outermost container is not carried.
 * - `looseWearable`: carried in no container, and a slotless wearable; it stays where it is (`decisions.md` D-10).
 * - `toMove`: carried in no container and not a slotless wearable (a carried sword too: it is not worn), or inside a container no row reaches the outside from;
 *   it belongs in a container or the Stash.
 */
export type GearPlace = 'worn' | 'pack' | 'stash' | 'looseWearable' | 'toMove';

export type GearTab = 'loadout' | 'pack' | 'stash';

export const GEAR_TABS: ReadonlyArray<{ tab: GearTab; label: string }> = [
  { tab: 'loadout', label: 'Loadout' },
  { tab: 'pack', label: 'Pack' },
  { tab: 'stash', label: 'Stash' },
];

/** The tab a place shows on. A `toMove` row shows on Pack, marked, until it is moved. */
export function tabOfPlace(place: GearPlace): GearTab {
  switch (place) {
    case 'worn':
    case 'looseWearable':
      return 'loadout';
    case 'pack':
    case 'toMove':
      return 'pack';
    case 'stash':
      return 'stash';
  }
}

/** The tab row's arrow, Home and End keys; null for any other key. */
export function tabKeyStep(tab: GearTab, key: string): GearTab | null {
  const index = GEAR_TABS.findIndex((candidate) => candidate.tab === tab);
  const count = GEAR_TABS.length;
  const to = key === 'ArrowRight' ? (index + 1) % count : key === 'ArrowLeft' ? (index + count - 1) % count : key === 'Home' ? 0 : key === 'End' ? count - 1 : null;
  return to === null ? null : GEAR_TABS[to].tab;
}

const sameCopy = (a: CopyKeyDto, b: CopyKeyDto) => a.itemId === b.itemId && a.bonus === b.bonus && a.ordinal === b.ordinal;

/**
 * The place of every row, by row id. `slotlessWearable` is the data rule for a slotless wearable, such as a belt
 * pouch; without it no carried row stays loose.
 */
export function gearPlaces(rows: ReadonlyArray<GearRow>, slotlessWearable: (row: GearRow) => boolean = () => false): Map<string, GearPlace> {
  const ownerOf = (copy: CopyKeyDto) => rows.find((row) => row.held.copies.some((candidate) => sameCopy(candidate, copy)));
  // The outermost row a row sits in (itself when it is in no container); null for a missing container or a cycle.
  const outermost = (row: GearRow): GearRow | null => {
    const seen = new Set<GearRow>();
    let at = row;
    while (at.held.location.kind === 'inside') {
      if (seen.has(at)) {
        return null;
      }
      seen.add(at);
      const owner = ownerOf(at.held.location.container);
      if (!owner) {
        return null;
      }
      at = owner;
    }
    return at;
  };
  const placeOf = (row: GearRow): GearPlace => {
    const kind = row.held.location.kind;
    if (kind === 'inside') {
      const top = outermost(row);
      return top === null ? 'toMove' : top.held.location.kind === 'notCarried' ? 'stash' : 'pack';
    }
    if (kind === 'notCarried') {
      return 'stash';
    }
    if (row.isContainer) {
      return 'pack';
    }
    if (kind === 'slot' || kind === 'equipped') {
      return 'worn';
    }
    return row.held.slot === 'none' && slotlessWearable(row) ? 'looseWearable' : 'toMove';
  };
  return new Map(rows.map((row) => [row.id, placeOf(row)]));
}
