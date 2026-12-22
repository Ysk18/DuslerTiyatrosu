//! E-mail: the `Mailer` port, its SMTP and in-memory implementations, and the account mails
//! (identity auth spec §11.4 and §13; templates E-01 to E-06 of `design/email/`).

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use async_trait::async_trait;
use kernel::AppError;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Mailbox, MultiPart, SinglePart, header::ContentType},
};
use time::{OffsetDateTime, UtcOffset, macros::format_description};
use tracing::Instrument;

/// Display name of every account mail (#56 Q16); the address comes from `MAIL_FROM`.
pub const SENDER_NAME: &str = "Solaris Team";

/// One e-mail. `template` names the design template (`verify`, `attempt`, `changed`, …) and is
/// the only part of a mail that may be logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mail {
    pub template: &'static str,
    pub to: String,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
}

/// Sends account mails. Use cases call it after their transaction commits.
#[async_trait]
pub trait Mailer: Send + Sync {
    async fn send(&self, mail: Mail) -> Result<(), AppError>;
}

/// SMTP over `lettre` (Mailpit in development, Gmail or Resend in production; ADR 0014).
///
/// `send` builds the message, hands it to a spawned task and returns at once: the request never
/// waits for the mail service, and an outage is only logged, with the template and the
/// recipient's domain, never the address, link or body (NFR-37).
#[derive(Clone)]
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl SmtpMailer {
    /// `smtp_url` as in `SMTP_URL` (`smtp://host:port`, `smtps://user:pass@host:465`); `from` is
    /// the bare address of `MAIL_FROM`.
    pub fn new(smtp_url: &str, from: &str) -> Result<Self, AppError> {
        let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(smtp_url)
            .map_err(|_| AppError::internal("SMTP_URL is not a valid SMTP URL"))?
            // A hanging mail service must not keep background sends alive for long.
            .timeout(Some(std::time::Duration::from_secs(10)))
            .build();
        let address = from
            .parse()
            .map_err(|_| AppError::internal("MAIL_FROM is not an e-mail address"))?;
        Ok(Self {
            transport,
            from: Mailbox::new(Some(SENDER_NAME.to_owned()), address),
        })
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, mail: Mail) -> Result<(), AppError> {
        let template = mail.template;
        let domain = recipient_domain(&mail.to).to_owned();
        let to = recipient(&mail.to)
            .ok_or_else(|| AppError::internal(format!("invalid recipient for {template} mail")))?;
        let builder = Message::builder()
            .from(self.from.clone())
            .to(to)
            .subject(mail.subject);
        let message = match mail.html {
            Some(html) => builder.multipart(MultiPart::alternative_plain_html(mail.text, html)),
            None => builder.singlepart(
                SinglePart::builder()
                    .header(ContentType::TEXT_PLAIN)
                    .body(mail.text),
            ),
        }
        .map_err(|_| AppError::internal(format!("could not build the {template} mail")))?;

        let transport = self.transport.clone();
        // Keep the caller's span (request context) on the log line of the background send.
        let span = tracing::Span::current();
        tokio::spawn(
            async move {
                if let Err(error) = transport.send(message).await {
                    // The error text can quote the recipient, so log only its category.
                    let kind = if error.is_permanent() {
                        "permanent"
                    } else if error.is_transient() {
                        "transient"
                    } else {
                        "connection"
                    };
                    tracing::warn!(template, %domain, kind, "mail not sent");
                }
            }
            .instrument(span),
        );
        Ok(())
    }
}

/// Keeps the mails in memory for tests; `sent()` returns them in order. `set_down(true)` makes
/// it fail like an unreachable mail service (NFR-37 tests).
#[derive(Default)]
pub struct MemoryMailer {
    sent: Mutex<Vec<Mail>>,
    down: AtomicBool,
}

impl MemoryMailer {
    pub fn set_down(&self, down: bool) {
        self.down.store(down, Ordering::SeqCst);
    }

    pub fn sent(&self) -> Vec<Mail> {
        self.sent.lock().expect("mailer lock").clone()
    }

