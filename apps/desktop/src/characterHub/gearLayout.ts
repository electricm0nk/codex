import type { CSSProperties } from 'react';

const fill: CSSProperties = { display: 'flex', flex: '1 1 0', flexDirection: 'column' };

/**
 * The Gear tab is a column of the window's height (`decisions.md` D-3): it takes what the sheet's centre column has
 * left, so the centre has nothing to scroll; the figure takes what it can of that and the lists scroll in their own
 * box. A window shorter than the figure's and the lists' least heights scrolls the tab's own box, never the page.
 */
/** The dot numbers' smallest size in px (CODEX-41: labels stay readable when the figure is scaled). */
export const LEAST_NUMBER_PX = 8;

export const GEAR_LAYOUT = {
  /** CharacterSheet: the sheet's tab row and tab box on the Gear tab. */
  area: { ...fill, marginTop: '0.4rem', minHeight: 0 },
  /** CharacterSheet: the Gear tab's box. */
  tabBox: { ...fill, minHeight: 0, overflowY: 'auto', padding: '1.25rem' },
  /** Money, carried weight and the Market in one row, so the gear screen keeps the height. */
  topRow: { alignItems: 'flex-start', display: 'flex', flex: 'none', flexWrap: 'wrap', gap: '0 0.75rem' },
  /** Each box between the tab box and the lists: grows into the height, never below its content (min-height auto). */
  link: fill,
  /** Loadout: the figure and the slot table side by side; the figure takes the board's height. Its least height (22rem = 352px) keeps the dot numbers at 4.6 x 352 / 200 = 8.1px, at least `LEAST_NUMBER_PX`. */
  board: { display: 'flex', flex: '1 1 0', gap: '0.75rem', marginBottom: '0.5rem', maxHeight: '34rem', minHeight: '22rem' },
  /** The rows, the Pack and Stash tables, the caption and the detail. */
  lists: { flex: '1 1 0', minHeight: '6rem', overflowY: 'auto' },
} satisfies Record<string, CSSProperties>;
