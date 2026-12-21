//! Mention extraction and preview text for comment notifications.
//!
//! Two composers write mentions in two shapes. The ProseMirror editor behind
//! ticket comments stores an HTML span carrying `data-mention="true"` and
//! `data-uuid`; the plain-text `MentionInput` behind canned-response templates
//! writes `@[Name](uuid)`. Both are recognised here, and nothing else in the
//! backend parses mention syntax.
//!
//! A mention names its person by key alone. [`key_only`] reduces a span to
//! its `data-uuid` when a comment is written, so a stored comment holds no
//! name or photo; whoever renders it names the person as they are now: the
//! app from its pool, and mail, notifications, the portal and exports
//! through [`named`].
//! Older spans also carry `data-name` and the name as their text.
//!
//! A ticket reference is the editor's `ticket_link` node, stored as a span
//! carrying `data-ticket-link` and `data-ticket-id`. Only the structured node
//! counts: bare `#123` in prose (or in inbound mail, where "Order #123" is
//! far more common than a ticket number) is left alone.

use once_cell::sync::Lazy;
use regex::Regex;
use uuid::Uuid;

const UUID: &str = r"[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}";

static MARKDOWN_UUID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(&format!(r"@\[[^\]]+\]\(({UUID})\)")).unwrap());
static MARKDOWN_DISPLAY_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"@\[([^\]]+)\]\([a-f0-9-]+\)").unwrap());
/// An opening tag that declares itself a mention. Attribute order is the
/// editor's business, so the uuid and name are pulled from the matched tag
/// separately rather than positionally.
static SPAN_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"<[a-zA-Z]+\b[^>]*\bdata-mention="true"[^>]*>"#).unwrap());
/// The whole mention element, for the preview: the span's own text is the
/// display name the editor rendered, and the attribute is the fallback.
static SPAN_ELEMENT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"(?s)<span\b[^>]*\bdata-mention="true"[^>]*>(.*?)</span>"#).unwrap());
static SPAN_UUID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(&format!(r#"\bdata-uuid="({UUID})""#)).unwrap());
static SPAN_NAME_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r#"\bdata-name="([^"]*)""#).unwrap());
/// An opening tag that declares itself a ticket link, id pulled separately
/// so attribute order does not matter.
static TICKET_LINK_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"<[a-zA-Z]+\b[^>]*\bdata-ticket-link\b[^>]*>"#).unwrap());
static TICKET_ID_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r#"\bdata-ticket-id="(\d{1,9})""#).unwrap());
static HTML_TAG_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"<[^>]+>").unwrap());
static WHITESPACE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+").unwrap());

/// Every user mentioned in `content`, in either syntax, deduplicated and
/// sorted.
pub fn parse_mentions(content: &str) -> Vec<Uuid> {
    let markdown = MARKDOWN_UUID_RE
        .captures_iter(content)
        .filter_map(|cap| cap.get(1).and_then(|m| Uuid::parse_str(m.as_str()).ok()));
    let spans = SPAN_RE.find_iter(content).filter_map(|tag| {
        SPAN_UUID_RE
            .captures(tag.as_str())
            .and_then(|cap| cap.get(1))
            .and_then(|m| Uuid::parse_str(m.as_str()).ok())
    });
    let mut mentions: Vec<Uuid> = markdown.chain(spans).collect();
    mentions.sort();
    mentions.dedup();
    mentions
}

/// `content` with every mention reduced to the person's key: a span loses
/// its `data-name` and `data-avatar-url` attributes and its text, and the
/// plain-text form `@[Name](uuid)` becomes the same span, so the stored
/// comment names no one. A span without a uuid is left alone.
pub fn key_only(content: &str) -> std::borrow::Cow<'_, str> {
    let spans = SPAN_ELEMENT_RE.replace_all(content, |caps: &regex::Captures| {
        match SPAN_UUID_RE.captures(&caps[0]).and_then(|c| c.get(1)) {
            Some(uuid) => key_only_span(uuid.as_str()),
            None => caps[0].to_string(),
        }
    });
    // The plain-text form (`@[Name](uuid)`) becomes the same span.
    match MARKDOWN_UUID_RE.replace_all(&spans, |caps: &regex::Captures| key_only_span(&caps[1])) {
        std::borrow::Cow::Borrowed(_) => spans,
        std::borrow::Cow::Owned(out) => std::borrow::Cow::Owned(out),
    }
}

