//! fdb-core: a Rust port of the core of fuck_data_brokers (MIT, The fuck_data_brokers contributors).
//!
//! Profile, the bundled broker list, letters quoting the law of where you live, drafts on disk, a send page,
//! SMTP sending with an optional keychain password, and the state file with its lock.

pub mod addresses;
pub mod brokers;
pub mod clock;
pub mod laws;
mod laws_data;
pub mod mailer;
pub mod outbox;
pub mod person;
pub mod state;
pub mod storage;
pub mod templates;
pub mod tracker;

/// Something the person can fix, shown as a plain message (errors.Oops).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Oops(pub String);

impl Oops {
    pub fn new(text: impl Into<String>) -> Self {
        Oops(text.into())
    }
}

impl std::fmt::Display for Oops {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Oops {}
