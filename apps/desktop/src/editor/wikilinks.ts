// [[wikilink]] completion and link opening (decisions.md §18, §15.4), read from plain text for mdxWikilinks.tsx.
// The page list and the resolution of a target to a file belong to the caller: this module only reads the text.
import { $isTextNode, type TextNode } from 'lexical';

export type OpenLink = (target: string) => void;

const OPEN_QUERY = /\[\[([^[\]|#\n]*)$/;

/** The query typed after an open `[[` that ends `textBefore`, else null. Editor-independent. */
export function wikilinkQuery(textBefore: string): string | null {
  return OPEN_QUERY.exec(textBefore)?.[1] ?? null;
}

/** The `[[link]]` covering `offset` in `text`: where it starts and its page (alias and heading dropped). */
function linkAt(text: string, offset: number): { from: number; page: string | null } | null {
  for (const match of text.matchAll(/\[\[([^[\]\n]+?)\]\]/g)) {
    const from = match.index ?? 0;
    if (offset < from || offset > from + match[0].length) continue;
    const page = match[1].split('|')[0].split('#')[0].trim();
    return { from, page: page === '' ? null : page };
  }
  return null;
}

/** The page the `[[link]]` covering `offset` in `text` names; null off a link. Editor-independent. */
export function wikilinkAt(text: string, offset: number): string | null {
  return linkAt(text, offset)?.page ?? null;
}

/** In MDXEditor: `node` holds exactly the typed `[[query`; it becomes `[[name]]`, an existing `]]` right after
 *  it is not doubled, and the cursor lands after the link. Call inside a Lexical update. */
export function $completeWikilink(node: TextNode, name: string): void {
  const next = node.getNextSibling();
  if ($isTextNode(next) && next.getTextContent().startsWith(']]')) {
    if (next.getTextContentSize() === 2) next.remove();
    else next.spliceText(0, 2, '');
  }
  node.setTextContent(`[[${name}]]`);
  node.selectEnd();
}
