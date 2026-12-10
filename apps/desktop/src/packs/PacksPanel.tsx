import { useEffect, useState, type CSSProperties } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { SettingRow, selectStyle } from '../settings/AppearancePanel';
import { addGithubPack, errorLines, licenceText, listPacks, removePack, uploadPack, type StoredPack } from './packStore';

/**
 * The pack screen (technical-design §7.5), drawn by Settings on its Packs tab: every stored pack
 * with its name, version, maker, licence, source, last pull and status, and every checker error
 * of a pack that fails; add from a file, add from GitHub, remove. The key field starts empty and is
 * emptied after each add: a stored key is never shown back.
 */
export function PacksPanel(props: { initialPacks?: StoredPack[] }) {
  const [packs, setPacks] = useState<StoredPack[] | null>(props.initialPacks ?? null);
  const [problems, setProblems] = useState<string[]>([]);
  const [message, setMessage] = useState('');
  const [busy, setBusy] = useState(false);
  const [repo, setRepo] = useState('');
  const [key, setKey] = useState('');

  const refresh = () =>
    listPacks()
      .then(setPacks)
      .catch((cause) => setProblems(errorLines(cause)));

  useEffect(() => {
    if (props.initialPacks === undefined) {
      void refresh();
    }
  }, []);

  const run = async (action: () => Promise<string>) => {
    setBusy(true);
    setProblems([]);
    setMessage('');
    try {
      setMessage(await action());
    } catch (cause) {
      setProblems(errorLines(cause));
    } finally {
      setBusy(false);
      await refresh();
    }
  };

  const addFromFile = () =>
    run(async () => {
      const path = await open({ title: 'Open a pack file', multiple: false, directory: false, filters: [{ name: 'Codex pack', extensions: ['codexpack'] }] });
      if (typeof path !== 'string') return '';
      const pack = await uploadPack(path);
      return `Added ${pack.name ?? pack.packId} ${pack.version ?? ''}`.trim();
    });

  const addFromGithub = () => {
    const typedKey = key;
    setKey('');
    return run(async () => {
      const pulled = await addGithubPack(repo.trim(), typedKey);
      const label = `${pulled.pack.name ?? pulled.pack.packId} ${pulled.pack.version ?? ''}`.trim();
      return pulled.outcome === 'stored' ? `Added ${label}` : `${label} is already the latest release`;
    });
  };

  return (
    <div>
      <SettingRow
        name="Add from a file"
        description="Pick a .codexpack file. It is checked; a pack that fails is not added and shows every error."
        control={
          <button type="button" disabled={busy} onClick={() => void addFromFile()} style={selectStyle}>
            Add from a file
          </button>
        }
      />
      <SettingRow
        name="Add from GitHub"
        description="The owner/repo whose latest release carries the pack. For a private repo, paste a key; it is kept in the system's key store."
        control={
          <form
            onSubmit={(event) => {
              event.preventDefault();
              void addFromGithub();
            }}
            style={{ display: 'flex', flexDirection: 'column', gap: '0.4rem' }}
          >
            <label style={fieldStyle}>
              Repo (owner/repo)
              <input aria-label="Repo" value={repo} onChange={(event) => setRepo(event.target.value)} style={selectStyle} />
            </label>
            <label style={fieldStyle}>
              Key (a private repo only)
              <input aria-label="Key" type="password" autoComplete="off" value={key} onChange={(event) => setKey(event.target.value)} style={selectStyle} />
            </label>
            <button type="submit" disabled={busy || !repo.trim()} style={selectStyle}>
              Add from GitHub
            </button>
          </form>
        }
      />
      {message ? <p role="status">{message}</p> : null}
      {problems.length > 0 ? (
        <ul role="alert" style={{ color: 'var(--color-danger, #c0392b)' }}>
          {problems.map((line, index) => (
            <li key={index}>{line}</li>
          ))}
        </ul>
      ) : null}
      {packs === null ? <p>Reading the pack store…</p> : packs.length === 0 ? <p>No packs yet.</p> : null}
      {(packs ?? []).map((pack) => (
        <PackRow key={pack.packId} pack={pack} busy={busy} onRemove={() => run(async () => (await removePack(pack, packs ?? []), `Removed ${pack.name ?? pack.packId}`))} />
      ))}
    </div>
  );
}

const fieldStyle: CSSProperties = { display: 'flex', flexDirection: 'column', fontSize: '0.85rem', gap: '0.2rem' };
const rowStyle: CSSProperties = { borderBottom: '1px solid var(--color-border)', padding: '1rem 0' };
const lineStyle: CSSProperties = { margin: '0.2rem 0' };

function PackRow(props: { pack: StoredPack; busy: boolean; onRemove: () => void }) {
  const { pack } = props;
  const source = pack.source;
  return (
    <section aria-label={pack.name ?? pack.packId} style={rowStyle}>
      <h3 style={{ margin: 0 }}>
        {pack.name ?? pack.packId} {pack.version ?? ''}
      </h3>
      <p style={lineStyle}>Maker: {pack.maker ?? 'not named'}</p>
      <p style={lineStyle}>Licence: {licenceText(pack.license)}</p>
      <p style={lineStyle}>{source?.kind === 'github' ? `From GitHub ${source.repo ?? ''}` : source ? 'From a file' : 'Source not recorded'}</p>
      {source ? <p style={lineStyle}>Last pulled: {new Date(source.pulledAt * 1000).toLocaleString()}</p> : null}
      <p style={lineStyle}>{pack.offered ? 'Ready' : `Not offered: ${pack.errors.length} ${pack.errors.length === 1 ? 'error' : 'errors'}`}</p>
      {pack.errors.length > 0 ? (
        <ul style={{ color: 'var(--color-danger, #c0392b)' }}>
          {pack.errors.map((line, index) => (
            <li key={index}>{line}</li>
          ))}
        </ul>
      ) : null}
      {source?.lastError ? <p style={lineStyle}>Last check failed: {source.lastError}</p> : null}
      <button type="button" disabled={props.busy} onClick={props.onRemove} style={selectStyle}>
        Remove
      </button>
    </section>
  );
}
