//! The state file: profile, your copy of the broker list, every request and the mail queue.
//! Same shape as the Python tool's state.json, so fields this port does not know are carried along unchanged.

use crate::{brokers::Broker, clock, person::Profile, Oops};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum RequestState {
    Draft,
    Form,
    IdWall,
    Sent,
    Acknowledged,
    Answered,
    Refused,
    Bounced,
    Done,
    NoRecord,
}

impl RequestState {
    /// tracker.STATE_WORDS
    pub fn words(self) -> &'static str {
        match self {
            Self::IdWall => "their only form demands ID",
            Self::Form => "they want their form filled in",
            Self::Draft => "letter written, not sent",
            Self::Sent => "sent, waiting",
            Self::Acknowledged => "they said \"received\"",
            Self::Answered => "you answered their excuse",
            Self::Refused => "refused twice",
            Self::Bounced => "their address is dead",
            Self::Done => "they say deleted",
            Self::NoRecord => "they hold nothing",
        }
    }

    /// Which moves a request can make. The prototype only drives draft → sent and the bounce paths;
    /// the rest are reached by reading replies, which is still on the TODO list.
    pub fn can_become(self, next: RequestState) -> bool {
        use RequestState::*;
        matches!(
            (self, next),
            (Draft, Sent) | (Draft, Form) | (Draft, Bounced) | (Form, Sent) | (Form, IdWall) | (IdWall, Draft)
                | (Sent | Acknowledged | Answered, Acknowledged | Answered | Refused | Done | NoRecord | Bounced | Form)
                | (Refused, Answered | Done | NoRecord)
                | (Bounced, Form)
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Request {
    #[serde(rename = "ref")]
    pub reference: String,
    pub broker: String,
    pub law: String,
    pub state: RequestState,
    pub subject: String,
    pub body: String,
    #[serde(default)]
    pub sent_at: i64,
    #[serde(default)]
    pub due_at: i64,
    #[serde(default)]
    pub answers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sent_ids: Vec<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Request {
    pub fn log(&mut self, text: &str, now: i64) {
        self.log.push(format!("{}  {}", clock::day(now), text));
    }
    pub fn by_form(&self) -> bool {
        self.via.as_deref() == Some("form")
    }
    /// Move to another state, refusing a move the state machine does not allow.
    pub fn become_(&mut self, next: RequestState) -> Result<(), Oops> {
        if !self.state.can_become(next) {
            return Err(Oops::new(format!("{} cannot go from {:?} to {:?}.", self.reference, self.state, next)));
        }
        self.state = next;
        Ok(())
    }
}

/// A follow-up email waiting in the queue (reminder, answer, final notice).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MailItem {
    #[serde(rename = "ref")]
    pub reference: String,
    pub label: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct State {
    #[serde(default)]
    pub profile: Option<Profile>,
    #[serde(default)]
    pub brokers: BTreeMap<String, Broker>,
    #[serde(default)]
    pub requests: BTreeMap<String, Request>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mail: Vec<MailItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skip: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub business: bool,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl State {
    pub fn need_profile(&self) -> Result<&Profile, Oops> {
        self.profile.as_ref().ok_or_else(|| Oops::new("E_NEED_PROFILE"))
    }
}
