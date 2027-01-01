import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert } from '../testSupport/asserts';
import type { PcgImportReport } from '../boundary/importPcg';
import { loadListRows, savedAtLabel, type PackCharacterRow } from '../packs/build/packCharacterList';
import type { CharacterHubListRowSurface } from './buildCharacterHubListSurface';
import { deleteLoadListRow, importCodexFile, ImportFileChoices, ImportReportPrompt, LoadListRowsView, PackPreview, PcgImportReportPanel, pcgImportedStatus, pcgenVersionOf } from './LoadCharacterScreen';

const report = (over: Partial<PcgImportReport> = {}): PcgImportReport => ({
  sourceFile: 'pf_Rogue.pcg',
  gameMode: 'Pathfinder_RPG',
  unknownKeys: [],
  unmappedClasses: [],
  unmappedRace: null,
  warnings: [],
  importErrors: [],
  lines: [
    { key: 'RACE', from: 'Human', outcome: 'mapped', to: 'race:human' },
    { key: 'EQUIPNAME', from: 'Odd Hat', outcome: 'custom', to: 'custom equipment' },
    { key: 'item:longsword', from: '', outcome: 'added', to: 'a worn Longsword' },
  ],
  ...over,
});

const panel = (over: Partial<PcgImportReport> = {}) =>
  renderToStaticMarkup(createElement(PcgImportReportPanel, { report: report(over), onClose: () => {} }));

function verifiesTheImportButtonOffersBothKindsOfFile() {
  const html = renderToStaticMarkup(createElement(ImportFileChoices, { onCodexFile: () => {}, onPcgenFile: () => {} }));
  assert(html.includes('>Codex file<'), 'a Codex file');
  assert(html.includes('>PCGen file<'), 'a PCGen file');
}

function verifiesTheReportNamesTheFileAndEveryLine() {
  const html = panel();
  assert(html.includes('pf_Rogue.pcg'), 'the file');
  assert(html.includes('Pathfinder_RPG'), 'its game mode');
  assert(html.includes('1 mapped') && html.includes('1 custom') && html.includes('1 added'), 'the counts');
  for (const text of ['RACE', 'Human', 'race:human', 'Odd Hat', 'custom equipment', 'item:longsword', 'a worn Longsword']) {
    assert(html.includes(text), `the line text ${text}`);
  }
  assert(html.includes('>Close report<'), 'it can be closed');
}

function verifiesTheReportShowsWarningsAndWhatCodexDoesNotHold() {
  const html = panel({ warnings: ['Eqmod not applied'], unknownKeys: ['ZZKEY'], unmappedClasses: ['Soldier 3'], unmappedRace: 'Android' });
  assert(html.includes('Eqmod not applied'), 'a warning');
  assert(html.includes('ZZKEY'), 'an unknown key');
  assert(html.includes('Soldier 3'), 'a class Codex does not hold');
  assert(html.includes('Android'), 'a race Codex does not hold');
}

function verifiesAReportWithNothingToFlagHasNoEmptySections() {
  const html = panel();
  for (const heading of ['Warnings', 'Unknown keys', 'Classes Codex does not hold', 'Race Codex does not hold']) {
    assert(!html.includes(heading), `no ${heading} section`);
  }
}

function verifiesTheReportListsWhatTheImportLeftOut() {
  const html = panel({ importErrors: ['spell Haste: not on the Skald list'] });
  assert(html.includes('Import Errors') && html.includes('spell Haste: not on the Skald list'), 'the Import Errors section');
  assert(!panel().includes('Import Errors'), 'no section when nothing was left out');
}

function verifiesAnImportWithErrorsSaysHowManyAndStillSaves() {
  assert(pcgImportedStatus('Aldric', report()) === 'Imported "Aldric".', 'no errors');
  assert(pcgImportedStatus('Aldric', report({ importErrors: ['a', 'b'] })) === 'Imported "Aldric" with 2 errors (see Import Errors in its notes).', 'two errors');
  assert(pcgImportedStatus('Aldric', report({ importErrors: ['a'] })) === 'Imported "Aldric" with 1 error (see Import Errors in its notes).', 'one error');
}


const preview = { title: 'PCGen import errors', body: 'A PCGen import left out 1 thing(s).', shown: 'A PCGen import left out 1 thing(s).\n\n---\nVersion: 0.47.0 & more' };
const prompt = (result: string | null, sending = false) =>
  renderToStaticMarkup(createElement(ImportReportPrompt, { preview, result, sending, onYes: () => {}, onNo: () => {}, onClose: () => {} }));

