import type { CSSProperties, ReactNode } from 'react';
import { chosenMethod, pointsLeft, valuePieces, type BuildPiece, type BuildStep, type StepAnswer } from './buildSteps';

/**
 * The generic screen pieces (docs/packs/build-steps.md "The screen pieces"), one per piece kind,
 * and one step's screen built from them in the step's order. Each piece shows what the pack gives
 * and reports the player's answer; the app never rolls (a rolled value is typed).
 */

type Of<K extends BuildPiece['piece']> = Extract<BuildPiece, { piece: K }>;
interface PieceProps<K extends BuildPiece['piece']> {
  piece: Of<K>;
  answer: StepAnswer;
  onChange: (answer: StepAnswer) => void;
}

const BOX: CSSProperties = { border: '1px solid var(--color-border)', borderRadius: 8, display: 'flex', flexDirection: 'column', gap: '0.4rem', margin: 0, padding: '0.75rem' };
const MUTED: CSSProperties = { color: 'var(--color-text-muted)', margin: 0 };

function Frame(props: { piece: BuildPiece; children: ReactNode }) {
  return (
    <fieldset data-build-piece={props.piece.piece} style={BOX}>
      <legend style={{ fontWeight: 700 }}>{props.piece.name}</legend>
      {props.piece.text ? <p style={MUTED}>{props.piece.text}</p> : null}
      {props.children}
    </fieldset>
  );
}

function range(r: { min: number; max: number } | undefined): string {
  return r ? ` (${r.min} to ${r.max})` : '';
}

export function PickListPiece({ piece, answer, onChange }: PieceProps<'pick_list'>) {
  const count = piece.count ?? 1;
  const chosen = answer.picks[piece.name] ?? [];
  const single = count === 1 && !piece.optional;
  const set = (name: string, on: boolean) => {
    const next = single ? [name] : on ? [...chosen, name] : chosen.filter((c) => c !== name);
    onChange({ ...answer, picks: { ...answer.picks, [piece.name]: next } });
  };
  return (
    <Frame piece={piece}>
      <p style={MUTED}>
        Pick {count}
        {piece.optional ? ', or none' : ''}
        {piece.where ? `: ${piece.where}` : ''}
      </p>
      {piece.options.map((option) => (
        <label key={option}>
          <input
            type={single ? 'radio' : 'checkbox'}
            name={piece.name}
            checked={chosen.includes(option)}
            onChange={(e) => set(option, e.target.checked)}
          />{' '}
          {option}
        </label>
      ))}
    </Frame>
  );
}

export function PointBuyPiece({ piece, answer, onChange }: PieceProps<'point_buy'>) {
  const left = pointsLeft(piece, answer.values);
  const cost = new Map(piece.costs);
  const value = (t: string) => answer.values[t] ?? piece.range.min;
  const step = (t: string, by: number) => onChange({ ...answer, values: { ...answer.values, [t]: value(t) + by } });
  return (
    <Frame piece={piece}>
      <p style={MUTED} data-points-left={left}>
        Points left: {left} of {piece.points}
        {range(piece.range)}
      </p>
      {piece.options.map((t) => {
        const v = value(t);
        const nextCost = (cost.get(v + 1) ?? Infinity) - (cost.get(v) ?? 0);
        return (
          <div key={t} style={{ alignItems: 'center', display: 'flex', gap: '0.5rem' }}>
            <span style={{ minWidth: '8rem' }}>{t}</span>
            <button type="button" aria-label={`Lower ${t}`} disabled={v <= piece.range.min} onClick={() => step(t, -1)}>
              −
            </button>
            <span data-value={t}>{v}</span>
            <button type="button" aria-label={`Raise ${t}`} disabled={v >= piece.range.max || nextCost > left} onClick={() => step(t, 1)}>
              +
            </button>
          </div>
        );
      })}
    </Frame>
  );
}

export function ArrayAssignmentPiece({ piece, answer, onChange }: PieceProps<'array_assignment'>) {
  return (
    <Frame piece={piece}>
      <p style={MUTED}>Place each of {piece.values.join(', ')} on one target.</p>
      {piece.options.map((t) => (
        <label key={t}>
          {t}{' '}
          <select
            aria-label={`Value for ${t}`}
            value={answer.values[t] ?? ''}
            onChange={(e) => {
              const values = { ...answer.values };
              if (e.target.value === '') delete values[t];
              else values[t] = Number(e.target.value);
              onChange({ ...answer, values });
            }}
          >
            <option value="">—</option>
            {[...new Set(piece.values)].map((v) => (
              <option key={v} value={v}>
                {v}
              </option>
            ))}
          </select>
        </label>
      ))}
    </Frame>
  );
}

export function RolledValuePiece({ piece, answer, onChange }: PieceProps<'rolled_value'>) {
  const count = piece.count ?? 1;
  return (
    <Frame piece={piece}>
      <p style={MUTED}>
        Roll {piece.dice ?? 'at the table'} and type {count} value{count === 1 ? '' : 's'}, each on the target it goes to{range(piece.range)}.
      </p>
      {piece.steps?.length ? (
        <ol style={{ margin: 0 }}>
          {piece.steps.map((s, i) => (
            <li key={i}>{s}</li>
          ))}
        </ol>
      ) : null}
      {piece.options.map((t) => (
        <label key={t}>
          {t}{' '}
          <input
            type="number"
            aria-label={`Rolled value for ${t}`}
            min={piece.range?.min}
            max={piece.range?.max}
            value={answer.values[t] ?? ''}
            onChange={(e) => {
              const values = { ...answer.values };
              if (e.target.value === '') delete values[t];
              else values[t] = Number(e.target.value);
              onChange({ ...answer, values });
            }}
          />
        </label>
      ))}
    </Frame>
  );
}

