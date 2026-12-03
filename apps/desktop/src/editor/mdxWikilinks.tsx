// [[wikilink]] completion and opening inside MDXEditor (decisions.md §18, §15.4): the rules of wikilinks.ts,
// read from Lexical's text nodes. The page list and the resolution of a target to a file belong to the caller.
import { useEffect, useMemo, useState } from 'react';
import { addComposerChild$, realmPlugin, type RealmPlugin } from '@mdxeditor/editor';
import { useLexicalComposerContext } from '@lexical/react/LexicalComposerContext';
import { LexicalTypeaheadMenuPlugin, MenuOption, type MenuTextMatch } from '@lexical/react/LexicalTypeaheadMenuPlugin';
import { $getSelection, $isRangeSelection, $isTextNode, CLICK_COMMAND, COMMAND_PRIORITY_HIGH, KEY_ENTER_COMMAND } from 'lexical';
import { $completeWikilink, wikilinkAt, wikilinkQuery, type OpenLink } from './wikilinks';
import './mdxWikilinks.css';

interface WikilinkParams {
  /** Every wiki page title and filename stem, for `[[` completion. */
  pages: () => Promise<string[]>;
  onOpenLink: OpenLink;
}

/** The caret's text node, unless the caret is a range or sits in inline code. Call inside a Lexical read. */
function $caretText() {
  const selection = $getSelection();
  if (!$isRangeSelection(selection) || !selection.isCollapsed()) return null;
  const node = selection.anchor.getNode();
  return $isTextNode(node) && !node.hasFormat('code') ? { node, offset: selection.anchor.offset } : null;
}

function WikilinkTools({ pages, onOpenLink }: WikilinkParams) {
  const [editor] = useLexicalComposerContext();
  const [query, setQuery] = useState<string | null>(null);
  const [names, setNames] = useState<string[]>([]);
  const typing = query !== null;

  // The page list is read again each time a `[[` opens.
  useEffect(() => {
    if (!typing) return;
    let live = true;
    pages()
      .then((list) => live && setNames([...new Set(list)]))
      .catch(() => live && setNames([]));
    return () => {
      live = false;
    };
  }, [typing, pages]);

  const options = useMemo(() => {
    const typed = (query ?? '').toLowerCase();
    return names
      .filter((name) => name.toLowerCase().includes(typed))
      .map((name) => {
        const option = new MenuOption(name);
        option.title = name;
        return option;
      });
  }, [names, query]);

  // Ctrl/Cmd-click and Ctrl/Cmd-Enter open the link under the caret; a plain click places the caret to edit it.
  useEffect(() => {
    const openAtCaret = (event: MouseEvent | KeyboardEvent | null) => {
      if (!event || !(event.ctrlKey || event.metaKey)) return false;
      const caret = $caretText();
      const target = caret && wikilinkAt(caret.node.getTextContent(), caret.offset);
      if (!target) return false;
      event.preventDefault();
      // Outside the Lexical update this runs in, so the caller may change the screen.
      queueMicrotask(() => onOpenLink(target));
      return true;
    };
    const offClick = editor.registerCommand(CLICK_COMMAND, openAtCaret, COMMAND_PRIORITY_HIGH);
    const offEnter = editor.registerCommand(KEY_ENTER_COMMAND, openAtCaret, COMMAND_PRIORITY_HIGH);
    return () => {
      offClick();
      offEnter();
    };
  }, [editor, onOpenLink]);

  return (
    <LexicalTypeaheadMenuPlugin<MenuOption>
      triggerFn={(text): MenuTextMatch | null => {
        const typed = $caretText() ? wikilinkQuery(text) : null;
        if (typed === null) return null;
        return { leadOffset: text.length - typed.length - 2, matchingString: typed, replaceableString: `[[${typed}` };
      }}
      onQueryChange={setQuery}
      options={options}
      onSelectOption={(option, node, closeMenu) => {
        if (node) $completeWikilink(node, option.key);
        closeMenu();
      }}
      anchorClassName="wikilink-menu"
    />
  );
}

/** `[[` completion over `pages()` and link opening through `onOpenLink`, as an MDXEditor plugin. */
export function wikilinkPlugin(params: WikilinkParams): RealmPlugin {
  return realmPlugin<WikilinkParams>({
    init(realm, p) {
      if (p) realm.pub(addComposerChild$, () => <WikilinkTools pages={p.pages} onOpenLink={p.onOpenLink} />);
    },
  })(params);
}
