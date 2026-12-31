import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import type { ContainerLoadDto } from '../boundary/loadSavedCharacterDetail';
import { assert, assertEqual } from '../testSupport/asserts';
import { gearPlaces } from './gearPlaces';
import type { GearCatalog } from './gearKind';
import { ONE_TIME_MOVE_LOADING, OneTimeMoveNote, OneTimeMovePending, oneTimeMoveAtOpen, oneTimeMoves, runOneTimeMove, type OneTimeMoveCalls } from './gearOneTimeMove';
import { gearScreenModel, type GearModel, type GearRow } from './gearScreenModel';

// The one-time move (`decisions.md` D-10, D-11): when the gear tabs open, every row carried in no container that is
// not a slotless wearable moves into the carried container with the most room, else to the Stash, and a note names
// each item and its new place. The move command here is a recorder over a held list it really changes.

const key = (itemId: string): CopyKeyDto => ({ itemId, bonus: 0, ordinal: 0 });
const idOf = (name: string) => `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
function held(name: string, location: LocationDto, slot: BodySlotDto = location.kind === 'slot' ? location.slot : 'none'): PlacedEquipmentCopyDto {
  const itemId = idOf(name);
  return { itemId, name, baseName: name, bonus: 0, activeState: 'SelectedInactive', slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
}
const load = (name: string, contentsLbs: number, lbs: number): ContainerLoadDto => ({ copy: key(idOf(name)), contentsLbs, capacity: { kind: 'pounds', lbs }, over: contentsLbs > lbs });
const where = (location: LocationDto): string => (location.kind === 'slot' ? `slot:${location.slot}` : location.kind === 'inside' ? `inside:${location.container.itemId}` : location.kind);

function recorder(start: PlacedEquipmentCopyDto[], refuse: Record<string, string> = {}) {
  let list = start.map((row) => ({ ...row }));
  const log: string[] = [];
  const calls: OneTimeMoveCalls = {
    refresh: async () => undefined,
    move: async (copy, to) => {
      const at = list.find((row) => row.copies.some((candidate) => candidate.itemId === copy.itemId));
      log.push(`${at?.name ?? copy.itemId} -> ${where(to)}`);
      if (at && refuse[at.name] !== undefined) {
        return refuse[at.name];
      }
      list = list.map((row) => (row === at ? { ...row, location: to } : row));
      return null;
    },
    reread: async () => list.map((row) => ({ ...row })),
  };
  return { calls, log, now: () => list };
}

// The data rule for a slotless wearable, as `isSlotlessWearable` gives it: here the pouch and the outfit.
const slotlessWearable = (row: GearRow) => row.held.name === 'Belt Pouch' || row.held.name === 'Outfit';
// The pouch here is a slotless wearable the engine gives no container load, so it is no place to put things.
const LOADS = [load('Sack', 2, 30)];
const modelOf = (rows: PlacedEquipmentCopyDto[], loads: ContainerLoadDto[] = LOADS): GearModel => gearScreenModel(rows, { perItem: [], containerLoads: loads });
const placeOf = (list: PlacedEquipmentCopyDto[], name: string) => where(list.find((row) => row.name === name)!.location);

const WITH_BAG = [
  held('Longsword', { kind: 'slot', slot: 'wield_main' }),
  held('Short Sword', { kind: 'carried' }, 'wield_main'),
  held('Belt Pouch', { kind: 'carried' }),
  held('Outfit', { kind: 'carried' }),
  held('Sack', { kind: 'carried' }),
];

void (async () => {
  // 1. The loose second sword is "to move" (it takes a slot but is not worn); the pouch and the outfit are not.
  {
    const model = modelOf(WITH_BAG);
    const places = gearPlaces(model.rows, slotlessWearable);
    const placeById = (name: string) => places.get(model.rows.find((row) => row.held.name === name)!.id);
    assertEqual(placeById('Short Sword'), 'toMove', 'a carried sword in no container is to move');
    assertEqual(placeById('Outfit'), 'looseWearable', 'a carried slotless wearable stays');
    const planned = oneTimeMoves(model, slotlessWearable);
    assertEqual(planned.map((move) => `${move.row.held.name} -> ${where(move.to)}`).join('; '), 'Short Sword -> inside:item:sack', 'one move planned: the sword into the bag with the most room');
  }

  // 2. With one carried bag: one move (the sword into the bag), the pouch untouched, a note naming the sword and the bag.
  {
    const rec = recorder(WITH_BAG);
    const result = await runOneTimeMove(modelOf(WITH_BAG), slotlessWearable, rec.calls);
    assertEqual(rec.log.join('; '), 'Short Sword -> inside:item:sack', 'bag: one call, the sword into the bag');
    assertEqual(placeOf(rec.now(), 'Belt Pouch'), 'carried', 'bag: the pouch is untouched');
    assertEqual(placeOf(rec.now(), 'Outfit'), 'carried', 'bag: the outfit is untouched');
    assertEqual(result.lines.join(' | '), 'Short Sword: moved into Sack.', 'bag: the note names the sword and the bag');

    // 3. Running it again on the result: no moves, no note.
    const again = recorder(rec.now());
    const second = await runOneTimeMove(modelOf(rec.now()), slotlessWearable, again.calls);
    assertEqual(again.log.length, 0, 'second run: no move');
    assertEqual(second.lines.length, 0, 'second run: no note');
  }

  // 4. The same character with no bag: the sword goes to the Stash; the pouch still stays.
  {
    const noBag = WITH_BAG.filter((row) => row.name !== 'Sack');
    const rec = recorder(noBag);
    const result = await runOneTimeMove(modelOf(noBag), slotlessWearable, rec.calls);
    assertEqual(rec.log.join('; '), 'Short Sword -> notCarried', 'no bag: the sword goes to the Stash');
    assertEqual(placeOf(rec.now(), 'Belt Pouch'), 'carried', 'no bag: the pouch is untouched');
    assertEqual(result.lines.join(' | '), 'Short Sword: moved to the Stash.', 'no bag: the note names the Stash');
    const after = recorder(rec.now());
    assertEqual((await runOneTimeMove(modelOf(rec.now()), slotlessWearable, after.calls)).lines.length, 0, 'no bag: a second run has no note');
  }

  // 5. A blocked move: the item is in the note with the backend's message, and it stays "to move" (on Pack, Not packed).
  {
    const rows = [...WITH_BAG, held('Rope', { kind: 'carried' })];
    const rec = recorder(rows, { 'Short Sword': 'Blocked: Sack is sealed' });
    const result = await runOneTimeMove(modelOf(rows), slotlessWearable, rec.calls);
    assertEqual(rec.log.join('; '), 'Short Sword -> inside:item:sack; Rope -> inside:item:sack', 'blocked: the other moves still go ahead');
    assertEqual(result.lines.join(' | '), 'Short Sword: not moved. Blocked: Sack is sealed | Rope: moved into Sack.', 'blocked: the note names the item and the message');
    const after = modelOf(rec.now());
    assertEqual(gearPlaces(after.rows, slotlessWearable).get(after.rows.find((row) => row.held.name === 'Short Sword')!.id), 'toMove', 'blocked: the sword is still to move, so Pack shows it as Not packed');
  }

  // 6. A call that throws is a failed move too, named with its message.
  {
    const rec = recorder(WITH_BAG);
    const throwing: OneTimeMoveCalls = { ...rec.calls, move: async () => Promise.reject(new Error('disk full')) };
    const result = await runOneTimeMove(modelOf(WITH_BAG), slotlessWearable, throwing);
    assertEqual(result.lines.join(' | '), 'Short Sword: not moved. disk full', 'thrown: the note carries the message');
  }

  // 8. Three items to move, one refused: three writes, a re-read of the held list after each, and one sheet reload,
  // after the last write; the refused item is in the note and the others still move.
  {
    const rows = [...WITH_BAG, held('Rope', { kind: 'carried' }), held('Torch', { kind: 'carried' })];
    const rec = recorder(rows, { Rope: 'Blocked: Sack is sealed' });
    const order: string[] = [];
    const calls = {
      move: async (copy: CopyKeyDto, to: LocationDto) => {
        order.push('write');
        return rec.calls.move(copy, to);
      },
      reread: async () => {
        order.push('reread');
        return rec.calls.reread();
      },
      refresh: async () => {
        order.push('reload');
      },
    };
    const result = await runOneTimeMove(modelOf(rows), slotlessWearable, calls);
    assertEqual(order.join(' '), 'write reread write reread write reread reload', 'three moves: a write and a re-read each, one reload after the last');
    assertEqual(
      result.lines.join(' | '),
      'Short Sword: moved into Sack. | Rope: not moved. Blocked: Sack is sealed | Torch: moved into Sack.',
      'three moves: the refused item is named and does not stop the others',
    );
    const none: string[] = [];
    await runOneTimeMove(modelOf(WITH_BAG.slice(0, 1)), slotlessWearable, { ...calls, refresh: async () => void none.push('reload') });
    assertEqual(none.length, 0, 'nothing to move: no reload');

    // A reload that fails leaves the moves saved and the note whole, with one line for the reload.
    const again = recorder(rows);
    const failed = await runOneTimeMove(modelOf(rows), slotlessWearable, { ...again.calls, refresh: async () => Promise.reject(new Error('read failed')) });
    assertEqual(failed.lines.at(-1), 'The sheet did not reload: read failed', 'failed reload: named in the note');
    assertEqual(failed.lines.length, 4, 'failed reload: the three item lines stay');
  }

  // 7. The note: a list of the lines and a Close button; nothing when there is nothing to say.
  {
    const noop = () => undefined;
    const markup = renderToStaticMarkup(createElement(OneTimeMoveNote, { lines: ['Short Sword: moved into Sack.'], onClose: noop }));
    assert(markup.includes('data-testid="gear-one-time-move-note"') && markup.includes('Short Sword: moved into Sack.'), 'note: renders each line');
    assert(/<button[^>]*data-testid="gear-one-time-move-close"[^>]*>Close<\/button>/.test(markup), 'note: has a Close button');
    assertEqual(renderToStaticMarkup(createElement(OneTimeMoveNote, { lines: [], onClose: noop })), '', 'note: renders nothing with no lines');
  }

  // 9. A character whose move is saved: a later load's first Gear visit plans from the saved list and sends no write
  // and asks for no sheet reload.
  {
    const rec = recorder(WITH_BAG);
    await runOneTimeMove(modelOf(WITH_BAG), slotlessWearable, rec.calls);
    const order: string[] = [];
    const later = await runOneTimeMove(modelOf(rec.now()), slotlessWearable, {
      move: async () => (order.push('write'), null),
      reread: async () => (order.push('reread'), rec.now()),
      refresh: async () => void order.push('reload'),
    });
    assertEqual(order.join(' '), '', 'move saved: the next load sends no write, no re-read and no reload');
    assertEqual(later.lines.length, 0, 'move saved: no note');
  }

  // 10. The move runs at the open, inside the load: the open reads the held list and the catalog, plans from them, and
  // resolves only after the last write and the reload. The sheet shows its loading note until then, so no tab can be
  // clicked while the move writes or reloads, and the first Gear visit holds no write.
  {
    const rec = recorder(WITH_BAG);
    const order: string[] = [];
    const catalog = new Map() as GearCatalog;
    const opened = await oneTimeMoveAtOpen(
      {
        held: async () => (order.push('held'), rec.now()),
        catalog: async () => (order.push('catalog'), catalog),
      },
      { perItem: [], containerLoads: LOADS },
      {
        move: async (copy, to) => (order.push('write'), rec.calls.move(copy, to)),
        reread: async () => (order.push('reread'), rec.calls.reread()),
        refresh: async () => void order.push('reload'),
      },
      (row, given) => given === catalog && slotlessWearable(row),
    );
    order.push('sheet shown');
    assertEqual(order.join(' '), 'held catalog write reread reload sheet shown', 'at the open: the reads, the write and the reload all end before the sheet shows');
    assertEqual(opened.lines.join(' | '), 'Short Sword: moved into Sack.', 'at the open: the note names the sword and the bag');

    // A load whose move is saved: the open reads and plans, and sends no write and no reload.
    const later: string[] = [];
    const again = await oneTimeMoveAtOpen(
      { held: async () => rec.now(), catalog: async () => catalog },
      { perItem: [], containerLoads: LOADS },
      { move: async () => (later.push('write'), null), reread: async () => (later.push('reread'), rec.now()), refresh: async () => void later.push('reload') },
      (row) => slotlessWearable(row),
    );
    assertEqual(later.join(' '), '', 'at the open, move saved: no write, no re-read, no reload');
    assertEqual(again.lines.length, 0, 'at the open, move saved: no note');

    // The note the sheet shows while the move runs is a loading note, so the open waits for it.
    assert(/^Loading\b[^\n]{0,60}[….]$/.test(ONE_TIME_MOVE_LOADING), `the open's note while the move runs is a loading note: '${ONE_TIME_MOVE_LOADING}'`);
  }

  // 11. A failed move at the open ends with a note, never a rejection with none (a thrown read of the held list or of the
  // catalog moves nothing; a thrown read after a saved write names the saved item and the ones left for the next open).
  {
    const catalog = new Map() as GearCatalog;
    const ctx = { perItem: [], containerLoads: LOADS };
    const rec0 = recorder(WITH_BAG);
    const readFailed = await oneTimeMoveAtOpen({ held: async () => { throw new Error('held read failed'); }, catalog: async () => catalog }, ctx, rec0.calls, slotlessWearable);
    assert(readFailed.lines.length === 1 && readFailed.lines[0].includes('held read failed') && /not moved/i.test(readFailed.lines[0]) && /next time|again|next open/i.test(readFailed.lines[0]), `held read thrown: one plain note: ${readFailed.lines.join('|')}`);
    const catFailed = await oneTimeMoveAtOpen({ held: async () => rec0.now(), catalog: async () => { throw new Error('catalog failed'); } }, ctx, rec0.calls, slotlessWearable);
    assert(catFailed.lines.length === 1 && catFailed.lines[0].includes('catalog failed'), 'catalog read thrown: one note');
    assertEqual(rec0.log.length, 0, 'failed reads: no write was sent');

    const two = [...WITH_BAG, held('Dagger', { kind: 'carried' }, 'wield_off')];
    const rec = recorder(two);
    const afterSave = await oneTimeMoveAtOpen({ held: async () => rec.now(), catalog: async () => catalog }, ctx, {
      ...rec.calls,
      reread: async () => { throw new Error('reread failed'); },
    }, slotlessWearable);
    assert(afterSave.lines.some((line) => line.includes('moved') && !line.includes('not moved')), `reread thrown: the saved item is named as moved: ${afterSave.lines.join('|')}`);
    assert(afterSave.lines.some((line) => line.includes('reread failed')), 'reread thrown: the message is shown');
    assertEqual(rec.log.length, 1, 'reread thrown: no further write is sent on a list that is not read');

    const writeThrown = await oneTimeMoveAtOpen({ held: async () => rec0.now(), catalog: async () => catalog }, ctx, { ...rec0.calls, move: async () => { throw new Error('write failed'); } }, slotlessWearable);
    assert(writeThrown.lines.some((line) => line.includes('not moved') && line.includes('write failed')), 'write thrown: named');
  }

  // 12. While the move is pending the sheet shows the loading note and a Close control that closes the character.
  {
    let closed = 0;
    const el = OneTimeMovePending({ onClose: () => void (closed += 1) });
    const markup = renderToStaticMarkup(el);
    assert(markup.includes(ONE_TIME_MOVE_LOADING), 'pending: the loading note shows');
    assert(/<button[^>]*data-testid="one-time-move-pending-close"[^>]*>Close<\/button>/.test(markup), 'pending: has a Close button');
    const button = (el.props.children as unknown[]).flat().find((child) => (child as { type?: string })?.type === 'button') as { props: { onClick: () => void } };
    button.props.onClick();
    assertEqual(closed, 1, 'pending: Close calls the close it is given');
  }

  // 13. A closed sheet stops the move before the next write; the saved writes stay and the rest is left for the next open.
  {
    const two = [...WITH_BAG, held('Dagger', { kind: 'carried' }, 'wield_off')];
    const rec = recorder(two);
    let stop = false;
    const stopped = await runOneTimeMove(modelOf(two), slotlessWearable, { ...rec.calls, move: async (c, t) => { const r = await rec.calls.move(c, t); stop = true; return r; }, stopped: () => stop });
    assertEqual(rec.log.length, 1, 'closed: one write, then the move stops');
    assertEqual(stopped.lines.length, 1, 'closed: only the saved item is named');
  }

  console.log('gearOneTimeMove.test.ts: 13 cases passed');
})().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
