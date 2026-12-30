import { useEffect, useRef, useState, type CSSProperties, type DragEvent, type HTMLAttributes, type KeyboardEvent, type MouseEvent, type ReactNode } from 'react';
import type { HeldEquipmentDetailDto } from '../boundary/describeHeldEquipment';
import { discardEquipmentCopy } from '../boundary/discardEquipmentCopy';
import { activateEquipmentSet, createEquipmentSet, deleteEquipmentSet, renameEquipmentSet } from '../boundary/equipmentSets';
import type { CopyKeyDto, LocationDto, PlacedEquipmentCopyDto } from '../boundary/listHeldEquipment';
import { moveEquipmentCopy } from '../boundary/moveEquipmentCopy';
import { renameEquipmentCopy } from '../boundary/renameEquipmentCopy';
import { CustomizeCopyDialog, renameRequest, type CustomizeTarget } from './CustomizeCopyDialog';
import { GearDetail } from './GearDetail';
import { listMarket } from '../boundary/listMarket';
import { MARKET_CATEGORIES, rowOfHeldCopy } from './MarketDialog';
import { mapMarketTableRows } from './marketModel';
import { SellDialog } from './SellDialog';
import { sellBundleGp } from './sellDialogModel';
import type { EquipmentSetsSummaryDto } from '../boundary/loadSavedCharacterDetail';
import { OverrideTag } from './OverrideTag';
import {
  copyId,
  doubleClickTarget,
  DRAG_FORMAT,
  dropTarget,
  ROW_CONTROLS,
  rowActivates,
  insideZoneId,
  filterGearRows,
  lb,
  gearScreenModel,
  menuKeyStep,
  moveTargets,
  parseQuantity,
  quantityPrompt,
  slotKindsAllowed,
  type GearContext,
  type GearFilter,
  type GearModel,
  type GearRow,
  type GearTreeItem,
  type GearTreeSection,
} from './gearScreenModel';
import { OneTimeMoveNote, runOneTimeMove } from './gearOneTimeMove';
import { GEAR_TABS, gearPlaces, tabKeyStep, tabOfPlace, type GearTab } from './gearPlaces';
import { LoadoutFigure, LoadoutSlotTable } from './LoadoutFigure';
import { loadoutSlots, type LoadoutSlot } from './loadoutSlots';
import { loadoutList, wornSlotless } from './loadoutList';
import { gearCatalog, gearKind, gearKindLabel, isSlotlessWearable, type GearCatalog, type GearKind } from './gearKind';
import { nextPackSort, PACK_COLUMNS, packNote, packTable, type PackSort } from './gearPack';
import { loadEquipmentCatalogWithNotice } from '../equipmentCatalog/equipmentCatalogRuntime';
import { wearPlan } from './gearMoves';
import { wearItem } from './gearWear';
import { GEAR_LAYOUT } from './gearLayout';
import { GEAR_ICONS, overCapacity, packIconAction, vaultIconAction, type GearIcon } from './gearIcons';

const DROP_SELL_DISCARD_CAPTION =
  'Drop keeps the item and marks it Not Carried; Sell opens the sell window (Market Rate, Build or Negotiate); Discard removes it for nothing.';

const panel: CSSProperties = { border: '1px solid var(--color-border)', borderRadius: 6, minWidth: 0, padding: '0.5rem 0.75rem' };
/** A container's light box (today's panel border, tighter); nested boxes sit inside the parent's. */
const box: CSSProperties = { ...panel, margin: '0.25rem 0', padding: '0.1rem 0.5rem' };
const rowStyle: CSSProperties = { alignItems: 'center', borderBottom: '1px solid var(--color-border)', display: 'flex', flexWrap: 'wrap', gap: '0.4rem', justifyContent: 'space-between', padding: '0.25rem 0' };
const quiet: CSSProperties = { color: 'var(--color-text-faint)', fontSize: '0.75rem' };
const danger: CSSProperties = { color: 'var(--color-danger, #c0392b)', fontSize: '0.8rem', margin: '0 0 0.25rem' };
const button: CSSProperties = {
  backgroundColor: 'var(--color-surface-2)',
  border: '1px solid var(--color-border)',
  borderRadius: 4,
  color: 'var(--color-text)',
  cursor: 'pointer',
  fontSize: '0.7rem',
  padding: '0.2rem 0.55rem',
};
const input: CSSProperties = { fontSize: '0.75rem', padding: '0.15rem 0.3rem', width: '5rem' };

type PendingKind = 'move' | 'drop' | 'sell' | 'discard';
interface Pending {
  kind: PendingKind;
  row: GearRow;
  location?: LocationDto;
  targetLabel?: string;
  /** A Discard of a container that holds something: the form asks "Empty first?" (`decisions.md §6`). */
  filled?: boolean;
}

export interface GearSetActions {
  activate: (name: string) => void;
  create: (name: string, copyActive: boolean) => void;
  rename: (to: string) => void;
  remove: () => void;
}

export interface GearPanelsProps {
  model: GearModel;
  /** The sheet's Armor Class, as the Defense tab shows it. */
  armorClass: number | null;
  /** `encumbrance.totalCarriedWeightLbs`, the engine's. */
  carriedLbs: number | null;
  sets?: EquipmentSetsSummaryDto;
  busy: boolean;
  /** The backend's refusal of the last change, word for word. */
  refusal: string | null;
  onMove: (row: GearRow, location: LocationDto, quantity?: number) => void;
  /** Wear `row` in its own slot (`wearItem`); `takeOff`: the ring the user chose to take off. */
  onWear: (row: GearRow, takeOff?: GearRow) => void;
  /** The last wear's note naming what came off and where it went. */
  notice?: string | null;
  onDrop: (row: GearRow, quantity?: number) => void;
  onSell: (row: GearRow, quantity?: number, negotiatedGp?: number) => void;
  /** The sell window's bundle price for a row (`sellBundleGp`); `null` when none is listed. */
  loadSellPrice: (row: GearRow) => Promise<number | null>;
  /** `emptyFirst`: the answer to "Empty first?", given only for a container that holds something. */
  onDiscard: (row: GearRow, quantity?: number, emptyFirst?: boolean) => void;
  onSets: GearSetActions;
  /** Customize's Save: names `copy` `text` (blank restores the record's name). */
  onCustomizeName: (copy: CopyKeyDto, text: string) => void;
  /** Customize's Attach modifier: the Equipmods picker for this copy. */
  onCustomizeModifier: (target: CustomizeTarget) => void;
  /** The selected row's id (`aria-selected`), whose detail panel shows under the tables. */
  selectedId?: string | null;
  /** A click on a row, outside its buttons, selects it. */
  onSelect?: (row: GearRow) => void;
  /** The selected row's detail panel (SD-42 `decisions.md §27.4`). */
  detail?: ReactNode;
  /** The open tab: Loadout, Pack or Stash; each held row shows on the one tab its place names. */
  tab: GearTab;
  onTab: (tab: GearTab) => void;
  /** The data rule for a slotless wearable (`isSlotlessWearable`); without it no slotless row counts as worn. */
  slotlessWearable?: (row: GearRow) => boolean;
  /** The broad kind of a row (`gearKind`), the Pack table's type column; without it the column reads "—". */
  kindOf?: (row: GearRow) => GearKind;
}

