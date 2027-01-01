import { useEffect, useState } from 'react';
import { MdxMarkdownEditor } from '../../editor/MdxMarkdownEditor';
import { campaignImageUrl, readCampaignFile, statCampaignFile, writeCampaignFile } from '../../boundary/campaignFolder/campaignFiles';
import { saveAttachment } from '../../boundary/campaignFolder/attachments';
import { deleteAdventureLogEntry, listAdventureLog, newAdventureLogEntry, type AdventureLogEntry } from '../../boundary/campaignFolder/adventureLog';
import type { CampaignTreeEntry } from '../../boundary/campaignFolder/types';
import {
  adventureLogColumns,
  deleteShownEntry,
  editButtonLabel,
  localIsoDate,
  nextSessionTitle,
  sessionLabel,
  shownEntry,
  statusMark,
  type AdventureLogColumn,
} from '../adventureLogModel';
import { readYourName, rememberYourName } from '../campaignMembersModel';
import { markdownStems } from './partyResourcesModel';
import { resolveWikiLink } from '../../boundary/campaignFolder/wiki';
import { AdventureLogView } from './AdventureLogView';

/**
 * Adventure Log (SD-42 `decisions.md §15.2`): one file per session per author under
 * `Adventure Log/`, listed newest session first. Two columns (decisions.md D-18 to D-21): left, the toolbar
 * (Add, Edit, Delete) and the list, with a narrow In-game date column only when the campaign's option is on;
 * right, the pane, read-only, showing the selected entry or the first row. Edit swaps in the editor (frontmatter
 * included) and reads Done. Delete asks first and removes the entry's file only. A narrow window wraps the pane
 * below the list.
 */

const message = (cause: unknown) => (cause instanceof Error ? cause.message : String(cause));
const button = { background: 'none', border: '1px solid var(--color-border)', borderRadius: 6, cursor: 'pointer', padding: '0.35rem 0.8rem' } as const;
const input = { border: '1px solid var(--color-border)', borderRadius: 6, padding: '0.3rem 0.5rem' } as const;
const cell = { borderBottom: '1px solid var(--color-border)', fontSize: '0.85rem', padding: '0.35rem 0.4rem', textAlign: 'left' } as const;
// D-19: the date column is narrow; every other column shares what is left.
const columnStyle = (column: AdventureLogColumn) => (column === 'In-game date' ? { ...cell, width: '6.5rem', overflowWrap: 'anywhere' as const } : cell);

