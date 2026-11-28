//! Lint: every email the server sends passes through the one function that
//! stamps the `X-Nosdesk-Origin` marker.
//!
//! The inbound pipeline recognises its own mail by that marker (see
//! `services::channels::own_mail`), so a send path that skipped it would
//! reopen the forwarding loop the marker closes. The marker is added in
//! `utils/email.rs`'s `build_outbound_message_keyed`, the only place a lettre
//! `Message` is built, and the only transport is `SmtpEmailTransport`, which
//! builds through it. This holds both facts, so a second builder or transport
//! fails here rather than in production.

#![allow(clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use walkdir::WalkDir;

const EMAIL_RS: &str = "utils/email.rs";

/// Source text of every `.rs` file under `src`, without `//` comment lines.
fn sources() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    WalkDir::new(&root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
        .map(|e| {
            let rel = e
                .path()
                .strip_prefix(&root)
                .expect("under src")
                .to_string_lossy()
                .replace('\\', "/");
            let code: String = fs::read_to_string(e.path())
                .expect("read source")
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .map(|l| format!("{l}\n"))
                .collect();
            (rel, code)
        })
        .collect()
}

/// `(file, count)` for each file where `needle` occurs.
fn occurrences(needle: &str) -> Vec<(String, usize)> {
    sources()
        .into_iter()
        .map(|(rel, code)| (rel, code.matches(needle).count()))
        .filter(|(_, n)| *n > 0)
        .collect()
}

#[test]
fn one_function_builds_every_message() {
    assert_eq!(
        occurrences("Message::builder("),
        vec![(EMAIL_RS.to_string(), 1)],
        "a lettre Message is built outside build_outbound_message_keyed; build it there \
         so it carries the X-Nosdesk-Origin marker"
    );
}

#[test]
fn one_transport_sends_every_message() {
    assert_eq!(
        occurrences("impl EmailTransport for"),
        vec![(EMAIL_RS.to_string(), 1)],
        "a second EmailTransport must build its message through build_outbound_message"
    );
    for transport in [
        "SmtpTransport",
        "SendmailTransport",
        "FileTransport",
        "StubTransport",
        "lettre::Transport",
    ] {
        let outside: Vec<_> = occurrences(transport)
            .into_iter()
            .filter(|(rel, _)| rel != EMAIL_RS)
            .collect();
        assert!(
            outside.is_empty(),
            "{transport} used outside {EMAIL_RS}: {outside:?}; send through EmailService"
        );
    }
}

#[test]
fn the_builder_stamps_the_marker() {
    let (_, code) = sources()
        .into_iter()
        .find(|(rel, _)| rel == EMAIL_RS)
        .expect("utils/email.rs");
    let start = code
        .find("fn build_outbound_message_keyed(")
        .expect("the builder");
    let end = code[start..]
        .find("\n}\n")
        .map_or(code.len(), |e| start + e);
    let body = &code[start..end];
    assert!(
        body.contains("NosdeskOrigin(") && body.contains("Message::builder("),
        "build_outbound_message_keyed must build the message and stamp NosdeskOrigin"
    );
    // The SMTP transport builds through it.
    assert!(
        code.contains("build_outbound_message(&self.config, msg)"),
        "SmtpEmailTransport::send must build through build_outbound_message"
    );
}