/** The Pack table's weight and type cells, fixed widths so the column headers line up over them. */
const cellWidth: Record<'weight' | 'type', CSSProperties> = { weight: { display: 'inline-block', width: '5rem' }, type: { display: 'inline-block', width: '5.5rem' } };

// The catalog is the same for every character: one load per app run, shared by every gear screen (the sheet asks it at
// its open, so the first Gear visit finds it loaded). A failed load is not kept, so the next ask tries again.
let catalogOnce: Promise<GearCatalog> | null = null;
export function loadGearCatalog(): Promise<GearCatalog> {
  catalogOnce ??= loadEquipmentCatalogWithNotice().then(
    (loaded) => {
      if (loaded.typesError) {
        throw new Error(`Item types unavailable: ${loaded.typesError}`);
      }
      return gearCatalog(loaded.entries);
    },
  );
  catalogOnce.catch(() => {
    catalogOnce = null;
  });
  return catalogOnce;
}

/** The tab a location section belongs to when it holds nothing: slots on Loadout, Carried on Pack, Not Carried on Stash. */
function homeTab(section: GearTreeSection): GearTab {
  return section.location.kind === 'carried' ? 'pack' : section.location.kind === 'notCarried' ? 'stash' : 'loadout';
}

/** A "Move to" button and its keyboard-complete `role="menu"` (`decisions.md §14`). */
function MoveToMenu(props: { model: GearModel; row: GearRow; busy: boolean; slotlessWearable?: (row: GearRow) => boolean; onChoose: (location: LocationDto, label: string) => void }) {
  const [open, setOpen] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const targets = open ? moveTargets(props.model, props.row, props.slotlessWearable) : [];
  const items = () => Array.from(menu.current?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]') ?? []);
  useEffect(() => {
    if (open) {
      items()[0]?.focus();
    }
  }, [open]);
  const close = () => {
    setOpen(false);
    opener.current?.focus();
  };
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const list = items();
    const step = menuKeyStep(Math.max(0, list.indexOf(document.activeElement as HTMLButtonElement)), event.key, list.length);
    if (step === 'close') {
      event.preventDefault();
      close();
    } else if (step !== null) {
      event.preventDefault();
      list[step]?.focus();
    }
  };
  return (
    <span style={{ position: 'relative' }}>
      <button
        ref={opener}
        type="button"
        data-testid="gear-move-to"
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={`Move ${props.row.label} to`}
        disabled={props.busy}
        onClick={() => setOpen(!open)}
        style={button}
      >
        Move to
      </button>
      {open ? (
        <div
          ref={menu}
          role="menu"
          aria-label={`Move ${props.row.label} to`}
          onKeyDown={onKeyDown}
          style={{
            backgroundColor: 'var(--color-surface)',
            border: '1px solid var(--color-border)',
            borderRadius: 4,
            display: 'flex',
            flexDirection: 'column',
            maxHeight: 280,
            overflowY: 'auto',
            position: 'absolute',
            right: 0,
            zIndex: 10,
          }}
        >
          {targets.map((target) => (
            <button
              key={target.id}
              type="button"
              role="menuitem"
              data-testid={`gear-move-target-${target.id}`}
              onClick={() => {
                setOpen(false);
                props.onChoose(target.location, target.label);
              }}
              style={{ ...button, border: 'none', borderRadius: 0, textAlign: 'left', whiteSpace: 'nowrap' }}
            >
              {target.label}
            </button>
          ))}
        </div>
      ) : null}
    </span>
  );
}

/** The inline "how many?" (and Discard's confirm) under a row; Sell has its own window. */
function PendingForm(props: { pending: Pending; busy: boolean; onConfirm: (quantity?: number, emptyFirst?: boolean) => void; onCancel: () => void }) {
  const held = props.pending.row.held;
  const prompt = quantityPrompt(held);
  const [count, setCount] = useState(String(held.quantity));
  const [error, setError] = useState<string | null>(null);
  const verb = { move: `Move to ${props.pending.targetLabel ?? ''}`.trim(), drop: 'Drop', sell: 'Sell', discard: 'Discard' }[props.pending.kind];
  const confirm = (emptyFirst?: boolean) => {
    const quantity = prompt ? parseQuantity(count, held) : undefined;
    if (typeof quantity === 'string') {
      setError(quantity);
      return;
    }
    props.onConfirm(quantity, emptyFirst);
  };
  const asks = props.pending.kind === 'discard' && props.pending.filled === true;
  return (
    <div role="group" aria-label={`${verb} ${props.pending.row.label}`} style={{ display: 'flex', flexWrap: 'wrap', gap: '0.4rem', padding: '0.25rem 0 0.4rem 1rem' }}>
      {props.pending.kind === 'discard' ? <span style={{ fontSize: '0.75rem' }}>{`Discard ${props.pending.row.label} for nothing?${asks ? ' Empty first?' : ''}`}</span> : null}
      {prompt ? (
        <label style={{ fontSize: '0.75rem' }}>
          How many?{' '}
          <input type="number" min={prompt.min} max={prompt.max} step={1} value={count} onChange={(event) => setCount(event.target.value)} style={input} />
          {` of ${prompt.max}`}
        </label>
      ) : null}
      {asks ? (
        <>
          <button type="button" data-testid="gear-discard-empty-first-yes" aria-label="Yes: move the contents to Carried, then discard" disabled={props.busy} onClick={() => confirm(true)} style={button}>
            Yes
          </button>
          <button type="button" data-testid="gear-discard-empty-first-no" aria-label="No: discard it and everything in it" disabled={props.busy} onClick={() => confirm(false)} style={button}>
            No
          </button>
        </>
      ) : (
        <button type="button" disabled={props.busy} onClick={() => confirm()} style={button}>
          {verb}
        </button>
      )}
      <button type="button" onClick={props.onCancel} style={button}>
        Cancel
      </button>
      {error ? <span role="alert" style={danger}>{error}</span> : null}
    </div>
  );
}