function verifiesTheReportPromptShowsTheExactTextAndAsks() {
  const html = prompt(null);
  assert(html.includes('Version: 0.47.0 &amp; more'), 'the whole text that is sent, diagnostics included');
  assert(html.includes('>Yes, send it<') && html.includes('>No<'), 'it asks');
  assert(!html.includes('>Close<'), 'no outcome yet');
}

function verifiesTheReportPromptShowsTheOutcomeInItsOwnWords() {
  const html = prompt('Rejected: 403.');
  assert(html.includes('Rejected: 403.') && html.includes('>Close<'), 'the outcome and a way out');
  assert(!html.includes('>Yes, send it<'), 'it does not ask twice');
  assert(prompt(null, true).includes('disabled'), 'Yes cannot be pressed twice while sending');
}

function verifiesThePcgenVersionIsTheVersionLine() {
  assert(pcgenVersionOf(report({ lines: [{ key: 'VERSION', from: '6.09.08.RC1', outcome: 'setting', to: '' }] })) === '6.09.08.RC1', 'the VERSION line');
  assert(pcgenVersionOf(report()) === null, 'none in the file');
}

const packRow: PackCharacterRow = {
  pack: { packId: 'lantern-road', name: 'Lantern Road', version: '1.0.0', maker: null, license: null, source: null, errors: [], offered: false },
  packName: 'Lantern Road',
  character: { character_id: 'pc-7', label: 'Wren', pack_version: '1.0.0', saved_at_ms: Date.parse('2026-12-20T10:00:00.000Z') },
};
const coreRow: CharacterHubListRowSurface = {
  characterId: 'core-1',
  displayLabel: 'Aldric',
  gameSystemLabel: 'Pathfinder 1e',
  raceLabel: 'Human',
  classSummary: 'class:fighter:1',
  savedAtLabel: 'Dec 27, 2026',
  savedAt: '2026-12-27T10:00:00.000Z',
};

function buttonsOf(node: unknown): { props: { onClick: () => void; children?: unknown } }[] {
  const found: { props: { onClick: () => void } }[] = [];
  const walk = (n: unknown): void => {
    if (Array.isArray(n)) return n.forEach(walk);
    if (n && typeof n === 'object' && 'props' in n) {
      const element = n as { type: unknown; props: { children?: unknown; onClick: () => void } };
      if (typeof element.type === 'function') return walk((element.type as (p: unknown) => unknown)(element.props));
      if (element.type === 'button') found.push(element);
      walk(element.props.children);
    }
  };
  walk(node);
  return found;
}

function verifiesARulePackCharacterIsOneRowOfTheOneListAndSelects() {
  const rows = loadListRows([coreRow], [packRow]);
  const picked: string[] = [];
  const props = { rows, selectedKey: null, onSelect: (key: string) => picked.push(key), packErrors: ['Grey Moor: not JSON'] };
  const html = renderToStaticMarkup(createElement(LoadListRowsView, props));
  assert(!html.includes('Rule-pack characters'), `no separate section: ${html}`);
  assert(!html.includes('>Open<'), `no Open button of its own: ${html}`);
  assert(html.indexOf('Aldric') < html.indexOf('Wren'), `one list, newest first: ${html}`);
  assert(html.includes('Lantern Road'), `the pack row names its pack: ${html}`);
  assert(html.includes(`Last modified: ${savedAtLabel(packRow.character.saved_at_ms)}`), `the pack row date in the one format: ${html}`);
  assert(html.includes('Grey Moor: not JSON'), `a failing pack's error line shows: ${html}`);
  const buttons = buttonsOf(LoadListRowsView(props));
  assert(buttons.length === 2, `one button per row: ${buttons.length}`);
  buttons[1].props.onClick();
  assert(picked.join(',') === 'pack:pc-7', `a click selects the pack row by kind and id: ${picked}`);
}

