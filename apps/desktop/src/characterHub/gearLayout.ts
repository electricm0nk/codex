import type { CSSProperties } from 'react';

const fill: CSSProperties = { display: 'flex', flex: '1 1 0', flexDirection: 'column', minHeight: 0 };

/**
 * The Gear tab is a column of the window's height (`decisions.md` D-3): it takes what the sheet's centre column has
 * left, so the centre has nothing to scroll; the figure takes what it can of that and the lists scroll in their own
 * box. A short window shrinks the figure, never scrolls past it (CODEX-116). The boxes above the board are capped by
 * the tab box's height (`cqh`): first the money row, then the gear heading and the tools row give up height (each
 * scrolls in its own box) so the board keeps its 22rem; in a window too short even for that, the board shrinks to
 * 2.5rem and its dot numbers drop below their least size (D-3 wins over CODEX-41).
 */
const yields = (maxHeight: string): CSSProperties => ({ flex: 'none', maxHeight, overflowY: 'auto' });
/** The dot numbers' smallest size in px (CODEX-41: labels stay readable when the figure is scaled). */
export const LEAST_NUMBER_PX = 8;

export const GEAR_LAYOUT = {
  /** CharacterSheet: the sheet's tab row and tab box on the Gear tab. */
  area: { ...fill, marginTop: '0.4rem' },
  /** CharacterSheet: the Gear tab's box. */
  tabBox: { ...fill, containerType: 'size', overflowY: 'auto', padding: '1.25rem' },
  /** Money, carried weight and the Market in one row; in a short window it shrinks and scrolls in its own box. */
  topRow: { ...yields('max(0px, 100cqh - 41rem)'), alignItems: 'flex-start', display: 'flex', flexWrap: 'wrap', gap: '0 0.75rem' },
  /** GearScreen: the heading, the tab buttons, the set row and the notes; one line of it stays in a tiny window. */
  head: yields('max(2.25rem, 100cqh - 30rem)'),
  /** GearScreen: the warnings, the pack and vault icons and the filter, above the board. */
  tools: yields('max(2.25rem, 100cqh - 30rem)'),
  /** Each box between the tab box and the lists: grows into the height and may shrink, so the room reaches the figure. */
  link: fill,
  /** Loadout: the figure and the slot table side by side; the figure takes the board's height. Its first height (22rem = 352px) keeps the dot numbers at 4.6 x 352 / 200 = 8.1px, at least `LEAST_NUMBER_PX`; a window too short for that shrinks it to 2.5rem (D-3 wins, CODEX-116). */
  board: { display: 'flex', flex: '1 1 22rem', gap: '0.75rem', marginBottom: '0.5rem', maxHeight: '34rem', minHeight: '2.5rem' },
  /** The rows, the Pack and Stash tables, the caption and the detail. */
  lists: { flex: '1 1 0', minHeight: '2rem', overflowY: 'auto' },
} satisfies Record<string, CSSProperties>;
