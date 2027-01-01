import type { CSSProperties } from 'react';
import type { EncumbranceDto } from '../boundary/loadCreateCharacter';
import type { ExplanationDto } from '../boundary/loadSavedCharacterDetail';
import { describeEncumbrance } from './encumbranceTabModel';
import { fmt, panel } from './panels/StatBox';

/**
 * The stat block under the name collapses to one line. The open block and the line both read one
 * `StatSources` built by the sheet from the engine; `STAT_LINE` is the one list of what the line shows.
 */
export interface StatSources {
  /** The engine's `hit_points.max`; `null` = Unknown. */
  hp: number | null;
  /** The engine's `initiative.total` row; `null` = absent. */
  initiative: ExplanationDto | null;
  /** The Armor Class the Defense tile shows. */
  ac: number;
  /** The engine's carried load; absent reads as absent. */
  encumbrance: EncumbranceDto | undefined;
}

export const STAT_LINE: readonly { label: string; value: (stats: StatSources) => string }[] = [
  { label: 'HP', value: (stats) => (stats.hp === null ? 'Unknown' : `${stats.hp}`) },
  { label: 'Initiative', value: (stats) => (stats.initiative ? fmt(stats.initiative.value) : '—') },
  { label: 'AC', value: (stats) => `${stats.ac}` },
  // The open block's label without " Load": "Light", as the operator wrote it.
  { label: 'Encumbrance', value: (stats) => (stats.encumbrance ? describeEncumbrance(stats.encumbrance).levelLabel.replace(/ Load$/, '') : '—') },
];

export function statLineEntries(stats: StatSources): { label: string; value: string }[] {
  return STAT_LINE.map((entry) => ({ label: entry.label, value: entry.value(stats) }));
}

// Open or collapsed, held while the app runs (across characters); every app start opens.
let statBlockOpen = true;
export const isStatBlockOpen = () => statBlockOpen;
export function rememberStatBlockOpen(open: boolean) {
  statBlockOpen = open;
}

/** The name box's style; the collapsed line uses it too, so both boxes are one size. */
export const NAME_BOX_STYLE: CSSProperties = {
  ...panel,
  alignItems: 'center',
  boxSizing: 'border-box',
  display: 'flex',
  gap: '0.75rem',
  height: '3.4rem',
  justifyContent: 'space-between',
  padding: '0.6rem 0.75rem',
};

export function StatBlockToggle(props: { open: boolean; onToggle: () => void }) {
  return (
    <button
      type="button"
      className="no-print"
      aria-expanded={props.open}
      aria-label={props.open ? 'Collapse the stat block' : 'Expand the stat block'}
      title={props.open ? 'Collapse the stat block' : 'Expand the stat block'}
      onClick={props.onToggle}
      style={{ background: 'none', border: 'none', color: 'var(--color-text-secondary)', cursor: 'pointer', fontSize: '0.9rem', padding: '0 0.2rem' }}
    >
      {props.open ? '▾' : '◂'}
    </button>
  );
}

/** No `onToggle` = no triangle (the Gear tab, where the block does not open). */
export function StatLine(props: { stats: StatSources; open: boolean; onToggle?: () => void }) {
  return (
    <div className="no-print" data-testid="sheet-stat-line" style={{ ...NAME_BOX_STYLE, justifyContent: 'flex-start' }}>
      {props.onToggle ? <StatBlockToggle open={props.open} onToggle={props.onToggle} /> : null}
      <p style={{ display: 'flex', flexWrap: 'nowrap', gap: '1.25rem', margin: 0, overflow: 'hidden', whiteSpace: 'nowrap' }}>
        {statLineEntries(props.stats).map((entry) => (
          <span key={entry.label}>
            <span style={{ color: 'var(--color-text-muted)', fontSize: '0.75rem' }}>{entry.label}:</span>{' '}
            <span style={{ fontWeight: 700 }}>{entry.value}</span>
          </span>
        ))}
      </p>
    </div>
  );
}
