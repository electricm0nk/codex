import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../../testSupport/asserts';
import { PackSavedScreen, SavedCharactersList } from './PackBuildScreen';
import type { PackView } from './buildSteps';

/**
 * Opening a saved pack character again (technical-design §7.7, R-9): the build screen lists the
 * pack's saved characters (`pack_list_characters`) by the label the print uses and the pack version
 * each was saved with, and Open shows the character on the same saved screen as after Finish and
 * save (`pack_load_character`): the print controls and the sheet tab. A character whose pack has
 * since dropped a picked record opens with the engine's warning row on its sheet. Static renders;
 * the screen's source is read to prove the commands are called; the UI smoke row
 * `pack-reopen-example-character-from-the-list` opens one in the app.
 */

const here = dirname(fileURLToPath(import.meta.url));
const expected = JSON.parse(readFileSync(join(here, '..', '..', '..', '..', '..', 'docs', 'packs', 'example_expected_rows.json'), 'utf8')) as { rows: PackView['rows'] };

function theListShowsEachSavedCharacterWithItsPackVersionAndAnOpenButton() {
  const characters = [
    { character_id: 'pc-2', label: 'Lantern Road character', pack_version: '0.2.0', saved_at_ms: 1765280000000 },
    { character_id: 'pc-1', label: 'Wren', pack_version: '0.1.0', saved_at_ms: 1765200000000 },
  ];
  const html = renderToStaticMarkup(createElement(SavedCharactersList, { characters, onOpen: () => undefined }));
  assert(html.includes('Saved characters'), `the list is headed: ${html}`);
  const when = (ms: number) => new Date(ms).toLocaleString();
  assert(html.includes(`Lantern Road character (saved ${when(1765280000000)} with 0.2.0)`), `the first entry with its save time and version: ${html}`);
  assert(html.includes(`Wren (saved ${when(1765200000000)} with 0.1.0)`), `the second entry with its save time and version: ${html}`);
  assertEqual((html.match(/aria-label="Open [^"]*"/g) ?? []).length, 2, 'one Open button per saved character');
  assertEqual(renderToStaticMarkup(createElement(SavedCharactersList, { characters: [], onOpen: () => undefined })), '', 'no saved character: no list');
}

function anOpenedCharacterWhosePackDroppedARecordShowsTheWarningRow() {
  const warning = { id: 'Gear.warning.1', label: 'Coil of Rope is not in Lantern Road 0.2.0', value: 'warning', parts: [] };
  const view: PackView = {
    character: {
      schema_version: 1,
      character_id: 'pc-1',
      display_label: '',
      saved_at: 1,
      game_system: 'lantern-road',
      pack: { id: 'lantern-road', version: '0.1.0', rules_version: '1.0' },
      choices: { abilities: {}, picks: { Gear: ['Tin Lantern', 'Coil of Rope'] }, track_current: {}, texts: {} },
    },
    rows: [...expected.rows.filter((r) => r.id !== 'Pack Frame.used'), warning],
    errors: [],
  };
  const html = renderToStaticMarkup(createElement(PackSavedScreen, { view, sheet: { layout: null, records: [] } }));
  assert(html.includes('Saved with lantern-road 0.1.0.'), `the pack version it was saved with: ${html}`);
  assert(html.includes(warning.label) && html.includes('>warning<'), `the warning row on the sheet: ${html}`);
  assert(html.includes('>Save PDF<') && html.includes('>Print<'), `the print controls stand on the opened screen: ${html}`);
}

function theScreenListsAndOpensThroughTheCommands() {
  const screen = readFileSync(join(here, 'PackBuildScreen.tsx'), 'utf8');
  const steps = readFileSync(join(here, 'buildSteps.ts'), 'utf8');
  assert(steps.includes("invoke<SavedPackCharacter[]>('pack_list_characters', { packId })"), 'packListCharacters calls pack_list_characters');
  assert(steps.includes("invoke<PackView>('pack_load_character', { characterId })"), 'packLoadCharacter calls pack_load_character');
  assert(/packListCharacters\(props\.packId\)/.test(screen) && /packLoadCharacter\(characterId\)/.test(screen), 'the build screen lists and opens through them');
}

theListShowsEachSavedCharacterWithItsPackVersionAndAnOpenButton();
anOpenedCharacterWhosePackDroppedARecordShowsTheWarningRow();
theScreenListsAndOpensThroughTheCommands();
console.log('packSavedCharacters.test.ts: all assertions passed');