function SetPicker(props: { sets: EquipmentSetsSummaryDto; busy: boolean; actions: GearSetActions }) {
  const [form, setForm] = useState<null | 'new' | 'rename' | 'delete'>(null);
  const [name, setName] = useState('');
  const [copyActive, setCopyActive] = useState(true);
  const open = (next: 'new' | 'rename' | 'delete') => {
    setForm(next);
    setName(next === 'rename' ? props.sets.active : '');
  };
  return (
    <div style={{ alignItems: 'center', display: 'flex', flexWrap: 'wrap', gap: '0.4rem', marginBottom: '0.5rem' }}>
      <label style={{ fontSize: '0.8rem' }}>
        Equipment set{' '}
        <select data-testid="gear-set-select" value={props.sets.active} disabled={props.busy} onChange={(event) => props.actions.activate(event.target.value)}>
          {props.sets.names.map((setName) => (
            <option key={setName} value={setName}>
              {setName}
            </option>
          ))}
        </select>
      </label>
      <button type="button" data-testid="gear-set-new" disabled={props.busy} onClick={() => open('new')} style={button}>
        New
      </button>
      <button type="button" data-testid="gear-set-rename" disabled={props.busy} onClick={() => open('rename')} style={button}>
        Rename
      </button>
      <button type="button" data-testid="gear-set-delete" disabled={props.busy || props.sets.names.length <= 1} onClick={() => open('delete')} style={button}>
        Delete
      </button>
      {form === 'new' || form === 'rename' ? (
        <span style={{ alignItems: 'center', display: 'flex', flexWrap: 'wrap', gap: '0.4rem' }}>
          <input aria-label="Set name" data-testid="gear-set-name" value={name} maxLength={40} onChange={(event) => setName(event.target.value)} style={{ ...input, width: '10rem' }} />
          {form === 'new' ? (
            <label style={{ fontSize: '0.75rem' }}>
              <input type="checkbox" checked={copyActive} onChange={(event) => setCopyActive(event.target.checked)} />
              {` Copy of ${props.sets.active}`}
            </label>
          ) : null}
          <button
            type="button"
            data-testid="gear-set-save"
            disabled={props.busy}
            onClick={() => {
              setForm(null);
              if (form === 'new') {
                props.actions.create(name, copyActive);
              } else {
                props.actions.rename(name);
              }
            }}
            style={button}
          >
            {form === 'new' ? 'Create' : 'Rename'}
          </button>
          <button type="button" onClick={() => setForm(null)} style={button}>
            Cancel
          </button>
        </span>
      ) : null}
      {form === 'delete' ? (
        <span style={{ alignItems: 'center', display: 'flex', gap: '0.4rem' }}>
          <span style={{ fontSize: '0.75rem' }}>{`Delete the set ${props.sets.active}?`}</span>
          <button
            type="button"
            data-testid="gear-set-delete-confirm"
            disabled={props.busy}
            onClick={() => {
              setForm(null);
              props.actions.remove();
            }}
            style={button}
          >
            Delete
          </button>
          <button type="button" onClick={() => setForm(null)} style={button}>
            Cancel
          </button>
        </span>
      ) : null}
    </div>
  );
}

/** The Loadout tab's figure and slot table, side by side; a drop anywhere on the figure wears the item (D-5). */
function LoadoutBoard(props: { slots: ReadonlyArray<LoadoutSlot>; extra: ReadonlyArray<GearRow>; figureDrop: HTMLAttributes<HTMLDivElement> }) {
  return (
    <div data-testid="loadout-board" style={GEAR_LAYOUT.board}>
      <div data-testid="loadout-figure-drop" {...props.figureDrop} style={{ flex: '0 1 auto', aspectRatio: '1 / 2', height: '100%', minWidth: '11rem' }}>
        <LoadoutFigure slots={props.slots} />
      </div>
      <div style={{ flex: '1 1 0', minWidth: 0, overflowY: 'auto' }}>
        <LoadoutSlotTable slots={props.slots} extra={props.extra} />
      </div>
    </div>
  );
}

