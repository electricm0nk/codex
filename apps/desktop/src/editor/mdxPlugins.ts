// The MDXEditor plugin list for campaign and character Markdown (decisions.md §8). One list, so the
// editor and its round-trip test (mdxRoundTrip.test.ts) parse and write the same shapes.
import {
  codeBlockPlugin,
  codeMirrorPlugin,
  frontmatterPlugin,
  headingsPlugin,
  imagePlugin,
  linkPlugin,
  listsPlugin,
  markdownShortcutPlugin,
  quotePlugin,
  tablePlugin,
  thematicBreakPlugin,
  type RealmPlugin,
  type ToMarkdownOptions,
} from '@mdxeditor/editor';

/** mdast-util-to-markdown settings that match how the app's own files are written. */
export const MDX_TO_MARKDOWN_OPTIONS: ToMarkdownOptions = {
  bullet: '-',
  emphasis: '*',
  strong: '*',
  rule: '-',
  listItemIndent: 'one',
  // The app writes a file's front matter with no blank line before the body.
  join: [(left) => (left.type === 'yaml' ? 0 : undefined)],
};

/** `resolveImage` turns a Markdown image path into a URL the webview can show. */
export function markdownPlugins(resolveImage?: (src: string) => Promise<string>): RealmPlugin[] {
  return [
    frontmatterPlugin(),
    headingsPlugin(),
    listsPlugin(),
    quotePlugin(),
    thematicBreakPlugin(),
    linkPlugin(),
    imagePlugin(resolveImage ? { imagePreviewHandler: resolveImage } : {}),
    // Unaligned: an edited cell rewrites its own row, not every row of the table.
    tablePlugin({ tablePipeAlign: false }),
    codeBlockPlugin({ defaultCodeBlockLanguage: '' }),
    codeMirrorPlugin({ codeBlockLanguages: { '': 'Plain text', text: 'Text' } }),
    markdownShortcutPlugin(),
  ];
}
