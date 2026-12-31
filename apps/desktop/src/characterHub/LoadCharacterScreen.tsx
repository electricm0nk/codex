import { useEffect, useState, type CSSProperties } from 'react';
import { open, save } from '@tauri-apps/plugin-dialog';
import type { CharacterHubListSurface, CharacterHubListRowSurface } from './buildCharacterHubListSurface';
import { loadSavedCharacterDetail, type LoadSavedCharacterResponse } from '../boundary/loadSavedCharacterDetail';
import { hasTauriRuntime } from '../boundary/runtime';
import { exportCharacter } from '../boundary/exportCharacter';
import { cloneCharacter } from '../boundary/cloneCharacter';
import { loadDeleteCharacter } from '../boundary/loadDeleteCharacter';
import { loadImportCharacter } from '../boundary/loadImportCharacter';
import { importPcg, PCG_FILE_FILTER, pcgReportCounts, type PcgImportReport } from '../boundary/importPcg';
import { loadImportReportPreview, type ImportReportPreview } from '../boundary/sendReport';
import { sendImportReport } from '../feedback/reportRoute';
import { loadCharacterPortrait } from '../boundary/characterPortrait';
import { listStarterSeedErrors, restoreStarterCharacters } from '../boundary/restoreStarterCharacters';
import { buildPreviewDetail } from './previewData';
import { formatHeldClasses } from './characterProgression';
import { toCharacterMutationRefresh } from './characterSheetRefresh';
import { restoreStarterCharactersMessage, starterSeedErrorsMessage } from './starterCharactersModel';
import { listPacks } from '../packs/packStore';
import { packCloneCharacter, packDeleteCharacter, packExportCharacter, packImportCharacter, packListCharacters, packLoadCharacter, type PackImport } from '../packs/build/buildSteps';
import { loadListRows, loadPackCharacterList, type LoadListRow, type PackCharacterRow } from '../packs/build/packCharacterList';
import { errorLines, type PackRow } from '../packs/packStore';

/**
 * Load Character screen, patterned after Pathbuilder's loader: a selectable
 * character list on the left, a stat-block detail pane (portrait + summary +
 * computed stats) on the right, and a bottom action bar
 * (Load / Delete / Export / Clone / Import / Restore starter characters / Cancel).
 *
 * Storage is the database (no folders). Load, Delete, Export, Clone, and
 * Import all operate on the real desktop runtime — Delete removes the saved
 * character's on-disk directory via `delete_character`; Import reads a
 * user-picked JSON file via `import_character` and mints a fresh saved
 * character from it, or a PCGen file through the `pcg_import` sidecar
 * (`import_pcg`), showing the sidecar's report; Export serializes the character's real saved build
 * (via `export_character`, not a locally-built summary payload) so a file
 * this screen exports is always a file this screen can re-import. Export
 * and Import both prompt via the native file dialog. Clone duplicates the
 * full saved build (including its portrait) under a new id via the
 * `clone_character` command, then refreshes the list.
 */

const barButton = (variant: 'primary' | 'default' | 'danger', enabled: boolean): CSSProperties => ({
  backgroundColor: variant === 'primary' && enabled ? 'var(--color-accent)' : 'var(--color-surface-2)',
  border: `1px solid ${variant === 'danger' ? 'var(--color-error-border)' : 'var(--color-border)'}`,
  borderRadius: 8,
  color:
    variant === 'primary' && enabled
      ? 'var(--color-on-accent)'
      : variant === 'danger'
        ? 'var(--color-error)'
        : 'var(--color-text)',
  cursor: enabled ? 'pointer' : 'not-allowed',
  fontSize: '0.9rem',
  fontWeight: variant === 'primary' ? 700 : 500,
  opacity: enabled ? 1 : 0.5,
  padding: '0.55rem 1.4rem',
});

function StatLine(props: { label: string; children: React.ReactNode }) {
  return (
    <p style={{ margin: '0.15rem 0' }}>
      <span style={{ fontWeight: 700 }}>{props.label}</span> {props.children}
    </p>
  );
}

