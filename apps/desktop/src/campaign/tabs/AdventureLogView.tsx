import { useEffect, useState } from 'react';
import { MDXEditor } from '@mdxeditor/editor';
import { markdownPlugins } from '../../editor/mdxPlugins';
import { wikilinkPlugin } from '../../editor/mdxWikilinks';
import { decode } from '../../editor/roundTrip';
import type { OpenLink } from '../../editor/wikilinks';

/**
 * The Adventure Log pane's read-only view (decisions.md D-18): the recap's Markdown rendered by the app's one
 * Markdown engine with editing off. Edit swaps in `MdxMarkdownEditor` (D-20); this view never writes.
 */
export function AdventureLogView(props: {
  campaignDir: string;
  path: string;
  readFile: (campaignDir: string, path: string) => Promise<{ bytes: Uint8Array }>;
  resolveImage: (path: string) => Promise<string>;
  pages: () => Promise<string[]>;
  onOpenLink: OpenLink;
}) {
  const { campaignDir, path, readFile } = props;
  const [state, setState] = useState<{ kind: 'loading' } | { kind: 'ready'; text: string } | { kind: 'error'; message: string }>({ kind: 'loading' });

  useEffect(() => {
    let live = true;
    setState({ kind: 'loading' });
    readFile(campaignDir, path)
      .then(({ bytes }) => live && setState({ kind: 'ready', text: decode(bytes).text }))
      .catch((cause: unknown) => live && setState({ kind: 'error', message: `Could not open ${path}: ${String(cause)}` }));
    return () => {
      live = false;
    };
  }, [campaignDir, path, readFile]);

  if (state.kind === 'loading') return <p style={{ color: 'var(--color-text-muted)', margin: 0 }}>Loading {path}…</p>;
  if (state.kind === 'error') return <p role="alert" style={{ color: 'var(--color-error)', margin: 0 }}>{state.message}</p>;
  return (
    <div className="markdown-editor" data-testid="adventure-log-view">
      <MDXEditor
        key={`${campaignDir}\u0000${path}`}
        className="markdown-editor__source"
        markdown={state.text}
        readOnly
        plugins={[...markdownPlugins(props.resolveImage), wikilinkPlugin({ pages: props.pages, onOpenLink: props.onOpenLink })]}
      />
    </div>
  );
}
