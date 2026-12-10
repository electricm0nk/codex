import { useEffect, useState, type CSSProperties } from 'react';
import { loadSavedCharacterDetail, type LoadSavedCharacterResponse } from '../boundary/loadSavedCharacterDetail';
import { loadCharacterCustom } from '../boundary/characterCustom';
import { loadSystemMarketState, type MarketShellStateDto } from '../boundary/systemMarket';
import { addAbilitySelection, removeAbilitySelection } from '../boundary/abilities';
import { AbilitiesTab } from './AbilitiesTab';
import { AbilitySubTab } from './AbilitySubTab';
import { blockedMessageFromDiagnostics } from './characterSheetRefresh';
import { RulesAndFeaturesSection } from './CharacterSheet';
import { StarfinderChoicesDialog } from './StarfinderChoicesDialog';
import { StarfinderLevelUpDialog } from './StarfinderLevelUpDialog';
import { StarfinderSkillRanksDialog } from './StarfinderSkillRanksDialog';
import { STARFINDER_MARKET_CATEGORIES, SystemMarketDialog } from './SystemMarketDialog';
import { MarketButton } from './MarketButton';
import { PrintDialog } from './PrintDialog';
import { SheetFrame } from './SheetFrame';
import type { CharacterCustom, CustomRecord } from './customModel';
import { buildStarfinderSheet, type StarfinderSheetCell, type StarfinderSheetSection } from './starfinderSheetModel';

/**
 * The Starfinder 1e character sheet (SD-37 E6.3): Stamina, Hit Points and
 * Resolve; EAC and KAC; saves, initiative, base attack bonus, skills, spells,
 * credits and bulk. No CMB, CMD, touch or flat-footed AC -- Starfinder has
 * none. Every number is one engine explanation row (`starfinderSheetModel.ts`);
 * the printed lines are the engine's "Rules and features", rendered verbatim.
 *
 * "Level up" (SD-37 E6.5) opens the Starfinder level-up; once the level is saved the sheet
 * re-reads the character (`load_saved_character`) and shows the engine's totals at the new level.
 * "Feats, spells and gear" (SD-37 E6.5a) opens the choices dialog; once they are saved the sheet
 * re-reads the character the same way and prints the engine's EAC, KAC, credits and bulk. "Market"
 * buys and sells gear in credits (`SystemMarketDialog`), and the sheet re-reads the same way.
 * "Skill ranks" opens the ranks dialog (`StarfinderSkillRanksDialog`); the backend refuses ranks in one
 * skill above the character level, and the sheet re-reads after a save.
 * "Abilities" opens the Abilities tab with the sub-tabs the engine serves a Starfinder character
 * (Class Features: `ability_budget::SubTab::of_system`); Add and Remove go to the engine's commands,
 * whose refusal is shown word for word, and the sheet re-reads after a save.
 * "Player-made items" lists the character's `custom.json` equipment (an imported character's own items,
 * read with `load_character_custom`), each whole name in a cell that wraps, with its description; the
 * print's block of that name reads the same records.
 */
