/**
 * The engine's granted-feat and senses rows, read for the screen. A held record (a worn item, a
 * class level, the race) grants a feat as `feat.granted.<feat>`, value 1, detail
 * "<name>: granted by <source>; not a chosen feat": it is shown beside the chosen feats, never
 * added to them. Each sense the character holds from any source is `senses.<sense>`, its value the
 * range in feet (1 for a sense with no range). The print reads the same rows (`print/blocks`).
 */
type Row = { id: string; value: number; detail?: string };

const GRANTED_PREFIX = 'feat.granted.';
const SENSES_PREFIX = 'senses.';
const NOT_CHOSEN = '; not a chosen feat';

export interface GrantedFeatLine {
  id: string;
  name: string;
  /** The row's words naming the source: "granted by the worn <item>". */
  source: string;
}

export function readGrantedFeats(rows: ReadonlyArray<Row>): GrantedFeatLine[] {
  return rows
    .filter((row) => row.id.startsWith(GRANTED_PREFIX))
    .map((row) => {
      const detail = row.detail ?? '';
      const at = detail.indexOf(': ');
      const name = at < 0 ? row.id.slice(GRANTED_PREFIX.length) : detail.slice(0, at);
      const rest = at < 0 ? detail : detail.slice(at + 2);
      const source = rest.endsWith(NOT_CHOSEN) ? rest.slice(0, -NOT_CHOSEN.length) : rest;
      return { id: row.id, name, source };
    });
}

const SENSE_NAMES: Record<string, string> = { low_light_vision: 'Low-Light Vision', see_in_darkness: 'See in Darkness' };

/** `darkvision` 60 reads `Darkvision 60 ft.`; a sense with no range (value 1) reads its name. */
function senseText(sense: string, range: number): string {
  const name = SENSE_NAMES[sense] ?? sense.split('_').map((word) => word.charAt(0).toUpperCase() + word.slice(1)).join(' ');
  return range > 1 ? `${name} ${range} ft.` : name;
}

/** Every `senses.<sense>` row as the Vision cell prints it, in the engine's order; `null` with none. */
export function readSenses(rows: ReadonlyArray<Row>): string | null {
  const senses = rows.filter((row) => row.id.startsWith(SENSES_PREFIX)).map((row) => senseText(row.id.slice(SENSES_PREFIX.length), row.value));
  return senses.length === 0 ? null : senses.join(', ');
}

/** The Vision cell: the Minesight row's darkvision, else the engine's senses rows, else the race roster's words. */
export function visionCell(minesightFt: number | null, senses: string | null, roster: string): string {
  if (minesightFt !== null) {
    return `Darkvision ${minesightFt} ft.`;
  }
  return senses ?? roster;
}
