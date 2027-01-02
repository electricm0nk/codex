import { assertEqual } from '../testSupport/asserts';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterCreate, loadCancelTarget } from './hubNavigation';

const rows = [{ characterId: 'a' }, { characterId: 'b' }];

// sheet -> Open -> Cancel = the sheet
assertEqual(loadCancelTarget({ enteredFromSheet: true, sheetCharacterId: 'a', rows }), 'sheet', 'Cancel returns to the open sheet');
// main screen -> Load -> Cancel = the main screen
assertEqual(loadCancelTarget({ enteredFromSheet: false, sheetCharacterId: 'a', rows }), 'landing', 'Load from the main screen cancels to the main screen');
assertEqual(loadCancelTarget({ enteredFromSheet: false, sheetCharacterId: null, rows }), 'landing', 'no sheet: main screen');
// the open character was deleted on Load -> Cancel = the main screen
assertEqual(
  loadCancelTarget({ enteredFromSheet: true, sheetCharacterId: 'a', rows: [{ characterId: 'b' }] }),
  'landing',
  'a deleted open character cancels to the main screen',
);
assertEqual(loadCancelTarget({ enteredFromSheet: true, sheetCharacterId: 'a', rows: null }), 'sheet', 'list not loaded yet: keep the sheet');
// campaign -> character -> Open -> Cancel -> Close = the campaign: Open on any of the three sheet kinds
// must not overwrite the sheet's Close target (it only marks that Load came from a sheet).
const page = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'CharacterHubPage.tsx'), 'utf8');
assertEqual(page.split("setLoadFromSheet(true);").length - 1, 3, 'all three sheet kinds mark Load as entered from a sheet');
assertEqual(/setSheetReturnMode\('load'\);\s*setMode\('load'\)/.test(page), false, 'Open does not reset the sheet return target');
// sheet -> Open -> pick + Load -> Close -> Cancel = the main screen: picking a character on Load ends "entered from a sheet".
assertEqual(
  /onOpenSheet=\{\(row, detail\) => \{\s*(?:\/\/[^\n]*\s*)?setLoadFromSheet\(false\);\s*setSheet\(\{ row, detail \}\);\s*setSheetReturnMode\('load'\)/.test(page),
  true,
  'opening a character from the Load list clears the entered-from-sheet mark',
);

// After a create: saved and opened = the sheet, holding what was read.
const detail = { id: 'new' };
const opened = afterCreate(true, { detail });
assertEqual(opened.to, 'sheet', 'saved and opened: the sheet');
assertEqual(opened.to === 'sheet' && opened.detail === detail, true, 'the sheet gets the detail that was read');
// saved and not opened = the form, with a message that says both things and where the character is.
const notOpened = afterCreate(true, { error: 'disk read failed' });
assertEqual(
  notOpened.to === 'form' ? notOpened.message : notOpened.to,
  'The character is saved, but it could not be opened. Open it from Load Character. Reason: disk read failed',
  'saved and not opened: the form says so',
);
// the player left the form while the save ran = no jump, opened or not.
assertEqual(afterCreate(false, { detail }).to, 'nowhere', 'the player left the form: no jump to the sheet');
assertEqual(afterCreate(false, { error: 'disk read failed' }).to, 'nowhere', 'the player left the form: no message either');

// The wiring around it (no DOM here, so read as text). The Pathfinder form opens the sheet; Close goes to the Load list.
assertEqual(page.includes('<CreateCharacterForm onCreated={openCreated} />'), true, 'the Pathfinder form opens the new character');
const openCreated = page.slice(page.indexOf('async function openCreated'), page.indexOf("if (mode === 'landing')"));
assertEqual(openCreated.split('loadSavedCharacterDetail(').length - 1, 1, 'one load of the new character');
assertEqual(/setLoadFromSheet\(false\);[^}]*setSheet\([^;]*;\s*setSheetReturnMode\('load'\);\s*setMode\('sheet'\)/.test(openCreated), true, 'Close on the sheet goes to the Load list');
// The form saves the bio, then Custom, then opens; a saved draft keeps Create disabled.
const form = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'CreateCharacterForm.tsx'), 'utf8');
const order = ['await createCharacterRuntime(', 'await updateCharacterBio(', 'await saveCharacterCustom(', 'await props.onCreated('].map((call) => form.indexOf(call));
assertEqual(order.every((at, i) => at > (i === 0 ? 0 : order[i - 1])), true, 'create, bio, Custom, open: in that order');
assertEqual(form.includes('disabled={submitting || savedNotOpened !== null || levels.length === 0}'), true, 'a saved draft cannot be created again');