function DetailPane(props: {
  row: CharacterHubListRowSurface | null;
  detail: LoadSavedCharacterResponse | null;
  detailError: string | null;
  portraitUrl: string | null;
}) {
  const { row, detail, detailError, portraitUrl } = props;

  if (!row) {
    return (
      <p style={{ color: 'var(--color-text-muted)', margin: 0 }}>Select a character to preview, then press Load for the full sheet.</p>
    );
  }

  return (
    <div>
      <div style={{ display: 'flex', gap: '1rem' }}>
        {portraitUrl ? (
          <img
            src={portraitUrl}
            alt={`${row.displayLabel} portrait`}
            style={{ borderRadius: 8, flexShrink: 0, height: 96, objectFit: 'cover', width: 96 }}
          />
        ) : null}
        <div style={{ flex: 1, minWidth: 0 }}>
          <div style={{ alignItems: 'baseline', display: 'flex', justifyContent: 'space-between', gap: '1rem' }}>
            <h2 style={{ margin: 0 }}>{row.displayLabel}</h2>
            <span style={{ color: 'var(--color-text-secondary)', fontWeight: 700 }}>{formatHeldClasses(row.classSummary)}</span>
          </div>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.4rem', margin: '0.6rem 0' }}>
            {[row.raceLabel, row.gameSystemLabel].map((tag) => (
              <span
                key={tag}
                style={{
                  backgroundColor: 'var(--color-surface-2)',
                  border: '1px solid var(--color-border)',
                  borderRadius: 6,
                  color: 'var(--color-text-secondary)',
                  fontSize: '0.78rem',
                  padding: '0.15rem 0.5rem',
                }}
              >
                {tag}
              </span>
            ))}
          </div>
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.8rem', margin: 0 }}>Last modified: {row.savedAtLabel}</p>
        </div>
      </div>

      <hr style={{ border: 'none', borderTop: '1px solid var(--color-border)', margin: '0.75rem 0' }} />

      {detailError ? (
        <p style={{ color: 'var(--color-warn)', margin: 0 }}>{detailError}</p>
      ) : detail?.snapshot ? (
        <div style={{ fontSize: '0.9rem', lineHeight: 1.5 }}>
          <StatLine label="Ability modifiers">
            Str {fmt(detail.snapshot.abilityModifiers.strength)}, Dex {fmt(detail.snapshot.abilityModifiers.dexterity)}, Con{' '}
            {fmt(detail.snapshot.abilityModifiers.constitution)}, Int {fmt(detail.snapshot.abilityModifiers.intelligence)}, Wis{' '}
            {fmt(detail.snapshot.abilityModifiers.wisdom)}, Cha {fmt(detail.snapshot.abilityModifiers.charisma)}
          </StatLine>
          <hr style={{ border: 'none', borderTop: '1px solid var(--color-border)', margin: '0.6rem 0' }} />
          <StatLine label="AC">{detail.snapshot.baselineArmorClass}</StatLine>
          <StatLine label="Saves">
            Fort {fmt(detail.snapshot.totalSaves.fortitude)}, Ref {fmt(detail.snapshot.totalSaves.reflex)}, Will{' '}
            {fmt(detail.snapshot.totalSaves.will)}
          </StatLine>
          <hr style={{ border: 'none', borderTop: '1px solid var(--color-border)', margin: '0.6rem 0' }} />
          <StatLine label="Base attack bonus">{fmt(detail.snapshot.baseAttackBonus)}</StatLine>
          <StatLine label="Melee">{fmt(detail.snapshot.baselineMeleeAttackBonus)}</StatLine>
          <StatLine label="Skills">
            Climb {fmt(detail.snapshot.selectedSkillModifiers.climb)}, Intimidate {fmt(detail.snapshot.selectedSkillModifiers.intimidate)},
            Swim {fmt(detail.snapshot.selectedSkillModifiers.swim)}
          </StatLine>
        </div>
      ) : detail && !detail.snapshot ? (
        <p style={{ color: 'var(--color-warn)', margin: 0 }}>
          This character loaded with blocking diagnostics, so no computed sheet is available.
        </p>
      ) : (
        <p style={{ color: 'var(--color-text-muted)', margin: 0 }}>Press Load to compute and view the full sheet.</p>
      )}
    </div>
  );
}

function fmt(value: number): string {
  return value >= 0 ? `+${value}` : `${value}`;
}

/** What the Import button offers once clicked. */
export function ImportFileChoices(props: { onCodexFile: () => void; onPcgenFile: () => void }) {
  return (
    <>
      <button type="button" onClick={props.onCodexFile} style={barButton('default', true)}>
        Codex file
      </button>
      <button type="button" onClick={props.onPcgenFile} style={barButton('default', true)}>
        PCGen file
      </button>
    </>
  );
}

