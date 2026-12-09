import { useEffect, useState } from 'react';
import { errorLines } from '../packStore';
import { PackSheetTab } from '../PackSheetTab';
import { StepScreen } from './BuildPieces';
import {
  answerToSend,
  emptyAnswer,
  packApplyStep,
  packBuildSteps,
  packNewCharacter,
  packSaveCharacter,
  packSheetInputs,
  type BuildStep,
  type PackView,
  type SheetInputs,
  type StepAnswer,
} from './buildSteps';

/**
 * Making a pack character (technical-design §7.8): one screen per build step, in `order`. Next
 * sends the step's answers to `pack_apply_step`, which refuses what the pack does not allow (the
 * refusals show on the step); after the last step the character is saved (`pack_save_character`)
 * and its sheet tab shows the engine's rows by the pack's layout (`pack_sheet_inputs`).
 */
export function PackBuildScreen(props: { packId: string; packName: string; onClose: () => void }) {
  const [steps, setSteps] = useState<BuildStep[] | null>(null);
  const [view, setView] = useState<PackView | null>(null);
  const [at, setAt] = useState(0);
  const [answers, setAnswers] = useState<Record<string, StepAnswer>>({});
  const [errors, setErrors] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState<PackView | null>(null);
  const [sheet, setSheet] = useState<SheetInputs | null>(null);

  useEffect(() => {
    Promise.all([packBuildSteps(props.packId), packNewCharacter(props.packId)]).then(
      ([s, v]) => {
        setSteps(s);
        setView(v);
      },
      (cause: unknown) => setErrors(errorLines(cause)),
    );
  }, [props.packId]);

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
        <button type="button" onClick={props.onClose}>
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
        <p style={{ margin: 0 }}>
          Saved with {saved.character.pack.id} {saved.character.pack.version}.
          {saved.errors.length ? ` ${saved.errors.length} value(s) could not be computed: ${saved.errors.join('; ')}` : ''}
        </p>
      ) : null}
      {saved && sheet ? (
        <section aria-label="Sheet">
          <h3 style={{ margin: '0 0 0.5rem' }}>Sheet</h3>
          <PackSheetTab rows={saved.rows} picks={saved.character.choices.picks} layout={sheet.layout} records={sheet.records} />
        </section>
      ) : saved ? null : step ? (
        <>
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