/** The gear screen: three tabs (Loadout, Pack, Stash), each a column of location sections holding the rows its place names, each row with its buttons on its line. */
export function GearPanels(props: GearPanelsProps) {
  const [filter, setFilter] = useState<GearFilter>('all');
  const [pending, setPending] = useState<(Pending & { at: string }) | null>(null);
  const [customizing, setCustomizing] = useState<(CustomizeTarget & { row: GearRow }) | null>(null);
  const model = props.model;
  const customize = (row: GearRow, copy: CopyKeyDto, title: string, testId: string) => (
    <button type="button" data-testid={testId} aria-label={`Customize ${title}`} disabled={props.busy} onClick={() => setCustomizing({ row, copy, title })} style={button}>
      Customize
    </button>
  );

  const run = (next: Pending, at: string) => {
    const needsForm = next.kind === 'sell' || next.kind === 'discard' || quantityPrompt(next.row.held) !== null;
    if (needsForm) {
      setPending({ ...next, at });
    } else if (next.kind === 'move' && next.location) {
      props.onMove(next.row, next.location);
    } else if (next.kind === 'drop') {
      props.onDrop(next.row);
    }
  };
  const confirm = (quantity?: number, negotiatedGp?: number, emptyFirst?: boolean) => {
    if (!pending) {
      return;
    }
    setPending(null);
    switch (pending.kind) {
      case 'move':
        props.onMove(pending.row, pending.location!, quantity);
        break;
      case 'drop':
        props.onDrop(pending.row, quantity);
        break;
      case 'sell':
        props.onSell(pending.row, quantity, negotiatedGp);
        break;
      case 'discard':
        props.onDiscard(pending.row, quantity, emptyFirst);
        break;
    }
  };
  const formAt = (at: string) =>
    pending && pending.kind !== 'sell' && pending.at === at ? <PendingForm key={`${pending.kind}-${at}`} pending={pending} busy={props.busy} onConfirm={(quantity, emptyFirst) => confirm(quantity, undefined, emptyFirst)} onCancel={() => setPending(null)} /> : null;
  // Drag (`decisions.md §14`, SD-g): HTML5 only. `dragover` cannot read the drag data, so the dragged
  // row's id is kept here too; the drop itself reads the data.
  const dragging = useRef('');
  const dragSource = (row: GearRow): HTMLAttributes<HTMLDivElement> => ({
    draggable: !props.busy,
    onDragStart: (event: DragEvent<HTMLDivElement>) => {
      event.stopPropagation();
      event.dataTransfer.setData(DRAG_FORMAT, row.id);
      event.dataTransfer.effectAllowed = 'move';
      dragging.current = row.id;
    },
    onDragEnd: () => {
      dragging.current = '';
    },
  });
  // A container box (`swallow`) swallows every drop over it, so a refused or same-container drop never falls through to an outer box or section.
  const dropZone = (targetId: string, at: string, swallow = false): HTMLAttributes<HTMLDivElement> => ({
    onDragOver: (event: DragEvent<HTMLDivElement>) => {
      if (dropTarget({ getData: (format) => (format === DRAG_FORMAT ? dragging.current : '') }, targetId, model, props.slotlessWearable)) {
        event.preventDefault();
        event.stopPropagation();
        event.dataTransfer.dropEffect = 'move';
      } else if (swallow) {
        event.stopPropagation();
      }
    },
    onDrop: (event: DragEvent<HTMLDivElement>) => {
      event.preventDefault();
      event.stopPropagation();
      dragging.current = '';
      const location = dropTarget(event.dataTransfer, targetId, model, props.slotlessWearable);
      const row = model.rows.find((candidate) => candidate.id === event.dataTransfer.getData(DRAG_FORMAT));
      if (location && row) {
        // The same call the Move to menu makes: a stack asks "how many?" first.
        run({ kind: 'move', row, location, targetLabel: moveTargets(model, row, props.slotlessWearable).find((target) => target.id === targetId)?.label }, at);
      }
    },
  });
  // Wear (D-5 to D-8): the ring question first when both places are in use; a slotless row says why on its line.
  const [note, setNote] = useState<{ at: string; text: string } | null>(null);
  const [ringAsk, setRingAsk] = useState<{ row: GearRow; rings: GearRow[] } | null>(null);
  const isWorn = (row: GearRow) => row.held.location.kind === 'slot' || row.held.location.kind === 'equipped';
  const canWear = (row: GearRow) => !isWorn(row) && slotKindsAllowed(row.held.slot).length > 0;
  const startWear = (row: GearRow, at: string) => {
    const plan = wearPlan(model, row);
    if (plan.kind === 'none') {
      setNote({ at, text: plan.reason });
    } else if (plan.kind === 'ask') {
      setNote(null);
      setRingAsk({ row, rings: plan.rings });
    } else {
      setNote(null);
      props.onWear(row);
    }
  };
  const figureDrop: HTMLAttributes<HTMLDivElement> = {
    onDragOver: (event: DragEvent<HTMLDivElement>) => {
      const row = model.rows.find((candidate) => candidate.id === dragging.current);
      if (row && canWear(row)) {
        event.preventDefault();
        event.dataTransfer.dropEffect = 'move';
      }
    },
    onDrop: (event: DragEvent<HTMLDivElement>) => {
      event.preventDefault();
      dragging.current = '';
      const row = model.rows.find((candidate) => candidate.id === event.dataTransfer.getData(DRAG_FORMAT));
      if (row && !props.busy) {
        startWear(row, `row:${row.id}`);
      }
    },
  };
  const tag = (row: GearRow) => (row.held.override ? <OverrideTag flag={row.held.override} /> : null);
  // A row is selected by a click on it, not on one of its buttons, menus or forms.
  // Double-click or Enter on a row (SD-43 E1.4): a worn row comes off as the pack icon moves it, else to the Stash (D-9, D-10); any other row is worn (`startWear`).
  const activate = (row: GearRow, at: string) => (event: MouseEvent<HTMLElement> | KeyboardEvent<HTMLElement>) => {
    if (props.busy || !rowActivates(event)) {
      return;
    }
    event.preventDefault();
    const target = doubleClickTarget(model, row);
    if (!isWorn(row) || 'reason' in target) {
      startWear(row, at);
      return;
    }
    setNote(null);
    props.onMove(row, target.location, target.quantity);
  };
  const selectable = (row: GearRow, at: string) => ({
    'aria-selected': props.selectedId === row.id,
    tabIndex: 0,
    onClick: (event: MouseEvent<HTMLElement>) => {
      if (!(event.target as HTMLElement).closest(ROW_CONTROLS)) {
        props.onSelect?.(row);
      }
    },
    onDoubleClick: activate(row, at),
    onKeyDown: activate(row, at),
  });

  // One held row with its buttons on its line (operator 5-a); a container's capacity and Customize read the copy it stands for.
  // `where`: the Loadout list's tag saying where the item is (`decisions.md` D-13).
  // `columns`: the Pack table's line, weight and type before the name (`decisions.md` D-13).
  const kindText = (row: GearRow) => (props.kindOf ? gearKindLabel(props.kindOf(row)) : '—');
  const gearRow = (item: GearTreeItem, at: string, where?: string, columns = false) => {
    const row = item.row;
    return (
      <div {...dragSource(row)} style={rowStyle}>
        <span>
          {columns ? (
            <>
              <span data-testid="pack-weight" style={{ ...quiet, ...cellWidth.weight }}>
                {row.weightLabel}
              </span>
              <span data-testid="pack-type" style={{ ...quiet, ...cellWidth.type }}>
                {kindText(row)}
              </span>
            </>
          ) : null}
          {row.label}
          {where !== undefined ? (
            <span data-testid="loadout-where" style={{ ...quiet, border: '1px solid var(--color-border)', borderRadius: '0.6rem', marginLeft: '0.4rem', padding: '0 0.4rem' }}>
              {where}
            </span>
          ) : null}
          {tag(row)}
          <span style={{ ...quiet, marginLeft: '0.5rem' }}>
            {columns ? row.locationLabel : `${row.weightLabel} · ${row.locationLabel}`}
            {item.capacityLabel ? ` · ${item.capacityLabel}` : ''}
          </span>
          {row.isContainer && overCapacity(model, item.copy, item.overrideTag) ? (
            <span data-testid={`gear-over-capacity-${copyId(item.copy)}`} style={{ ...danger, display: 'inline', marginLeft: '0.4rem' }}>
              (over capacity)
            </span>
          ) : null}
          {item.overrideTag ? <OverrideTag flag="ignoreContainerCapacity" /> : null}
          {(row.held.properties ?? []).map((property) => (
            <span key={property} data-testid="gear-property" style={{ ...quiet, display: 'block' }}>
              {property}
            </span>
          ))}
        </span>
        <span style={{ display: 'flex', flexShrink: 0, gap: '0.3rem' }}>
          {props.selectedId === row.id && canWear(row) ? (
            <button type="button" data-testid="gear-wear" aria-label={`Wear ${row.label}`} disabled={props.busy} onClick={() => startWear(row, at)} style={button}>
              Wear
            </button>
          ) : null}
          {customize(row, item.copy, row.label, `gear-row-customize-${row.id}`)}
          <MoveToMenu model={model} row={row} busy={props.busy} slotlessWearable={props.slotlessWearable} onChoose={(location, label) => run({ kind: 'move', row, location, targetLabel: label }, at)} />
          {row.held.location.kind !== 'notCarried' ? (
            <button type="button" data-testid="gear-drop" aria-label={`Drop ${row.label}`} disabled={props.busy} onClick={() => run({ kind: 'drop', row }, at)} style={button}>
              Drop
            </button>
          ) : null}
          {row.held.itemId.startsWith('custom:') ? null : (
            <button type="button" data-testid="gear-sell" aria-label={`Sell ${row.label}`} disabled={props.busy} onClick={() => run({ kind: 'sell', row }, at)} style={button}>
              Sell
            </button>
          )}
          <button type="button" data-testid="gear-discard" aria-label={`Discard ${row.label}`} disabled={props.busy} onClick={() => run({ kind: 'discard', row, filled: item.children.length > 0 }, at)} style={button}>
            Discard
          </button>
        </span>
      </div>
    );
  };
  // A loose row, or a container's light box holding its own row and, indented, its contents (operator 5-b).
  const gearLine = (item: GearTreeItem, at: string, where?: string, columns = false) => (
    <div data-testid={`gear-row-${item.row.id}`} {...selectable(item.row, at)}>
      {gearRow(item, at, where, columns)}
      {note && note.at === at ? (
        <p role="status" data-testid="gear-row-note" style={{ ...quiet, margin: '0 0 0.25rem 1rem' }}>
          {note.text}
        </p>
      ) : null}
      {formAt(at)}
    </div>
  );
  const gearItem = (item: GearTreeItem, columns = false): ReactNode => {
    const at = `row:${item.row.id}`;
    const line = gearLine(item, at, undefined, columns);
    if (!item.row.isContainer) {
      return <div key={at}>{line}</div>;
    }
    return (
      <div key={at} data-testid={`gear-container-${copyId(item.copy)}`} {...dropZone(insideZoneId(item.copy), at, true)} style={box}>
        {line}
        <div style={{ paddingLeft: '1rem' }}>{item.children.length === 0 ? <p style={{ ...quiet, margin: '0.2rem 0' }}>Empty</p> : item.children.map((child) => gearItem(child, columns))}</div>
      </div>
    );
  };
  // The tab keeps the top-level rows its place names; the filter narrows them; a container shows all it holds.
  const places = gearPlaces(model.rows, props.slotlessWearable);
  const shown = new Set(filterGearRows(model.rows, filter).filter((row) => tabOfPlace(places.get(row.id)!) === props.tab));
  const sections = model.tree
    .map((section) => ({ ...section, items: section.items.filter((item) => shown.has(item.row)) }))
    .filter((section) => section.items.length > 0 || (filter === 'all' && homeTab(section) === props.tab));
  // Loadout is one list instead of location sections: wearables from every place, by slot, each with its where-tag.
  const treeItems = (items: GearTreeItem[]): GearTreeItem[] => items.flatMap((item) => [item, ...treeItems(item.children)]);
  const itemOf = new Map(model.tree.flatMap((section) => treeItems(section.items)).map((item) => [item.row, item]));
  const filtered = new Set(filterGearRows(model.rows, filter));
  const wearables = props.tab === 'loadout' ? loadoutList(model, props.slotlessWearable ?? (() => false)).filter((entry) => filtered.has(entry.row)) : [];
  // Pack (`decisions.md` D-13): carried containers and their contents, sorted inside each container; no worn row.
  const [packSort, setPackSort] = useState<PackSort | null>(null);
  // Stash is the same table for everything not worn and not carried, with its own sort.
  const [stashSort, setStashSort] = useState<PackSort | null>(null);
  const tableSort = props.tab === 'stash' ? stashSort : packSort;
  const setTableSort = props.tab === 'stash' ? setStashSort : setPackSort;
  const pack = props.tab === 'pack' || props.tab === 'stash' ? packTable(sections.flatMap((section) => section.items), tableSort, kindText) : null;
  const stashSection = props.tab === 'stash' ? model.tree.find((section) => section.location.kind === 'notCarried') : undefined;
  const wornNote = props.tab === 'pack' ? packNote(model) : null;
  // The pack and vault icons (D-9): a button for the selected row and a drop zone for a dragged one.
  const selectedRow = model.rows.find((row) => row.id === props.selectedId) ?? null;
  const iconAction = (icon: GearIcon, row: GearRow | null) => (icon === 'pack' ? packIconAction(model, row) : vaultIconAction(model, row));
  const applyIcon = (icon: GearIcon, row: GearRow | null) => {
    const action = iconAction(icon, row);
    if (row && action.kind === 'move') {
      run({ kind: 'move', row, location: action.to, targetLabel: action.label }, `row:${row.id}`);
    }
  };
  const iconButton = (icon: GearIcon) => {
    const action = iconAction(icon, selectedRow);
    const name = icon === 'pack' ? 'Pack' : 'Vault';
    const reasonId = `gear-icon-${icon}-reason`;
    const label = action.kind === 'move' && selectedRow ? `${name}: put ${selectedRow.label} ${icon === 'pack' ? action.label.replace(/^Into /, 'into ') : 'in the Stash'}` : name;
    return (
      <span key={icon} style={{ alignItems: 'center', display: 'inline-flex', gap: '0.3rem' }}>
        <button
          type="button"
          data-testid={`gear-icon-${icon}`}
          aria-label={label}
          aria-describedby={action.kind === 'disabled' ? reasonId : undefined}
          disabled={props.busy || action.kind === 'disabled'}
          onClick={() => applyIcon(icon, selectedRow)}
          onDragOver={(event: DragEvent<HTMLButtonElement>) => {
            const row = model.rows.find((candidate) => candidate.id === dragging.current) ?? null;
            if (!props.busy && iconAction(icon, row).kind === 'move') {
              event.preventDefault();
              event.dataTransfer.dropEffect = 'move';
            }
          }}
          onDrop={(event: DragEvent<HTMLButtonElement>) => {
            event.preventDefault();
            dragging.current = '';
            if (!props.busy) {
              applyIcon(icon, model.rows.find((candidate) => candidate.id === event.dataTransfer.getData(DRAG_FORMAT)) ?? null);
            }
          }}
          style={{ ...button, alignItems: 'center', display: 'inline-flex', fontSize: '0.8rem', gap: '0.3rem', opacity: action.kind === 'disabled' ? 0.5 : 1 }}
        >
          <svg aria-hidden="true" viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.4">
            {icon === 'pack' ? (
              <path d="M5 4V3a3 3 0 0 1 6 0v1M3 6a2 2 0 0 1 2-2h6a2 2 0 0 1 2 2v8H3zM6 9h4" />
            ) : (
              <path d="M2 2h12v11H2zM2 13v1.5M14 13v1.5M8 5.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM8 5.5V4.5M11 7.5h1" />
            )}
          </svg>
          {name}
        </button>
        {action.kind === 'disabled' ? (
          <span id={reasonId} data-testid={reasonId} style={quiet}>
            {action.reason}
          </span>
        ) : null}
      </span>
    );
  };
  const tabKey = (event: KeyboardEvent<HTMLButtonElement>) => {
    const next = tabKeyStep(props.tab, event.key);
    if (next) {
      event.preventDefault();
      props.onTab(next);
      document.getElementById(`gear-tab-${next}`)?.focus();
    }
  };

  return (
    <section aria-label="Gear" className="no-print" style={GEAR_LAYOUT.link}>
      <div data-testid="gear-head" style={GEAR_LAYOUT.head}>
      <h3 style={{ fontSize: '0.95rem', margin: '0 0 0.25rem' }}>Gear</h3>
      <p style={{ fontSize: '0.85rem', margin: '0 0 0.5rem' }}>
        {props.armorClass !== null ? `AC ${props.armorClass}` : null}
        {props.armorClass !== null && props.carriedLbs !== null ? ' · ' : null}
        {props.carriedLbs !== null ? `${Number(props.carriedLbs.toFixed(2))} lb carried` : null}
      </p>
      <div role="tablist" aria-label="Gear" style={{ display: 'flex', gap: '0.25rem', marginBottom: '0.5rem' }}>
        {GEAR_TABS.map(({ tab, label }) => (
          <button
            key={tab}
            type="button"
            role="tab"
            id={`gear-tab-${tab}`}
            data-testid={`gear-tab-${tab}`}
            aria-selected={props.tab === tab}
            aria-controls="gear-tabpanel"
            tabIndex={props.tab === tab ? 0 : -1}
            onClick={() => props.onTab(tab)}
            onKeyDown={tabKey}
            style={{ ...button, fontWeight: props.tab === tab ? 700 : 400 }}
          >
            {label}
          </button>
        ))}
      </div>
      {props.sets && props.tab === 'loadout' ? <SetPicker sets={props.sets} busy={props.busy} actions={props.onSets} /> : null}
      {props.refusal ? (
        <p role="alert" style={danger}>
          {props.refusal}
        </p>
      ) : null}
      {props.notice ? (
        <p role="status" data-testid="gear-wear-note" style={{ ...quiet, margin: '0 0 0.25rem' }}>
          {props.notice}
        </p>
      ) : null}
      {ringAsk ? (
        <div role="dialog" aria-label="Which ring comes off?" data-testid="gear-ring-question" style={{ ...box, alignItems: 'center', display: 'flex', flexWrap: 'wrap', gap: '0.4rem' }}>
          <span style={{ fontSize: '0.8rem' }}>{`Both ring places are in use. Which ring comes off for ${ringAsk.row.label}?`}</span>
          {ringAsk.rings.map((ring) => (
            <button
              key={ring.id}
              type="button"
              data-testid={`gear-ring-off-${ring.id}`}
              disabled={props.busy}
              onClick={() => {
                setRingAsk(null);
                props.onWear(ringAsk.row, ring);
              }}
              style={button}
            >
              {`Take off ${ring.label}`}
            </button>
          ))}
          <button type="button" onClick={() => setRingAsk(null)} style={button}>
            Cancel
          </button>
        </div>
      ) : null}
      </div>
      <div role="tabpanel" id="gear-tabpanel" aria-labelledby={`gear-tab-${props.tab}`} style={{ ...panel, ...GEAR_LAYOUT.link }}>
        <div data-testid="gear-tools" style={GEAR_LAYOUT.tools}>
        {model.warnings.map((warning) => (
          <p key={copyId(warning.copy)} role="alert" data-testid={`gear-over-${copyId(warning.copy)}`} style={danger}>
            {warning.text}
          </p>
        ))}
        <div role="group" aria-label="Put the selected item away" data-testid="gear-icons" style={{ display: 'flex', flexWrap: 'wrap', gap: '0.75rem', margin: '0 0 0.4rem' }}>
          {GEAR_ICONS[props.tab].map(iconButton)}
        </div>
        <label style={{ fontSize: '0.8rem' }}>
          Show{' '}
          <select data-testid="gear-filter" value={filter} onChange={(event) => setFilter(event.target.value as GearFilter)}>
            <option value="all">All</option>
            <option value="equipped">Equipped</option>
            <option value="notEquipped">Not equipped</option>
          </select>
        </label>
        </div>
        {props.tab === 'loadout' ? <LoadoutBoard slots={loadoutSlots(model)} extra={wornSlotless(model)} figureDrop={figureDrop} /> : null}
        <div data-testid="gear-lists" style={GEAR_LAYOUT.lists}>
        {model.rows.length === 0 ? <p style={quiet}>Nothing held yet.</p> : null}
        {props.tab === 'loadout' ? (
          <div data-testid="loadout-list">
            {model.rows.length > 0 && wearables.length === 0 ? <p style={quiet}>No wearable items.</p> : null}
            {wearables.map((entry) => {
              const at = `row:${entry.row.id}`;
              return <div key={at}>{gearLine(itemOf.get(entry.row)!, at, entry.where)}</div>;
            })}
          </div>
        ) : null}
        {pack ? (
          <div data-testid={`${props.tab}-table`} {...(stashSection ? dropZone(stashSection.id, `section:${stashSection.id}`) : {})}>
            {wornNote ? (
              <div data-testid="pack-note" role="note" style={{ ...quiet, margin: '0.4rem 0' }}>
                <div>{`Worn in slots: ${lb(wornNote.wornSlotLbs)} lb${wornNote.unweighed > 0 ? ` (${wornNote.unweighed} worn item${wornNote.unweighed === 1 ? '' : 's'} with no weight from the engine)` : ''}`}</div>
                {wornNote.slotless.map((line) => (
                  <div key={line.row.id}>{line.text}</div>
                ))}
              </div>
            ) : null}
            {stashSection ? (
              <>
                <div data-testid={`gear-location-${stashSection.id}`} style={{ fontSize: '0.8rem', fontWeight: 700, marginTop: '0.4rem' }}>
                  {stashSection.label}
                  {stashSection.places ? <span style={{ ...quiet, fontWeight: 400, marginLeft: '0.4rem' }}>{stashSection.places}</span> : null}
                  <span style={{ ...quiet, fontWeight: 400, marginLeft: '0.4rem' }}>Not counted in carried weight</span>
                </div>
                {formAt(`section:${stashSection.id}`)}
              </>
            ) : null}
            <div role="group" aria-label={props.tab === 'stash' ? 'Sort the Stash table' : 'Sort the Pack table'} style={{ display: 'flex', gap: 0, margin: '0.25rem 0' }}>
              {PACK_COLUMNS.map(({ key, label }) => {
                const on = tableSort?.key === key;
                const arrow = on ? (tableSort.descending ? ' ▼' : ' ▲') : '';
                return (
                  <button
                    key={key}
                    type="button"
                    data-testid={`${props.tab}-sort-${key}`}
                    aria-label={`Sort by ${label.toLowerCase()}${on ? (tableSort.descending ? ', descending' : ', ascending') : ''}`}
                    aria-pressed={on}
                    onClick={() => setTableSort(nextPackSort(tableSort, key))}
                    style={{ ...button, ...(key === 'name' ? {} : cellWidth[key]), fontWeight: on ? 700 : 400, textAlign: 'left' }}
                  >
                    {`${label}${arrow}`}
                  </button>
                );
              })}
            </div>
            {pack.loose.length > 0 ? (
              <div data-testid="pack-loose">
                <div style={{ fontSize: '0.8rem', fontWeight: 700, marginTop: '0.4rem' }}>{props.tab === 'stash' ? 'Loose' : 'Not packed'}</div>
                {pack.loose.map((item) => gearItem(item, true))}
              </div>
            ) : null}
            {pack.containers.length === 0 ? props.tab === 'pack' ? <p style={quiet}>No carried container.</p> : null : pack.containers.map((item) => gearItem(item, true))}
          </div>
        ) : null}
        <p style={{ ...quiet, marginTop: '0.5rem' }}>{DROP_SELL_DISCARD_CAPTION}</p>
        {props.detail}
        {pending?.kind === 'sell' ? (
          <SellDialog
            key={`sell-${pending.row.id}`}
            label={pending.row.label}
            held={pending.row.held}
            busy={props.busy}
            loadBundleGp={() => props.loadSellPrice(pending.row)}
            onConfirm={confirm}
            onCancel={() => setPending(null)}
          />
        ) : null}
        {customizing ? (
          <CustomizeCopyDialog
            key={copyId(customizing.copy)}
            held={customizing.row.held}
            target={customizing}
            busy={props.busy}
            onRename={(copy, text) => {
              setCustomizing(null);
              props.onCustomizeName(copy, text);
            }}
            onAttach={(target) => {
              setCustomizing(null);
              props.onCustomizeModifier({ copy: target.copy, title: target.title });
            }}
            onClose={() => setCustomizing(null)}
          />
        ) : null}
        </div>
      </div>
    </section>
  );
}