function ReportList(props: { heading: string; items: string[] }) {
  if (props.items.length === 0) {
    return null;
  }
  return (
    <div style={{ marginTop: '0.5rem' }}>
      <h4 style={{ fontSize: '0.8rem', margin: 0 }}>{props.heading}</h4>
      <ul style={{ fontSize: '0.8rem', margin: '0.2rem 0 0', paddingLeft: '1.1rem' }}>
        {props.items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </div>
  );
}

/** The status line of a saved PCGen import: how many things it left out, when it left any out. */
export function pcgImportedStatus(displayLabel: string, report: PcgImportReport): string {
  const count = report.importErrors.length;
  return count === 0 ? `Imported "${displayLabel}".` : `Imported "${displayLabel}" with ${count} ${count === 1 ? 'error' : 'errors'} (see Import Errors in its notes).`;
}

/** The PCGen version the file states (its `VERSION` line), else null. */
export function pcgenVersionOf(report: PcgImportReport): string | null {
  return report.lines.find((line) => line.key === 'VERSION')?.from ?? null;
}

/**
 * After an import that left things out: the exact text a report would send, and the question. Once
 * answered Yes, the outcome in its own words, and Close.
 */
export function ImportReportPrompt(props: {
  preview: ImportReportPreview;
  result: string | null;
  sending: boolean;
  onYes: () => void;
  onNo: () => void;
  onClose: () => void;
}) {
  return (
    <section role="dialog" aria-label="Send an import report" style={{ border: '1px solid var(--color-border)', borderRadius: 12, marginTop: '0.75rem', padding: '0.75rem 1rem' }}>
      <h3 style={{ fontSize: '0.95rem', margin: 0 }}>Send a report of what the import left out?</h3>
      <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.8rem', margin: '0.35rem 0' }}>This is the whole text that would be sent. It holds no name, notes or file name.</p>
      <pre style={{ fontSize: '0.75rem', maxHeight: '12rem', overflowY: 'auto', whiteSpace: 'pre-wrap' }}>{props.preview.shown}</pre>
      {props.result === null ? (
        <div style={{ display: 'flex', gap: '0.6rem' }}>
          <button type="button" onClick={props.onYes} disabled={props.sending} style={barButton('primary', !props.sending)}>
            Yes, send it
          </button>
          <button type="button" onClick={props.onNo} disabled={props.sending} style={barButton('default', !props.sending)}>
            No
          </button>
        </div>
      ) : (
        <div style={{ alignItems: 'baseline', display: 'flex', gap: '0.6rem' }}>
          <p style={{ fontSize: '0.85rem', margin: 0 }}>{props.result}</p>
          <button type="button" onClick={props.onClose} style={barButton('default', true)}>
            Close
          </button>
        </div>
      )}
    </section>
  );
}

/** The sidecar's report: what became of every line of the file, and every row the engine needed. */
export function PcgImportReportPanel(props: { report: PcgImportReport; onClose: () => void }) {
  const { report } = props;
  const cell: CSSProperties = { borderTop: '1px solid var(--color-border)', fontSize: '0.75rem', overflowWrap: 'break-word', padding: '0.15rem 0.5rem 0.15rem 0', textAlign: 'left', verticalAlign: 'top' };
  return (
    <section aria-label="Import report" style={{ border: '1px solid var(--color-border)', borderRadius: 12, marginTop: '0.75rem', maxHeight: '18rem', overflowY: 'auto', padding: '0.75rem 1rem' }}>
      <div style={{ alignItems: 'baseline', display: 'flex', gap: '0.75rem' }}>
        <h3 style={{ fontSize: '0.95rem', margin: 0 }}>Import report: {report.sourceFile}</h3>
        <span style={{ color: 'var(--color-text-muted)', fontSize: '0.8rem' }}>Game mode: {report.gameMode}</span>
        <div style={{ flex: 1 }} />
        <button type="button" onClick={props.onClose} style={barButton('default', true)}>
          Close report
        </button>
      </div>
      <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.8rem', margin: '0.35rem 0 0' }}>
        {pcgReportCounts(report)
          .map(({ outcome, count }) => `${count} ${outcome}`)
          .join(' · ')}
      </p>
      <ReportList heading="Classes Codex does not hold" items={report.unmappedClasses} />
      <ReportList heading="Race Codex does not hold" items={report.unmappedRace ? [report.unmappedRace] : []} />
      <ReportList heading="Unknown keys" items={report.unknownKeys} />
      <ReportList heading="Import Errors" items={report.importErrors} />
      <ReportList heading="Warnings" items={report.warnings} />
      <table style={{ borderCollapse: 'collapse', marginTop: '0.5rem', width: '100%' }}>
        <thead>
          <tr>
            {['Key', 'In the file', 'Outcome', 'In Codex'].map((heading) => (
              <th key={heading} style={cell}>
                {heading}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {report.lines.map((line, index) => (
            <tr key={index}>
              <td style={cell}>{line.key}</td>
              <td style={cell}>{line.from}</td>
              <td style={cell}>{line.outcome}</td>
              <td style={cell}>{line.to}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

/** The Load screen's one list: core and rule-pack rows alike, each a button that selects it by kind and id. */
export function LoadListRowsView(props: { rows: LoadListRow[]; selectedKey: string | null; onSelect: (key: string) => void; packErrors: string[] }) {
  return (
    <>
      {props.packErrors.length ? (
        <ul role="alert" style={{ color: 'var(--color-error)', fontSize: '0.8rem', margin: 0, padding: '0.75rem 1rem 0.75rem 2.2rem' }}>
          {props.packErrors.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      ) : null}
      {props.rows.map((row) => {
        const selected = row.key === props.selectedKey;
        return (
          <button
            key={row.key}
            type="button"
            onClick={() => props.onSelect(row.key)}
            style={{
              background: selected ? 'var(--color-surface-2)' : 'none',
              border: 'none',
              borderBottom: '1px solid var(--color-border)',
              cursor: 'pointer',
              padding: '0.75rem 1rem',
              textAlign: 'left',
            }}
          >
            <p style={{ color: selected ? 'var(--color-accent)' : 'var(--color-text)', fontWeight: 700, margin: 0 }}>{row.label}</p>
            <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.82rem', margin: '0.2rem 0 0' }}>
              {row.kind === 'core' ? `${row.core.raceLabel} ${formatHeldClasses(row.core.classSummary)}` : row.pack.packName}
            </p>
            <p style={{ color: 'var(--color-text-muted)', fontSize: '0.75rem', margin: '0.15rem 0 0' }}>Last modified: {row.savedAtLabel}</p>
          </button>
        );
      })}
    </>
  );
}

/** The preview of a rule-pack row: its name, its pack's name and the engine rows `pack_load_character` gives. */
export function PackPreview(props: { row: Extract<LoadListRow, { kind: 'pack' }>; detail: { rows: PackRow[]; errors: string[] } | null; error: string | null }) {
  const { row, detail, error } = props;
  return (
    <div>
      <h2 style={{ margin: 0 }}>{row.label}</h2>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: '0.4rem', margin: '0.6rem 0' }}>
        <span style={{ backgroundColor: 'var(--color-surface-2)', border: '1px solid var(--color-border)', borderRadius: 6, color: 'var(--color-text-secondary)', fontSize: '0.78rem', padding: '0.15rem 0.5rem' }}>
          {row.pack.packName}
        </span>
      </div>
      <p style={{ color: 'var(--color-text-muted)', fontSize: '0.8rem', margin: 0 }}>Last modified: {row.savedAtLabel}</p>
      <hr style={{ border: 'none', borderTop: '1px solid var(--color-border)', margin: '0.75rem 0' }} />
      {error ? (
        <p style={{ color: 'var(--color-warn)', margin: 0 }}>{error}</p>
      ) : detail ? (
        <div style={{ fontSize: '0.9rem', lineHeight: 1.5 }}>
          {detail.errors.map((line) => (
            <p key={line} style={{ color: 'var(--color-warn)', margin: '0 0 0.3rem' }}>{line}</p>
          ))}
          {detail.rows.map((r) => (
            <StatLine key={r.id} label={r.label}>{r.value}</StatLine>
          ))}
        </div>
      ) : (
        <p style={{ color: 'var(--color-text-muted)', margin: 0 }}>Reading the character…</p>
      )}
    </div>
  );
}

/**
 * Deletes one row of the list with the command of its kind (a rule-pack id never reaches the core
 * delete, which reports success for an id it has no folder for), then reads that list again.
 * Gives the status line.
 */
export async function deleteLoadListRow(
  row: LoadListRow,
  deps: {
    deleteCore: (characterId: string) => Promise<{ ok: boolean; error?: string }>;
    deletePack: (characterId: string) => Promise<void>;
    reloadCore: () => void;
    reloadPack: () => void;
  },
): Promise<string> {
  try {
    if (row.kind === 'pack') {
      await deps.deletePack(row.pack.character.character_id);
      deps.reloadPack();
    } else {
      const response = await deps.deleteCore(row.core.characterId);
      if (!response.ok) return response.error ?? 'Could not delete the character.';
      deps.reloadCore();
    }
    return `Deleted ${row.label}.`;
  } catch (cause: unknown) {
    return errorLines(cause).join(' ') || 'Could not delete the character.';
  }
}

/**
 * Imports a Codex file: the pack import asks first, and only a file that is not a pack character
 * goes on to the core import. A pack that is not stored rejects with the pack store's lines.
 */
export async function importCodexFile<T>(
  filePath: string,
  deps: { importPack: (filePath: string) => Promise<PackImport>; importCore: (filePath: string) => Promise<T> },
): Promise<{ kind: 'pack'; view: Extract<PackImport, { kind: 'Imported' }>['view'] } | { kind: 'core'; outcome: T }> {
  const pack = await deps.importPack(filePath);
  if (pack.kind === 'Imported') return { kind: 'pack', view: pack.view };
  return { kind: 'core', outcome: await deps.importCore(filePath) };
}

export function LoadCharacterScreen(props: {
  surface: CharacterHubListSurface | null;
  error: string | null;
  onCancel: () => void;
  onOpenSheet: (row: CharacterHubListRowSurface, detail: LoadSavedCharacterResponse | null) => void;
  onRefresh: () => void;
  /** Opens a saved rule-pack character on its pack's screen. */
  onOpenPackCharacter: (row: PackCharacterRow) => void;
}) {
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [detail, setDetail] = useState<LoadSavedCharacterResponse | null>(null);
  const [detailError, setDetailError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [portraitUrl, setPortraitUrl] = useState<string | null>(null);
  const [cloning, setCloning] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [importing, setImporting] = useState(false);
  const [choosingImport, setChoosingImport] = useState(false);
  const [importReport, setImportReport] = useState<PcgImportReport | null>(null);
  const [reportPreview, setReportPreview] = useState<ImportReportPreview | null>(null);
  const [reportResult, setReportResult] = useState<string | null>(null);
  const [reportSending, setReportSending] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const [seedNotice, setSeedNotice] = useState<string | null>(null);
  const [packCharacters, setPackCharacters] = useState<{ rows: PackCharacterRow[]; errors: string[] }>({ rows: [], errors: [] });
  const [packReads, setPackReads] = useState(0);
  const [packDetail, setPackDetail] = useState<{ rows: PackRow[]; errors: string[] } | null>(null);
  const [packDetailError, setPackDetailError] = useState<string | null>(null);

  const listRows = loadListRows(props.surface?.rows ?? [], packCharacters.rows);
  const selected = listRows.find((row) => row.key === selectedKey) ?? null;
  const selectedRow = selected?.kind === 'core' ? selected.core : null;
  const selectedPack = selected?.kind === 'pack' ? selected : null;
  const selectedId = selectedRow?.characterId ?? null;
  const selectedPackId = selectedPack?.pack.character.character_id ?? null;

  // The portrait is read for a core row only; a rule-pack character has none.
  useEffect(() => {
    if (!selectedId || !hasTauriRuntime()) {
      setPortraitUrl(null);
      return;
    }
    let cancelled = false;
    loadCharacterPortrait(selectedId)
      .then((url) => {
        if (!cancelled) {
          setPortraitUrl(url);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setPortraitUrl(null);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [selectedId]);

  // A starter character the latest seeding pass could not create is shown here,
  // not only on the backend's stderr (Brief 3 S1).
  useEffect(() => {
    if (!hasTauriRuntime()) {
      return;
    }
    let cancelled = false;
    listStarterSeedErrors()
      .then((errors) => {
        if (!cancelled) {
          setSeedNotice(starterSeedErrorsMessage(errors));
        }
      })
      .catch((cause: unknown) => {
        if (!cancelled) {
          setSeedNotice(cause instanceof Error ? cause.message : 'Could not read the starter character status.');
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  // A rule-pack row's preview: the character and its engine rows (`pack_load_character`).
  useEffect(() => {
    setPackDetail(null);
    setPackDetailError(null);
    if (!selectedPackId || !hasTauriRuntime()) {
      return;
    }
    let cancelled = false;
    packLoadCharacter(selectedPackId)
      .then((view) => {
        if (!cancelled) setPackDetail({ rows: view.rows, errors: view.errors });
      })
      .catch((cause: unknown) => {
        if (!cancelled) setPackDetailError(errorLines(cause).join(' '));
      });
    return () => {
      cancelled = true;
    };
  }, [selectedPackId]);

  // Every stored pack's saved characters (`pack_list_characters`), in the one list; read again after a delete.
  useEffect(() => {
    if (!hasTauriRuntime()) {
      return;
    }
    let cancelled = false;
    loadPackCharacterList({ listPacks, packListCharacters })
      .then((list) => {
        if (!cancelled) {
          setPackCharacters(list);
        }
      })
      .catch((cause: unknown) => {
        if (!cancelled) {
          setPackCharacters({ rows: [], errors: [cause instanceof Error ? cause.message : 'Could not list the rule packs.'] });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [packReads]);

  function selectRow(key: string) {
    setSelectedKey(key);
    setDetail(null);
    setDetailError(null);
    setStatus(null);
  }

  async function handleLoad() {
    if (selectedPack) {
      props.onOpenPackCharacter(selectedPack.pack);
      return;
    }
    if (!selectedId || !selectedRow) {
      return;
    }
    setDetailError(null);
    // Without the desktop backend (e.g. the browser preview) there is nothing to
    // fetch — open the sheet with the summary and placeholder stats so the view
    // is still reachable for UI work.
    if (!hasTauriRuntime()) {
      props.onOpenSheet(selectedRow, buildPreviewDetail());
      return;
    }
    try {
      const loaded = await loadSavedCharacterDetail({ characterId: selectedId });
      setDetail(loaded);
      setStatus(null);
      props.onOpenSheet(selectedRow, loaded);
    } catch (cause: unknown) {
      setDetailError(cause instanceof Error ? cause.message : 'Unable to load character detail.');
    }
  }

  async function handleExport() {
    if (!selectedRow && !selectedPack) {
      return;
    }

    // Without the Tauri runtime (e.g. the browser preview) there's no native
    // save dialog, and the real export payload is built server-side from the
    // on-disk saved character, so there's nothing meaningful to export.
    if (!hasTauriRuntime()) {
      setStatus('Exporting requires the desktop runtime.');
      return;
    }

    const label = selectedPack ? selectedPack.label : selectedRow!.displayLabel;
    const safeName = label.replace(/[^a-z0-9-_ ]/gi, '').trim() || 'character';
    try {
      const filePath = await save({
        defaultPath: `${safeName}.json`,
        filters: [{ name: 'Character JSON', extensions: ['json'] }],
      });
      if (!filePath) {
        return;
      }
      if (selectedPack) await packExportCharacter(selectedPack.pack.character.character_id, filePath);
      else await exportCharacter({ characterId: selectedRow!.characterId, filePath });
      setStatus(`Exported ${label} to ${filePath}.`);
    } catch (cause: unknown) {
      setStatus(errorLines(cause).join(' ') || 'Could not export the character.');
    }
  }

  async function handleDelete() {
    if (!selected) {
      return;
    }
    if (!hasTauriRuntime()) {
      setStatus('Deleting requires the desktop runtime.');
      return;
    }
    // Destructive and irreversible — this codebase has no existing
    // confirm-dialog/modal pattern to reuse, so a native confirm is the
    // simplest honest guard against an accidental click.
    if (!window.confirm(`Delete "${selected.label}"? This cannot be undone.`)) {
      return;
    }
    setDeleting(true);
    let deleted = false;
    const message = await deleteLoadListRow(selected, {
      deleteCore: loadDeleteCharacter,
      deletePack: packDeleteCharacter,
      reloadCore: () => ((deleted = true), props.onRefresh()),
      reloadPack: () => ((deleted = true), setPackReads((n) => n + 1)),
    });
    if (deleted) {
      setSelectedKey(null);
      setDetail(null);
      setDetailError(null);
    }
    setStatus(message);
    setDeleting(false);
  }

  async function pickImportFile(filter: { name: string; extensions: string[] }): Promise<string | null> {
    setChoosingImport(false);
    if (!hasTauriRuntime()) {
      setStatus('Importing requires the desktop runtime.');
      return null;
    }
    try {
      return await open({ multiple: false, filters: [filter] });
    } catch (cause: unknown) {
      setStatus(cause instanceof Error ? cause.message : 'Could not open the file picker.');
      return null;
    }
  }

  async function handleImportPcgen() {
    const filePath = await pickImportFile(PCG_FILE_FILTER);
    if (!filePath) {
      return;
    }

    setImporting(true);
    setImportReport(null);
    setReportPreview(null);
    setReportResult(null);
    setStatus(`Importing ${filePath}…`);
    try {
      const { outcome, report } = await importPcg({ filePath, savedAt: new Date().toISOString() });
      setImportReport(report);
      if (outcome.kind === 'Saved') {
        setStatus(pcgImportedStatus(outcome.summary.displayLabel, report));
        setSelectedKey(`core:${outcome.summary.characterId}`);
        props.onRefresh();
        if (report.importErrors.length > 0) {
          try {
            setReportPreview(await loadImportReportPreview(report.importErrors, pcgenVersionOf(report)));
          } catch {
            // No prompt when the report cannot be built; the notes still list the errors.
          }
        }
      } else {
        const refresh = toCharacterMutationRefresh(outcome, [], []);
        setStatus(refresh.kind === 'blocked' ? `Import failed: ${refresh.message}` : 'Import failed.');
      }
    } catch (cause: unknown) {
      setStatus(cause instanceof Error ? cause.message : 'Could not import the PCGen file.');
    } finally {
      setImporting(false);
    }
  }

  async function handleSendImportReport() {
    if (!reportPreview) {
      return;
    }
    setReportSending(true);
    try {
      setReportResult((await sendImportReport(reportPreview)).message);
    } finally {
      setReportSending(false);
    }
  }

  async function handleImport() {
    const filePath = await pickImportFile({ name: 'Character JSON', extensions: ['json'] });
    if (!filePath) {
      return;
    }

    setImporting(true);
    setImportReport(null);
    try {
      const found = await importCodexFile(filePath, {
        importPack: packImportCharacter,
        importCore: (path) => loadImportCharacter({ filePath: path, savedAt: new Date().toISOString() }),
      });
      if (found.kind === 'pack') {
        setStatus(`Imported "${found.view.character.display_label}".`);
        setSelectedKey(`pack:${found.view.character.character_id}`);
        setPackReads((n) => n + 1);
        return;
      }
      const outcome = found.outcome;
      if (outcome.kind === 'Saved') {
        setStatus(`Imported "${outcome.summary.displayLabel}".`);
        props.onRefresh();
      } else {
        const refresh = toCharacterMutationRefresh(outcome, [], []);
        setStatus(refresh.kind === 'blocked' ? `Import failed: ${refresh.message}` : 'Import failed.');
      }
    } catch (cause: unknown) {
      setStatus(errorLines(cause).join(' ') || 'Could not import the character.');
    } finally {
      setImporting(false);
    }
  }

  // Rebuilds every starter character whose folder is missing; one that still
  // exists (edited or not) is never touched. A deleted starter only comes back
  // through this button, never on launch.
  async function handleRestore() {
    if (!hasTauriRuntime()) {
      setStatus('Restoring requires the desktop runtime.');
      return;
    }
    setRestoring(true);
    try {
      const response = await restoreStarterCharacters();
      setStatus(restoreStarterCharactersMessage(response));
      setSeedNotice(starterSeedErrorsMessage(response.errors));
      props.onRefresh();
    } catch (cause: unknown) {
      setStatus(cause instanceof Error ? cause.message : 'Could not restore the starter characters.');
    } finally {
      setRestoring(false);
    }
  }

  async function handleClone() {
    if (!selectedRow && !selectedPack) {
      return;
    }
    if (!hasTauriRuntime()) {
      setStatus('Cloning requires the desktop runtime.');
      return;
    }
    setCloning(true);
    try {
      if (selectedPack) {
        const copy = await packCloneCharacter(selectedPack.pack.character.character_id);
        setStatus(`Cloned ${selectedPack.label} as "${copy.character.display_label}".`);
        setPackReads((n) => n + 1);
        return;
      }
      const outcome = await cloneCharacter({
        characterId: selectedRow!.characterId,
        newCharacterId: crypto.randomUUID(),
        newDisplayLabel: `${selectedRow!.displayLabel} (Copy)`,
        savedAt: new Date().toISOString(),
      });
      if (outcome.kind === 'Saved') {
        setStatus(`Cloned ${selectedRow!.displayLabel} as "${outcome.summary.displayLabel}".`);
        props.onRefresh();
      } else {
        setStatus('Clone failed: the copy no longer computes cleanly, so nothing was saved.');
      }
    } catch (cause: unknown) {
      setStatus(errorLines(cause).join(' ') || 'Could not clone the character.');
    } finally {
      setCloning(false);
    }
  }

  return (
    <section style={{ display: 'flex', flexDirection: 'column', height: 'calc(100vh - 8rem)', marginTop: '1rem' }}>
      <h2 style={{ margin: '0 0 1rem' }}>Load Character</h2>
      {seedNotice ? <p style={{ color: 'var(--color-warn)', margin: '0 0 1rem' }}>{seedNotice}</p> : null}

      <div style={{ display: 'flex', flex: 1, gap: '1rem', minHeight: 0 }}>
        {/* Character list */}
        <div
          style={{
            border: '1px solid var(--color-border)',
            borderRadius: 12,
            display: 'flex',
            flexDirection: 'column',
            minWidth: 280,
            overflowY: 'auto',
            width: 320,
          }}
        >
          {props.error ? <p style={{ color: 'var(--color-error)', padding: '1rem' }}>{props.error}</p> : null}
          {props.surface?.isEmpty && listRows.length === 0 ? (
            <p style={{ color: 'var(--color-text-secondary)', padding: '1rem' }}>{props.surface.emptyStateMessage}</p>
          ) : null}
          <LoadListRowsView rows={listRows} selectedKey={selectedKey} onSelect={selectRow} packErrors={packCharacters.errors} />
        </div>

        {/* Detail pane */}
        <div style={{ border: '1px solid var(--color-border)', borderRadius: 12, flex: 1, overflowY: 'auto', padding: '1.25rem' }}>
          {selectedPack ? (
            <PackPreview row={selectedPack} detail={packDetail} error={packDetailError} />
          ) : (
            <DetailPane row={selectedRow} detail={detail} detailError={detailError} portraitUrl={portraitUrl} />
          )}
        </div>
      </div>

      {status ? <p style={{ color: 'var(--color-text-secondary)', fontSize: '0.85rem', margin: '0.75rem 0 0' }}>{status}</p> : null}
      {reportPreview ? (
        <ImportReportPrompt
          preview={reportPreview}
          result={reportResult}
          sending={reportSending}
          onYes={() => void handleSendImportReport()}
          onNo={() => setReportPreview(null)}
          onClose={() => setReportPreview(null)}
        />
      ) : null}
      {importReport ? <PcgImportReportPanel report={importReport} onClose={() => setImportReport(null)} /> : null}

      {/* Action bar */}
      <div style={{ borderTop: '1px solid var(--color-border)', display: 'flex', gap: '0.6rem', marginTop: '1rem', paddingTop: '1rem' }}>
        <button type="button" onClick={handleLoad} disabled={!selected} style={barButton('primary', Boolean(selected))}>
          Load
        </button>
        <button
          type="button"
          onClick={handleDelete}
          disabled={!selected || deleting}
          style={barButton('danger', Boolean(selected) && !deleting)}
        >
          {deleting ? 'Deleting…' : 'Delete'}
        </button>
        <button type="button" onClick={handleExport} disabled={!selected} style={barButton('default', Boolean(selected))}>
          Export
        </button>
        <button type="button" onClick={handleClone} disabled={!selected || cloning} style={barButton('default', Boolean(selected) && !cloning)}>
          {cloning ? 'Cloning…' : 'Clone'}
        </button>
        <button
          type="button"
          onClick={() => setChoosingImport((choosing) => !choosing)}
          disabled={importing}
          style={barButton('default', !importing)}
        >
          {importing ? 'Importing…' : 'Import'}
        </button>
        {choosingImport ? <ImportFileChoices onCodexFile={handleImport} onPcgenFile={handleImportPcgen} /> : null}
        <button type="button" onClick={handleRestore} disabled={restoring} style={barButton('default', !restoring)}>
          {restoring ? 'Restoring…' : 'Restore starter characters'}
        </button>
        <div style={{ flex: 1 }} />
        <button type="button" onClick={props.onCancel} style={barButton('default', true)}>
          Cancel
        </button>
      </div>
    </section>
  );
}
