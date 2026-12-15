import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert } from '../testSupport/asserts';
import type { PcgImportReport } from '../boundary/importPcg';
import type { PackCharacterRow } from '../packs/build/packCharacterList';
import { ImportFileChoices, ImportReportPrompt, PackCharacterRows, PcgImportReportPanel, pcgImportedStatus, pcgenVersionOf } from './LoadCharacterScreen';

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

function verifiesAPackCharacterRowShowsItsPackAndOpensItThere() {
  const pack = { packId: 'lantern-road', name: 'Lantern Road', version: '1.0.0', maker: null, license: null, source: null, errors: [], offered: false };
  const row: PackCharacterRow = { pack, packName: 'Lantern Road', character: { character_id: 'pc-7', label: 'Wren', pack_version: '1.0.0', saved_at_ms: 1765280000000 } };
  const opened: PackCharacterRow[] = [];
  const props = { rows: [row], errors: ['Grey Moor: not JSON'], onOpen: (r: PackCharacterRow) => opened.push(r) };
  const html = renderToStaticMarkup(createElement(PackCharacterRows, props));
  assert(html.includes('Rule-pack characters'), `the pack rows are headed: ${html}`);
  assert(html.includes('Wren') && html.includes('Lantern Road'), `the row names the character and its pack: ${html}`);
  assert(html.includes('aria-label="Open Wren (Lantern Road)"'), `the row has its Open: ${html}`);
  assert(html.includes('Grey Moor: not JSON'), `a failing pack's error line shows: ${html}`);
  // The Open target: the row itself (its pack and character id), handed to the hub.
  const tree = PackCharacterRows(props) as { props: { children: unknown } };
  const buttons: { props: { onClick: () => void } }[] = [];
  const walk = (node: unknown): void => {
    if (Array.isArray(node)) return node.forEach(walk);
    if (node && typeof node === 'object' && 'props' in node) {
      const element = node as unknown as { type: unknown; props: { children?: unknown; onClick: () => void } };
      if (element.type === 'button') buttons.push(element);
      walk(element.props.children);
    }
  };
  walk(tree);
  assert(buttons.length === 1, `one Open button: ${buttons.length}`);
  buttons[0].props.onClick();
  assert(opened.length === 1 && opened[0].pack.packId === 'lantern-road' && opened[0].character.character_id === 'pc-7', 'Open hands the pack and the character to open');
  assert(renderToStaticMarkup(createElement(PackCharacterRows, { rows: [], errors: [], onOpen: () => {} })) === '', 'no pack character: nothing');
}

verifiesAPackCharacterRowShowsItsPackAndOpensItThere();
verifiesTheImportButtonOffersBothKindsOfFile();
verifiesTheReportPromptShowsTheExactTextAndAsks();
verifiesTheReportPromptShowsTheOutcomeInItsOwnWords();
verifiesThePcgenVersionIsTheVersionLine();
verifiesTheReportListsWhatTheImportLeftOut();
verifiesAnImportWithErrorsSaysHowManyAndStillSaves();
verifiesTheReportNamesTheFileAndEveryLine();
verifiesTheReportShowsWarningsAndWhatCodexDoesNotHold();
verifiesAReportWithNothingToFlagHasNoEmptySections();
