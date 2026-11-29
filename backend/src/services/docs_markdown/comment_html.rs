//! The document tree as the comment editor's HTML: the one writer every
//! imported reply body goes through, whatever its source format. A new body
//! format is then one reader into the tree (Markdown, an editor's HTML,
//! later BlockNote or ProseMirror JSON), not a new converter.
//!
//! The comment editor holds paragraphs, headings, lists, quotes, code,
//! rules, links, bold, italic and its ticket-link span, as
//! `services::comment_markdown` writes them. What it has no element for
//! degrades the same way there: a table becomes a paragraph per row with
//! its cells joined by " · ", an image its alt text linked to the image on
//! the web, an embedded document its title, a mention its name. The result
//! is sanitised to that element set regardless.

use std::fmt::Write as _;

use super::ir::{Block, Document, Inline, ListItem, Marks, Table};

/// Joins a table row's cells, as the composer does with a pasted table.
const CELL_SEPARATOR: &str = " · ";

/// `document` as comment HTML.
pub fn write(document: &Document) -> String {
    let mut out = String::new();
    for block in &document.blocks {
        block_html(&mut out, block);
    }
    crate::services::comment_markdown::sanitise(&out)
}

fn block_html(out: &mut String, block: &Block) {
    match block {
        Block::Paragraph(inlines) => {
            out.push_str("<p>");
            inlines_html(out, inlines);
            out.push_str("</p>");
        }
        Block::Heading { level, content } => {
            let level = (*level).clamp(1, 6);
            let _ = write!(out, "<h{level}>");
            inlines_html(out, content);
            let _ = write!(out, "</h{level}>");
        }
        Block::Blockquote(blocks) => {
            out.push_str("<blockquote>");
            for b in blocks {
                block_html(out, b);
            }
            out.push_str("</blockquote>");
        }
        Block::CodeBlock { text, .. } => {
            out.push_str("<pre><code>");
            escape_into(out, text);
            out.push_str("</code></pre>");
        }
        Block::HorizontalRule => out.push_str("<hr>"),
        Block::BulletList(items) => {
            out.push_str("<ul>");
            items_html(out, items);
            out.push_str("</ul>");
        }
        Block::OrderedList { order, items } => {
            if *order == 1 {
                out.push_str("<ol>");
            } else {
                let _ = write!(out, "<ol start=\"{order}\">");
            }
            items_html(out, items);
            out.push_str("</ol>");
        }
        Block::EmbeddedDocument { document_title, .. } => {
            out.push_str("<p>");
            escape_into(out, document_title);
            out.push_str("</p>");
        }
        Block::Table(table) => table_html(out, table),
    }
}

fn items_html(out: &mut String, items: &[ListItem]) {
    for item in items {
        out.push_str("<li>");
        for b in &item.blocks {
            block_html(out, b);
        }
        out.push_str("</li>");
    }
}

/// A paragraph per row, cells joined.
fn table_html(out: &mut String, table: &Table) {
    for row in &table.rows {
        out.push_str("<p>");
        for (i, cell) in row.iter().enumerate() {
            if i > 0 {
                out.push_str(CELL_SEPARATOR);
            }
            let mut first = true;
            for b in &cell.blocks {
                if !first {
                    out.push(' ');
                }
                first = false;
                cell_text(out, b);
            }
        }
        out.push_str("</p>");
    }
}

/// A cell block's inline content, flattened onto one line.
fn cell_text(out: &mut String, block: &Block) {
    match block {
        Block::Paragraph(inlines)
        | Block::Heading {
            content: inlines, ..
        } => inlines_html(out, inlines),
        Block::CodeBlock { text, .. } => {
            out.push_str("<code>");
            escape_into(out, text);
            out.push_str("</code>");
        }
        Block::BulletList(items) | Block::OrderedList { items, .. } => {
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                for b in &item.blocks {
                    cell_text(out, b);
                }
            }
        }
        Block::Blockquote(blocks) => {
            for b in blocks {
                cell_text(out, b);
            }
        }
        Block::EmbeddedDocument { document_title, .. } => escape_into(out, document_title),
        Block::HorizontalRule | Block::Table(_) => {}
    }
}

