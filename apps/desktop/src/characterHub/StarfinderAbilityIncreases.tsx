import type { CSSProperties } from 'react';
import type { SfChoicesDto, SfChoicesPreviewDto } from '../boundary/starfinderChoices';
import { SF_ABILITY_CODES, increaseShown, setIncreaseAbility } from './starfinderChoicesModel';

/**
 * The sheet dialog's "Ability increases": one row per increase the character level has reached
 * (5th, 10th, 15th, 20th), four ability pickers each. A row saved before the increase was recorded
 * reads "not recorded": stating its four moves no score. The final scores shown are the engine's
 * rows; the backend undoes a changed level and replays the later ones.
 */
export function StarfinderAbilityIncreases(props: {
  preview: Pick<SfChoicesPreviewDto, 'increases' | 'abilityScores'>;
  choices: SfChoicesDto;
  onChange: (choices: SfChoicesDto) => void;
}) {
  const { preview, choices, onChange } = props;
  if (preview.increases.length === 0) {
    return null;
  }
  return (
    <div data-testid="sf-ability-increases" style={{ margin: '0.75rem 0' }}>
      <h4 style={{ margin: '0 0 0.3rem' }}>Ability increases</h4>
      {preview.increases.map((row) => (
        <div key={row.level} style={{ alignItems: 'center', display: 'flex', gap: '0.4rem', margin: '0.2rem 0' }}>
          <span style={{ fontSize: '0.85rem', minWidth: '5.5rem' }}>Level {row.level}</span>
          {increaseShown(choices, row.level).map((ability, position) => (
            <select
              key={`${row.level}:${position}`}
              aria-label={`Level ${row.level} increase ${position + 1}`}
              data-sf-increase={`${row.level}:${position}`}
              value={ability}
              onChange={(event) => onChange(setIncreaseAbility(choices, row.level, position, event.target.value))}
              style={SELECT_STYLE}
            >
              <option value="">Choose</option>
              {SF_ABILITY_CODES.map((code) => (
                <option key={code} value={code}>
                  {code}
                </option>
              ))}
            </select>
          ))}
          {row.recorded ? null : <span style={MUTED_STYLE}>not recorded: state the four once; no score moves</span>}
        </div>
      ))}
      <p style={MUTED_STYLE}>{preview.abilityScores.map((s) => `${s.id.slice(s.id.lastIndexOf('.') + 1)} ${s.value}`).join(', ')}</p>
    </div>
  );
}

const MUTED_STYLE: CSSProperties = { color: 'var(--color-text-muted)', fontSize: '0.78rem', margin: '0.2rem 0' };
const SELECT_STYLE: CSSProperties = {
  backgroundColor: 'var(--color-surface-2)',
  border: '1px solid var(--color-border)',
  borderRadius: 6,
  color: 'var(--color-text)',
  padding: '0.15rem 0.35rem',
};
