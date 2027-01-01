import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import type { BodySlotDto, CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { assert, assertEqual } from '../testSupport/asserts';
import { GearPanels } from './GearScreen';
import { gearScreenModel, type GearModel, type GearRow } from './gearScreenModel';
import { wearItem, type WearCalls, type WearResult } from './gearWear';

// The gear screen's wear action: it makes the move rules' moves with the move command, one call at a time, reading
// the held list again after each; a refused call puts back what already moved and returns the backend's message.
// The move command here is a recorder over a small held list that it really changes, so each re-read sees the moves.

function key(itemId: string, ordinal = 0): CopyKeyDto {
  return { itemId, bonus: 0, ordinal };
}

function held(name: string, location: LocationDto, slot: BodySlotDto = location.kind === 'slot' ? location.slot : 'none'): PlacedEquipmentCopyDto {
  const itemId = `item:${name.toLowerCase().replace(/[^a-z]+/g, '_')}`;
  const activeState = location.kind === 'slot' || location.kind === 'equipped' ? 'EquippedActive' : location.kind === 'notCarried' ? 'Absent' : 'SelectedInactive';
  return { itemId, name, baseName: name, bonus: 0, activeState, slot, location, ordinal: 0, quantity: 1, copies: [key(itemId)], baseQuantity: 1 };
}

const where = (location: LocationDto): string => (location.kind === 'slot' ? `slot:${location.slot}` : location.kind === 'inside' ? `inside:${location.container.itemId}` : location.kind);

/** A recorder for the move command over `start`: logs each call, moves the copy, and refuses the calls numbered in `refuse` (1 = the first) with that message. */
function recorder(start: PlacedEquipmentCopyDto[], refuse: Record<number, string> = {}) {
  let list = start.map((row) => ({ ...row }));
  const log: string[] = [];
  const calls: WearCalls = {
    move: async (copy, to) => {
      const at = list.find((row) => row.copies.some((candidate) => candidate.itemId === copy.itemId && candidate.ordinal === copy.ordinal));
      const call = `${at?.name ?? copy.itemId} -> ${where(to)}`;
      log.push(call);
      const refusal = refuse[log.length];
      if (refusal !== undefined) {
        return refusal;
      }
      list = list.map((row) => (row === at ? { ...row, location: to } : row));
      return null;
    },
    reread: async () => list.map((row) => ({ ...row })),
  };
  return { calls, log, now: () => list };
}

const modelOf = (rows: PlacedEquipmentCopyDto[]): GearModel => gearScreenModel(rows, { perItem: [], containerLoads: [{ copy: key('item:backpack'), contentsLbs: 3, capacity: { kind: 'pounds', lbs: 60 }, over: false }] });
const rowOf = (model: GearModel, name: string): GearRow => model.rows.find((row) => row.held.name === name)!;
const done = (result: WearResult) => {
  if (result.kind !== 'done') {
    throw new Error(`expected done, got ${result.kind}: ${result.rings.map((row) => row.held.name).join(', ')}`);
  }
  return result;
};
const placeOf = (list: PlacedEquipmentCopyDto[], name: string) => where(list.find((row) => row.name === name)!.location);

const BACKPACK = key('item:backpack');

void (async () => {
  // 1. A wear with a swap: the occupant goes out to where the incoming item came from, then the incoming item goes in.
  {
    const rows = [held('Backpack', { kind: 'carried' }), held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'inside', container: BACKPACK }, 'head')];
    const model = modelOf(rows);
    const rec = recorder(rows);
    const result = done(await wearItem(model, rowOf(model, 'Silver Helm'), rec.calls));
    assertEqual(rec.log.join('; '), 'Iron Helm -> inside:item:backpack; Silver Helm -> slot:head', 'swap: occupant out (to where the incoming item came from), then incoming in');
    assertEqual(result.refusal, null, 'swap: nothing refused');
    assert(result.note !== null && result.note.includes('Iron Helm'), `swap: the note names the item that came off (${result.note})`);
  }

  // 2. The second call blocked: the occupants go back, last moved first, and the backend's message comes back word for word.
  {
    const rows = [held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Heavy Shield', { kind: 'slot', slot: 'shield' }), held('Greatbow', { kind: 'notCarried' }, 'wield_two_handed')];
    const model = modelOf(rows);
    const rec = recorder(rows, { 3: 'wield slot is taken by Cursed Gauntlet' });
    const result = done(await wearItem(model, rowOf(model, 'Greatbow'), rec.calls));
    assertEqual(
      rec.log.join('; '),
      'Longsword -> notCarried; Heavy Shield -> notCarried; Greatbow -> slot:wield_two_handed; Heavy Shield -> slot:shield; Longsword -> slot:wield_main',
      'blocked: the put-back calls follow the refused call, last moved first',
    );
    assertEqual(result.refusal, 'wield slot is taken by Cursed Gauntlet', 'blocked: the backend message comes back');
    assertEqual(placeOf(rec.now(), 'Longsword'), 'slot:wield_main', 'blocked: the longsword is back in the main hand');
    assertEqual(placeOf(rec.now(), 'Heavy Shield'), 'slot:shield', 'blocked: the shield is back');
    assertEqual(result.note, null, 'blocked: no "took off" note when nothing stayed off');
  }

  // 3. A put-back that fails too: the message says exactly what is where.
  {
    const rows = [held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'notCarried' }, 'head')];
    const model = modelOf(rows);
    const rec = recorder(rows, { 2: 'head slot is taken by Hat', 3: 'save failed: disk full' });
    const result = done(await wearItem(model, rowOf(model, 'Silver Helm'), rec.calls));
    assertEqual(rec.log.join('; '), 'Iron Helm -> notCarried; Silver Helm -> slot:head; Iron Helm -> slot:head', 'put-back fails: one try each');
    const text = result.refusal ?? '';
    assert(text.startsWith('head slot is taken by Hat'), `put-back fails: the first message leads (${text})`);
    assert(text.includes('save failed: disk full'), `put-back fails: the put-back's own message is there (${text})`);
    assert(text.includes('Iron Helm: Not Carried') && text.includes('Silver Helm: Not Carried'), `put-back fails: each item and where it is now (${text})`);
  }

  // 4. The first call refused: nothing to put back, the message comes back.
  {
    const rows = [held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'notCarried' }, 'head')];
    const model = modelOf(rows);
    const rec = recorder(rows, { 1: 'Iron Helm is cursed' });
    const result = done(await wearItem(model, rowOf(model, 'Silver Helm'), rec.calls));
    assertEqual(rec.log.join('; '), 'Iron Helm -> notCarried', 'first refused: no more calls');
    assertEqual(result.refusal, 'Iron Helm is cursed', 'first refused: the message comes back');
  }

  // 5. The ring: both places in use → the question names both rings, no call made; the answer takes off the chosen ring.
  {
    const rows = [held('Ring A', { kind: 'slot', slot: 'ring' }), held('Ring B', { kind: 'slot', slot: 'ring' }), held('Ring C', { kind: 'notCarried' }, 'ring')];
    const model = modelOf(rows);
    const rec = recorder(rows);
    const ask = await wearItem(model, rowOf(model, 'Ring C'), rec.calls);
    assertEqual(ask.kind === 'ask' ? ask.rings.map((row) => row.held.name).join(', ') : ask.kind, 'Ring A, Ring B', 'ring: the question names both rings');
    assertEqual(rec.log.length, 0, 'ring: no call before the answer');
    const answered = done(await wearItem(model, rowOf(model, 'Ring C'), rec.calls, rowOf(model, 'Ring B')));
    assertEqual(rec.log.join('; '), 'Ring B -> notCarried; Ring C -> slot:ring', 'ring: the answer takes off the chosen ring');
    assert(answered.note !== null && answered.note.includes('Ring B') && !answered.note.includes('Ring A'), `ring: the note names only the ring that came off (${answered.note})`);
  }

  // 6. The hands: the note names each pushed-out item.
  {
    const rows = [held('Longsword', { kind: 'slot', slot: 'wield_main' }), held('Heavy Shield', { kind: 'slot', slot: 'shield' }), held('Backpack', { kind: 'carried' }), held('Greatsword', { kind: 'inside', container: BACKPACK }, 'wield_two_handed')];
    const model = modelOf(rows);
    const rec = recorder(rows);
    const result = done(await wearItem(model, rowOf(model, 'Greatsword'), rec.calls));
    assertEqual(rec.log.join('; '), 'Longsword -> inside:item:backpack; Heavy Shield -> inside:item:backpack; Greatsword -> slot:wield_two_handed', 'hands: both out, then the two-hander in');
    const note = result.note ?? '';
    assert(note.includes('Longsword') && note.includes('Heavy Shield'), `hands: the note names each pushed-out item (${note})`);
    assert(note.includes('In Backpack'), `hands: the note says where they went (${note})`);
  }

  // 7. Nothing to wear: no call, the reason is said, never silent.
  {
    const rows = [held('Rope', { kind: 'carried' })];
    const model = modelOf(rows);
    const rec = recorder(rows);
    const result = done(await wearItem(model, rowOf(model, 'Rope'), rec.calls));
    assertEqual(rec.log.length, 0, 'slotless: no call');
    assertEqual(result.refusal, 'Rope takes no body slot, so nothing moved.', 'slotless: the reason is said');
  }

  // 8. A call that throws (the command failed): treated as a refusal, the occupant goes back.
  {
    const rows = [held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'notCarried' }, 'head')];
    const model = modelOf(rows);
    const rec = recorder(rows);
    const move = rec.calls.move;
    let n = 0;
    const calls: WearCalls = { ...rec.calls, move: async (copy, to, quantity) => (++n === 2 ? Promise.reject(new Error('Failed to move equipment: lost')) : move(copy, to, quantity)) };
    const result = done(await wearItem(model, rowOf(model, 'Silver Helm'), calls));
    assertEqual(result.refusal, 'Failed to move equipment: lost', 'throws: the error is the message');
    assertEqual(placeOf(rec.now(), 'Iron Helm'), 'slot:head', 'throws: the occupant is back on');
  }
  // 9. The screen: a Wear button on the selected row that can be worn (not on a worn one); the figure is a drop zone; the note shows.
  {
    const model = modelOf([held('Iron Helm', { kind: 'slot', slot: 'head' }), held('Silver Helm', { kind: 'notCarried' }, 'head')]);
    const noop = () => undefined;
    const render = (selected: string) =>
      renderToStaticMarkup(
        createElement(GearPanels, { model, tab: 'loadout', onTab: noop, selectedId: rowOf(model, selected).id, notice: 'Took off Iron Helm; moved to Not Carried.', armorClass: null, carriedLbs: null, busy: false, refusal: null, onMove: noop, onWear: noop, onDrop: noop, onSell: noop, loadSellPrice: async () => null, onDiscard: noop, onSets: { activate: noop, create: noop, rename: noop, remove: noop }, onCustomizeName: noop, onCustomizeModifier: noop }),
      );
    const stashed = render('Silver Helm');
    assert(stashed.includes('aria-label="Wear Silver Helm"'), 'screen: the selected stashed helmet has a Wear button');
    assert(!render('Iron Helm').includes('data-testid="gear-wear"'), 'screen: a worn row has no Wear button');
    assert(stashed.includes('data-testid="loadout-figure-drop"'), 'screen: the figure is a drop zone');
    assert(stashed.includes('Took off Iron Helm; moved to Not Carried.'), 'screen: the wear note shows');
  }

  console.log('gearWear.test.ts: 9 cases passed');
})().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
