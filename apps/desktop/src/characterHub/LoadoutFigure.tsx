import type { CSSProperties } from 'react';
import type { GearRow } from './gearScreenModel';
import type { LoadoutSlot } from './loadoutSlots';

// The line figure: one gender-neutral outline, drawn in the figure's 100 × 200 view box, in theme colours only.
const OUTLINE = [
  'M50 8 a10 11 0 1 1 -0.01 0', // head
  'M45 29 L45 34 M55 29 L55 34', // neck
  'M45 34 L30 40 L22 70 L14 112 M55 34 L70 40 L78 70 L86 112', // shoulders and arms
  'M30 40 L34 96 L36 120 L40 186 L48 186 L50 126 L52 186 L60 186 L64 120 L66 96 L70 40', // body and legs
  'M34 96 L66 96', // waist
].join(' ');

/** A dot number's size in view-box units; its px size follows the figure's box (`GEAR_LAYOUT` keeps that box big enough). */
export const NUMBER_SIZE = 4.6;

/** The Loadout figure: every slot's numbered dot, hollow when open, filled when in use. Only numbers are drawn on it, so it can shrink with its box. */
export function LoadoutFigure(props: { slots: ReadonlyArray<LoadoutSlot> }) {
  return (
    <svg role="img" aria-label="Worn slots" data-testid="loadout-figure" viewBox="0 0 100 200" preserveAspectRatio="xMidYMid meet" style={{ display: 'block', height: '100%', width: '100%' }}>
      <path d={OUTLINE} fill="none" stroke="var(--color-text-faint)" strokeWidth={1.2} strokeLinejoin="round" strokeLinecap="round" />
      {props.slots.map((slot) => (
        <g key={slot.number}>
          <title>{`${slot.number} ${slot.label}: ${slot.item ?? 'Open'}`}</title>
          <circle
            data-testid={`loadout-dot-${slot.number}`}
            data-state={slot.inUse ? 'in-use' : 'open'}
            cx={slot.x}
            cy={slot.y}
            r={4.2}
            fill={slot.inUse ? 'var(--color-text)' : 'none'}
            stroke="var(--color-text)"
            strokeWidth={0.8}
          />
          <text x={slot.x} y={slot.y} dy="0.35em" textAnchor="middle" fontSize={NUMBER_SIZE} fontWeight={700} fill={slot.inUse ? 'var(--color-surface)' : 'var(--color-text)'}>
            {slot.number}
          </text>
        </g>
      ))}
    </svg>
  );
}

const cell: CSSProperties = { borderBottom: '1px solid var(--color-border)', padding: '0.15rem 0.4rem', textAlign: 'left' };

/** The slot table beside the figure: the dot's number, the slot, and the item worn there or "Open"; then one row per worn slotless item, with no number (it has no dot). */
export function LoadoutSlotTable(props: { slots: ReadonlyArray<LoadoutSlot>; extra?: ReadonlyArray<GearRow> }) {
  return (
    <table data-testid="loadout-slot-table" style={{ borderCollapse: 'collapse', fontSize: '0.8rem', width: '100%' }}>
      <thead>
        <tr>
          <th style={cell}>#</th>
          <th style={cell}>Slot</th>
          <th style={cell}>Item</th>
        </tr>
      </thead>
      <tbody>
        {props.slots.map((slot) => (
          <tr key={slot.number} data-testid={`loadout-slot-${slot.number}`} data-state={slot.inUse ? 'in-use' : 'open'}>
            <td style={{ ...cell, fontWeight: 700 }}>{slot.number}</td>
            <td style={cell}>{slot.label}</td>
            <td style={{ ...cell, color: slot.inUse ? 'var(--color-text)' : 'var(--color-text-faint)', fontStyle: slot.inUse ? 'normal' : 'italic' }}>{slot.item ?? 'Open'}</td>
          </tr>
        ))}
        {(props.extra ?? []).map((row) => (
          <tr key={row.id} data-testid={`loadout-extra-${row.id}`} data-state="in-use">
            <td style={cell} />
            <td style={cell}>No slot</td>
            <td style={cell}>{row.label}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