export function AdventureLogTab(props: { campaignDir: string; tree: readonly CampaignTreeEntry[]; showDate: boolean; onTreeChanged: () => void }) {
  const { campaignDir, tree } = props;
  const [entries, setEntries] = useState<AdventureLogEntry[] | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [editing, setEditing] = useState(false);
  // A [[link]] followed from the pane opens that page in the pane until a row is clicked.
  const [linked, setLinked] = useState<string | null>(null);
  const [draft, setDraft] = useState<{ author: string; title: string } | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // Re-read on folder change, on every selection and when the editor closes, so frontmatter edits show.
  useEffect(() => {
    let live = true;
    listAdventureLog(campaignDir)
      .then((fresh) => live && setEntries(fresh))
      .catch((cause: unknown) => live && setNotice(message(cause)));
    return () => {
      live = false;
    };
  }, [campaignDir, tree, selected, editing]);

  const shown = shownEntry(entries ?? [], selected);
  const panePath = linked ?? shown?.path ?? null;
  const columns = adventureLogColumns(props.showDate);

  const pick = (path: string) => {
    setSelected(path);
    setLinked(null);
    setEditing(false);
  };

  const create = () => {
    if (!draft) return;
    setNotice(null);
    newAdventureLogEntry(campaignDir, draft.author, draft.title, localIsoDate(new Date()))
      .then((path) => {
        rememberYourName(draft.author);
        setDraft(null);
        pick(path);
        // Add keeps what "+" did: the new entry opens in the editor.
        setEditing(true);
        props.onTreeChanged();
      })
      .catch((cause: unknown) => setNotice(message(cause)));
  };

  const remove = () => {
    setNotice(null);
    deleteShownEntry(shown, (question) => window.confirm(question), (path) => deleteAdventureLogEntry(campaignDir, path))
      .then((deleted) => {
        if (!deleted) return;
        // D-21: the pane goes back to the latest recap that is left.
        setSelected(null);
        setLinked(null);
        setEditing(false);
        props.onTreeChanged();
      })
      .catch((cause: unknown) => setNotice(message(cause)));
  };

  const onOpenLink = (target: string) =>
    resolveWikiLink(campaignDir, target)
      .then((found) => {
        setNotice(found ? null : `No page named "${target}" in this campaign yet.`);
        if (found) setLinked(found);
      })
      .catch((cause: unknown) => setNotice(message(cause)));

  const cellText = (entry: AdventureLogEntry, column: AdventureLogColumn) => {
    if (column === 'Session') return sessionLabel(entry.session);
    if (column === 'In-game date') return entry.inGameDate ?? '';
    if (column === 'Author') return entry.author ?? '';
    const mark = statusMark(entry);
    return (
      <>
        {entry.title}
        {mark && <span style={{ color: 'var(--color-text-muted)', fontSize: '0.75rem', marginLeft: '0.5rem' }}>({mark})</span>}
      </>
    );
  };

  return (
    <div data-testid="adventure-log" style={{ alignItems: 'flex-start', display: 'flex', flexWrap: 'wrap', gap: '1rem' }}>
      <div style={{ flex: '1 1 20rem', minWidth: 0 }}>
        <div style={{ alignItems: 'center', display: 'flex', flexWrap: 'wrap', gap: '0.6rem', marginBottom: '0.6rem' }}>
          <button
            type="button"
            style={button}
            disabled={!entries || draft !== null}
            onClick={() => setDraft({ author: readYourName(), title: nextSessionTitle(entries ?? []) })}
          >
            Add
          </button>
          <button type="button" style={button} disabled={!panePath} onClick={() => setEditing(!editing)}>
            {editButtonLabel(editing)}
          </button>
          <button type="button" style={button} disabled={!shown || linked !== null} onClick={remove}>
            Delete
          </button>
          {draft && (
            <>
              <label style={{ fontSize: '0.85rem' }}>
                Your name <input style={input} value={draft.author} onChange={(e) => setDraft({ ...draft, author: e.target.value })} />
              </label>
              <label style={{ fontSize: '0.85rem' }}>
                Title <input style={input} value={draft.title} onChange={(e) => setDraft({ ...draft, title: e.target.value })} />
              </label>
              <button type="button" style={button} disabled={!draft.author.trim() || !draft.title.trim()} onClick={create}>
                Create
              </button>
              <button type="button" style={button} onClick={() => setDraft(null)}>
                Cancel
              </button>
            </>
          )}
        </div>
        {notice && <p role="alert" style={{ color: 'var(--color-error)', marginTop: 0 }}>{notice}</p>}
        {entries === null ? (
          <p style={{ color: 'var(--color-text-muted)', margin: 0 }}>Reading the Adventure Log…</p>
        ) : entries.length === 0 ? (
          <p style={{ color: 'var(--color-text-muted)', fontSize: '0.85rem', margin: 0 }}>No sessions logged yet. Add starts one.</p>
        ) : (
          <table data-testid="adventure-log-list" style={{ borderCollapse: 'collapse', width: '100%' }}>
            <thead>
              <tr>
                {columns.map((column) => (
                  <th key={column} style={columnStyle(column)}>
                    {column}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {entries.map((entry) => (
                <tr
                  key={entry.path}
                  onClick={() => pick(entry.path)}
                  style={{ background: entry.path === shown?.path && !linked ? 'var(--color-surface-raised, rgba(127,127,127,0.12))' : undefined, cursor: 'pointer' }}
                >
                  {columns.map((column) => (
                    <td key={column} style={column === 'Title' ? { ...cell, overflowWrap: 'anywhere' } : columnStyle(column)}>
                      {cellText(entry, column)}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
      <div data-testid="adventure-log-pane" style={{ flex: '2 1 24rem', minWidth: 0 }}>
        {panePath &&
          (editing ? (
            <MdxMarkdownEditor
              key={panePath}
              campaignDir={campaignDir}
              path={panePath}
              readFile={readCampaignFile}
              writeFile={writeCampaignFile}
              statFile={statCampaignFile}
              saveAttachment={saveAttachment}
              resolveImage={(image) => campaignImageUrl(campaignDir, image)}
              pages={async () => markdownStems(tree)}
              onOpenLink={onOpenLink}
            />
          ) : (
            <AdventureLogView
              key={panePath}
              campaignDir={campaignDir}
              path={panePath}
              readFile={readCampaignFile}
              resolveImage={(image) => campaignImageUrl(campaignDir, image)}
              pages={async () => markdownStems(tree)}
              onOpenLink={onOpenLink}
            />
          ))}
      </div>
    </div>
  );
}