export interface GearScreenProps {
  characterId: string;
  load: () => Promise<PlacedEquipmentCopyDto[]>;
  /** A new value re-reads the held list: any saved change arrives as a new detail. */
  refreshKey: unknown;
  context: GearContext;
  armorClass: number | null;
  carriedLbs: number | null;
  sets?: EquipmentSetsSummaryDto;
  /**
   * Runs one write (a move, a discard, a set change) with its `savedAt`, then re-reads the sheet (not when `reload` is
   * false); resolves to the refusal, word for word, or null when it saved.
   */
  onChange: (write: (savedAt: string) => Promise<unknown>, reload?: boolean) => Promise<string | null>;
  /** Re-reads the sheet: the one-time move's single reload after its last write. */
  onRefresh: () => Promise<void>;
  /** Sells pieces of a stack for the sell window's gp total (none when no price is listed); resolves like `onChange`. */
  onSell: (held: PlacedEquipmentCopyDto, quantity?: number, negotiatedGp?: number) => Promise<string | null>;
  /** Customize's Attach modifier: opens the Equipmods picker for this copy. */
  onPickModifier: (target: CustomizeTarget) => void;
  /** Reads the detail panel's data for one held copy (`describe_held_equipment`). */
  describe: (copy: CopyKeyDto) => Promise<HeldEquipmentDetailDto>;
}

