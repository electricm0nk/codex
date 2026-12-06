//! The free-text boxes' Markdown (the Biography, the Notes, a campaign's description: the editor
//! stores Markdown) as the sheet prints it: headings, paragraphs and list items, each a run of
//! spans in bold, italic or a link. The looks print each span's text with `text()`; user text is
//! never Typst markup or code. What is not one of these prints as the plain text it is.
//!
//! A line is a paragraph (as the sheet printed before: one paragraph per line); a blank line only
//! separates. `#`–`######` and a space is a heading; `-`, `*` or `+` and a space a list item; a
//! number, `.` or `)` and a space a numbered item, its number kept; two spaces of indent nest an
//! item one level. In a line: `**`/`__` bold, `*`/`_` italic, `[text](url)` a link, `\` escapes
//! the punctuation after it.

use serde::Serialize;

/// One printed line of the text.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MarkdownLine {
    /// `heading`, `paragraph` or `item`.
    pub kind: &'static str,
    /// A heading's level (1–6); an item's depth (0 at the margin); 0 for a paragraph.
    pub level: u8,
    /// An item's marker as it prints: `•`, or its number and `.`. Empty for a paragraph or heading.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub marker: String,
    pub spans: Vec<MarkdownSpan>,
}

/// A run of text in one style.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MarkdownSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

/// `text` as the printed lines it holds; blank lines print nothing.
pub fn markdown_lines(text: &str) -> Vec<MarkdownLine> {
    text.lines().filter(|line| !line.trim().is_empty()).map(markdown_line).collect()
}

fn markdown_line(line: &str) -> MarkdownLine {
    let body = line.trim_start();
    let indent = line.len() - body.len();
    let hashes = body.bytes().take_while(|byte| *byte == b'#').count();
    if (1..=6).contains(&hashes) && body[hashes..].starts_with(' ') {
        return MarkdownLine { kind: "heading", level: hashes as u8, marker: String::new(), spans: spans(body[hashes..].trim()) };
    }
    let item = |marker: String, rest: &str| MarkdownLine { kind: "item", level: (indent / 2).min(6) as u8, marker, spans: spans(rest) };
    if let Some(rest) = ["- ", "* ", "+ "].iter().find_map(|bullet| body.strip_prefix(bullet)) {
        return item("•".to_owned(), rest);
    }
    let digits = body.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=9).contains(&digits) && (body[digits..].starts_with(". ") || body[digits..].starts_with(") ")) {
        return item(format!("{}.", &body[..digits]), &body[digits + 2..]);
    }
    MarkdownLine { kind: "paragraph", level: 0, marker: String::new(), spans: spans(body.trim_end()) }
}

#[derive(Clone, Copy, Default)]
struct Style<'a> {
    bold: bool,
    italic: bool,
    link: Option<&'a str>,
}

fn spans(text: &str) -> Vec<MarkdownSpan> {
    let mut out = Vec::new();
    inline(text, Style::default(), &mut out);
    out
}

fn push(out: &mut Vec<MarkdownSpan>, text: &str, style: Style) {
    if text.is_empty() {
        return;
    }
    let link = style.link.map(str::to_owned);
    match out.last_mut() {
        Some(last) if last.bold == style.bold && last.italic == style.italic && last.link == link => last.text.push_str(text),
        _ => out.push(MarkdownSpan { text: text.to_owned(), bold: style.bold, italic: style.italic, link }),
    }
}

/// Appends `text`'s spans in `style` to `out`. A mark with no closing partner prints as itself.
fn inline<'a>(text: &'a str, style: Style<'a>, out: &mut Vec<MarkdownSpan>) {
    let mut plain = String::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let ch = rest.chars().next().expect("at is on a char boundary");
        if ch == '\\' {
            if let Some(next) = rest[1..].chars().next().filter(char::is_ascii_punctuation) {
                plain.push(next);
                at += 2;
                continue;
            }
        }
        if let Some((inner, used, styled)) = emphasis(text, at, style).or_else(|| link(rest, style)) {
            push(out, &plain, style);
            plain.clear();
            inline(inner, styled, out);
            at += used;
            continue;
        }
        plain.push(ch);
        at += ch.len_utf8();
    }
    push(out, &plain, style);
}