export function KitOrMoneyPiece({ piece, answer, onChange }: PieceProps<'kit_or_money'>) {
  const bought = answer.picks[piece.name];
  const kit = answer.texts[piece.name] === 'kit';
  const unit = piece.money.unit ? ` ${piece.money.unit}` : '';
  const spent = (bought ?? []).reduce((sum, name) => sum + (piece.shop.find((s) => s.name === name)?.price ?? 0), 0);
  // The kit and a purchase exclude each other: each choice drops the other's answer.
  const texts = Object.fromEntries(Object.entries(answer.texts).filter(([k]) => k !== piece.name));
  const picks = Object.fromEntries(Object.entries(answer.picks).filter(([k]) => k !== piece.name));
  const takeKit = () => onChange({ ...answer, picks, texts: { ...texts, [piece.name]: 'kit' } });
  const buy = (next: string[]) => onChange({ ...answer, texts, picks: { ...picks, [piece.name]: next } });
  return (
    <Frame piece={piece}>
      <label>
        <input type="radio" name={piece.name} checked={kit} onChange={takeKit} /> Take the kit: {piece.kit.text}
      </label>
      <label>
        <input type="radio" name={piece.name} checked={bought !== undefined} onChange={() => buy([])} /> Buy with {piece.money.amount}
        {unit}
        {piece.money.text ? `: ${piece.money.text}` : ''}
      </label>
      {piece.money.buys?.length ? <p style={MUTED}>At most {piece.money.buys.map((b) => `${b.count} ${b.kind}`).join(', ')}.</p> : null}
      {bought !== undefined ? (
        <>
          <p style={MUTED}>
            Spent {spent} of {piece.money.amount}
            {unit}
          </p>
          {piece.shop.map((s) => (
            <label key={`${s.kind}:${s.name}`}>
              <input
                type="checkbox"
                checked={bought.includes(s.name)}
                onChange={(e) => buy(e.target.checked ? [...bought, s.name] : bought.filter((b) => b !== s.name))}
              />{' '}
              {s.name} ({s.price}
              {unit})
            </label>
          ))}
        </>
      ) : null}
    </Frame>
  );
}

export function TextBoxPiece({ piece, answer, onChange }: PieceProps<'text_box'>) {
  const lines = piece.lines ?? 1;
  const set = (text: string) => onChange({ ...answer, texts: { ...answer.texts, [piece.name]: text } });
  const value = answer.texts[piece.name] ?? '';
  return (
    <Frame piece={piece}>
      {lines > 1 ? (
        <textarea aria-label={piece.name} rows={lines} value={value} onChange={(e) => set(e.target.value)} />
      ) : (
        <input type="text" aria-label={piece.name} value={value} onChange={(e) => set(e.target.value)} />
      )}
    </Frame>
  );
}

export function BuildPieceView(props: { piece: BuildPiece; answer: StepAnswer; onChange: (answer: StepAnswer) => void }) {
  const { piece, answer, onChange } = props;
  switch (piece.piece) {
    case 'pick_list':
      return <PickListPiece piece={piece} answer={answer} onChange={onChange} />;
    case 'point_buy':
      return <PointBuyPiece piece={piece} answer={answer} onChange={onChange} />;
    case 'array_assignment':
      return <ArrayAssignmentPiece piece={piece} answer={answer} onChange={onChange} />;
    case 'rolled_value':
      return <RolledValuePiece piece={piece} answer={answer} onChange={onChange} />;
    case 'kit_or_money':
      return <KitOrMoneyPiece piece={piece} answer={answer} onChange={onChange} />;
    case 'text_box':
      return <TextBoxPiece piece={piece} answer={answer} onChange={onChange} />;
  }
}

/**
 * One step's screen: its text, then its pieces top to bottom. Two or more value pieces are methods
 * offered side by side; the player picks one, and only that one is shown and answered.
 */
export function StepScreen(props: { step: BuildStep; answer: StepAnswer; onChange: (answer: StepAnswer) => void }) {
  const { step, answer, onChange } = props;
  const methods = valuePieces(step);
  const method = chosenMethod(step, answer);
  const pieces = (step.pieces ?? []).filter((p) => !methods.includes(p) || p === method);
  return (
    <div data-build-step={step.name} style={{ display: 'flex', flexDirection: 'column', gap: '0.75rem' }}>
      {step.text ? <p style={{ margin: 0 }}>{step.text}</p> : null}
      {methods.length > 1 ? (
        <fieldset style={BOX}>
          <legend style={{ fontWeight: 700 }}>Use one method</legend>
          {methods.map((m) => (
            <label key={m.name}>
              <input
                type="radio"
                name={`${step.name} method`}
                checked={answer.method === m.name}
                onChange={() => onChange({ ...answer, method: m.name, values: {} })}
              />{' '}
              {m.name}
            </label>
          ))}
        </fieldset>
      ) : null}
      {pieces.map((piece) => (
        <BuildPieceView key={piece.name} piece={piece} answer={answer} onChange={onChange} />
      ))}
    </div>
  );
}