/**
 * The Gear tab's gear screen (SD-41 `decisions.md §13`): replaces the Equipment panel. Reads the held
 * stacks off `list_held_equipment` whenever `refreshKey` changes; every button is a real write.
 */
export function GearScreen(props: GearScreenProps) {
  const [copies, setCopies] = useState<PlacedEquipmentCopyDto[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [tab, setTab] = useState<GearTab>('loadout');
  const [catalog, setCatalog] = useState<GearCatalog | null>(null);
  const [catalogError, setCatalogError] = useState<string | null>(null);
  const [detail, setDetail] = useState<{ id: string; dto: HeldEquipmentDetailDto } | { id: string; error: string } | null>(null);
  const model = copies === null ? null : gearScreenModel(copies, props.context);
  // A sold, discarded or regrouped row is no longer there to describe.
  const selected = model?.rows.find((row) => row.id === selectedId) ?? null;

  useEffect(() => {
    if (!selected) {
      setDetail(null);
      return;
    }
    let current = true;
    const id = selected.id;
    props
      .describe(selected.held.copies[0])
      .then((dto) => current && setDetail({ id, dto }))
      .catch((cause: unknown) => current && setDetail({ id, error: cause instanceof Error ? cause.message : String(cause) }));
    return () => {
      current = false;
    };
    // `describe` is a new closure each render; the row and the held list are what change it.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selected?.id, copies]);

  useEffect(() => {
    let current = true;
    loadGearCatalog()
      .then((loaded) => current && setCatalog(loaded))
      .catch((cause: unknown) => current && setCatalogError(cause instanceof Error ? cause.message : String(cause)));
    return () => {
      current = false;
    };
  }, []);

  // The character the held list in `copies` belongs to: the one-time move acts only on its own character's list.
  const loadedFor = useRef<string | null>(null);
  useEffect(() => {
    let current = true;
    const forId = props.characterId;
    props
      .load()
      .then((loaded) => {
        if (current) {
          loadedFor.current = forId;
          setCopies(loaded);
          setLoadError(null);
        }
      })
      .catch((cause: unknown) => {
        if (current) {
          setLoadError(cause instanceof Error ? cause.message : String(cause));
        }
      });
    return () => {
      current = false;
    };
    // `load` is a new closure each render; `refreshKey` is what says the character changed.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.refreshKey]);

  const [notice, setNotice] = useState<string | null>(null);
  const act = (result: Promise<string | null>) => {
    setBusy(true);
    setRefusal(null);
    setNotice(null);
    void result.then(setRefusal).finally(() => setBusy(false));
  };
  const write = (call: (savedAt: string) => Promise<unknown>) => act(props.onChange(call));
  const characterId = props.characterId;

  // The one-time move (`decisions.md` D-10, D-11): on opening the gear tabs, loose carried items are put away and a
  // note says where. It waits for the catalog (the slotless-wearable rule) and runs once per character while the
  // screen is open, so a move the backend refuses is named in the note, not retried on every re-read.
  const [moveNote, setMoveNote] = useState<string[]>([]);
  const movedFor = useRef<string | null>(null);
  useEffect(() => {
    if (model === null || catalog === null || loadedFor.current !== characterId || movedFor.current === characterId) {
      return;
    }
    movedFor.current = characterId;
    const calls = {
      move: (copy: CopyKeyDto, location: LocationDto, quantity?: number) => props.onChange((savedAt) => moveEquipmentCopy({ characterId, copy, location, quantity, savedAt }), false),
      reread: props.load,
      refresh: props.onRefresh,
    };
    setBusy(true);
    void runOneTimeMove(model, (row) => isSlotlessWearable(row, catalog), calls)
      .then((result) => setMoveNote(result.lines))
      .catch((cause: unknown) => setRefusal(cause instanceof Error ? cause.message : String(cause)))
      .finally(() => setBusy(false));
    // `model` is rebuilt each render; the held list, the catalog and the character are what can start the move.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [copies, catalog, characterId]);
  const active = props.sets?.active ?? '';

  if (loadError) {
    return (
      <p role="alert" style={danger}>
        {loadError}
      </p>
    );
  }
  if (model === null) {
    return <p style={quiet}>Loading what this character holds.</p>;
  }
  const shown = selected && detail?.id === selected.id ? detail : null;
  return (
    <>
      {catalogError ? (
        <p role="alert" style={danger}>
          {catalogError}
        </p>
      ) : null}
      <OneTimeMoveNote lines={moveNote} onClose={() => setMoveNote([])} />
      <GearPanels
        model={model}
        tab={tab}
        slotlessWearable={catalog ? (row) => isSlotlessWearable(row, catalog) : undefined}
        kindOf={catalog ? (row) => gearKind(row.held.itemId, catalog) : undefined}
        onTab={setTab}
        selectedId={selected?.id ?? null}
        onSelect={(row) => setSelectedId(row.id)}
        detail={
          shown === null ? null : 'dto' in shown ? (
            <GearDetail detail={shown.dto} locationLabel={selected!.locationLabel} />
          ) : (
            <p role="alert" style={danger}>
              {shown.error}
            </p>
          )
        }
        armorClass={props.armorClass}
        carriedLbs={props.carriedLbs}
        sets={props.sets}
        busy={busy}
        refusal={refusal}
        onMove={(row, location, quantity) => write((savedAt) => moveEquipmentCopy({ characterId, copy: row.held.copies[0], location, quantity, savedAt }))}
        notice={notice}
        onWear={(row, takeOff) => {
          setBusy(true);
          setRefusal(null);
          setNotice(null);
          const calls = { move: (copy: CopyKeyDto, location: LocationDto, quantity?: number) => props.onChange((savedAt) => moveEquipmentCopy({ characterId, copy, location, quantity, savedAt })), reread: props.load };
          void wearItem(model, row, calls, takeOff)
            .then((result) => {
              // A ring question here means the held list changed since the click; the user asks again on the new list.
              setRefusal(result.kind === 'ask' ? 'Both ring places are in use now; pick the ring again.' : result.refusal);
              setNotice(result.kind === 'done' ? result.note : null);
            })
            .catch((cause: unknown) => setRefusal(cause instanceof Error ? cause.message : String(cause)))
            .finally(() => setBusy(false));
        }}
        onDrop={(row, quantity) => write((savedAt) => moveEquipmentCopy({ characterId, copy: row.held.copies[0], location: { kind: 'notCarried' }, quantity, savedAt }))}
        onSell={(row, quantity, negotiatedGp) => act(props.onSell(row.held, quantity, negotiatedGp))}
        loadSellPrice={async ({ held }) => {
          // A `+N` copy is priced at the Market's offer, as `copy_price_gp` prices it; a plain one at its record.
          if (held.bonus > 0 && held.costOverrideCopper === undefined) {
            const lists = await Promise.all(MARKET_CATEGORIES.map(({ value }) => listMarket({ category: value, nameContains: held.baseName })));
            return sellBundleGp(held, null, rowOfHeldCopy(lists.flatMap((list) => mapMarketTableRows(list.entries)), held));
          }
          return sellBundleGp(held, (await props.describe(held.copies[0])).entry.costGp, null);
        }}
        onDiscard={(row, quantity, emptyFirst) => write((savedAt) => discardEquipmentCopy({ characterId, copy: row.held.copies[0], quantity, emptyFirst, savedAt }))}
        onCustomizeName={(copy, text) => write(() => renameEquipmentCopy(renameRequest(characterId, copy, text)))}
        onCustomizeModifier={props.onPickModifier}
        onSets={{
          activate: (name) => write((savedAt) => activateEquipmentSet({ characterId, name, savedAt })),
          create: (name, copyActive) => write(() => createEquipmentSet({ characterId, name, copyActive })),
          rename: (to) => write(() => renameEquipmentSet({ characterId, from: active, to })),
          remove: () => write((savedAt) => deleteEquipmentSet({ characterId, name: active, savedAt })),
        }}
      />
    </>
  );
}
