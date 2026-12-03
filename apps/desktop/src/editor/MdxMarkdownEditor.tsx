// The campaign-folder Markdown editor on MDXEditor (decisions.md §8): the same props as MarkdownEditor,
// the same byte round trip (roundTrip.ts), autosave with the disk-change check (autosave.ts), image drop into
// `Attachments/` (imageDrop.ts), `[[wikilinks]]` (mdxWikilinks.tsx) and the read-only limit. A file is written
// only after an edit, so opening one never rewrites it; the shapes an edit normalises are pinned in
// mdxRoundTrip.test.ts.
import { useEffect, useRef, useState } from 'react';
import {
  BlockTypeSelect,
  BoldItalicUnderlineToggles,
  CreateLink,
  InsertFrontmatter,
  InsertTable,
  linkDialogPlugin,
  ListsToggle,
  MDXEditor,
  toolbarPlugin,
  type MDXEditorMethods,
} from '@mdxeditor/editor';
import { decode, encode, readOnlyReason, type DecodedFile } from './roundTrip';
import type { MarkdownEditorProps } from './MarkdownEditor';
import { markdownPlugins, MDX_TO_MARKDOWN_OPTIONS } from './mdxPlugins';
import { createAutosave, type Autosave, type AutosaveState } from './autosave';
import { imageUploadHandler } from './imageDrop';
import { wikilinkPlugin } from './mdxWikilinks';

type Status =
  | { kind: 'loading' }
  | { kind: 'ready'; key: string; text: string; readOnlyReason?: string }
  | { kind: 'error'; message: string };

export function MdxMarkdownEditor(props: MarkdownEditorProps) {
  const { campaignDir, path } = props;
  // IO callbacks are read through a ref so a parent's inline closures never re-open the file mid-edit.
  const io = useRef(props);
  io.current = props;
  const editor = useRef<MDXEditorMethods>(null);
  const [status, setStatus] = useState<Status>({ kind: 'loading' });
  const [save, setSave] = useState<AutosaveState>({ kind: 'idle' });
  const saver = useRef<Autosave | null>(null);
  // The open file's edit handler; null once it closes, so a late event never reaches the next file.
  const onEdit = useRef<((markdown: string) => void) | null>(null);

  useEffect(() => {
    let cancelled = false;
    setStatus({ kind: 'loading' });

    io.current
      .readFile(campaignDir, path)
      .then(({ bytes, modifiedMs }) => {
        if (cancelled) return;
        let decoded: DecodedFile;
        try {
          decoded = decode(bytes);
        } catch {
          setStatus({ kind: 'error', message: 'This file is not UTF-8 text. Edit it in another editor.' });
          return;
        }
        const reason = readOnlyReason(bytes.length);
        // Local to this open file, so a write finishing after the file closes still encodes it right.
        let loadedFile: DecodedFile = decoded;
        let text = decoded.text;
        if (reason === undefined) {
          const autosave = (saver.current = createAutosave(
            {
              getText: () => text,
              write: async (out) => {
                const bytesOut = encode(out, loadedFile);
                const written = await io.current.writeFile(campaignDir, path, bytesOut);
                loadedFile = { ...loadedFile, sourceText: out, original: bytesOut };
                return written.modifiedMs;
              },
              stat: async () => (await io.current.statFile(campaignDir, path)).modifiedMs,
              read: async () => {
                const file = await io.current.readFile(campaignDir, path);
                const next = decode(file.bytes);
                loadedFile = next;
                return { text: next.text, modifiedMs: file.modifiedMs };
              },
              replaceDoc: (next) => {
                text = next;
                // setMarkdown raises no onChange, so a reload is not an edit.
                editor.current?.setMarkdown(next);
              },
              onState: (state) => {
                if (!cancelled) setSave(state);
              },
            },
            modifiedMs,
          ));
          onEdit.current = (markdown) => {
            text = markdown;
            autosave.changed();
          };
        }
        setStatus({ kind: 'ready', key: `${campaignDir}\u0000${path}`, text: decoded.text, readOnlyReason: reason });
      })
      .catch((err: unknown) => {
        if (!cancelled) setStatus({ kind: 'error', message: `Could not open ${path}: ${String(err)}` });
      });

    return () => {
      // An edit inside the last second is written before the file closes (unless the banner is up).
      void saver.current?.flush();
      saver.current?.dispose();
      saver.current = null;
      onEdit.current = null;
      cancelled = true;
      setSave({ kind: 'idle' });
    };
  }, [campaignDir, path]);

  const flush = () => void saver.current?.flush();
  const editable = status.kind === 'ready' && status.readOnlyReason === undefined;
  const upload = imageUploadHandler((name, bytes) => io.current.saveAttachment(campaignDir, name, bytes));

  return (
    <div
      className="markdown-editor"
      onKeyDown={(event) => {
        if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
          event.preventDefault();
          flush();
        }
      }}
    >
      <div className="markdown-editor__bar">
        {status.kind === 'loading' && <span>Loading {path}…</span>}
        {status.kind === 'error' && <span role="alert">{status.message}</span>}
        {status.kind === 'ready' && status.readOnlyReason && <span role="status">{status.readOnlyReason}</span>}
        {save.kind === 'saved' && <span role="status">Saved</span>}
        {save.kind === 'error' && <span role="alert">{save.message}</span>}
      </div>
      {save.kind === 'conflict' && (
        <div className="markdown-editor__banner" role="alert">
          Changed on disk. Your edits are not saved while this shows.
          <button type="button" onClick={() => void saver.current?.reload()}>
            Reload
          </button>
          <button type="button" onClick={() => void saver.current?.keepMine()}>
            Keep mine
          </button>
        </div>
      )}
      {status.kind === 'ready' && (
        <MDXEditor
          key={status.key}
          ref={editor}
          className="markdown-editor__source"
          markdown={status.text}
          readOnly={!editable}
          toMarkdownOptions={MDX_TO_MARKDOWN_OPTIONS}
          plugins={[
            ...markdownPlugins(
              (src) => io.current.resolveImage(src),
              editable
                ? (file) =>
                    upload(file).catch((err: unknown) => {
                      setSave({ kind: 'error', message: `Could not add the image: ${err instanceof Error ? err.message : String(err)}` });
                      throw err;
                    })
                : undefined,
            ),
            wikilinkPlugin({ pages: () => io.current.pages(), onOpenLink: (target) => io.current.onOpenLink(target) }),
            linkDialogPlugin(),
            // The formatting the CodeMirror toolbar had (bold, italic, heading, list, link, table), and the
            // front matter, which the rich view does not show as text.
            toolbarPlugin({
              toolbarContents: () => (
                <>
                  <BoldItalicUnderlineToggles options={['Bold', 'Italic']} />
                  <BlockTypeSelect />
                  <ListsToggle options={['bullet', 'number']} />
                  <CreateLink />
                  <InsertTable />
                  <InsertFrontmatter />
                </>
              ),
            }),
          ]}
          onChange={(markdown, initialMarkdownNormalize) => {
            // MDXEditor's own normalisation on open is not an edit.
            if (!initialMarkdownNormalize) onEdit.current?.(markdown);
          }}
          onBlur={flush}
        />
      )}
    </div>
  );
}
