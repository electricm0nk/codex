import { assertEqual } from '../testSupport/asserts';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadCancelTarget } from './hubNavigation';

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
