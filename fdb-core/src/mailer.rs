//! Sending through your own mailbox (outbound.py): SMTP with lettre, an app password kept in the macOS keychain
//! only if you ask for it, every email recorded and saved the moment the server takes it.

use crate::state::State;
use crate::storage::Store;
use crate::{addresses, clock, person, tracker, Oops};
use lettre::message::{header::ContentType, Mailbox};
use lettre::transport::smtp::{authentication::Credentials, extension::ClientId};
use lettre::{Message, SmtpTransport, Transport};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The sending servers of the common free providers, picked from your address (outbound.FREE_MAIL).
pub const FREE_MAIL: &[(&str, &str)] = &[
    ("gmail.com", "smtp.gmail.com"),
    ("googlemail.com", "smtp.gmail.com"),
    ("outlook.com", "smtp-mail.outlook.com"),
    ("hotmail.com", "smtp-mail.outlook.com"),
    ("live.com", "smtp-mail.outlook.com"),
    ("yahoo.com", "smtp.mail.yahoo.com"),
    ("icloud.com", "smtp.mail.me.com"),
    ("me.com", "smtp.mail.me.com"),
];

pub const SMTP_HELP: &str = "Sending from here uses your own mailbox. Create an \"app password\" in your email account's security settings (the provider needs two-step sign-in turned on first) and paste it here. No app password? Use the send page instead; it needs nothing.";

pub fn preset_host(email: &str) -> Option<&'static str> {
    let domain = addresses::email_domain(email);
    FREE_MAIL.iter().find(|(d, _)| *d == domain).map(|(_, h)| *h)
}

/// What the app remembers about your mail server (never the password; that is in the keychain, if anywhere).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SmtpSettings {
    /// Empty: picked from your address.
    #[serde(default)]
    pub host: String,
    /// 0: 587 with STARTTLS. 465 is encrypted from the first byte.
    #[serde(default)]
    pub port: u16,
    /// Empty: your email address.
    #[serde(default)]
    pub user: String,
}

impl SmtpSettings {
    pub fn resolve(&self, email: &str) -> Result<(String, u16, String), Oops> {
        let host = if self.host.trim().is_empty() { preset_host(email).unwrap_or("").to_string() } else { self.host.trim().to_string() };
        if host.is_empty() {
            return Err(Oops::new(format!(
                "This app does not know the sending server for {}. Your provider's help pages list it (search its name and \"SMTP server\"); enter it in the mail settings.",
                if addresses::email_domain(email).is_empty() { "your address".to_string() } else { addresses::email_domain(email) }
            )));
        }
        if host == "smtp-mail.outlook.com" {
            return Err(Oops::new("Outlook.com, Hotmail and Live mailboxes take only Microsoft's own sign-in, not a password or app password, so this app cannot send there. Use the send page instead."));
        }
        let port = if self.port == 0 { 587 } else { self.port };
        let user = if self.user.trim().is_empty() { email.to_string() } else { self.user.trim().to_string() };
        Ok((host, port, user))
    }
}

/// Why one email did not go.
#[derive(Debug, Clone, PartialEq)]
pub enum SendError {
    /// The server says the broker's address does not exist. The rest still go.
    Bounced(String),
    /// Your provider refuses to send more now (4xx, or it speaks of a limit). Stop; nothing is marked.
    Limit(String),
    /// The provider refused the password.
    Auth(String),
    Other(String),
}

const LIMIT_WORDS: &str = r"(?i)limit|begrenzt|quota|\brate\b|too many|exceed|try again later|temporar|throttl";

/// One outgoing email. `bcc` is your own copy when it is sent from a per-broker address.
pub struct Outgoing<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub bcc: Option<&'a str>,
    pub subject: &'a str,
    pub body: &'a str,
}

/// Anything that can send one email and return its Message-ID. Tests use a fake one.
pub trait Mailer {
    fn send(&mut self, mail: &Outgoing) -> Result<String, SendError>;
}

pub struct SmtpMailer {
    transport: SmtpTransport,
}

impl SmtpMailer {
    pub fn connect(settings: &SmtpSettings, email: &str, password: &str) -> Result<Self, Oops> {
        let (host, port, user) = settings.resolve(email)?;
        let builder = if port == 465 { SmtpTransport::relay(&host) } else { SmtpTransport::starttls_relay(&host) }.map_err(|e| Oops::new(e.to_string()))?;
        let transport = builder
            .port(port)
            .hello_name(ClientId::Domain("localhost".into())) // your computer's name is never given
            .credentials(Credentials::new(user, password.to_string()))
            .timeout(Some(Duration::from_secs(60)))
            .build();
        Ok(SmtpMailer { transport })
    }

    /// Connect and sign in once, to tell a wrong password apart from everything else before any letter is tried.
    pub fn check(&self) -> Result<(), SendError> {
        self.transport.test_connection().map(|_| ()).map_err(|e| classify(&e))
    }
}

fn chain(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut source = e.source();
    while let Some(s) = source {
        text.push_str(": ");
        text.push_str(&s.to_string());
        source = s.source();
    }
    text
}

fn classify(e: &lettre::transport::smtp::Error) -> SendError {
    let text = chain(e);
    let code = e.status().map(|c| c.to_string()).unwrap_or_default();
    if code.starts_with("535") || code.starts_with("534") || code.starts_with("530") {
        SendError::Auth(text)
    } else if e.is_transient() || regex::Regex::new(LIMIT_WORDS).unwrap().is_match(&text) {
        SendError::Limit(text)
    } else if e.is_permanent() && (code.starts_with("550") || code.starts_with("551") || code.starts_with("553")) {
        SendError::Bounced(text)
    } else {
        SendError::Other(text)
    }
}

