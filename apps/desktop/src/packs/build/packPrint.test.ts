import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { assert, assertEqual } from '../../testSupport/asserts';
import type { SavedSheetPdf } from '../../boundary/saveSheetPdf';
import { PackPrintControls, PackPrintOutcomeView, runPackPrint, type PackPrintDeps } from './PackBuildScreen';
import type { PackPrintRequest } from './buildSteps';

/**
 * Print and Save PDF on a pack character's saved screen: both go through `pack_print` with the
 * paper picked (Save PDF adds the save-as path; Print sends none, so the command writes a temp file
 * and opens it). A refused print shows the command's own error lines, one per line. The flow is
 * tested with the native dialog and the command injected; the controls by a static render; the
 * screen's source is read to prove the controls stand on the saved screen and call the command.
 */

const target = { characterId: 'pc-1', displayLabel: 'Wren' };

function depsWith(packPrint: (r: PackPrintRequest) => Promise<SavedSheetPdf>, saveTo: string | null = '/out/Wren.pdf') {
  const calls = { saveDefault: [] as string[], sent: [] as PackPrintRequest[] };
  const deps: PackPrintDeps = {
    hasRuntime: () => true,
    save: async (name) => {
      calls.saveDefault.push(name);
      return saveTo;
    },
    packPrint: async (request) => {
      calls.sent.push(request);
      return packPrint(request);
    },
  };
  return { deps, calls };
}

const wrote = async (r: PackPrintRequest): Promise<SavedSheetPdf> => ({ filePath: r.filePath ?? '/tmp/codex-print/pc-1.pdf', bytes: 2048, warnings: [] });

async function savePdfSendsThePathAndPaperToPackPrint() {
  const { deps, calls } = depsWith(wrote);
  const out = await runPackPrint('save', target, 'letter', deps);
  assertEqual(calls.saveDefault[0], 'Wren.pdf', 'the save-as dialog starts at the character name');
  assertEqual(JSON.stringify(calls.sent), JSON.stringify([{ characterId: 'pc-1', paper: 'letter', filePath: '/out/Wren.pdf' }]), 'one pack_print request');
  assertEqual(out.kind, 'Saved', 'the outcome is Saved');
  assert(out.kind === 'Saved' && out.message === 'Saved /out/Wren.pdf (2048 bytes) and opened it.', `the line names the file and its size: ${JSON.stringify(out)}`);
}

async function printSendsNoPathSoTheCommandOpensATempFile() {
  const { deps, calls } = depsWith(wrote);
  const out = await runPackPrint('print', target, 'a4', deps);
  assertEqual(calls.saveDefault.length, 0, 'Print opens no save-as dialog');
  assertEqual(JSON.stringify(calls.sent), JSON.stringify([{ characterId: 'pc-1', paper: 'a4' }]), 'Print sends no file path');
  assert(out.kind === 'Printed' && out.message === 'Opened /tmp/codex-print/pc-1.pdf in the PDF viewer. Print from there.', JSON.stringify(out));
}

async function aDismissedSaveDialogPrintsNothing() {
  const { deps, calls } = depsWith(wrote, null);
  const out = await runPackPrint('save', target, 'a4', deps);
  assertEqual(out.kind, 'Cancelled', 'a dismissed dialog is Cancelled');
  assertEqual(calls.sent.length, 0, 'pack_print is not called');
}

async function aRefusedPrintShowsTheCommandsErrorLines() {
  const lines = ['pc-1: no such character', 'the pack lantern-road is not stored'];
  const { deps } = depsWith(() => Promise.reject(lines));
  const out = await runPackPrint('save', target, 'a4', deps);
  assert(out.kind === 'Failed' && JSON.stringify(out.lines) === JSON.stringify(lines), `the refusal keeps each of the command's lines: ${JSON.stringify(out)}`);
  const one = await runPackPrint('print', target, 'a4', depsWith(() => Promise.reject(new Error('disk full'))).deps);
  assert(one.kind === 'Failed' && JSON.stringify(one.lines) === JSON.stringify(['disk full']), `an Error is one line: ${JSON.stringify(one)}`);
  const html = renderToStaticMarkup(createElement(PackPrintOutcomeView, { outcome: out }));
  assert(html.includes('role="alert"') && lines.every((l) => html.includes(`<li>${l}</li>`)), `the controls list the refusal's lines: ${html}`);
}

async function noRuntimeIsAFailedPrint() {
  const { deps, calls } = depsWith(wrote);
  const out = await runPackPrint('save', target, 'a4', { ...deps, hasRuntime: () => false });
  assert(out.kind === 'Failed' && out.lines[0] === 'Printing requires the desktop runtime.', JSON.stringify(out));
  assertEqual(calls.sent.length, 0, 'nothing is sent');
}

function theControlsOfferPaperSavePdfAndPrint() {
  const { deps } = depsWith(wrote);
  const html = renderToStaticMarkup(createElement(PackPrintControls, { ...target, deps }));
  assert(html.includes('aria-label="Paper"') && html.includes('>A4<') && html.includes('>US Letter<'), `the paper choice offers A4 and US Letter: ${html}`);
  assert(html.includes('>Save PDF<') && html.includes('>Print<'), `Save PDF and Print buttons: ${html}`);
}

function theSavedScreenHostsTheControlsAndTheCommandIsCalled() {
  const here = dirname(fileURLToPath(import.meta.url));
  const screen = readFileSync(join(here, 'PackBuildScreen.tsx'), 'utf8');
  const steps = readFileSync(join(here, 'buildSteps.ts'), 'utf8');
  assert(/saved \? \(?\s*<PackSavedScreen view=\{saved\}/.test(screen), 'the build screen shows the saved screen once a character is saved or opened');
  assert(/<PackPrintControls characterId=\{saved\.character\.character_id\}/.test(screen), 'the saved screen holds the print controls for the saved character');
  assert(steps.includes("invoke<SavedSheetPdf>('pack_print', { request })"), 'packPrint calls the pack_print command');
}

async function main() {
  await savePdfSendsThePathAndPaperToPackPrint();
  await printSendsNoPathSoTheCommandOpensATempFile();
  await aDismissedSaveDialogPrintsNothing();
  await aRefusedPrintShowsTheCommandsErrorLines();
  await noRuntimeIsAFailedPrint();
  theControlsOfferPaperSavePdfAndPrint();
  theSavedScreenHostsTheControlsAndTheCommandIsCalled();
  console.log('packPrint.test.ts: all assertions passed');
}

main().catch((error: unknown) => {
  console.error(error);
  throw error;
});
