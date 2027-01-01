import type { BodySlotDto } from '../boundary/listHeldEquipment';
import { placesOf, WORN_SLOTS, type GearModel } from './gearScreenModel';

/** One numbered dot on the Loadout figure: a place of a body slot, at (x, y) in the figure's 100 × 200 view box. */
export interface FigureDot {
  number: number;
  slot: BodySlotDto;
  /** 0, or 1 for the Ring's second place. */
  place: number;
  x: number;
  y: number;
}

/** One row of the slot table: the dot's number, the slot's label, and the item in that place, or null when open. */
export interface LoadoutSlot extends FigureDot {
  label: string;
  item: string | null;
  inUse: boolean;
}

// Where each body slot sits on the figure (x across, y down; the figure faces the reader, so its main hand is on the
// reader's left). "No slot" has no dot: worn slotless items are rows after the table (`decisions.md` D-13).
const POSITION: Partial<Record<BodySlotDto, ReadonlyArray<readonly [number, number]>>> = {
  head: [[50, 7]],
  headband: [[37, 15]],
  eyes: [[60, 19]],
  neck: [[50, 35]],
  shoulders: [[27, 44]],
  armor: [[64, 56]],
  chest: [[40, 62]],
  body: [[52, 80]],
  belt: [[50, 100]],
  wrist: [[80, 90]],
  shield: [[92, 102]],
  hands: [[24, 106]],
  wield_main: [[11, 118]],
  wield_off: [[89, 118]],
  wield_two_handed: [[50, 120]],
  ring: [
    [13, 132],
    [87, 132],
  ],
  feet: [[50, 190]],
};

/** Every dot, numbered from 1 in `WORN_SLOTS` order, one per place of each body slot (the Ring two). */
export const FIGURE_DOTS: ReadonlyArray<FigureDot> = WORN_SLOTS.filter(({ slot }) => slot !== 'none')
  .flatMap(({ slot }) => (POSITION[slot] ?? []).slice(0, placesOf(slot)).map(([x, y], place) => ({ slot, place, x, y })))
  .map((dot, index) => ({ ...dot, number: index + 1 }));

/** The slot table: each dot with what is worn there. A slot's items fill its places in the order the model lists them, one per copy. */
export function loadoutSlots(model: GearModel): LoadoutSlot[] {
  const wornIn = (slot: BodySlotDto): string[] =>
    model.tree
      .filter((section) => section.location.kind === 'slot' && section.location.slot === slot)
      .flatMap((section) => section.items)
      .flatMap((item) => item.row.held.copies.map(() => item.row.label));
  return FIGURE_DOTS.map((dot) => {
    const base = WORN_SLOTS.find((row) => row.slot === dot.slot)!.label;
    const item = wornIn(dot.slot)[dot.place] ?? null;
    return { ...dot, label: placesOf(dot.slot) > 1 ? `${base} ${dot.place + 1}` : base, item, inUse: item !== null };
  });
}