fn message_id(from: &str) -> String {
    let mut bytes = [0u8; 12];
    getrandom::fill(&mut bytes).expect("system random source");
    let domain = from.rsplit_once('@').map(|(_, d)| d).unwrap_or("localhost");
    format!("<{}.{}@{}>", clock::now(), bytes.iter().map(|b| format!("{b:02x}")).collect::<String>(), domain)
}

impl Mailer for SmtpMailer {
    fn send(&mut self, mail: &Outgoing) -> Result<String, SendError> {
        let parse = |a: &str| a.parse::<Mailbox>().map_err(|e| SendError::Other(format!("{a}: {e}")));
        let id = message_id(mail.from);
        let mut builder = Message::builder()
            .from(parse(mail.from)?)
            .to(parse(mail.to).map_err(|e| match e {
                SendError::Other(t) => SendError::Bounced(t),
                other => other,
            })?)
            .subject(mail.subject)
            .message_id(Some(id.clone()))
            .date_now()
            .header(ContentType::TEXT_PLAIN);
        if let Some(bcc) = mail.bcc {
            builder = builder.bcc(parse(bcc)?);
        }
        let message = builder.body(mail.body.to_string()).map_err(|e| SendError::Other(e.to_string()))?;
        self.transport.send(&message).map(|_| id).map_err(|e| classify(&e))
    }
}

#[derive(Debug, Default, Serialize)]
pub struct SendReport {
    pub sent: Vec<String>,
    pub bounced: Vec<String>,
    /// Why it stopped early, said plainly; empty if everything waiting went.
    pub stopped: String,
}

pub fn explain(problem: &SendError) -> String {
    match problem {
        SendError::Auth(_) => format!("Your email provider refused that password. It wants an app password, not your normal one. {SMTP_HELP}"),
        SendError::Limit(said) => format!(
            "Your email provider stopped sending: it limits how many emails you may send, and said \"{}\". That email did not go out, and nothing after it was tried. Wait an hour, or until tomorrow, before sending more.",
            said.chars().take(300).collect::<String>()
        ),
        SendError::Bounced(said) => format!("The address does not exist: {said}"),
        SendError::Other(said) => format!("That did not work: {said}"),
    }
}

/// Send what is waiting: follow-ups first, then up to `limit` first letters. Each email is recorded and the state
/// saved the moment the server takes it, so stopping half way never sends anything twice (tracker.send_all).
pub fn send_all(store: &Store, state: &mut State, mailer: &mut dyn Mailer, limit: usize, pause: Duration) -> Result<SendReport, Oops> {
    let profile = state.need_profile()?.clone();
    let all = tracker::unsent(state);
    let (follow, first): (Vec<_>, Vec<_>) = all.into_iter().partition(|i| i.label != "request");
    let items: Vec<_> = follow.into_iter().chain(first.into_iter().take(limit)).collect();
    let mut report = SendReport::default();
    for (n, item) in items.iter().enumerate() {
        if n > 0 {
            std::thread::sleep(pause); // no need to look like the spammers we are writing to
        }
        let bcc = (item.sender != profile.email).then_some(profile.email.as_str());
        let mail = Outgoing { from: &item.sender, to: &item.to, bcc, subject: &item.subject, body: &item.body };
        let now = clock::now();
        match mailer.send(&mail) {
            Ok(id) => {
                if let Some(r) = state.requests.get_mut(&item.reference) {
                    r.sent_ids.push(id);
                    let keep = r.sent_ids.len().saturating_sub(10);
                    r.sent_ids.drain(..keep);
                }
                if item.label == "request" {
                    tracker::mark_sent(state, &item.reference, now)?;
                } else {
                    state.mail.retain(|m| !(m.reference == item.reference && m.label == item.label));
                    if let Some(r) = state.requests.get_mut(&item.reference) {
                        r.log(&format!("{} sent.", item.label.replace(['-', '_'], " ")), now);
                    }
                }
                store.save(state)?;
                report.sent.push(item.reference.clone());
            }
            Err(SendError::Bounced(_)) => {
                tracker::mark_bounced(state, &item.reference, &item.to, now)?;
                store.save(state)?;
                report.bounced.push(item.reference.clone());
            }
            Err(problem) => {
                report.stopped = if report.sent.is_empty() {
                    explain(&problem)
                } else {
                    format!("{} sent and recorded, then it stopped: {} Send again for the rest; nothing will be sent twice.", report.sent.len(), explain(&problem))
                };
                break;
            }
        }
    }
    Ok(report)
}

/// The app password in the macOS keychain, saved only when you tick the box.
pub mod keychain {
    use crate::Oops;
    pub const SERVICE: &str = "Unlisted SMTP";

    fn entry(user: &str) -> Result<keyring::Entry, Oops> {
        keyring::Entry::new(SERVICE, user).map_err(|e| Oops::new(format!("Keychain: {e}")))
    }
    pub fn save(user: &str, password: &str) -> Result<(), Oops> {
        entry(user)?.set_password(password).map_err(|e| Oops::new(format!("Keychain: {e}")))
    }
    pub fn load(user: &str) -> Result<Option<String>, Oops> {
        match entry(user)?.get_password() {
            Ok(p) => Ok(Some(p)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Oops::new(format!("Keychain: {e}"))),
        }
    }
    pub fn forget(user: &str) -> Result<(), Oops> {
        match entry(user)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Oops::new(format!("Keychain: {e}"))),
        }
    }
}

/// The login the keychain entry is stored under.
pub fn login(settings: &SmtpSettings, profile: &person::Profile) -> String {
    if settings.user.trim().is_empty() { profile.email.clone() } else { settings.user.trim().to_string() }
}