export function StarfinderCharacterSheet(props: {
  detail: LoadSavedCharacterResponse;
  onClose: () => void;
  onOpen: () => void;
  /** Told the re-read character after a level-up, so the caller's copy stays current. */
  onDetailRefreshed?: (detail: LoadSavedCharacterResponse) => void;
}) {
  const [detail, setDetail] = useState(props.detail);
  const [levelUpOpen, setLevelUpOpen] = useState(false);
  const [choicesOpen, setChoicesOpen] = useState(false);
  const [ranksOpen, setRanksOpen] = useState(false);
  const [market, setMarket] = useState<MarketShellStateDto | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [printOpen, setPrintOpen] = useState(false);
  const [abilitiesOpen, setAbilitiesOpen] = useState(false);
  const sheet = buildStarfinderSheet(detail);
  const characterId = detail.summary.characterId;
  const [playerMadeItems, setPlayerMadeItems] = useState<CustomRecord[]>([]);

  useEffect(() => startPlayerMadeItemsLoad(characterId, loadCharacterCustom, setPlayerMadeItems, setStatus), [characterId]);

  async function reread(done: string) {
    try {
      const refreshed = await loadSavedCharacterDetail({ characterId });
      setDetail(refreshed);
      props.onDetailRefreshed?.(refreshed);
      setStatus(done);
    } catch (cause: unknown) {
      setStatus(`${done} (the sheet did not reload: ${cause instanceof Error ? cause.message : String(cause)})`);
    }
  }

  async function handleLeveledUp(levelLine: string) {
    setLevelUpOpen(false);
    await reread(`Leveled up: ${levelLine}`);
  }

  async function handleChoicesSaved(totalsLine: string) {
    setChoicesOpen(false);
    await reread(`Saved feats, spells and gear: ${totalsLine}`);
  }

  async function changeAbility(change: typeof addAbilitySelection, optionId: string, done: string) {
    try {
      const outcome = await change({ characterId, subtab: 'class_features', optionId, savedAt: new Date().toISOString() });
      if (outcome.kind === 'Blocked') {
        setStatus(blockedMessageFromDiagnostics(outcome.diagnostics));
        return;
      }
      await reread(done);
    } catch (cause: unknown) {
      setStatus(cause instanceof Error ? cause.message : String(cause));
    }
  }

  function openMarket() {
    loadSystemMarketState('starfinder', characterId)
      .then(setMarket)
      .catch((cause: unknown) => setStatus(cause instanceof Error ? cause.message : String(cause)));
  }
  return (
    <SheetFrame
      testId="sf-character-sheet"
      bar={
        <div style={{ alignItems: 'center', display: 'flex', flex: 1, gap: '0.75rem', justifyContent: 'space-between', marginRight: '4rem' }}>
        <div>
          <h2 data-sf-name style={{ margin: 0 }}>{sheet.name}</h2>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.8rem', margin: '0.2rem 0 0' }}>
            Starfinder{sheet.raceLabel === null ? '' : ` · ${sheet.raceLabel}`}
          </p>
        </div>
        <div style={{ display: 'flex', gap: '0.5rem' }}>
          <button type="button" data-testid="sf-sheet-level-up" onClick={() => setLevelUpOpen(true)} disabled={levelUpOpen || choicesOpen || ranksOpen} style={buttonStyle}>
            Level up
          </button>
          <button type="button" data-testid="sf-sheet-choices" onClick={() => setChoicesOpen(true)} disabled={levelUpOpen || choicesOpen || ranksOpen} style={buttonStyle}>
            Feats, spells and gear
          </button>
          <button type="button" data-testid="sf-sheet-skill-ranks" onClick={() => setRanksOpen(true)} disabled={levelUpOpen || choicesOpen || ranksOpen} style={buttonStyle}>
            Skill ranks
          </button>
          <button type="button" data-testid="sf-sheet-abilities" aria-pressed={abilitiesOpen} onClick={() => setAbilitiesOpen((open) => !open)} style={buttonStyle}>
            Abilities
          </button>
          <button type="button" data-testid="sf-sheet-print" onClick={() => setPrintOpen(true)} style={buttonStyle}>
            Print
          </button>
          <button type="button" data-testid="sf-sheet-open" onClick={props.onOpen} style={buttonStyle}>
            Open
          </button>
          <button type="button" data-testid="sf-sheet-close" onClick={props.onClose} style={buttonStyle}>
            Close
          </button>
        </div>
        </div>
      }
      centre={
        <>
      <MarketButton testId="sf-sheet-market" onClick={openMarket} disabled={levelUpOpen || choicesOpen} />

      {status === null ? null : (
        <p data-testid="sf-sheet-status" style={{ fontWeight: 700, margin: '0 0 1rem' }}>
          {status}
        </p>
      )}

      {printOpen ? <PrintDialog characterId={characterId} displayLabel={sheet.name} pathfinder={false} onClose={() => setPrintOpen(false)} /> : null}

      {levelUpOpen ? (
        <StarfinderLevelUpDialog characterId={characterId} onClose={() => setLevelUpOpen(false)} onLeveledUp={(line) => void handleLeveledUp(line)} />
      ) : null}

      {choicesOpen ? (
        <StarfinderChoicesDialog characterId={characterId} onClose={() => setChoicesOpen(false)} onSaved={(line) => void handleChoicesSaved(line)} />
      ) : null}

      {ranksOpen ? (
        <StarfinderSkillRanksDialog
          characterId={characterId}
          onClose={() => setRanksOpen(false)}
          onSaved={() => {
            setRanksOpen(false);
            void reread('Saved skill ranks.');
          }}
        />
      ) : null}

      {market ? (
        <SystemMarketDialog
          system="starfinder"
          categories={STARFINDER_MARKET_CATEGORIES}
          characterId={characterId}
          initial={market}
          onChanged={(line) => void reread(line)}
          onClose={() => setMarket(null)}
        />
      ) : null}

      {abilitiesOpen ? (
        <section data-testid="sf-sheet-abilities-tab" aria-label="Abilities" style={{ border: '1px solid var(--color-border)', borderRadius: 8, marginBottom: '1rem', padding: '0.75rem' }}>
          <AbilitiesTab
            names={['Class Features']}
            panels={{
              'Class Features': (
                <AbilitySubTab
                  characterId={characterId}
                  subtab="class_features"
                  title="Class Features"
                  info={() => null}
                  onAdd={(id) => changeAbility(addAbilitySelection, id, 'Added the ability.')}
                  onRemove={(id) => changeAbility(removeAbilitySelection, id, 'Removed the ability.')}
                />
              ),
            }}
          />
        </section>
      ) : null}

      {sheet.blocking.length === 0 ? null : (
        <div data-testid="sf-sheet-blocking" style={{ border: '1px solid var(--color-danger, #c0392b)', borderRadius: 8, marginBottom: '1rem', padding: '0.75rem' }}>
          <p style={{ fontWeight: 700, margin: '0 0 0.4rem' }}>This character did not compute:</p>
          <ul style={{ margin: 0, paddingLeft: '1.2rem' }}>
            {sheet.blocking.map((diagnostic) => (
              <li key={diagnostic.id}>{diagnostic.message}</li>
            ))}
          </ul>
        </div>
      )}

      <div style={{ display: 'grid', gap: '1rem', gridTemplateColumns: 'repeat(auto-fill, minmax(16rem, 1fr))' }}>
        {sheet.sections.map((section) => (
          <SheetSection key={section.id} section={section} />
        ))}
      </div>

      {sheet.notes.length === 0 ? null : (
        <div data-testid="sf-sheet-notes" style={{ marginTop: '1rem' }}>
          {sheet.notes.map((diagnostic) => (
            <p key={diagnostic.id} style={{ color: 'var(--color-text-muted)', fontSize: '0.75rem', margin: '0.2rem 0' }}>
              {diagnostic.message}
            </p>
          ))}
        </div>
      )}

      <PlayerMadeItemsList items={playerMadeItems} />

      <RulesAndFeaturesSection lines={sheet.sheetLines} unavailableReason={sheet.sheetRulesUnavailableReason} />
        </>
      }
    />
  );
}

