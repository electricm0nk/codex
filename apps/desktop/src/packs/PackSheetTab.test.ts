import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../testSupport/asserts';
import { PackSheetTab } from './PackSheetTab';
import type { PackRecord, PackRow, SheetLayout } from './packStore';

/**
 * The pack sheet tab (technical-design §7.9, R-7): it shows every explanation row the engine gives
 * the example character, laid out by the example pack's layout, with each row's parts; a row the
 * layout does not place is still shown; and it prints each value as the engine gave it, never one
 * it works out itself.
 */

const packsDir = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..', '..', 'docs', 'packs');
const expected = JSON.parse(readFileSync(join(packsDir, 'example_expected_rows.json'), 'utf8')) as {
  character: { picks: Record<string, string[]> };
  rows: PackRow[];
};
const layout = JSON.parse(readFileSync(join(packsDir, 'example', 'layout', 'sheet.json'), 'utf8')) as SheetLayout;
const records: PackRecord[] = readdirSync(join(packsDir, 'example'))
  .filter((name) => name.endsWith('.json') && name !== 'MANIFEST.json')
  .flatMap((name) => JSON.parse(readFileSync(join(packsDir, 'example', name), 'utf8')) as PackRecord[]);

function render(rows: PackRow[], sheet: SheetLayout | null): string {
  return renderToStaticMarkup(createElement(PackSheetTab, { rows, picks: expected.character.picks, layout: sheet, records }));
}

function escapeHtml(text: string): string {
  return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#x27;');
}

/** The markup of the element that shows row `id`: from its `data-row` attribute to the element's end marker. */
function rowMarkup(html: string, id: string): string {
  const start = html.indexOf(`data-row="${escapeHtml(id)}"`);
  if (start < 0) return '';
  const end = html.indexOf('data-row-end', start);
  return html.slice(start, end < 0 ? undefined : end);
}

function checkEveryRowShown(html: string, rows: PackRow[], what: string): void {
  assert(rows.length > 0, `${what}: the expected rows file holds rows`);
  for (const row of rows) {
    const shown = rowMarkup(html, row.id);
    assert(shown !== '', `${what}: row ${row.id} is on the sheet tab`);
    assert(shown.includes(escapeHtml(row.value)), `${what}: row ${row.id} shows its value ${row.value}`);
    for (const part of row.parts) {
      assert(
        shown.includes(escapeHtml(part.label)) && shown.includes(escapeHtml(part.value)),
        `${what}: row ${row.id} shows its part ${part.label} = ${part.value}`,
      );
    }
  }
}

// Every row of the expected rows file, by the example pack's layout.
const laidOut = render(expected.rows, layout);
checkEveryRowShown(laidOut, expected.rows, 'by the layout');

// The layout's own pieces: page titles, a text piece, a number piece's row, a track's two sides,
// the boxes of a box group, a list of the records the character has, and a record's rule text.
for (const page of layout.pages) {
  if (page.title) assert(laidOut.includes(escapeHtml(page.title)), `the page title ${page.title} is shown`);
}
assert(laidOut.includes('Name and calling'), 'a text piece shows its words');
const trackRows = rowMarkup(laidOut, 'Oil.current') + rowMarkup(laidOut, 'Oil.max');
assert(trackRows.includes('7'), 'the Oil track shows its current and max rows');
assertEqual(laidOut.split('data-box=').length - 1, 4, 'the box group draws 4 empty boxes');
assert(laidOut.includes('Tin Lantern') && laidOut.includes('Coil of Rope'), 'the Gear list names each item the character has');
assert(!laidOut.includes('Bridge Token'), 'the Gear list leaves out an item the character does not have');
assert(laidOut.includes(escapeHtml("Your lamp's oil.")), 'a rule_text piece shows its record text');
assertEqual(laidOut.split('data-blank-line').length - 1, 2, 'the Gear list adds its 2 blank lines');

// A row the layout does not place (the Pack Frame's counts) is still shown, with its parts.
assert(rowMarkup(laidOut, 'Pack Frame.used').includes('Tin Lantern'), 'an unplaced row shows with its parts');
// Each placed row is shown once.
assertEqual(laidOut.split('data-row="Grit"').length - 1, 1, 'a placed row is not shown again among the other rows');

// With no layout, the default sheet still shows every row.
checkEveryRowShown(render(expected.rows, null), expected.rows, 'the default sheet');

// R-7: the tab prints the engine's value as given; it does not add up the parts.
const told = expected.rows.map((row) => (row.id === 'Pack Frame.used' ? { ...row, value: '99' } : row));
const toldHtml = render(told, layout);
assert(rowMarkup(toldHtml, 'Pack Frame.used').includes('99'), "the tab shows the engine's value, not the sum of the parts");
// A warning row (a record the pack dropped) shows as the engine gave it.
const warned = [...expected.rows, { id: 'Gear.warning.1', label: 'an item is not in the pack', value: 'warning', parts: [] }];
checkEveryRowShown(render(warned, layout), warned, 'with a warning row');

console.log('PackSheetTab: every expected row shown, by the layout and by default; values as the engine gave them');
