import type { CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { putBack, wearPlan, type GearMove } from './gearMoves';
import { gearScreenModel, type GearModel, type GearRow } from './gearScreenModel';

/** The move command and the held list, as the gear screen has them. */
export interface WearCalls {
  /** One move; resolves to the refusal, word for word, or null when it saved. */
  move: (copy: CopyKeyDto, to: LocationDto, quantity?: number) => Promise<string | null>;
  reread: () => Promise<PlacedEquipmentCopyDto[]>;
}

/** The ring question (both places in use), or the wear done: the refusal (with what is where, when a put-back failed too) and the note naming what came off. */
export type WearResult = { kind: 'ask'; rings: GearRow[] } | { kind: 'done'; refusal: string | null; note: string | null };

const sameCopy = (a: CopyKeyDto, b: CopyKeyDto) => a.itemId === b.itemId && a.bonus === b.bonus && a.ordinal === b.ordinal;

function sameLocation(a: LocationDto, b: LocationDto): boolean {
  if (a.kind === 'slot' && b.kind === 'slot') {
    return a.slot === b.slot;
  }
  if (a.kind === 'inside' && b.kind === 'inside') {
    return sameCopy(a.container, b.container);
  }
  return a.kind === b.kind;
}

/** `row`'s stack in a freshly read held list, at `at` when given: the one holding its first copy, else the same item by name. */
export function find(list: PlacedEquipmentCopyDto[], row: GearRow, at?: LocationDto): PlacedEquipmentCopyDto | undefined {
  const same = list.filter((held) => held.itemId === row.held.itemId && held.bonus === row.held.bonus && held.name === row.held.name && (!at || sameLocation(held.location, at)));
  return same.find((held) => held.copies.some((copy) => sameCopy(copy, row.held.copies[0]))) ?? same[0];
}

/**
 * The screen's wear (D-5 to D-8): makes `wearPlan`'s moves one call at a time, reading the held list again after each
 * call, so no copy key is reused across calls. A refused or failed call stops the wear: the items already moved go
 * back, last first, and the result carries the message; if a put-back fails too, it says what is where now.
 */
export async function wearItem(model: GearModel, row: GearRow, calls: WearCalls, takeOff?: GearRow): Promise<WearResult> {
  const plan = wearPlan(model, row, takeOff);
  if (plan.kind === 'ask') {
    return plan;
  }
  if (plan.kind === 'none') {
    return { kind: 'done', refusal: plan.reason, note: null };
  }
  let list = model.rows.map((candidate) => candidate.held);
  // One move of `move.row`, found where it is now (`at`); a stack that grew there moves only the pieces planned.
  const make = async (move: GearMove, at: LocationDto): Promise<string | null> => {
    const now = find(list, move.row, at);
    if (!now) {
      return `${move.row.label} is no longer where it was, so nothing more moved.`;
    }
    const quantity = move.quantity ?? (now.quantity !== move.row.held.quantity ? move.row.held.quantity : undefined);
    let refusal: string | null;
    try {
      refusal = await calls.move(now.copies.find((copy) => sameCopy(copy, move.row.held.copies[0])) ?? now.copies[0], move.to, quantity);
    } catch (cause: unknown) {
      refusal = cause instanceof Error ? cause.message : String(cause);
    }
    list = await calls.reread();
    return refusal;
  };
  const done: GearMove[] = [];
  for (const move of plan.moves) {
    const refusal = await make(move, move.row.held.location);
    if (refusal === null) {
      done.push(move);
      continue;
    }
    const failed: string[] = [];
    for (const back of putBack(done)) {
      const moved = done.find((candidate) => candidate.row === back.row)!;
      const again = await make(back, moved.to);
      if (again !== null) {
        failed.push(again);
      }
    }
    if (failed.length === 0) {
      return { kind: 'done', refusal, note: null };
    }
    const after = gearScreenModel(list, { perItem: [], containerLoads: model.containerLoads });
    const whereNow = [...done.map((move) => move.row), row].map((moved) => {
      const now = find(list, moved);
      return `${moved.label}: ${now ? after.rows.find((candidate) => candidate.held === now)!.locationLabel : 'not found'}`;
    });
    return { kind: 'done', refusal: `${refusal} Putting back failed: ${failed.join(' ')} Now: ${whereNow.join('; ')}.`, note: null };
  }
  const note = plan.cameOff.length === 0 ? null : `Took off ${plan.cameOff.map((off) => off.label).join(', ')}; moved to ${row.locationLabel}.`;
  return { kind: 'done', refusal: null, note };
}