    /// The last mail sent to `to`, if any.
    pub fn last_to(&self, to: &str) -> Option<Mail> {
        self.sent().into_iter().rev().find(|mail| mail.to == to)
    }
}

#[async_trait]
impl Mailer for MemoryMailer {
    async fn send(&self, mail: Mail) -> Result<(), AppError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(AppError::internal("mail service is down"));
        }
        self.sent.lock().expect("mailer lock").push(mail);
        Ok(())
    }
}

#[async_trait]
impl<M: Mailer + ?Sized> Mailer for Arc<M> {
    async fn send(&self, mail: Mail) -> Result<(), AppError> {
        (**self).send(mail).await
    }
}

/// The recipient of a mail: the stored address as a bare addr-spec, never parsed as a mailbox
/// (a display name or angle brackets would deliver it somewhere other than the stored string;
/// SR-32, #285). `None` when it is not a bare address.
fn recipient(address: &str) -> Option<Mailbox> {
    address
        .parse::<lettre::Address>()
        .ok()
        .map(|address| Mailbox::new(None, address))
}

/// The part after `@`, the only part of an address that is logged.
pub(crate) fn recipient_domain(address: &str) -> &str {
    address.rsplit_once('@').map_or("?", |(_, domain)| domain)
}

// --- templates (design/email, copied; identity auth spec §13) ---

struct Template {
    id: &'static str,
    subject: &'static str,
    text: &'static str,
    html: &'static str,
}

const VERIFY: Template = Template {
    id: "verify",
    subject: "Verify your Solaris e-mail",
    text: include_str!("mail/templates/verify.txt"),
    html: include_str!("mail/templates/verify.html"),
};
const ATTEMPT: Template = Template {
    id: "attempt",
    subject: "Someone tried to sign up with your e-mail",
    text: include_str!("mail/templates/attempt.txt"),
    html: include_str!("mail/templates/attempt.html"),
};
const RESET: Template = Template {
    id: "reset",
    subject: "Reset your Solaris password",
    text: include_str!("mail/templates/reset.txt"),
    html: include_str!("mail/templates/reset.html"),
};
const CHANGED: Template = Template {
    id: "changed",
    subject: "Your Solaris password was changed",
    text: include_str!("mail/templates/changed.txt"),
    html: include_str!("mail/templates/changed.html"),
};
const GOOGLE_LINKED: Template = Template {
    id: "google-linked",
    subject: "Google was connected to your Solaris account",
    text: include_str!("mail/templates/google-linked.txt"),
    html: include_str!("mail/templates/google-linked.html"),
};

const ROLE_CHANGED: Template = Template {
    id: "role-changed",
    subject: "A staff role changed on Solaris",
    text: include_str!("mail/templates/role-changed.txt"),
    html: include_str!("mail/templates/role-changed.html"),
};

fn render(template: &Template, to: &str, values: &[(&str, &str)]) -> Mail {
    let fill = |body: &str, escape: bool| {
        values.iter().fold(body.to_owned(), |body, (key, value)| {
            let value = if escape {
                html_escape(value)
            } else {
                (*value).to_owned()
            };
            body.replace(&format!("{{{{{key}}}}}"), &value)
        })
    };
    Mail {
        template: template.id,
        to: to.to_owned(),
        subject: template.subject.to_owned(),
        text: fill(template.text, false),
        html: Some(fill(template.html, true)),
    }
}

fn html_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// E-01: the verification link (24 hours).
pub fn verify_email_mail(to: &str, username: &str, link: &str) -> Mail {
    render(
        &VERIFY,
        to,
        &[
            ("username", username),
            ("action_url", link),
            ("expires_in", "24 hours"),
        ],
    )
}

/// E-02: someone tried to register with the e-mail of a verified account.
pub fn already_registered_mail(to: &str, username: &str, login_url: &str, reset_url: &str) -> Mail {
    render(
        &ATTEMPT,
        to,
        &[
            ("username", username),
            ("login_url", login_url),
            ("reset_url", reset_url),
        ],
    )
}

