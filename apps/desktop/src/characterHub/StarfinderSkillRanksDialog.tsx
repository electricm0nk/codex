import { useEffect, useRef, useState, type CSSProperties } from 'react';
import {
  previewStarfinderChoices,
  saveStarfinderChoices,
  type SfChoicesDto,
  type SfChoicesPreviewDto,
} from '../boundary/starfinderChoices';
import type { DiagnosticDto } from '../boundary/loadCreateCharacter';
import { blockingChoiceProblems, setSkillRanks, skillRanksShown } from './starfinderChoicesModel';

/**
 * Starfinder skill ranks (operator ruling 2026-12-06, "Creation + sheet"): the creation form's
 * ranks step and the sheet's "Skill ranks" dialog share this table. The rows (skill, ranks, the
 * per-skill maximum, class skill or not) are the engine's preview; the class's printed `Skill
 * ranks per level` line stands beside them. No point total is computed here: the backend refuses
 * ranks in one skill above the character level, and that refusal is shown word for word.
 */
export function StarfinderSkillRanksTable(props: {
  preview: Pick<SfChoicesPreviewDto, 'skills' | 'skillLines'>;
  choices: SfChoicesDto;
  onChange: (choices: SfChoicesDto) => void;
}) {
  const { preview, choices, onChange } = props;
  return (
    <div data-testid="sf-skill-ranks">
      {preview.skillLines.map((line) => (
        <p key={line} style={MUTED_STYLE}>
          {line}
        </p>
      ))}
      <table style={{ borderCollapse: 'collapse', marginTop: '0.4rem', width: '100%' }}>
        <thead>
          <tr>
            <th style={HEAD_STYLE}>Skill</th>
            <th style={HEAD_STYLE}>Class skill</th>
            <th style={HEAD_STYLE}>Ranks</th>
            <th style={HEAD_STYLE}>At most</th>
          </tr>
        </thead>
        <tbody>
          {preview.skills.map((row) => (
            <tr key={row.skill}>
              <th scope="row" style={{ fontSize: '0.85rem', fontWeight: 600, padding: '0.15rem 0', textAlign: 'left' }}>
                {row.label}
              </th>
              <td style={CELL_STYLE}>{row.classSkill ? 'yes' : ''}</td>
              <td style={CELL_STYLE}>
                <input
                  type="number"
                  min={0}
                  aria-label={`${row.label} ranks`}
                  data-sf-skill-ranks={row.skill}
                  value={skillRanksShown(choices, row)}
                  onChange={(event) => onChange(setSkillRanks(choices, preview.skills, row.skill, event.target.valueAsNumber))}
                  style={INPUT_STYLE}
                />
              </td>
              <td style={CELL_STYLE}>{row.maxRanks}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/**
 * The Starfinder sheet's "Skill ranks" dialog. It opens on the saved character's ranks
 * (`preview_starfinder_choices` with none sent), re-asks the engine on every edit, and "Save skill
 * ranks" saves through `save_starfinder_choices`, which recomputes the character and refuses,
 * saving nothing, ranks above the maximum.
 */
export function StarfinderSkillRanksDialog(props: {
  characterId: string;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [choices, setChoices] = useState<SfChoicesDto | null>(null);
  const [preview, setPreview] = useState<SfChoicesPreviewDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [refused, setRefused] = useState<DiagnosticDto[]>([]);
  const [saving, setSaving] = useState(false);
  const round = useRef(0);

  const requestKey = JSON.stringify(choices);
  useEffect(() => {
    const mine = ++round.current;
    previewStarfinderChoices({ characterId: props.characterId, savedAt: '', choices })
      .then((next) => {
        if (mine !== round.current) {
          return;
        }
        setPreview(next);
        setError(null);
        if (choices === null) {
          setChoices(next.chosen);
        }
      })
      .catch((cause: unknown) => {
        if (mine === round.current) {
          setError(cause instanceof Error ? cause.message : String(cause));
        }
      });
  }, [requestKey]);

  async function save() {
    if (choices === null) {
      return;
    }
    setSaving(true);
    setRefused([]);
    try {
      const result = await saveStarfinderChoices({ characterId: props.characterId, savedAt: new Date().toISOString(), choices });
      if (result.kind === 'Saved') {
        props.onSaved();
      } else {
        setRefused(result.diagnostics);
      }
    } catch (cause: unknown) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSaving(false);
    }
  }

  const blocking = [...(preview ? blockingChoiceProblems(preview) : []), ...refused];
  return (
    <section role="dialog" aria-label="Skill ranks" data-testid="sf-skill-ranks-dialog" style={DIALOG_STYLE}>
      <h3 style={{ margin: '0 0 0.75rem' }}>Skill ranks</h3>
      {preview && choices ? (
        <StarfinderSkillRanksTable preview={preview} choices={choices} onChange={setChoices} />
      ) : (
        <p style={MUTED_STYLE}>Reading the character…</p>
      )}
      {blocking.length > 0 ? (
        <ul style={{ color: 'var(--color-warn)', fontSize: '0.85rem', margin: '0.5rem 0 0.75rem', paddingLeft: '1.1rem' }}>
          {blocking.map((problem) => (
            <li key={`${problem.id}:${problem.message}`}>{problem.message}</li>
          ))}
        </ul>
      ) : null}
      {error ? <p style={{ color: 'var(--color-error)' }}>{error}</p> : null}
      <div style={{ display: 'flex', gap: '0.5rem', marginTop: '0.5rem' }}>
        <button
          type="button"
          data-testid="sf-skill-ranks-save"
          disabled={saving || preview === null || choices === null || blocking.length > 0}
          onClick={() => void save()}
          style={{ backgroundColor: 'var(--color-accent)', border: 'none', borderRadius: 8, color: 'var(--color-on-accent)', cursor: 'pointer', padding: '0.5rem 1rem' }}
        >
          {saving ? 'Saving…' : 'Save skill ranks'}
        </button>
        <button type="button" onClick={props.onClose} style={CLOSE_STYLE}>
          Close skill ranks
        </button>
      </div>
    </section>
  );
}

const MUTED_STYLE: CSSProperties = { color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0.2rem 0' };
const HEAD_STYLE: CSSProperties = { color: 'var(--color-text-muted)', fontSize: '0.7rem', textAlign: 'left' };
const CELL_STYLE: CSSProperties = { fontSize: '0.85rem', padding: '0.15rem 0.5rem 0.15rem 0' };
const INPUT_STYLE: CSSProperties = {
  backgroundColor: 'var(--color-surface-2)',
  border: '1px solid var(--color-border)',
  borderRadius: 6,
  color: 'var(--color-text)',
  padding: '0.15rem 0.35rem',
  width: '4rem',
};
const DIALOG_STYLE: CSSProperties = { border: '1px solid var(--color-accent)', borderRadius: 10, margin: '0 0 1rem', padding: '1rem' };
const CLOSE_STYLE: CSSProperties = {
  backgroundColor: 'var(--color-surface-2)',
  border: '1px solid var(--color-border)',
  borderRadius: 6,
  color: 'var(--color-text)',
  cursor: 'pointer',
  padding: '0.5rem 1rem',
};
