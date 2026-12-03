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

type TextHandler = NonNullable<NonNullable<ToMarkdownOptions['handlers']>['text']>;

/** Writes a text node as mdast-util-to-markdown does, except that each `[[wikilink]]` is written as typed:
 *  the default escapes its `[` to `\\[`, which breaks the link. The text around a link keeps its escapes. */
export const wikilinkText: TextHandler = (node, parent, state, info) => {
  const value = node.value;
  const siblings = parent ? parent.children : [];
  const index = state.indexStack[state.indexStack.length - 1];
  const beforeNode = siblings[index - 1];
  const afterNode = siblings[index + 1];
  let out = '';
  let last = 0;
  // Each stretch between links is escaped with its real neighbouring characters, as one text node would be.
  const plain = (end: number) => {
    const atStart = last === 0;
    const atEnd = end === value.length;
    out += state.safe(value.slice(last, end), {
      ...info,
      before: atStart ? info.before : value[last - 1],
      after: atEnd ? info.after : value[end],
      beforeNode: atStart ? beforeNode : undefined,
      afterNode: atEnd ? afterNode : undefined,
    });
  };
  for (const match of value.matchAll(/\[\[[^[\]\n]+?\]\]/g)) {
    const from = match.index ?? 0;
    if (from > last) plain(from);
    out += match[0];
    last = from + match[0].length;
  }
  if (last < value.length || value.length === 0) plain(value.length);
  return out;
};

/** mdast-util-to-markdown settings that match how the app's own files are written. */
export const MDX_TO_MARKDOWN_OPTIONS: ToMarkdownOptions = {
  bullet: '-',
  emphasis: '*',
  strong: '*',
  rule: '-',
  listItemIndent: 'one',
  // The app writes a file's front matter with no blank line before the body.
  join: [(left) => (left.type === 'yaml' ? 0 : undefined)],
  handlers: { text: wikilinkText },
};

/** `resolveImage` turns a Markdown image path into a URL the webview can show; `uploadImage` saves a dropped or
 *  pasted image and resolves to the path its link uses. */
export function markdownPlugins(
  resolveImage?: (src: string) => Promise<string>,
  uploadImage?: (file: File) => Promise<string>,
): RealmPlugin[] {
  return [
    frontmatterPlugin(),
    headingsPlugin(),
    listsPlugin(),
    quotePlugin(),
    thematicBreakPlugin(),
    linkPlugin(),
    imagePlugin({
      ...(resolveImage ? { imagePreviewHandler: resolveImage } : {}),
      ...(uploadImage ? { imageUploadHandler: uploadImage } : {}),
    }),
    // Unaligned: an edited cell rewrites its own row, not every row of the table.
    tablePlugin({ tablePipeAlign: false }),
    codeBlockPlugin({ defaultCodeBlockLanguage: '' }),
    codeMirrorPlugin({ codeBlockLanguages: { '': 'Plain text', text: 'Text' } }),
    markdownShortcutPlugin(),
  ];
}
