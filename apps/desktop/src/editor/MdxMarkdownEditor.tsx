// The campaign-folder Markdown editor on MDXEditor (decisions.md §8): the same props as MarkdownEditor,
// the same byte round trip (roundTrip.ts). A file is written only after an edit, so opening one never
// rewrites it; the shapes an edit normalises are pinned in mdxRoundTrip.test.ts.
import { useEffect, useRef, useState } from 'react';
import { MDXEditor } from '@mdxeditor/editor';
import '@mdxeditor/editor/style.css';
import { decode, encode, type DecodedFile } from './roundTrip';
import { MAX_EDITABLE_BYTES, type MarkdownEditorProps } from './MarkdownEditor';
import { markdownPlugins, MDX_TO_MARKDOWN_OPTIONS } from './mdxPlugins';

type Status =
  | { kind: 'loading' }
  | { kind: 'ready'; file: DecodedFile; readOnlyReason?: string }
  | { kind: 'error'; message: string };

export function MdxMarkdownEditor(props: MarkdownEditorProps) {
  const { campaignDir, path } = props;
  // IO callbacks are read through a ref so a parent's inline closures never re-open the file mid-edit.
  const io = useRef(props);
  io.current = props;
  const [status, setStatus] = useState<Status>({ kind: 'loading' });
  const [saveError, setSaveError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);
  // The open file and the user's unsaved text; null text = nothing to write.
  const loaded = useRef<DecodedFile | null>(null);
  const pending = useRef<string | null>(null);

  const save = async () => {
    const file = loaded.current;
    const text = pending.current;
    if (!file || text === null) return;
    pending.current = null;
    const out = encode(text, file);
    try {
      await io.current.writeFile(campaignDir, path, out);
      loaded.current = { ...file, sourceText: text, original: out };
      setSaveError(null);
      setSaved(true);
    } catch (err: unknown) {
      if (pending.current === null) pending.current = text;
      setSaveError(`Could not save ${path}: ${String(err)}`);
    }
  };

  useEffect(() => {
    let cancelled = false;
    setStatus({ kind: 'loading' });
    setSaved(false);
    setSaveError(null);
    io.current
      .readFile(campaignDir, path)
      .then(({ bytes }) => {
        if (cancelled) return;
        let file: DecodedFile;
        try {
          file = decode(bytes);
        } catch {
          setStatus({ kind: 'error', message: 'This file is not UTF-8 text. Edit it in another editor.' });
          return;
        }
        loaded.current = file;
        pending.current = null;
        const readOnlyReason =
          bytes.length > MAX_EDITABLE_BYTES ? 'This file is larger than 2 MB. Edit it in another editor.' : undefined;
        setStatus({ kind: 'ready', file, readOnlyReason });
      })
      .catch((err: unknown) => {
        if (!cancelled) setStatus({ kind: 'error', message: `Could not open ${path}: ${String(err)}` });
      });
    return () => {
      cancelled = true;
      // An edit not yet written is saved before the file closes.
      void save();
    };
    // `save` reads refs only; re-running on its identity would re-open the file.
  }, [campaignDir, path]);

  return (
    <div className="markdown-editor">
      <div className="markdown-editor__bar">
        {status.kind === 'loading' && <span>Loading {path}…</span>}
        {status.kind === 'error' && <span role="alert">{status.message}</span>}
        {status.kind === 'ready' && status.readOnlyReason && <span role="status">{status.readOnlyReason}</span>}
        {saved && saveError === null && <span role="status">Saved</span>}
        {saveError !== null && <span role="alert">{saveError}</span>}
      </div>
      {status.kind === 'ready' && (
        <MDXEditor
          key={`${campaignDir}\u0000${path}`}
          className="markdown-editor__source"
          markdown={status.file.text}
          readOnly={status.readOnlyReason !== undefined}
          toMarkdownOptions={MDX_TO_MARKDOWN_OPTIONS}
          plugins={markdownPlugins((src) => io.current.resolveImage(src))}
          onChange={(markdown, initialMarkdownNormalize) => {
            // MDXEditor's own normalisation on open is not an edit.
            if (initialMarkdownNormalize) return;
            pending.current = markdown;
            setSaved(false);
          }}
          onBlur={() => void save()}
        />
      )}
    </div>
  );
}
