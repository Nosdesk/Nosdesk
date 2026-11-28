//! Lint: every email the server sends passes through the one function that
//! stamps the `X-Nosdesk-Origin` marker.
//!
//! The inbound pipeline recognises its own mail by that marker (see
//! `services::channels::own_mail`), so a send path that skipped it would
//! reopen the forwarding loop the marker closes. The marker is added in
//! `utils/email.rs`'s `build_outbound_message_keyed`, the only place a lettre
//! `Message` is built, and the only transport is `SmtpEmailTransport`, which
//! builds through it and hands lettre those bytes once. This holds those
//! facts, and that no other way of sending mail (another lettre transport,
//! the SES API, an HTTP mail API) appears in `src`, so a second path fails
//! here rather than in production.
//!
//! Comments are masked before matching, so prose and commented-out code don't
//! count; whitespace is removed, so a call split across lines still does.

#![allow(clippy::expect_used)]

use crate::lint_source::{mask, rust_sources};

const EMAIL_RS: &str = "utils/email.rs";

fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Every source file as (path, code with comments masked and all whitespace
/// removed). `strings` also masks string literal contents.
fn code(strings: bool) -> Vec<(String, String)> {
    rust_sources()
        .into_iter()
        .map(|(rel, src)| (rel, squeeze(&mask(&src, strings))))
        .collect()
}

/// `(file, count)` for each file where `needle` occurs in `sources`.
fn occurrences(sources: &[(String, String)], needle: &str) -> Vec<(String, usize)> {
    sources
        .iter()
        .map(|(rel, code)| (rel.clone(), code.matches(needle).count()))
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// `utils/email.rs` with comments and strings masked, whitespace kept.
fn email_rs() -> String {
    let (_, src) = rust_sources()
        .into_iter()
        .find(|(rel, _)| rel == EMAIL_RS)
        .expect("utils/email.rs");
    mask(&src, true)
}

#[test]
fn one_function_builds_every_message() {
    let sources = code(true);
    assert_eq!(
        occurrences(&sources, "Message::builder("),
        vec![(EMAIL_RS.to_string(), 1)],
        "a lettre Message is built outside build_outbound_message_keyed; build it there \
         so it carries the X-Nosdesk-Origin marker"
    );
    assert_eq!(
        occurrences(&sources, "MessageBuilder::new("),
        vec![],
        "a lettre MessageBuilder is built directly; build through build_outbound_message"
    );
}

#[test]
fn one_transport_sends_every_message() {
    let sources = code(true);
    assert_eq!(
        occurrences(&sources, "implEmailTransportfor"),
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
        let outside: Vec<_> = occurrences(&sources, transport)
            .into_iter()
            .filter(|(rel, _)| rel != EMAIL_RS)
            .collect();
        assert!(
            outside.is_empty(),
            "{transport} used outside {EMAIL_RS}: {outside:?}; send through EmailService"
        );
    }
    // lettre gets bytes once, the built message's own.
    assert_eq!(
        occurrences(&sources, "send_raw("),
        vec![(EMAIL_RS.to_string(), 1)],
        "send_raw outside the SMTP transport, or a second one in it"
    );
    assert!(
        squeeze(&email_rs()).contains("send_raw(&envelope,&message.formatted())"),
        "the one send_raw must send the built message's own bytes"
    );
}

#[test]
fn no_other_mail_api_is_called() {
    // The SES API's send operations (the identity management in
    // `services/ses_identity.rs` is fine), and HTTP mail APIs.
    let calls = code(true);
    for needle in [
        ".send_email()",
        "operation::send_email",
        ".send_bulk_email()",
        ".send_raw_email()",
        "aws_sdk_ses::",
    ] {
        assert_eq!(
            occurrences(&calls, needle),
            vec![],
            "{needle} sends mail around the X-Nosdesk-Origin marker"
        );
    }
    let with_strings = code(false);
    for needle in [
        "api.resend.com",
        "api.postmarkapp.com",
        "api.sendgrid.com",
        "api.mailgun.net",
        "api.sparkpost.com",
        "/v2/email/outbound-emails",
        "Action=SendEmail",
        "Action=SendRawEmail",
    ] {
        assert_eq!(
            occurrences(&with_strings, needle),
            vec![],
            "an HTTP mail API ({needle}) sends mail around the X-Nosdesk-Origin marker"
        );
    }
}

#[test]
fn the_builder_stamps_the_marker() {
    let code = email_rs();
    let start = code
        .find("fn build_outbound_message_keyed(")
        .expect("the builder");
    let end = code[start..]
        .find("\n}\n")
        .map_or(code.len(), |e| start + e);
    let body = squeeze(&code[start..end]);
    let builder = body.find("Message::builder(").expect("builds the message");
    let stamp = body.find("NosdeskOrigin(").expect("stamps the marker");
    assert!(
        stamp > builder,
        "build_outbound_message_keyed must stamp NosdeskOrigin on the message it builds"
    );
    // The SMTP transport builds through it.
    assert!(
        squeeze(&code).contains("build_outbound_message(&self.config,msg)"),
        "SmtpEmailTransport::send must build through build_outbound_message"
    );
}

#[test]
fn the_lint_sees_through_line_breaks_and_comments() {
    let split = "fn f() {\n    let m = Message::\n        builder();\n}\n";
    assert!(squeeze(&mask(split, true)).contains("Message::builder("));
    let commented = "fn f() {\n    // let m = Message::builder();\n    /* SmtpTransport */\n}\n";
    let masked = squeeze(&mask(commented, true));
    assert!(!masked.contains("Message::builder(") && !masked.contains("SmtpTransport"));
}