/// E-03: the reset link (30 minutes); also sets the first password of a Google-only account, and
/// says a reset disconnects Google (SR-01, ADR 0038).
pub fn reset_password_mail(to: &str, username: &str, link: &str) -> Mail {
    render(
        &RESET,
        to,
        &[
            ("username", username),
            ("action_url", link),
            ("expires_in", "30 minutes"),
        ],
    )
}

/// E-04: the password was changed (or reset).
pub fn password_changed_mail(
    to: &str,
    username: &str,
    changed_at: OffsetDateTime,
    reset_url: &str,
) -> Mail {
    let changed_at = istanbul_time(changed_at);
    render(
        &CHANGED,
        to,
        &[
            ("username", username),
            ("changed_at", &changed_at),
            ("reset_url", reset_url),
        ],
    )
}

/// E-05: a Google account was connected to the account, by hand or by an auto-link at Google
/// sign-in (ADR 0027). It names the Google address and the way back: disconnect Google in
/// `account_url`, then change the password (or reset it through `reset_url`).
pub fn google_linked_mail(
    to: &str,
    username: &str,
    google_email: &str,
    linked_at: OffsetDateTime,
    account_url: &str,
    reset_url: &str,
) -> Mail {
    let linked_at = istanbul_time(linked_at);
    render(
        &GOOGLE_LINKED,
        to,
        &[
            ("username", username),
            ("google_email", google_email),
            ("linked_at", &linked_at),
            ("account_url", account_url),
            ("reset_url", reset_url),
        ],
    )
}

/// E-06: an Admin changed a staff role (ADR 0037). Sent to every Admin and to the user after the
/// change committed; `username` is the recipient, `target` the user whose role changed, `admin`
/// the deciding Admin, the roles their labels ("User", "Moderator", "Admin"). No link, no token.
pub fn role_changed_mail(
    to: &str,
    username: &str,
    target: &str,
    old_role: &str,
    new_role: &str,
    admin: &str,
    changed_at: OffsetDateTime,
) -> Mail {
    let changed_at = istanbul_time(changed_at);
    render(
        &ROLE_CHANGED,
        to,
        &[
            ("username", username),
            ("target", target),
            ("old_role", old_role),
            ("new_role", new_role),
            ("admin", admin),
            ("changed_at", &changed_at),
        ],
    )
}