function verifiesThePackPreviewShowsItsPackNameAndEngineRowsAndNoPortrait() {
  const row = loadListRows([], [packRow])[0];
  if (row.kind !== 'pack') throw new Error('a pack row');
  const html = renderToStaticMarkup(
    createElement(PackPreview, { row, detail: { rows: [{ id: 'grit', label: 'Grit', value: '4', parts: [] }], errors: ['Gear: Tin Lantern is gone'] }, error: null }),
  );
  assert(html.includes('Wren') && html.includes('Lantern Road'), `the name and the pack: ${html}`);
  assert(html.includes('>Grit</span> 4<'), `an engine row: ${html}`);
  assert(html.includes('Gear: Tin Lantern is gone'), `the load's error lines: ${html}`);
  assert(!html.includes('<img'), `no portrait: ${html}`);
  const failed = renderToStaticMarkup(createElement(PackPreview, { row, detail: null, error: 'no pack' }));
  assert(failed.includes('no pack'), `a failed load says why: ${failed}`);
}

async function verifiesDeleteOfAPackRowNeverReachesTheCoreDeleteAndRereadsTheList() {
  const calls: string[] = [];
  const deps = {
    deleteCore: async (id: string) => (calls.push(`core:${id}`), { ok: true }),
    deletePack: async (id: string) => void calls.push(`pack:${id}`),
    reloadCore: () => void calls.push('reload-core'),
    reloadPack: () => void calls.push('reload-pack'),
  };
  const [core, pack] = [loadListRows([coreRow], [])[0], loadListRows([], [packRow])[0]];
  assert((await deleteLoadListRow(pack, deps)) === 'Deleted Wren.', 'the pack row is deleted');
  assert(calls.join(',') === 'pack:pc-7,reload-pack', `the pack delete and the pack list read again, no core delete: ${calls}`);
  calls.length = 0;
  assert((await deleteLoadListRow(core, deps)) === 'Deleted Aldric.', 'the core row is deleted');
  assert(calls.join(',') === 'core:core-1,reload-core', `the core delete and the core list read again: ${calls}`);
  calls.length = 0;
  const refused = await deleteLoadListRow(pack, { ...deps, deletePack: async () => Promise.reject(['No saved character `pc-7`.']) });
  assert(refused === 'No saved character `pc-7`.', `a refused delete says why: ${refused}`);
  assert(calls.length === 0, `a refused delete re-reads nothing and says no Deleted: ${calls}`);
}

async function verifiesACodexFileIsAskedOfThePackImportFirstAndOnlyAThatIsNotAPackCharacterReachesTheCoreImport() {
  const calls: string[] = [];
  const view = { character: { display_label: 'Wren' }, rows: [], errors: [] } as never;
  const core = async (path: string) => (calls.push(`core:${path}`), { kind: 'Saved' } as never);
  const imported = await importCodexFile('a.json', { importPack: async (p) => (calls.push(`pack:${p}`), { kind: 'Imported', view }), importCore: core });
  assert(imported.kind === 'pack' && calls.join(',') === 'pack:a.json', `a pack file stops at the pack import: ${calls}`);
  calls.length = 0;
  const other = await importCodexFile('b.json', { importPack: async () => ({ kind: 'NotPackCharacter' }), importCore: core });
  assert(other.kind === 'core' && calls.join(',') === 'core:b.json', `a core file goes on to the core import: ${calls}`);
  let refused = '';
  try {
    await importCodexFile('c.json', { importPack: async () => Promise.reject(['The pack `x` is not stored.']), importCore: core });
  } catch (cause) {
    refused = String(cause);
  }
  assert(refused.includes('not stored'), `a pack that is not stored gives its lines, not a success: ${refused}`);
  assert(calls.length === 1, 'the core import is not reached after a refusal');
}

verifiesARulePackCharacterIsOneRowOfTheOneListAndSelects();
await verifiesACodexFileIsAskedOfThePackImportFirstAndOnlyAThatIsNotAPackCharacterReachesTheCoreImport();
verifiesThePackPreviewShowsItsPackNameAndEngineRowsAndNoPortrait();
await verifiesDeleteOfAPackRowNeverReachesTheCoreDeleteAndRereadsTheList();
verifiesTheImportButtonOffersBothKindsOfFile();
verifiesTheReportPromptShowsTheExactTextAndAsks();
verifiesTheReportPromptShowsTheOutcomeInItsOwnWords();
verifiesThePcgenVersionIsTheVersionLine();
verifiesTheReportListsWhatTheImportLeftOut();
verifiesAnImportWithErrorsSaysHowManyAndStillSaves();
verifiesTheReportNamesTheFileAndEveryLine();
verifiesTheReportShowsWarningsAndWhatCodexDoesNotHold();
verifiesAReportWithNothingToFlagHasNoEmptySections();
