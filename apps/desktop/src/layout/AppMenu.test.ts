import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../testSupport/asserts';
import { AppMenuList, withOptions } from './AppMenu';

/**
 * The ☰ menu on every screen (decisions.md §24.10): Options opens the Settings modal; the fixed ⚙
 * button is gone. A screen with its own ☰ menu (the character sheet, the campaign sheet) puts
 * Options in it and claims the top bar; every other screen gets App's ☰ menu.
 */

const here = dirname(fileURLToPath(import.meta.url));
const srcRoot = join(here, '..');
const read = (path: string) => readFileSync(join(srcRoot, path), 'utf8');

// Options is the last entry and choosing it opens the Settings modal.
let opened = 0;
const sheetItems = [
  { label: 'Open', onSelect: () => undefined },
  { label: 'Print', onSelect: () => undefined },
];
const items = withOptions(sheetItems, () => {
  opened += 1;
});
assertEqual(items.map((item) => item.label).join(), 'Open,Print,Options', 'a screen menu keeps its entries and gains Options last');
assertEqual(items[2]!.dividerBefore, true, 'Options sits under a divider after the screen entries');
items[2]!.onSelect();
assertEqual(opened, 1, 'choosing Options opens the Settings modal');
assertEqual(withOptions([], () => undefined).map((item) => item.label).join(), 'Options', 'the app menu on a plain screen holds Options alone');

const html = renderToStaticMarkup(createElement(AppMenuList, { items, onChosen: () => undefined }));
assert(html.includes('>Options</button>'), `the open ☰ menu shows an Options entry: ${html}`);

// "Main menu" first (operator UI-1, decisions.md §26.1): present iff the hub claims a goMain (every mode but 'landing').
let wentMain = 0;
const goMain = () => {
  wentMain += 1;
};
const onScreen = withOptions(sheetItems, () => undefined, goMain);
assertEqual(onScreen.map((item) => item.label).join(), 'Main menu,Open,Print,Options', 'main menu is first on a screen menu');
assertEqual(onScreen[1]!.dividerBefore, true, 'main menu is first on a screen menu: a divider follows it');
assertEqual(
  withOptions([], () => undefined, goMain).map((item) => item.label).join(),
  'Main menu,Options',
  'main menu is first on the app menu'
);
assertEqual(
  withOptions(sheetItems, () => undefined, null).map((item) => item.label).join(),
  'Open,Print,Options',
  'main menu is absent when nothing claims it (the landing screen)'
);
assertEqual(withOptions([], () => undefined).map((item) => item.label).join(), 'Options', 'main menu is absent when nothing claims it (the landing screen): the app menu');
onScreen[0]!.onSelect();
assertEqual(wentMain, 1, 'choosing main menu runs the claimed goMain');
const mainHtml = renderToStaticMarkup(createElement(AppMenuList, { items: onScreen, onChosen: () => undefined }));
assert(mainHtml.indexOf('>Main menu</button>') >= 0 && mainHtml.indexOf('>Main menu</button>') < mainHtml.indexOf('>Open</button>'), `the open ☰ menu draws Main menu first: ${mainHtml}`);

// App: no ⚙ button; the host's openOptions opens SettingsModal; the app ☰ menu shows unless a screen claims the bar.
const app = read('App.tsx');
assert(!app.includes('⚙') && !/aria-label="Open\s+settings"/.test(app), 'the fixed ⚙ button is removed from App.tsx');
assert(/openOptions:\s*\(\)\s*=>\s*setSettingsOpen\(true\)/.test(app), 'the menu host opens the existing SettingsModal');
assert(/screenMenus === 0 \? <AppMenu items=\{\[\]\} fixed \/>/.test(app), 'App shows its own ☰ menu on every screen that has none');