fn key_only_span(uuid: &str) -> String {
    format!(
        r#"<span data-mention="true" data-uuid="{uuid}" class="mention-chip" contenteditable="false"></span>"#
    )
}

/// `content` with each mention span that shows no name filled with
/// `@Name` from `names`, for text a person reads outside the app (mail, a
/// notification, the portal). A span whose person isn't in `names` reads `@`;
/// [`names_in`] puts everyone it mentions in.
pub fn with_names(content: &str, names: &std::collections::HashMap<Uuid, String>) -> String {
    SPAN_ELEMENT_RE
        .replace_all(content, |caps: &regex::Captures| {
            let whole = &caps[0];
            let shown = HTML_TAG_RE.replace_all(&caps[1], "");
            if !shown.trim().trim_start_matches('@').is_empty() {
                return whole.to_string();
            }
            let name = SPAN_UUID_RE
                .captures(whole)
                .and_then(|c| c.get(1))
                .and_then(|m| Uuid::parse_str(m.as_str()).ok())
                .and_then(|u| names.get(&u))
                .map(|n| escape_text(n))
                .unwrap_or_default();
            let open_end = whole.find('>').map(|i| i + 1).unwrap_or(whole.len());
            format!("{}@{name}</span>", &whole[..open_end])
        })
        .into_owned()
}

/// The names of everyone `content` mentions, as they are now
/// ([`crate::repository::users::display_names`]): each in the map, an erased
/// or purged person as "Erased person".
pub fn names_in(
    conn: &mut crate::db::DbConnection,
    content: &str,
) -> diesel::QueryResult<std::collections::HashMap<Uuid, String>> {
    crate::repository::users::display_names(conn, &parse_mentions(content))
}

/// HTML `content` as someone outside the app reads it: every mention, in
/// either form, a span reading `@Name` with the person's name as it is now
/// (a name an older span stored gives way to it), read from the database.
pub fn named(conn: &mut crate::db::DbConnection, content: &str) -> String {
    let content = key_only(content);
    match names_in(conn, &content) {
        Ok(names) => with_names(&content, &names),
        Err(e) => {
            tracing::warn!(error = %e, "mention names unavailable; mentions render as @");
            with_names(&content, &std::collections::HashMap::new())
        }
    }
}

fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Every ticket referenced by a `ticket_link` node in `content`,
/// deduplicated and sorted. The caller drops self-references and ids that
/// do not resolve to a ticket it can see.
pub fn parse_ticket_references(content: &str) -> Vec<i32> {
    let mut ids: Vec<i32> = TICKET_LINK_RE
        .find_iter(content)
        .filter_map(|tag| {
            TICKET_ID_RE
                .captures(tag.as_str())
                .and_then(|cap| cap.get(1))
                .and_then(|m| m.as_str().parse::<i32>().ok())
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Plain text for a notification body: mentions reduced to `@Name`, tags
/// stripped, whitespace collapsed.
pub fn strip_html_for_preview(content: &str) -> String {
    let markdown = MARKDOWN_DISPLAY_RE.replace_all(content, "@$1");
    let spans = SPAN_ELEMENT_RE.replace_all(&markdown, |caps: &regex::Captures| {
        let inner = HTML_TAG_RE.replace_all(&caps[1], "");
        let inner = inner.trim();
        if !inner.is_empty() {
            return format!("@{}", inner.trim_start_matches('@'));
        }
        SPAN_NAME_RE
            .captures(&caps[0])
            .map(|c| format!("@{}", &c[1]))
            .unwrap_or_default()
    });
    let without_html = HTML_TAG_RE.replace_all(&spans, "");
    let normalized = WHITESPACE_RE.replace_all(&without_html, " ");
    normalized.trim().to_string()
}

/// How a mention stands in a stored preview: `@[@](uuid)`, the plain-text
/// mention form with no name. [`named_preview`] reads it.
fn preview_key(uuid: &str) -> String {
    format!("@[@]({uuid})")
}

/// The characters a mention counts for when a stored preview is cut: about
/// what a name takes.
const PREVIEW_MENTION_WIDTH: usize = 12;

/// A notification's stored preview of `content`: tags stripped and
/// whitespace collapsed as [`strip_html_for_preview`] does, cut at
/// `max_len` characters, with each mention kept as its person's key
/// ([`preview_key`]) and never cut through. It names no one; whoever reads
/// it names the people in it as they are now ([`named_preview`]).
pub fn keyed_preview(content: &str, max_len: usize) -> String {
    const OPEN: char = '\u{1}';
    const CLOSE: char = '\u{2}';
    let keyed = key_only(content);
    let marked = SPAN_ELEMENT_RE.replace_all(&keyed, |caps: &regex::Captures| {
        match SPAN_UUID_RE.captures(&caps[0]).and_then(|c| c.get(1)) {
            Some(uuid) => format!("{OPEN}{}{CLOSE}", uuid.as_str()),
            None => String::new(),
        }
    });
    let text = HTML_TAG_RE.replace_all(&marked, "");
    let text = WHITESPACE_RE.replace_all(&text, " ");
    let text = text.trim();
    let mut out = String::new();
    let mut width = 0;
    let mut cut = false;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c == OPEN {
            let end = rest.find(CLOSE).unwrap_or(rest.len());
            if width > 0 && width + PREVIEW_MENTION_WIDTH > max_len {
                cut = true;
                break;
            }
            out.push_str(&preview_key(&rest[OPEN.len_utf8()..end]));
            width += PREVIEW_MENTION_WIDTH;
            rest = rest.get(end + CLOSE.len_utf8()..).unwrap_or_default();
            continue;
        }
        if width >= max_len {
            cut = true;
            break;
        }
        out.push(c);
        width += 1;
        rest = &rest[c.len_utf8()..];
    }
    if cut {
        format!("{}...", out.trim_end())
    } else {
        out
    }
}

/// A stored preview ([`keyed_preview`]) as a person reads it: each mention
/// `@Name` from `names`, or `@` for anyone not in it. [`parse_mentions`]
/// gives the people it names.
pub fn named_preview(preview: &str, names: &std::collections::HashMap<Uuid, String>) -> String {
    MARKDOWN_UUID_RE
        .replace_all(preview, |caps: &regex::Captures| {
            let name = Uuid::parse_str(&caps[1])
                .ok()
                .and_then(|u| names.get(&u))
                .map(String::as_str)
                .unwrap_or_default();
            format!("@{name}")
        })
        .into_owned()
}

/// Truncate to `max_len` characters, marking the cut.
pub fn truncate_preview(text: &str, max_len: usize) -> String {
    if text.chars().count() > max_len {
        format!("{}...", text.chars().take(max_len).collect::<String>())
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "0192aaaa-0000-7000-8000-000000000001";
    const B: &str = "0192aaaa-0000-7000-8000-000000000002";

    #[test]
    fn markdown_form() {
        let got = parse_mentions(&format!("hi @[Alex Example]({A}) and @[Bo]({B})"));
        assert_eq!(
            got,
            vec![Uuid::parse_str(A).unwrap(), Uuid::parse_str(B).unwrap()]
        );
    }

    #[test]
    fn span_form_as_the_composer_stores_it() {
        let html = format!(
            r#"<p><span data-mention="true" data-uuid="{A}" data-name="Alex Example" data-avatar-url="" class="mention-chip" contenteditable="false">@Alex Example</span> can you look?</p>"#
        );
        assert_eq!(parse_mentions(&html), vec![Uuid::parse_str(A).unwrap()]);
    }

    #[test]
    fn span_form_attribute_order_does_not_matter() {
        let html =
            format!(r#"<span class="mention-chip" data-uuid="{A}" data-mention="true">x</span>"#);
        assert_eq!(parse_mentions(&html), vec![Uuid::parse_str(A).unwrap()]);
    }

    #[test]
    fn span_without_mention_flag_is_not_a_mention() {
        let html = format!(r#"<span data-uuid="{A}">not a mention</span>"#);
        assert!(parse_mentions(&html).is_empty());
    }

    #[test]
    fn ticket_links_as_the_composer_stores_them() {
        let html = r#"<p>See <span data-ticket-link="true" data-ticket-id="42" data-href="/tickets/42" class="ticket-link-card" contenteditable="false"></span> and <span class="ticket-link-card" data-ticket-id="7" data-ticket-link="true"></span>, also <span data-ticket-link="true" data-ticket-id="42"></span></p>"#;
        assert_eq!(parse_ticket_references(html), vec![7, 42]);
    }

    #[test]
    fn bare_numbers_and_unflagged_spans_are_not_references() {
        assert!(parse_ticket_references("see #42 and ticket 7").is_empty());
        assert!(parse_ticket_references(r#"<span data-ticket-id="42">x</span>"#).is_empty());
        assert!(parse_ticket_references(
            r#"<span data-ticket-link="true" data-ticket-id="9999999999"></span>"#
        )
        .is_empty());
    }

    #[test]
    fn both_forms_dedupe() {
        let mixed =
            format!(r#"@[Alex]({A}) <span data-mention="true" data-uuid="{A}">@Alex</span>"#);
        assert_eq!(parse_mentions(&mixed), vec![Uuid::parse_str(A).unwrap()]);
    }

    #[test]
    fn preview_reduces_both_forms_to_at_name() {
        let html = format!(
            r#"<p>ping <span data-mention="true" data-uuid="{A}" data-name="Alex">@Alex</span>  and @[Bo]({B})</p>"#
        );
        assert_eq!(strip_html_for_preview(&html), "ping @Alex and @Bo");
    }

    #[test]
    fn preview_uses_name_attribute_when_span_is_empty() {
        let html =
            format!(r#"<span data-mention="true" data-uuid="{A}" data-name="Alex"></span> hi"#);
        assert_eq!(strip_html_for_preview(&html), "@Alex hi");
    }

    #[test]
    fn key_only_keeps_the_uuid_and_drops_the_name() {
        let html = format!(
            r#"<p><span data-mention="true" data-uuid="{A}" data-name="Alex Example" data-avatar-url="/a.png" class="mention-chip" contenteditable="false">@Alex Example</span> look</p>"#
        );
        let out = key_only(&html);
        assert!(!out.contains("Alex"), "{out}");
        assert!(!out.contains("/a.png"), "{out}");
        assert_eq!(parse_mentions(&out), vec![Uuid::parse_str(A).unwrap()]);
        assert!(out.ends_with("</span> look</p>"), "{out}");
        let plain = key_only(&format!("hi @[Alex Example]({A})")).into_owned();
        assert!(!plain.contains("Alex"), "{plain}");
        assert_eq!(parse_mentions(&plain), vec![Uuid::parse_str(A).unwrap()]);
    }

    #[test]
    fn with_names_fills_key_only_spans_and_leaves_named_ones() {
        let names = std::collections::HashMap::from([
            (Uuid::parse_str(A).unwrap(), "Alex <Ex>".to_string()),
            (Uuid::parse_str(B).unwrap(), "Bo".to_string()),
        ]);
        let html = format!(
            r#"{} and <span data-mention="true" data-uuid="{B}">@Old</span>"#,
            key_only(&format!(
                r#"<span data-mention="true" data-uuid="{A}">@A</span>"#
            ))
        );
        let out = with_names(&html, &names);
        assert!(out.contains("@Alex &lt;Ex&gt;</span>"), "{out}");
        assert!(out.contains("@Old</span>"), "{out}");
        assert_eq!(strip_html_for_preview(&out), "@Alex &lt;Ex&gt; and @Old");
    }

    #[test]
    fn truncate_counts_characters_not_bytes() {
        assert_eq!(truncate_preview("héllo wörld", 5), "héllo...");
        assert_eq!(truncate_preview("short", 10), "short");
    }

    #[test]
    fn a_stored_preview_keeps_keys_and_readers_name_them() {
        let html = format!(
            r#"<p>ping <span data-mention="true" data-uuid="{A}" data-name="Alex">@Alex</span>, and @[Bo]({B}) too</p>"#
        );
        let stored = keyed_preview(&html, 100);
        assert!(
            !stored.contains("Alex") && !stored.contains("Bo"),
            "{stored}"
        );
        assert_eq!(stored, format!("ping @[@]({A}), and @[@]({B}) too"));
        assert_eq!(
            parse_mentions(&stored),
            vec![Uuid::parse_str(A).unwrap(), Uuid::parse_str(B).unwrap()]
        );
        let names = std::collections::HashMap::from([(Uuid::parse_str(A).unwrap(), "Alex".into())]);
        assert_eq!(named_preview(&stored, &names), "ping @Alex, and @ too");
    }

    #[test]
    fn a_stored_preview_is_cut_but_never_through_a_mention() {
        let html = format!(
            r#"{} <span data-mention="true" data-uuid="{A}"></span> end"#,
            "x".repeat(95)
        );
        let stored = keyed_preview(&html, 100);
        assert_eq!(stored, format!("{}...", "x".repeat(95)));
        assert_eq!(keyed_preview("short", 100), "short");
    }
}
