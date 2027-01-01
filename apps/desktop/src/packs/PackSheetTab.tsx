import type { ReactNode } from 'react';
import type { PackRecord, PackRow, SheetLayout, SheetPiece } from './packStore';

/**
 * A pack character's sheet tab (technical-design §7.9): the engine's explanation rows, placed by
 * the pack's layout on the 12-column grid the print uses (docs/packs/sheet-layout.md). Every value
 * is the engine row's `value` as given, with its parts; nothing here works a number out (R-7).
 * A row no piece places (a slot count, a warning row) follows the pages, so no row is hidden.
 * With no layout, the default sheet: every row, then the records picked at each pick list.
 */
export function PackSheetTab(props: {
  rows: PackRow[];
  /** The character's picks by pick-list name (`choices.picks`). */
  picks: Record<string, string[]>;
  layout: SheetLayout | null;
  /** The pack's records: the source of `list` lines and `rule_text`. */
  records: PackRecord[];
}) {
  const byId = new Map(props.rows.map((row) => [row.id, row]));
  const placed = new Set<string>();
  const picked = new Set(Object.values(props.picks).flat());

  function piece(p: SheetPiece): ReactNode {
    switch (p.piece) {
      case 'text':
        return <p style={{ margin: 0 }}>{p.text}</p>;
      case 'number':
        placed.add(p.row);
        return <RowLine id={p.row} row={byId.get(p.row)} label={p.label} />;
      case 'track':
        placed.add(`${p.track.name}.current`).add(`${p.track.name}.max`);
        return (
          <>
            <RowLine id={`${p.track.name}.current`} row={byId.get(`${p.track.name}.current`)} />
            <RowLine id={`${p.track.name}.max`} row={byId.get(`${p.track.name}.max`)} />
          </>
        );
      case 'box_group':
        return (
          <div style={{ alignItems: 'center', display: 'flex', flexWrap: 'wrap', gap: '0.25rem' }}>
            {p.label ? <span style={{ marginRight: '0.5rem' }}>{p.label}</span> : null}
            {Array.from({ length: p.boxes }, (_, i) => (
              <span key={i} data-box="" style={{ border: '1px solid var(--color-border)', height: '1rem', width: '1rem' }} />
            ))}
          </div>
        );
      case 'list':
        return (
          <ul style={{ margin: 0, paddingLeft: '1.2rem' }}>
            {props.records
              .filter((r) => p.kinds.includes(r.kind) && picked.has(r.name))
              .map((r) => (
                <li key={`${r.kind}:${r.name}`}>{r.name}</li>
              ))}
            {Array.from({ length: p.blank_lines ?? 0 }, (_, i) => (
              <li key={`blank-${i}`} data-blank-line="" style={{ borderBottom: '1px solid var(--color-border)', listStyle: 'none', minHeight: '1.2rem' }} />
            ))}
          </ul>
        );
      case 'rule_text': {
        const record = props.records.find((r) => r.kind === p.record.kind && r.name === p.record.name);
        return <p style={{ margin: 0 }}>{record?.text ?? `${p.record.name} has no text in this pack`}</p>;
      }
      case 'image':
        // The tab gets no image bytes; the printed sheet draws the picture.
        return <p style={{ margin: 0 }}>Picture: {p.image} (on the printed sheet)</p>;
    }
  }

  const pages = (props.layout?.pages ?? []).map((page, pageIndex) => {
    const cells: { piece: SheetPiece; body: ReactNode[] }[] = [];
    for (const [i, p] of page.pieces.entries()) {
      const body = (
        <div key={i} data-piece={p.piece}>
          {p.heading ? <h4 style={{ margin: '0 0 0.25rem' }}>{p.heading}</h4> : null}
          {piece(p)}
        </div>
      );
      if (p.place.under && cells.length > 0) cells[cells.length - 1].body.push(body);
      else cells.push({ piece: p, body: [body] });
    }
    return (
      <section key={pageIndex} style={{ marginBottom: '1rem' }}>
        {page.title ? <h3>{page.title}</h3> : null}
        <div style={{ display: 'grid', gap: '0.5rem', gridTemplateColumns: 'repeat(12, 1fr)' }}>
          {cells.map((cell, i) => (
            <div
              key={i}
              style={{
                display: 'flex',
                flexDirection: 'column',
                gap: '0.5rem',
                gridColumn: `${cell.piece.place.x + 1} / span ${cell.piece.place.span}`,
                gridRow: `span ${cell.piece.place.row_span ?? 1}`,
              }}
            >
              {cell.body}
            </div>
          ))}
        </div>
      </section>
    );
  });

  const rest = props.rows.filter((row) => !placed.has(row.id));
  return (
    <div>
      {pages}
      {rest.length > 0 ? (
        <section>
          <h3>{props.layout ? 'More rows' : 'Rows'}</h3>
          {rest.map((row) => (
            <RowLine key={row.id} id={row.id} row={row} />
          ))}
        </section>
      ) : null}
      {props.layout ? null : (
        <section>
          {Object.entries(props.picks).map(([list, names]) => (
            <div key={list}>
              <h4 style={{ margin: '0.5rem 0 0.25rem' }}>{list}</h4>
              <ul style={{ margin: 0, paddingLeft: '1.2rem' }}>
                {names.map((name) => (
                  <li key={name}>{name}</li>
                ))}
              </ul>
            </div>
          ))}
        </section>
      )}
    </div>
  );
}

/** One engine row: its label, its value as given, and its parts. */
function RowLine(props: { id: string; row: PackRow | undefined; label?: string }) {
  const { row } = props;
  return (
    <div data-row={props.id}>
      <div style={{ display: 'flex', gap: '0.5rem', justifyContent: 'space-between' }}>
        <span>{props.label ?? row?.label ?? props.id}</span>
        <strong>{row ? row.value : 'not computed'}</strong>
      </div>
      {row && row.parts.length > 0 ? (
        <ul style={{ color: 'var(--color-text-muted)', fontSize: '0.85rem', margin: 0, paddingLeft: '1.2rem' }}>
          {row.parts.map((part, i) => (
            <li key={i}>
              {part.label}: {part.value}
            </li>
          ))}
        </ul>
      ) : null}
      <span data-row-end="" hidden />
    </div>
  );
}