// The fixed copy sits top-left and its dropdown opens to the right (operator, decisions.md D-15).
const menuSource = read('layout/AppMenu.tsx');
assert(/props\.fixed \? \{ position: 'fixed', left: 18, top: 18, zIndex: 950 \}/.test(menuSource), "the fixed ☰ menu's style is left: 18, top: 18");
assert(!/position: 'fixed', right:/.test(menuSource), 'the fixed ☰ menu is not pinned to the right');
assert(/\{ \.\.\.DROPDOWN_STYLE, left: 0 \}/.test(menuSource), "the dropdown is left-anchored (opens to the right)");
assert(!/top-right/.test(app + menuSource), 'no comment still says top-right');
// A sheet in SheetFrame that draws no bar menu of its own shows the fixed copy over its bar, so its bar name clears it on the left.
const framed = readdirSync(join(srcRoot, 'characterHub')).filter((name) => name.endsWith('CharacterSheet.tsx') && read(`characterHub/${name}`).includes('<SheetFrame') && !read(`characterHub/${name}`).includes('<AppMenu '));
assert(framed.length === 2, `two framed sheets have no menu of their own: ${framed.join()}`);
for (const name of framed) {
  const source = read(`characterHub/${name}`);
  assert(/marginLeft: '5rem'/.test(source) && !/marginRight: '4rem'/.test(source), `${name}: the bar name leaves room on the left for the menu`);
}

// Every screen kind the hub renders (CharacterHubPage's Mode union → its component) has a ☰ menu:
// its own (with Options) or App's.
const hub = read('characterHub/CharacterHubPage.tsx');
const modes = [...hub.match(/type Mode =([^;]+);/)![1]!.matchAll(/'([^']+)'/g)].map((m) => m[1]!);
assertEqual(modes.length, 19, 'the census: 19 hub screens');
const OWN_MENU: Record<string, string> = {
  sheet: 'characterHub/CharacterSheet.tsx',
  'campaign-sheet': 'campaign/CampaignSheet.tsx',
};
for (const mode of modes) {
  if (OWN_MENU[mode]) {
    const source = read(OWN_MENU[mode]!);
    assert(source.includes('<AppMenu '), `${mode}: its own ☰ menu is the shared AppMenu (gains Options, claims the bar)`);
  }
}
for (const other of [
  'characterHub/LandingScreen.tsx',
  'characterHub/LoadCharacterScreen.tsx',
  'characterHub/StarfinderCharacterSheet.tsx',
  'characterHub/CyberpunkCharacterSheet.tsx',
  'dmToolkit/DmToolkitScreen.tsx',
  'campaign/CampaignManagerScreen.tsx',
  'packs/build/PackBuildScreen.tsx',
]) {
  assert(!read(other).includes('<AppMenu '), `${other}: no menu of its own, so App's ☰ menu shows there`);
}
assert(!read('characterHub/CharacterSheet.tsx').includes('setMenuOpen'), "the sheet's dropdown is the lifted AppMenu, not a copy");

// The hub claims Main menu whenever it is off the main screen; App's host holds the claim. Leaving the pack
// build screen that way asks the build screen's Close question first (its `mustAskRef`).
assert(
  /useLayoutEffect\(\s*\(\)\s*=>\s*\(offMain \? claimMain\(\(\) => \{ if \(closeAfterAsking\(packMustAsk\.current, \(q\) => window\.confirm\(q\)\)\) setMode\('landing'\); \}\) : undefined\)/.test(hub) &&
    /const offMain = mode !== 'landing';/.test(hub),
  "CharacterHubPage.tsx claims claimMain under mode !== 'landing', asking closeAfterAsking(packMustAsk.current, ...) before setMode('landing')"
);
const build = read('packs/build/PackBuildScreen.tsx');
assert(/mustAskRef=\{packMustAsk\}/.test(hub), 'the hub hands the pack build screen its must-ask ref');
assert(
  /props\.mustAskRef\.current = mustAskBeforeClose\(answers, buildSaved\)/.test(build) && /props\.mustAskRef\.current = false/.test(build),
  'the pack build screen keeps the ref at mustAskBeforeClose and clears it when it goes'
);
assert(/claimMain:\s*\(next\b/.test(app) && /\{ \.\.\.menuCallbacks, goMain \}/.test(app) && /<CharacterHubPage claimMain=\{menuCallbacks\.claimMain\}[ />]/.test(app), "App's menu host implements claimMain and hands AppMenu the claimed goMain");

console.log('AppMenu.test.ts: all assertions passed');