fn inlines_html(out: &mut String, inlines: &[Inline]) {
    for inline in inlines {
        match inline {
            Inline::Text(t) => marked(out, &t.marks, |out| escape_into(out, &t.text)),
            Inline::HardBreak => out.push_str("<br>"),
            Inline::Image(image) => {
                let alt = image
                    .alt
                    .as_deref()
                    .filter(|a| !a.trim().is_empty())
                    .unwrap_or("image");
                if web(&image.src) {
                    out.push_str("<a href=\"");
                    escape_into(out, &image.src);
                    out.push_str("\">");
                    escape_into(out, alt);
                    out.push_str("</a>");
                } else {
                    escape_into(out, alt);
                }
            }
            Inline::TicketLink { ticket_id, href } => {
                out.push_str("<span data-ticket-link=\"true\" data-ticket-id=\"");
                escape_into(out, ticket_id);
                out.push_str("\" data-href=\"");
                escape_into(out, href);
                out.push_str("\">#");
                escape_into(out, ticket_id);
                out.push_str("</span>");
            }
            Inline::Mention { name, .. } => {
                out.push('@');
                escape_into(out, name);
            }
        }
    }
}

/// `body` inside `marks`' elements, link outermost.
fn marked(out: &mut String, marks: &Marks, body: impl FnOnce(&mut String)) {
    let link = marks
        .link
        .as_ref()
        .filter(|l| web(&l.href) || l.href.starts_with("mailto:"));
    if let Some(l) = link {
        out.push_str("<a href=\"");
        escape_into(out, &l.href);
        out.push_str("\">");
    }
    if marks.strong {
        out.push_str("<strong>");
    }
    if marks.em {
        out.push_str("<em>");
    }
    if marks.code {
        out.push_str("<code>");
    }
    body(out);
    if marks.code {
        out.push_str("</code>");
    }
    if marks.em {
        out.push_str("</em>");
    }
    if marks.strong {
        out.push_str("</strong>");
    }
    if link.is_some() {
        out.push_str("</a>");
    }
}

fn web(href: &str) -> bool {
    let lower = href.trim_start().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
}

/// Markdown through the tree.
pub fn from_markdown(markdown: &str) -> String {
    write(&super::convert(markdown).document)
}

/// HTML an editor wrote (not mail) through the tree.
pub fn from_html(html: &str) -> String {
    let mut notes = super::Notes::default();
    let resolver = super::DefaultResolver;
    let read = super::html::read_document(
        html,
        &[],
        &super::html::DefaultDialect,
        &resolver,
        &mut notes,
    );
    write(&super::normalise::normalise(read, &resolver, &mut notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_reaches_the_comment_editors_elements() {
        let html = from_markdown(
            "# Printer\n\nIt **jams** on *page two*; see [the log](https://example.com/log).\n\n\
             - one\n- two\n\n3. three\n4. four\n\n> quoted\n\n```\nlp -d office\n```\n\n---\n",
        );
        assert!(html.contains("<h1>Printer</h1>"), "{html}");
        assert!(html.contains("<strong>jams</strong>"), "{html}");
        assert!(html.contains("<em>page two</em>"), "{html}");
        assert!(
            html.contains("<a href=\"https://example.com/log\""),
            "{html}"
        );
        assert!(html.contains("<ul><li><p>one</p></li>"), "{html}");
        assert!(html.contains("<ol start=\"3\">"), "{html}");
        assert!(
            html.contains("<blockquote><p>quoted</p></blockquote>"),
            "{html}"
        );
        assert!(html.contains("<pre><code>lp -d office"), "{html}");
        assert!(html.contains("<hr>"), "{html}");
    }

    #[test]
    fn what_comments_cannot_hold_degrades_and_nothing_unsafe_survives() {
        let html = from_markdown(
            "| Host | IP |\n|---|---|\n| nas | 10.0.0.2 |\n\n![diagram](https://example.com/d.png) \
             <script>alert(1)</script> [x](javascript:alert(1))",
        );
        assert!(
            html.contains("<p>Host · IP</p><p>nas · 10.0.0.2</p>"),
            "{html}"
        );
        assert!(
            html.contains(
                "<a href=\"https://example.com/d.png\" rel=\"noopener noreferrer\">diagram</a>"
            ),
            "{html}"
        );
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("javascript:"), "{html}");
    }

    #[test]
    fn an_editors_html_reads_through_the_tree() {
        let html = from_html(
            "<div><p>Hi <b>team</b>,</p><ul><li>restart</li></ul>\
             <p style=\"color:red\" onclick=\"x()\">done</p></div>",
        );
        assert!(html.contains("<strong>team</strong>"), "{html}");
        assert!(html.contains("<li><p>restart</p></li>"), "{html}");
        assert!(html.contains("<p>done</p>"), "{html}");
        assert!(
            !html.contains("onclick") && !html.contains("style"),
            "{html}"
        );
    }
}