const buttonStyle: CSSProperties = {
  background: 'none',
  border: '1px solid var(--color-border)',
  borderRadius: 8,
  cursor: 'pointer',
  padding: '0.5rem 1rem',
};

function SheetSection(props: { section: StarfinderSheetSection }) {
  const { section } = props;
  return (
    <div data-sf-section={section.id} style={{ border: '1px solid var(--color-border)', borderRadius: 8, padding: '0.75rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.5rem', textTransform: 'uppercase' }}>
        {section.title}
      </p>
      <table style={{ borderCollapse: 'collapse', width: '100%' }}>
        {section.columns === null || section.columns.length < 2 ? null : (
          <thead>
            <tr>
              <th />
              {section.columns.map((column) => (
                <th key={column} style={{ color: 'var(--color-text-muted)', fontSize: '0.7rem', textAlign: 'right' }}>
                  {column}
                </th>
              ))}
            </tr>
          </thead>
        )}
        <tbody>
          {section.rows.map((row) => {
            const ids = row.cells.flatMap((cell) => (cell === null ? [] : [cell.rowId])).join(' ');
            return (
              <tr key={`${row.label}:${ids}`}>
                <th data-sf-label-of={ids} scope="row" style={{ fontSize: '0.85rem', fontWeight: 600, padding: '0.2rem 0', textAlign: 'left' }}>
                  {row.label}
                </th>
                {row.cells.map((cell, index) => (
                  <td key={index} style={{ padding: '0.2rem 0 0.2rem 0.75rem', textAlign: 'right' }}>
                    {cell === null ? <span style={{ color: 'var(--color-text-faint)' }}>—</span> : <Value cell={cell} />}
                  </td>
                ))}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

function Value(props: { cell: StarfinderSheetCell }) {
  return (
    <span data-sf-row={props.cell.rowId} data-testid={props.cell.rowId} title={props.cell.detail} style={{ color: 'var(--color-accent)', fontSize: '0.95rem', fontWeight: 800 }}>
      {props.cell.value}
    </span>
  );
}

/**
 * Starts the read of a character's player-made items (its `custom.json` equipment): `show` gets the
 * records, `fail` the status line of a failed read. Returns the cancel the sheet calls when it closes.
 */
export function startPlayerMadeItemsLoad(
  characterId: string,
  load: (characterId: string) => Promise<CharacterCustom>,
  show: (items: CustomRecord[]) => void,
  fail: (message: string) => void,
): () => void {
  let cancelled = false;
  load(characterId)
    .then((custom) => {
      if (!cancelled) show(custom.equipment);
    })
    .catch((cause: unknown) => {
      if (!cancelled) fail(`The player-made items did not load: ${cause instanceof Error ? cause.message : String(cause)}`);
    });
  return () => {
    cancelled = true;
  };
}

/** The Starfinder sheet's "Player-made items": each whole name in a cell that wraps, its description under it; none, nothing. */
export function PlayerMadeItemsList(props: { items: CustomRecord[] }) {
  if (props.items.length === 0) return null;
  return (
    <section data-testid="sf-sheet-player-made-items" aria-label="Player-made items" style={{ border: '1px solid var(--color-border)', borderRadius: 8, marginTop: '1rem', padding: '0.75rem' }}>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.72rem', fontWeight: 700, letterSpacing: '0.04em', margin: '0 0 0.5rem', textTransform: 'uppercase' }}>Player-made items</p>
      <ul style={{ listStyle: 'none', margin: 0, padding: 0 }}>
        {props.items.map((item) => (
          <li key={item.id} style={{ margin: '0 0 0.4rem' }}>
            <span style={{ display: 'block', fontSize: '0.85rem', fontWeight: 600, overflowWrap: 'anywhere', whiteSpace: 'normal' }}>{item.name}</span>
            {item.description === '' ? null : <span style={{ color: 'var(--color-text-muted)', display: 'block', fontSize: '0.8rem', whiteSpace: 'pre-wrap' }}>{item.description}</span>}
          </li>
        ))}
      </ul>
    </section>
  );
}
