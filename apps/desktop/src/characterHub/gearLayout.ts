import type { CSSProperties } from 'react';

const fill: CSSProperties = { display: 'flex', flex: '1 1 0', flexDirection: 'column', minHeight: 0 };

/**
 * The Gear tab is a column of the window's height (`decisions.md` D-3): it takes what the sheet's centre column has
 * left, so the centre has nothing to scroll; the figure takes what it can of that and the lists scroll in their own
 * box. A short window shrinks the figure, never scrolls past it (CODEX-116): the board asks for 22rem first, then the
 * money row and the board give up height together, down to the board's least height (D-3 over CODEX-41's number size).
 */
/** The dot numbers' smallest size in px (CODEX-41: labels stay readable when the figure is scaled). */
export const LEAST_NUMBER_PX = 8;

export const GEAR_LAYOUT = {
  /** CharacterSheet: the sheet's tab row and tab box on the Gear tab. */
  area: { ...fill, marginTop: '0.4rem' },
  /** CharacterSheet: the Gear tab's box. */
  tabBox: { ...fill, overflowY: 'auto', padding: '1.25rem' },
  /** Money, carried weight and the Market in one row; in a short window it shrinks and scrolls in its own box. */
  topRow: { alignItems: 'flex-start', display: 'flex', flex: '0 1 auto', flexWrap: 'wrap', gap: '0 0.75rem', minHeight: 0, overflowY: 'auto' },
  /** Each box between the tab box and the lists: grows into the height and may shrink, so the room reaches the figure. */
  link: fill,
  /** Loadout: the figure and the slot table side by side; the figure takes the board's height. Its first height (22rem = 352px) keeps the dot numbers at 4.6 x 352 / 200 = 8.1px, at least `LEAST_NUMBER_PX`; a window too short for that shrinks it to 2.5rem (D-3 wins, CODEX-116). */
  board: { display: 'flex', flex: '1 1 22rem', gap: '0.75rem', marginBottom: '0.5rem', maxHeight: '34rem', minHeight: '2.5rem' },
  /** The rows, the Pack and Stash tables, the caption and the detail. */
  lists: { flex: '1 1 0', minHeight: '2rem', overflowY: 'auto' },
} satisfies Record<string, CSSProperties>;