/// "19 Nov 2026, 14:05 (Istanbul time, UTC+3)". Istanbul is UTC+3 all year (#56 Q26).
pub(crate) fn istanbul_time(at: OffsetDateTime) -> String {
    let istanbul = UtcOffset::from_hms(3, 0, 0).expect("valid offset");
    let format = format_description!(
        "[day padding:none] [month repr:short] [year], [hour]:[minute] (Istanbul time, UTC+3)"
    );
    at.to_offset(istanbul)
        .format(format)
        .expect("formatting a date never fails")
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    const LINK: &str = "http://localhost:8080/verify-email#token=abc";

    #[test]
    fn the_recipient_is_the_bare_address_never_a_mailbox() {
        let to = recipient("ada@solaris.test").unwrap();
        assert_eq!(to.name, None);
        assert_eq!(to.email.to_string(), "ada@solaris.test");
        for mailbox in [
            "<victim@example.com>",
            "a<victim@example.com>",
            "Victim <victim@example.com>",
        ] {
            assert!(recipient(mailbox).is_none(), "{mailbox}");
        }
    }

    #[tokio::test]
    async fn memory_mailer_records_mail() {
        let mailer = MemoryMailer::default();
        mailer
            .send(verify_email_mail("ada@solaris.test", "ada", LINK))
            .await
            .unwrap();
        let sent = mailer.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].to, "ada@solaris.test");
        assert_eq!(sent[0].template, "verify");
    }

    #[test]
    fn verify_mail_contains_the_link_and_ignore_notice() {
        let mail = verify_email_mail("ada@solaris.test", "ada", LINK);
        assert_eq!(mail.subject, "Verify your Solaris e-mail");
        assert!(mail.text.contains(LINK));
        assert!(mail.text.contains("Hi ada,"));
        assert!(mail.text.contains("The link works for 24 hours."));
        assert!(
            mail.text
                .contains("If you didn't create a Solaris account, you can ignore")
        );
        assert!(mail.html.as_deref().unwrap().contains(LINK));
    }

    #[test]
    fn reset_mail_says_it_disconnects_google() {
        // SR-01 (ADR 0038): a reset also removes the Google link; the mail says so first.
        const SENTENCE: &str = "Resetting also disconnects Google from this account; you can connect it again in Account.";
        let mail = reset_password_mail("ada@solaris.test", "ada", LINK);
        assert!(mail.text.contains(SENTENCE), "{}", mail.text);
        assert!(mail.html.as_deref().unwrap().contains(SENTENCE));
    }

    #[test]
    fn attempt_mail_links_to_login_and_reset() {
        let mail = already_registered_mail(
            "ada@solaris.test",
            "ada",
            "http://localhost:8080/login",
            "http://localhost:8080/forgot-password",
        );
        assert_eq!(mail.subject, "Someone tried to sign up with your e-mail");
        assert!(mail.text.contains("http://localhost:8080/login"));
        assert!(mail.text.contains("http://localhost:8080/forgot-password"));
    }

    #[test]
    fn headings_keep_e_mail_together() {
        // UI-176: a plain hyphen in a 24 px heading breaks as "e-" / "mail"; the headings use a
        // non-breaking hyphen (U+2011). Subjects and plain text keep the plain hyphen.
        let attempt = already_registered_mail(
            "ada@solaris.test",
            "ada",
            "http://localhost:8080/login",
            "http://localhost:8080/forgot-password",
        );
        let verify = verify_email_mail("ada@solaris.test", "ada", LINK);
        for (mail, heading) in [
            (
                &attempt,
                "Someone tried to sign up with your e&#8209;mail</td>",
            ),
            (&verify, "Verify your e&#8209;mail</td>"),
        ] {
            let html = mail.html.as_deref().unwrap();
            assert!(html.contains(heading), "{heading}");
        }
        assert_eq!(attempt.subject, "Someone tried to sign up with your e-mail");
    }

    #[test]
    fn changed_mail_shows_istanbul_time() {
        let mail = password_changed_mail(
            "ada@solaris.test",
            "ada",
            datetime!(2026-11-19 11:05 UTC),
            "http://localhost:8080/forgot-password",
        );
        assert_eq!(mail.subject, "Your Solaris password was changed");
        assert!(
            mail.text
                .contains("19 Nov 2026, 14:05 (Istanbul time, UTC+3)")
        );
    }

    #[test]
    fn google_linked_mail_names_the_google_address_and_the_way_back() {
        let mail = google_linked_mail(
            "ada@solaris.test",
            "ada",
            "ada.films@gmail.com",
            datetime!(2026-11-19 11:05 UTC),
            "http://localhost:8080/settings/account",
            "http://localhost:8080/forgot-password",
        );
        assert_eq!(mail.template, "google-linked");
        assert_eq!(mail.to, "ada@solaris.test");
        assert_eq!(mail.subject, "Google was connected to your Solaris account");
        let html = mail.html.clone().unwrap();
        for body in [&mail.text, &html] {
            assert!(body.contains("ada.films@gmail.com"), "{body}");
            assert!(body.contains("http://localhost:8080/settings/account"));
            assert!(body.contains("http://localhost:8080/forgot-password"));
            assert!(body.contains("19 Nov 2026, 14:05 (Istanbul time, UTC+3)"));
        }
        assert!(mail.text.contains("Hi ada,"));
        assert!(mail.text.contains("Disconnect Google"), "{}", mail.text);
        assert!(mail.text.contains("change your password"), "{}", mail.text);
    }

    #[test]
    fn role_changed_mail_names_the_user_both_roles_and_the_admin() {
        let mail = role_changed_mail(
            "ece@solaris.test",
            "ece",
            "mertkaya",
            "User",
            "Moderator",
            "bkoc",
            datetime!(2026-11-19 11:05 UTC),
        );
        assert_eq!(mail.template, "role-changed");
        assert_eq!(mail.to, "ece@solaris.test");
        assert_eq!(mail.subject, "A staff role changed on Solaris");
        let html = mail.html.clone().unwrap();
        for body in [&mail.text, &html] {
            assert!(body.contains("@mertkaya"), "{body}");
            assert!(body.contains("@bkoc"), "{body}");
            assert!(body.contains("User"), "{body}");
            assert!(body.contains("Moderator"), "{body}");
            assert!(body.contains("19 Nov 2026, 14:05 (Istanbul time, UTC+3)"));
            assert!(body.contains("Tell another Admin now."), "{body}");
        }
        assert!(mail.text.contains("Hi ece,"));
    }

    #[test]
    fn istanbul_time_crosses_midnight() {
        assert_eq!(
            istanbul_time(datetime!(2026-01-05 22:30 UTC)),
            "6 Jan 2026, 01:30 (Istanbul time, UTC+3)"
        );
    }

    #[test]
    fn every_placeholder_is_filled_and_no_support_line() {
        let base = "http://localhost:8080";
        let mails = [
            verify_email_mail("a@b.test", "ada", LINK),
            already_registered_mail("a@b.test", "ada", base, base),
            reset_password_mail("a@b.test", "ada", base),
            password_changed_mail("a@b.test", "ada", datetime!(2026-11-19 11:05 UTC), base),
            google_linked_mail(
                "a@b.test",
                "ada",
                "ada@gmail.com",
                datetime!(2026-11-19 11:05 UTC),
                base,
                base,
            ),
            role_changed_mail(
                "a@b.test",
                "ada",
                "mertkaya",
                "Moderator",
                "Admin",
                "bkoc",
                datetime!(2026-11-19 11:05 UTC),
            ),
        ];
        for mail in mails {
            let html = mail.html.unwrap();
            for body in [&mail.text, &html] {
                assert!(!body.contains("{{"), "{}: {body}", mail.template);
                assert!(!body.contains("support_text"), "{}", mail.template);
            }
        }
    }

    #[test]
    fn html_values_are_escaped() {
        let mail = verify_email_mail("a@b.test", "<b>&\"", "http://x.test/?a=1&b=2");
        let html = mail.html.unwrap();
        assert!(html.contains("&lt;b&gt;&amp;&quot;"));
        assert!(html.contains("http://x.test/?a=1&amp;b=2"));
        assert!(mail.text.contains("<b>&\""), "plain text is not escaped");
    }

    #[tokio::test]
    async fn smtp_mailer_needs_a_bare_from_address() {
        assert!(SmtpMailer::new("smtp://127.0.0.1:1025", "no-reply@solaris.test").is_ok());
        assert!(SmtpMailer::new("smtp://127.0.0.1:1025", "not an address").is_err());
        assert!(SmtpMailer::new("not a url", "no-reply@solaris.test").is_err());
    }

    /// A mail service that is "down": it accepts the connection and refuses with 421.
    async fn unavailable_smtp_server() -> String {
        use tokio::io::AsyncWriteExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let _ = socket.write_all(b"421 service not available\r\n").await;
            }
        });
        format!("smtp://127.0.0.1:{port}")
    }

    #[tokio::test]
    #[tracing_test::traced_test]
    async fn smtp_failure_is_logged_without_the_link_and_send_returns_at_once() {
        let mailer =
            SmtpMailer::new(&unavailable_smtp_server().await, "no-reply@solaris.test").unwrap();
        let started = std::time::Instant::now();
        mailer
            .send(verify_email_mail("ada@solaris.test", "ada", LINK))
            .await
            .unwrap();
        assert!(started.elapsed() < std::time::Duration::from_millis(500));

        for _ in 0..100 {
            if logs_contain("mail not sent") {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(logs_contain("mail not sent"));
        assert!(logs_contain("template=\"verify\""));
        assert!(logs_contain("solaris.test"));
        assert!(!logs_contain("token=abc"));
        assert!(!logs_contain("ada@solaris.test"));
    }
}
