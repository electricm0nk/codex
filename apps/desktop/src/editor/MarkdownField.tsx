// A free-text box edited in MDXEditor (decisions.md §8): the field still holds the Markdown string it held as a
// plain text box; the same plugin list and write options as the campaign editor (mdxPlugins.ts).
import { useEffect, useRef } from 'react';
import { BlockTypeSelect, BoldItalicUnderlineToggles, ListsToggle, MDXEditor, toolbarPlugin, type MDXEditorMethods, type MDXEditorProps } from '@mdxeditor/editor';
import { markdownPlugins, MDX_TO_MARKDOWN_OPTIONS } from './mdxPlugins';

type Translation = NonNullable<MDXEditorProps['translation']>;

/** MDXEditor's strings, except that the editable area is named `label` (its default is "editable markdown"). */
export function labelledTranslation(label: string): Translation {
  return (key, defaultValue, interpolations = {}) =>
    key === 'contentArea.editableMarkdown'
      ? label
      : Object.entries(interpolations).reduce((text, [name, value]) => text.split(`{{${name}}}`).join(String(value)), defaultValue);
}

const plugins = [
  ...markdownPlugins(),
  toolbarPlugin({
    toolbarContents: () => (
      <>
        <BoldItalicUnderlineToggles options={['Bold', 'Italic']} />
        <BlockTypeSelect />
        <ListsToggle options={['bullet', 'number']} />
      </>
    ),
  }),
];

export function MarkdownField(props: { label: string; value: string; onChange: (markdown: string) => void; onBlur?: () => void; placeholder?: string }) {
  const editor = useRef<MDXEditorMethods>(null);
  // The Markdown this field last handed up; a different `value` came from outside (another record, a reset).
  const last = useRef(props.value);
  useEffect(() => {
    if (props.value !== last.current) {
      last.current = props.value;
      editor.current?.setMarkdown(props.value);
    }
  }, [props.value]);

  return (
    <MDXEditor
      ref={editor}
      className="markdown-field"
      contentEditableClassName="markdown-field__text"
      markdown={props.value}
      placeholder={props.placeholder}
      translation={labelledTranslation(props.label)}
      toMarkdownOptions={MDX_TO_MARKDOWN_OPTIONS}
      plugins={plugins}
      onChange={(markdown, initialMarkdownNormalize) => {
        // MDXEditor's own normalisation on open is not an edit.
        if (initialMarkdownNormalize) return;
        last.current = markdown;
        props.onChange(markdown);
      }}
      onBlur={() => props.onBlur?.()}
    />
  );
}
