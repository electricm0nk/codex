import { useEffect, useState } from 'react';
import { save } from '@tauri-apps/plugin-dialog';
import { hasTauriRuntime } from '../../boundary/runtime';
import type { SavedSheetPdf } from '../../boundary/saveSheetPdf';
import { printFileName } from '../../characterHub/PrintDialog';
import { PRINT_PAPERS, getPrintPaper, isPrintPaper, type PrintPaper } from '../../settings/printPaper';
import { errorLines } from '../packStore';
import { PackSheetTab } from '../PackSheetTab';
import { StepScreen } from './BuildPieces';
import {
  answerToSend,
  emptyAnswer,
  packApplyStep,
  packBuildSteps,
  packListCharacters,
  packLoadCharacter,
  packNewCharacter,
  packPrint,
  packSaveCharacter,
  packSheetInputs,
  type BuildStep,
  type PackPrintRequest,
  type PackView,
  type SavedPackCharacter,
  type SheetInputs,
  type StepAnswer,
} from './buildSteps';
import { closeAfterAsking, mustAskBeforeClose } from './packCharacterList';

/**
 * Making a pack character (technical-design §7.8): one screen per build step, in `order`. Next
 * sends the step's answers to `pack_apply_step`, which refuses what the pack does not allow (the
 * refusals show on the step); after the last step the character is saved (`pack_save_character`)
 * and its sheet tab shows the engine's rows by the pack's layout (`pack_sheet_inputs`). The pack's
 * saved characters are listed (`pack_list_characters`); Open shows one on the same saved screen
 * (`pack_load_character`), computed against the newest stored copy of its pack. `openCharacterId`
 * (from the Load screen) opens that saved character at once. Close asks first while an answer stands
 * and the build is not saved; after a save the saved list is loaded again. `mustAskRef` holds the same
 * "must ask" for the ☰ menu's Main menu, which leaves this screen from outside it.
 */
export function PackBuildScreen(props: {
  packId: string;
  packName: string;
  openCharacterId?: string | null;
  onClose: () => void;
  mustAskRef?: { current: boolean };
}) {
  const [steps, setSteps] = useState<BuildStep[] | null>(null);
  const [view, setView] = useState<PackView | null>(null);
  const [at, setAt] = useState(0);
  const [answers, setAnswers] = useState<Record<string, StepAnswer>>({});
  const [errors, setErrors] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState<PackView | null>(null);
  const [sheet, setSheet] = useState<SheetInputs | null>(null);
  const [list, setList] = useState<SavedPackCharacter[]>([]);
  // True once this build was saved by Finish and save (opening another saved character does not save it).
  const [buildSaved, setBuildSaved] = useState(false);

  useEffect(() => {
    if (props.mustAskRef) props.mustAskRef.current = mustAskBeforeClose(answers, buildSaved);
  }, [answers, buildSaved, props.mustAskRef]);
  useEffect(() => () => {
    if (props.mustAskRef) props.mustAskRef.current = false;
  }, [props.mustAskRef]);

  function loadList() {
    packListCharacters(props.packId).then(setList, (cause: unknown) => setErrors(errorLines(cause)));
  }

  useEffect(() => {
    Promise.all([packBuildSteps(props.packId), packNewCharacter(props.packId)]).then(
      ([s, v]) => {
        setSteps(s);
        setView(v);
      },
      (cause: unknown) => setErrors(errorLines(cause)),
    );
    loadList();
    if (props.openCharacterId) void open(props.openCharacterId);
  }, [props.packId, props.openCharacterId]);

  async function open(characterId: string) {
    setBusy(true);
    setErrors([]);
    try {
      const [loaded, inputs] = await Promise.all([packLoadCharacter(characterId), packSheetInputs(props.packId)]);
      setSaved(loaded);
      setSheet(inputs);
    } catch (cause) {
      setErrors(errorLines(cause));
    } finally {
      setBusy(false);
    }
  }

  const step = steps?.[at];
  const answer = (step && answers[step.name]) ?? emptyAnswer();

  async function next() {
    if (!steps || !step || !view) return;
    setBusy(true);
    setErrors([]);
    try {
      const applied = step.text_only ? view : await packApplyStep(view.character, step.name, answerToSend(step, answer));
      setView(applied);
      if (at + 1 < steps.length) setAt(at + 1);
      else {
        const [done, inputs] = await Promise.all([packSaveCharacter(applied.character), packSheetInputs(props.packId)]);
        setSaved(done);
        setSheet(inputs);
        setBuildSaved(true);
        loadList();
      }
    } catch (cause) {
      setErrors(errorLines(cause));
    } finally {
      setBusy(false);
    }
  }

  return (
    <section style={{ display: 'flex', flexDirection: 'column', gap: '1rem', marginTop: '2rem' }}>
      <div style={{ alignItems: 'center', display: 'flex', justifyContent: 'space-between' }}>
        <h2 style={{ margin: 0 }}>
          {saved ? `${props.packName} character saved` : step ? `${step.name} (step ${at + 1} of ${steps?.length})` : `New ${props.packName} character`}
        </h2>
        <button
          type="button"
          onClick={() => {
            if (closeAfterAsking(mustAskBeforeClose(answers, buildSaved), (q) => window.confirm(q))) props.onClose();
          }}
        >
          Close
        </button>
      </div>
      {errors.length ? (
        <ul role="alert" style={{ color: 'var(--color-danger, #c0392b)', margin: 0 }}>
          {errors.map((e) => (
            <li key={e}>{e}</li>
          ))}
        </ul>
      ) : null}
      {saved ? (
        <PackSavedScreen view={saved} sheet={sheet} />
      ) : step ? (
        <>
          <SavedCharactersList characters={list} onOpen={(id) => void open(id)} busy={busy} />
          <StepScreen step={step} answer={answer} onChange={(a) => setAnswers({ ...answers, [step.name]: a })} />
          <div style={{ display: 'flex', gap: '0.5rem' }}>
            <button type="button" disabled={at === 0 || busy} onClick={() => setAt(at - 1)}>
              Back
            </button>
            <button type="button" disabled={busy} onClick={next}>
              {at + 1 < (steps?.length ?? 0) ? 'Next' : 'Finish and save'}
            </button>
          </div>
        </>
      ) : steps?.length === 0 ? (
        <p style={{ margin: 0 }}>This pack has no build steps.</p>
      ) : null}
    </section>
  );
}

