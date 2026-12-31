import type { LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { isSlotlessWearable, type GearCatalog } from './gearKind';
import { mostRoom } from './gearMoves';
import { gearPlaces } from './gearPlaces';
import { gearScreenModel, type GearContext, type GearModel, type GearRow } from './gearScreenModel';
import { find, type WearCalls } from './gearWear';

/**
 * The one-time move (`decisions.md` D-10, D-11; `technical-design.md` §2.6): when the sheet opens, each row whose
 * place is "to move" goes into the carried container with the most room (`mostRoom`), else to the Stash. "Once" is
 * held by the data: after the move no row is "to move", so the next open finds nothing and shows no note.
 */
export interface OneTimeMove {
  row: GearRow;
  to: LocationDto;
  /** The new place, as the note says it: "into Sack", "to the Stash". */
  where: string;
}

/** The moves to make, in held order. Planned from one read of the engine's loads; capacity never blocks (the `over` tag shows it). */
export function oneTimeMoves(model: GearModel, slotlessWearable: (row: GearRow) => boolean): OneTimeMove[] {
  const places = gearPlaces(model.rows, slotlessWearable);
  return model.rows
    .filter((row) => places.get(row.id) === 'toMove')
    .map((row) => {
      const pick = mostRoom(model, row);
      return pick.kind === 'container' ? { row, to: pick.to, where: `into ${pick.container.label}` } : { row, to: { kind: 'notCarried' }, where: 'to the Stash' };
    });
}

/** The move's calls: `move` writes without reloading the sheet; `refresh` reloads it once, after the last write. */
export interface OneTimeMoveCalls extends WearCalls {
  refresh: () => Promise<void>;
  /** True once the sheet is closed: the move sends no further write, and the items left stay "to move" for the next open. */
  stopped?: () => boolean;
}

/**
 * Makes the moves one call at a time, reading the held list again after each so no copy key is reused. A refused or
 * failed move does not stop the others; it is named in the note with the message, and the item stays "to move"
 * (Pack shows it under Not packed). The sheet reloads once, after the last move. Resolves to the note's lines: none
 * when nothing was to move.
 */
export async function runOneTimeMove(model: GearModel, slotlessWearable: (row: GearRow) => boolean, calls: OneTimeMoveCalls): Promise<{ lines: string[] }> {
  const moves = oneTimeMoves(model, slotlessWearable);
  let list = model.rows.map((row) => row.held);
  const lines: string[] = [];
  for (const [index, move] of moves.entries()) {
    if (calls.stopped?.()) {
      break;
    }
    const now = find(list, move.row, move.row.held.location);
    let refusal: string | null;
    if (!now) {
      refusal = 'It is no longer where it was.';
    } else {
      try {
        refusal = await calls.move(now.copies[0], move.to);
      } catch (cause: unknown) {
        refusal = cause instanceof Error ? cause.message : String(cause);
      }
      try {
        list = await calls.reread();
      } catch (cause: unknown) {
        // The write is saved; the list cannot be read, so no further write is sent on a list that may be stale.
        lines.push(refusal === null ? `${move.row.label}: moved ${move.where}.` : `${move.row.label}: not moved. ${refusal}`);
        lines.push(`The held list could not be read again: ${cause instanceof Error ? cause.message : String(cause)}. The ${moves.length - index - 1} items left are not moved; they move the next time the sheet opens.`);
        break;
      }
    }
    lines.push(refusal === null ? `${move.row.label}: moved ${move.where}.` : `${move.row.label}: not moved. ${refusal}`);
  }
  if (moves.length > 0 && !calls.stopped?.()) {
    try {
      await calls.refresh();
    } catch (cause: unknown) {
      // The moves are saved; the note still says where each item went.
      lines.push(`The sheet did not reload: ${cause instanceof Error ? cause.message : String(cause)}`);
    }
  }
  return { lines };
}

/** What the sheet shows in place of its tabs while the move runs at the open: a loading note, so the open waits for it. */
export const ONE_TIME_MOVE_LOADING = 'Loading: putting loose items away…';

/** The view while the move runs: the loading note and a Close button, so the character can be closed at any time. */
export function OneTimeMovePending(props: { onClose: () => void }) {
  return (
    <div style={{ padding: '1.25rem' }}>
      <p style={{ color: 'var(--color-text-muted)' }}>{ONE_TIME_MOVE_LOADING}</p>
      <button type="button" data-testid="one-time-move-pending-close" onClick={props.onClose}>
        Close
      </button>
    </div>
  );
}

/**
 * The move at the open, inside the load: reads the held list and the gear catalog (the slotless-wearable rule), plans
 * from them and runs {@link runOneTimeMove}. The sheet shows {@link ONE_TIME_MOVE_LOADING} until this resolves, so no
 * tab is clicked while the move writes or reloads; a load whose move is saved sends no write and no reload.
 */
export async function oneTimeMoveAtOpen(
  reads: { held: () => Promise<PlacedEquipmentCopyDto[]>; catalog: () => Promise<GearCatalog> },
  context: GearContext,
  calls: OneTimeMoveCalls,
  slotlessWearable: (row: GearRow, catalog: GearCatalog) => boolean = isSlotlessWearable,
): Promise<{ lines: string[] }> {
  let held: PlacedEquipmentCopyDto[];
  let catalog: GearCatalog;
  try {
    [held, catalog] = await Promise.all([reads.held(), reads.catalog()]);
  } catch (cause: unknown) {
    return { lines: [`Loose items were not moved: ${cause instanceof Error ? cause.message : String(cause)}. They move the next time the sheet opens.`] };
  }
  return runOneTimeMove(gearScreenModel(held, context), (row) => slotlessWearable(row, catalog), calls);
}

/** The note after the move: each item and its new place, or why it did not move. Close hides it; the items stay moved. */
export function OneTimeMoveNote(props: { lines: ReadonlyArray<string>; onClose: () => void }) {
  if (props.lines.length === 0) {
    return null;
  }
  return (
    <div role="status" data-testid="gear-one-time-move-note" style={{ border: '1px solid #c9c2b0', borderRadius: 4, fontSize: '0.8rem', margin: '0 0 0.5rem', padding: '0.4rem 0.6rem' }}>
      <div style={{ fontWeight: 700 }}>Loose items were put away</div>
      <ul style={{ margin: '0.2rem 0', paddingLeft: '1.2rem' }}>
        {props.lines.map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
      <button type="button" data-testid="gear-one-time-move-close" onClick={props.onClose}>
        Close
      </button>
    </div>
  );
}
