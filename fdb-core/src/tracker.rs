//! Each request from draft to sent: your copy of the list, writing letters, recording what went, where things stand
//! (tracker.py, roster.py, records.py).

use crate::brokers::{self, Broker};
use crate::state::{Request, RequestState, State};
use crate::templates::{self, Scope};
use crate::{clock, laws, outbox, person, storage::Store, Oops};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};

/// A broker that said "done" or "nothing here" is asked again after this many days (tracker.AGAIN_DAYS).
pub const AGAIN_DAYS: i64 = 180;
/// Days a broker gets after a reminder (tracker.SILENCE_DAYS).
pub const SILENCE_DAYS: i64 = 14;
/// Letters written or sent per run.
pub const BATCH: usize = 20;

pub fn new_ref() -> String {
    let mut bytes = [0u8; 4];
    getrandom::fill(&mut bytes).expect("system random source");
    format!("req-{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// Bring your copy of the list up to date from the bundled lists (roster.take, without the online registry fetch).
pub fn load_brokers(state: &mut State, list: BTreeMap<String, Broker>) -> usize {
    let added = list.keys().filter(|k| !state.brokers.contains_key(*k)).count();
    for (key, broker) in list {
        state.brokers.insert(key, broker);
    }
    added
}

pub fn load_bundled(state: &mut State) -> usize {
    load_brokers(state, brokers::bundled())
}

fn business_ok(state: &State, broker: &Broker, want: &str) -> bool {
    !broker.business || state.business || want == broker.name.to_lowercase()
}

/// Write first letters for brokers that have an email address and no request yet (tracker.prepare).
/// `want` keeps it to names containing that text; `region` to brokers whose "only" list falls in that region.
pub fn prepare(store: &Store, state: &mut State, limit: usize, want: &str, region: Option<&str>, now: i64) -> Result<Vec<String>, Oops> {
    let profile = state.need_profile()?.clone();
    let law = person::law_of(&profile);
    let want = want.trim().to_lowercase();
    let mut asked: HashSet<String> = state
        .requests
        .values()
        .filter(|r| !matches!(r.state, RequestState::Done | RequestState::NoRecord) || r.sent_at > now - AGAIN_DAYS * clock::DAY)
        .map(|r| r.broker.clone())
        .collect();
    let same: Vec<String> = asked.iter().filter_map(|k| state.brokers.get(k).and_then(|b| b.same_as.clone())).collect();
    asked.extend(same);
    let skipped: HashSet<&String> = state.skip.iter().collect();
    let mut order: Vec<(&String, &Broker)> = state.brokers.iter().collect();
    order.sort_by_key(|(_, b)| b.name.to_lowercase());
    let mut chosen = Vec::new();
    for (key, broker) in order {
        if chosen.len() >= limit {
            break;
        }
        let in_region = match region {
            None | Some("All brokers") => true,
            Some("Region unspecified") => broker.regions().is_empty(),
            Some(r) => broker.regions().contains(&r),
        };
        if asked.contains(key)
            || skipped.contains(key)
            || broker.same_as.is_some()
            || !broker.name.to_lowercase().contains(&want)
            || (key.starts_with("app-") && want.is_empty())
            || !broker.covers(&profile.place)
            || !business_ok(state, broker, &want)
            || broker.email.is_empty()
            || !in_region
        {
            continue;
        }
        chosen.push((key.clone(), broker.clone()));
    }
    let mut made = Vec::new();
    for (key, broker) in chosen {
        let reference = new_ref();
        let mine = person::for_broker(&profile, &broker.name);
        let scope = if key.starts_with("app-") { Scope::AppKeepAccount } else { Scope::Broker };
        let (subject, body) = templates::first_letter(&mine, &broker.name, law, &reference, scope);
        let draft = outbox::write_draft(store, &mine.email, &broker.email, &subject, &body, &reference, "request")?;
        let mut request = Request {
            reference: reference.clone(),
            broker: key,
            law: law.to_string(),
            state: RequestState::Draft,
            subject,
            body,
            sent_at: 0,
            due_at: 0,
            answers: vec![],
            via: None,
            draft: Some(draft),
            log: vec![],
            sent_ids: vec![],
            extra: Default::default(),
        };
        request.log("Letter written.", now);
        state.requests.insert(reference.clone(), request);
        made.push(reference);
    }
    Ok(made)
}

/// One email waiting to go.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Unsent {
    pub reference: String,
    pub label: String,
    pub to: String,
    pub sender: String,
    pub broker: String,
    pub subject: String,
    pub body: String,
}

/// Every email waiting to go, first letters then follow-ups, each to the address the list has now (records.unsent).
pub fn unsent(state: &State) -> Vec<Unsent> {
    let Some(profile) = &state.profile else { return vec![] };
    let mut items: Vec<(String, String, String, String)> = state
        .requests
        .values()
        .filter(|r| r.state == RequestState::Draft && !r.by_form())
        .map(|r| (r.reference.clone(), "request".to_string(), r.subject.clone(), r.body.clone()))
        .collect();
    items.extend(state.mail.iter().filter(|m| state.requests.contains_key(&m.reference)).map(|m| (m.reference.clone(), m.label.clone(), m.subject.clone(), m.body.clone())));
    // References are random, so go by company name: the order letters were written in.
    let name = |reference: &str| state.brokers.get(&state.requests[reference].broker).map(|b| b.name.to_lowercase()).unwrap_or_default();
    items.sort_by_cached_key(|(reference, label, _, _)| (label != "request", name(reference), reference.clone()));
    items
        .into_iter()
        .filter_map(|(reference, label, subject, body)| {
            let broker = state.brokers.get(&state.requests[&reference].broker)?;
            (!broker.email.is_empty()).then(|| Unsent {
                sender: person::for_broker(profile, &broker.name).email,
                to: broker.email.clone(),
                broker: broker.name.clone(),
                reference,
                label,
                subject,
                body,
            })
        })
        .collect()
}

/// Record a first letter as sent: the clock starts now (tracker.mark_sent for one reference).
pub fn mark_sent(state: &mut State, reference: &str, now: i64) -> Result<(), Oops> {
    let request = state.requests.get_mut(reference).ok_or_else(|| Oops::new(format!("No request with reference {reference}.")))?;
    let form = request.by_form();
    request.become_(RequestState::Sent)?;
    if request.sent_at == 0 {
        request.sent_at = now;
    }
    request.due_at = now + laws::deadline_days(&request.law) * clock::DAY;
    let due = clock::day(request.due_at);
    request.log(&format!("{}. They have until {due}.", if form { "Form submitted" } else { "Sent" }), now);
    state.mail.retain(|m| m.reference != reference);
    Ok(())
}

/// The server said the address does not exist: the broker's form if it has one, otherwise the address is dead.
pub fn mark_bounced(state: &mut State, reference: &str, to: &str, now: i64) -> Result<(), Oops> {
    let profile = state.need_profile()?.clone();
    let broker = state.requests.get(reference).and_then(|r| state.brokers.get(&r.broker)).cloned();
    let request = state.requests.get_mut(reference).ok_or_else(|| Oops::new(format!("No request with reference {reference}.")))?;
    if broker.map(|b| !b.form_url().is_empty()).unwrap_or(false) {
        request.become_(RequestState::Form)?;
        request.via = Some("form".into());
        request.body = templates::form_text(&profile, &request.law, reference);
    } else {
        request.become_(RequestState::Bounced)?;
    }
    request.log(&format!("Bounced: {to} does not exist."), now);
    state.mail.retain(|m| m.reference != reference);
    Ok(())
}

/// Leave brokers out: never written to, and a letter written but not sent is thrown away (roster.skip_brokers).
pub fn skip(state: &mut State, broker_key: &str, undo: bool) {
    if undo {
        state.skip.retain(|k| k != broker_key);
        return;
    }
    if !state.skip.iter().any(|k| k == broker_key) {
        state.skip.push(broker_key.to_string());
        state.skip.sort();
    }
    state.requests.retain(|_, r| !(r.broker == broker_key && r.state == RequestState::Draft && r.sent_at == 0));
}

#[derive(Debug, Serialize)]
pub struct Status {
    pub you: String,
    pub brokers_known: usize,
    pub brokers_with_email: usize,
    pub requests: usize,
    pub by_state: BTreeMap<RequestState, usize>,
    pub overdue: usize,
    pub waiting_to_send: usize,
    pub note: &'static str,
}

pub fn status(state: &State, now: i64) -> Status {
    let mut by_state = BTreeMap::new();
    for r in state.requests.values() {
        *by_state.entry(r.state).or_insert(0) += 1;
    }
    Status {
        you: state.profile.as_ref().map(|p| p.name.clone()).unwrap_or_default(),
        brokers_known: state.brokers.len(),
        brokers_with_email: state.brokers.values().filter(|b| !b.email.is_empty()).count(),
        requests: state.requests.len(),
        by_state,
        overdue: state
            .requests
            .values()
            .filter(|r| matches!(r.state, RequestState::Sent | RequestState::Acknowledged | RequestState::Answered) && r.due_at != 0 && r.due_at < now)
            .count(),
        waiting_to_send: unsent(state).len(),
        note: "A sent letter is not a deletion. \"Done\" means the broker said so.",
    }
}

#[derive(Debug, Serialize)]
pub struct Row {
    pub reference: String,
    pub sent: String,
    pub due: String,
    pub state: RequestState,
    pub state_words: &'static str,
    pub company: String,
    pub to: String,
}

/// Every request on one line, by company, then by when the letter went (tracker.listing, without paging).
pub fn listing(state: &State, text: &str) -> Vec<Row> {
    let want = text.trim().to_lowercase();
    let company = |r: &Request| state.brokers.get(&r.broker).map(|b| b.name.clone()).unwrap_or_else(|| r.broker.clone());
    let mut rows: Vec<&Request> = state.requests.values().filter(|r| company(r).to_lowercase().contains(&want)).collect();
    rows.sort_by_key(|r| (company(r).to_lowercase(), r.sent_at, r.reference.clone()));
    rows.into_iter()
        .map(|r| Row {
            reference: r.reference.clone(),
            sent: if r.sent_at != 0 { clock::day(r.sent_at) } else { String::new() },
            due: if r.due_at != 0 { clock::day(r.due_at) } else { String::new() },
            state: r.state,
            state_words: r.state.words(),
            company: company(r),
            to: state.brokers.get(&r.broker).map(|b| b.email.clone()).unwrap_or_default(),
        })
        .collect()
}

/// Your details changed: every letter not yet gone out is written again from them (tracker.redraft).
pub fn redraft(store: &Store, state: &mut State, now: i64) -> Result<usize, Oops> {
    let profile = state.need_profile()?.clone();
    let law = person::law_of(&profile);
    let mut done = 0;
    let refs: Vec<String> = state.requests.keys().cloned().collect();
    for reference in refs {
        let request = &state.requests[&reference];
        if request.sent_at != 0 || !matches!(request.state, RequestState::Draft | RequestState::Form) {
            continue;
        }
        let Some(broker) = state.brokers.get(&request.broker).cloned() else { continue };
        if !broker.covers(&profile.place) {
            state.requests.remove(&reference);
            continue;
        }
        let form = request.by_form();
        let mine = person::for_broker(&profile, &broker.name);
        let (subject, body) = if form {
            (format!("{} [{}]", laws::law_name(law), reference), templates::form_text(&mine, law, &reference))
        } else {
            let scope = if request.body.contains(templates::APP_ALL) {
                Scope::AppEverything
            } else if request.broker.starts_with("app-") {
                Scope::AppKeepAccount
            } else {
                Scope::Broker
            };
            templates::first_letter(&mine, &broker.name, law, &reference, scope)
        };
        if (subject.as_str(), body.as_str(), law) == (request.subject.as_str(), request.body.as_str(), request.law.as_str()) {
            continue;
        }
        let draft = if form { None } else { Some(outbox::write_draft(store, &mine.email, &broker.email, &subject, &body, &reference, "request")?) };
        let request = state.requests.get_mut(&reference).unwrap();
        request.law = law.to_string();
        request.subject = subject;
        request.body = body;
        if draft.is_some() {
            request.draft = draft;
        }
        request.log("Written again with your new details.", now);
        done += 1;
    }
    Ok(done)
}