/** A saved character's screen: the pack it was saved with, the print controls and the sheet tab. */
export function PackSavedScreen(props: { view: PackView; sheet: SheetInputs | null }) {
  const saved = props.view;
  return (
    <>
      <p style={{ margin: 0 }}>
        Saved with {saved.character.pack.id} {saved.character.pack.version}.
        {saved.errors.length ? ` ${saved.errors.length} value(s) could not be computed: ${saved.errors.join('; ')}` : ''}
      </p>
      <PackPrintControls characterId={saved.character.character_id} displayLabel={saved.character.display_label} />
      {props.sheet ? (
        <section aria-label="Sheet">
          <h3 style={{ margin: '0 0 0.5rem' }}>Sheet</h3>
          <PackSheetTab rows={saved.rows} picks={saved.character.choices.picks} layout={props.sheet.layout} records={props.sheet.records} />
        </section>
      ) : null}
    </>
  );
}

/** The pack's saved characters, each with Open. */
export function SavedCharactersList(props: { characters: SavedPackCharacter[]; onOpen: (characterId: string) => void; busy?: boolean }) {
  if (props.characters.length === 0) return null;
  return (
    <section aria-label="Saved characters">
      <h3 style={{ margin: '0 0 0.5rem' }}>Saved characters</h3>
      <ul style={{ display: 'flex', flexDirection: 'column', gap: '0.25rem', margin: 0, paddingLeft: '1.2rem' }}>
        {props.characters.map((c) => (
          <li key={c.character_id}>
            {c.label} (saved {new Date(c.saved_at_ms).toLocaleString()} with {c.pack_version}){' '}
            <button type="button" aria-label={`Open ${c.label}`} disabled={props.busy} onClick={() => props.onOpen(c.character_id)}>
              Open
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

export interface PackPrintDeps {
  hasRuntime: () => boolean;
  /** Native save dialog; resolves `null` when the player dismisses it. */
  save: (defaultFileName: string) => Promise<string | null>;
  packPrint: (request: PackPrintRequest) => Promise<SavedSheetPdf>;
}

export type PackPrintOutcome =
  | { kind: 'Saved' | 'Printed'; message: string }
  | { kind: 'Cancelled' }
  | { kind: 'Failed'; lines: string[] };

/**
 * Save PDF or Print a saved pack character through `pack_print` (technical-design §7.9): the
 * command lays the sheet out by the pack's layout, writes the PDF and opens it. A refusal keeps the
 * command's error lines.
 */
export async function runPackPrint(
  action: 'save' | 'print',
  target: { characterId: string; displayLabel: string },
  paper: PrintPaper,
  deps: PackPrintDeps,
): Promise<PackPrintOutcome> {
  if (!deps.hasRuntime()) return { kind: 'Failed', lines: ['Printing requires the desktop runtime.'] };
  try {
    if (action === 'print') {
      const printed = await deps.packPrint({ characterId: target.characterId, paper });
      return { kind: 'Printed', message: `Opened ${printed.filePath} in the PDF viewer. Print from there.` };
    }
    const filePath = await deps.save(printFileName(target.displayLabel));
    if (!filePath) return { kind: 'Cancelled' };
    const saved = await deps.packPrint({ characterId: target.characterId, paper, filePath });
    return { kind: 'Saved', message: `Saved ${saved.filePath} (${saved.bytes} bytes) and opened it.` };
  } catch (cause) {
    return { kind: 'Failed', lines: errorLines(cause) };
  }
}

const DESKTOP_PACK_PRINT_DEPS: PackPrintDeps = {
  hasRuntime: hasTauriRuntime,
  save: (defaultFileName) => save({ title: 'Save PDF', defaultPath: defaultFileName, filters: [{ name: 'PDF', extensions: ['pdf'] }] }),
  packPrint,
};

export function PackPrintOutcomeView(props: { outcome: PackPrintOutcome | null }) {
  const { outcome } = props;
  if (!outcome || outcome.kind === 'Cancelled') return null;
  if (outcome.kind === 'Failed') {
    return (
      <ul role="alert" style={{ color: 'var(--color-danger, #c0392b)', margin: 0 }}>
        {outcome.lines.map((line) => (
          <li key={line}>{line}</li>
        ))}
      </ul>
    );
  }
  return (
    <p role="status" style={{ margin: 0, overflowWrap: 'anywhere' }}>
      {outcome.message}
    </p>
  );
}

/** The saved screen's print controls: the paper (from Settings, changeable for this print), Save PDF and Print. */
export function PackPrintControls(props: { characterId: string; displayLabel: string; deps?: PackPrintDeps }) {
  const deps = props.deps ?? DESKTOP_PACK_PRINT_DEPS;
  const [paper, setPaper] = useState<PrintPaper>(getPrintPaper);
  const [busy, setBusy] = useState<'save' | 'print' | null>(null);
  const [outcome, setOutcome] = useState<PackPrintOutcome | null>(null);

  async function run(action: 'save' | 'print') {
    setBusy(action);
    setOutcome(null);
    try {
      setOutcome(await runPackPrint(action, props, paper, deps));
    } finally {
      setBusy(null);
    }
  }

  return (
    <section aria-label="Print" style={{ display: 'flex', flexDirection: 'column', gap: '0.5rem' }}>
      <div style={{ alignItems: 'center', display: 'flex', gap: '0.5rem' }}>
        <label style={{ alignItems: 'center', display: 'flex', gap: '0.5rem' }}>
          Paper
          <select aria-label="Paper" value={paper} onChange={(e) => isPrintPaper(e.target.value) && setPaper(e.target.value)}>
            {PRINT_PAPERS.map((p) => (
              <option key={p.value} value={p.value}>
                {p.label}
              </option>
            ))}
          </select>
        </label>
        <button type="button" disabled={busy !== null} onClick={() => void run('save')}>
          {busy === 'save' ? 'Saving…' : 'Save PDF'}
        </button>
        <button type="button" disabled={busy !== null} onClick={() => void run('print')}>
          {busy === 'print' ? 'Printing…' : 'Print'}
        </button>
      </div>
      <PackPrintOutcomeView outcome={outcome} />
    </section>
  );
}