/// `**x**`, `__x__`, `*x*` or `_x_` opening at `at`: the inner text, the bytes it spans, its style.
fn emphasis<'a>(text: &'a str, at: usize, style: Style<'a>) -> Option<(&'a str, usize, Style<'a>)> {
    let rest = &text[at..];
    let mark = ["**", "__", "*", "_"].into_iter().find(|mark| rest.starts_with(mark))?;
    let underscore = mark.starts_with('_');
    // An underscore inside a word (`snake_case`) is a letter, not a mark.
    if underscore && text[..at].chars().next_back().is_some_and(char::is_alphanumeric) {
        return None;
    }
    let body = &rest[mark.len()..];
    if body.starts_with(char::is_whitespace) || body.is_empty() {
        return None;
    }
    let close = closing(body, mark)?;
    if underscore && body[close + mark.len()..].starts_with(char::is_alphanumeric) {
        return None;
    }
    let styled = if mark.len() == 2 { Style { bold: true, ..style } } else { Style { italic: true, ..style } };
    Some((&body[..close], mark.len() * 2 + close, styled))
}

/// Where `mark` closes in `body`: not escaped, not after a space, and for a single mark not part
/// of a double one.
fn closing(body: &str, mark: &str) -> Option<usize> {
    let bytes = body.as_bytes();
    let first = mark.as_bytes()[0];
    let mut at = 1;
    while at < bytes.len() {
        if bytes[at] == b'\\' {
            at += 2;
            continue;
        }
        if bytes[at..].starts_with(mark.as_bytes()) && !bytes[at - 1].is_ascii_whitespace() {
            let doubled = mark.len() == 1 && (bytes.get(at + 1) == Some(&first) || bytes[at - 1] == first);
            if !doubled {
                return Some(at);
            }
            if mark.len() == 1 {
                // Step over the whole run of marks.
                while bytes.get(at) == Some(&first) {
                    at += 1;
                }
                continue;
            }
        }
        at += 1;
    }
    None
}

/// `[text](url)` at the start of `rest`: the text, the bytes it spans, its style.
fn link<'a>(rest: &'a str, style: Style<'a>) -> Option<(&'a str, usize, Style<'a>)> {
    let label_end = rest.strip_prefix('[')?.find(']')? + 1;
    if !rest[label_end..].starts_with("](") {
        return None;
    }
    let url_end = rest[label_end + 2..].find(')')? + label_end + 2;
    let url = rest[label_end + 2..url_end].trim();
    if label_end == 1 || url.is_empty() || url.contains(char::is_whitespace) {
        return None;
    }
    Some((&rest[1..label_end], url_end + 1, Style { link: Some(url), ..style }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(text: &str, bold: bool, italic: bool) -> MarkdownSpan {
        MarkdownSpan { text: text.to_owned(), bold, italic, link: None }
    }

    #[test]
    fn markdown_lines_reads_headings_items_and_paragraphs() {
        let lines = markdown_lines("## Import Errors\n\n- Wand: gone\n  * nested\n3. third\n#import \"x\"\n#nospace");
        let shape: Vec<(&str, u8, &str)> = lines.iter().map(|line| (line.kind, line.level, line.marker.as_str())).collect();
        assert_eq!(shape, [("heading", 2, ""), ("item", 0, "•"), ("item", 1, "•"), ("item", 0, "3."), ("paragraph", 0, ""), ("paragraph", 0, "")]);
        assert_eq!(lines[0].spans, [span("Import Errors", false, false)]);
        assert_eq!(lines[4].spans, [span("#import \"x\"", false, false)], "Typst syntax is text");
    }

    #[test]
    fn markdown_spans_read_bold_italic_links_and_escapes() {
        assert_eq!(spans("a **b** _c_ d"), [span("a ", false, false), span("b", true, false), span(" ", false, false), span("c", false, true), span(" d", false, false)]);
        assert_eq!(spans("*a **b** c*"), [span("a ", false, true), span("b", true, true), span(" c", false, true)]);
        assert_eq!(spans("snake_case_name and 2 * 3 * 4"), [span("snake_case_name and 2 * 3 * 4", false, false)], "no mark in a word or before a space");
        assert_eq!(spans("\\*not\\* **open"), [span("*not* **open", false, false)], "escaped and unclosed marks print");
        let linked = spans("see [the map](https://example.org/m) now");
        assert_eq!(linked[1], MarkdownSpan { text: "the map".to_owned(), bold: false, italic: false, link: Some("https://example.org/m".to_owned()) });
        assert_eq!(spans("[x] (y) [](z)"), [span("[x] (y) [](z)", false, false)], "not a link");
        assert_eq!(spans("é **ü**"), [span("é ", false, false), span("ü", true, false)], "multi-byte text");
    }
}
