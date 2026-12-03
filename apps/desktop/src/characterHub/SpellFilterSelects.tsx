import { spellFilterColumns } from './spellDialogModel';

/**
 * The add-spell windows' Level and School drop-downs (the Create screen's Spells dialog and the
 * sheet's Add Spell picker). Each offers All plus the values the rows themselves carry; rows with no
 * filter values (feats, traits, equipment) render nothing.
 */
export function SpellFilterSelects(props: {
  rows: readonly { facets?: Readonly<Record<string, string>> }[];
  chosen: Readonly<Record<string, string | null>>;
  onChange: (label: string, value: string | null) => void;
}) {
  return (
    <>
      {spellFilterColumns(props.rows).map((column) => (
        <label key={column.label} style={{ alignItems: 'center', display: 'flex', fontSize: '0.85rem', gap: '0.4rem' }}>
          {column.label}
          <select
            aria-label={`${column.label} filter`}
            value={props.chosen[column.label] ?? ''}
            onChange={(event) => props.onChange(column.label, event.target.value === '' ? null : event.target.value)}
          >
            <option value="">All</option>
            {column.values.map((value) => (
              <option key={value} value={value}>
                {value}
              </option>
            ))}
          </select>
        </label>
      ))}
    </>
  );
}
