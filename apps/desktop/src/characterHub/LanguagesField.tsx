import { useEffect, useState } from 'react';
import { parseLanguages } from '../boundary/characterBio';

/** The saved language list as one wrapping text area; commits the parsed list on blur, only when it changed. */
export function LanguagesField(props: { known: readonly string[]; onCommit: (languages: string[]) => void }) {
  const shown = props.known.join(', ');
  const [draft, setDraft] = useState(shown);
  useEffect(() => setDraft(shown), [shown]);
  return (
    <textarea
      aria-label="Languages"
      rows={3}
      style={{
        backgroundColor: 'var(--color-surface-2)',
        border: '1px solid var(--color-border)',
        borderRadius: 6,
        boxSizing: 'border-box',
        color: 'var(--color-text)',
        fontFamily: 'inherit',
        fontSize: '0.85rem',
        fontWeight: 600,
        padding: '0.3rem 0.4rem',
        resize: 'vertical',
        width: '100%',
      }}
      value={draft}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={() => {
        if (draft !== shown) {
          props.onCommit(parseLanguages(draft));
        }
      }}
    />
  );
}
