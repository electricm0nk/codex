import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import type { ContainerLoadDto } from '../boundary/loadSavedCharacterDetail';
import { assert, assertEqual } from '../testSupport/asserts';
import { gearPlaces } from './gearPlaces';
import { OneTimeMoveNote, oneTimeMoves, runOneTimeMove } from './gearOneTimeMove';
import { gearScreenModel, type GearModel, type GearRow } from './gearScreenModel';
import type { WearCalls } from './gearWear';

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
  const calls: WearCalls = {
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
    const throwing: WearCalls = { ...rec.calls, move: async () => Promise.reject(new Error('disk full')) };
    const result = await runOneTimeMove(modelOf(WITH_BAG), slotlessWearable, throwing);
    assertEqual(result.lines.join(' | '), 'Short Sword: not moved. disk full', 'thrown: the note carries the message');
  }

  // 7. The note: a list of the lines and a Close button; nothing when there is nothing to say.
  {
    const noop = () => undefined;
    const markup = renderToStaticMarkup(createElement(OneTimeMoveNote, { lines: ['Short Sword: moved into Sack.'], onClose: noop }));
    assert(markup.includes('data-testid="gear-one-time-move-note"') && markup.includes('Short Sword: moved into Sack.'), 'note: renders each line');
    assert(/<button[^>]*data-testid="gear-one-time-move-close"[^>]*>Close<\/button>/.test(markup), 'note: has a Close button');
    assertEqual(renderToStaticMarkup(createElement(OneTimeMoveNote, { lines: [], onClose: noop })), '', 'note: renders nothing with no lines');
  }

  console.log('gearOneTimeMove.test.ts: 7 cases passed');
})().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
