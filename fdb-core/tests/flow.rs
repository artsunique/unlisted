//! Writing letters, state transitions, saving and sending, in a throwaway folder.

use fdb_core::mailer::{self, Mailer, Outgoing, SendError};
use fdb_core::person::{self, ProfileInput};
use fdb_core::state::{RequestState, State};
use fdb_core::storage::Store;
use fdb_core::{brokers, clock, tracker, Oops};
use std::collections::BTreeMap;
use std::time::Duration;

const NOW: i64 = 1_800_000_000;

fn me(place: &str) -> person::Profile {
    person::set_profile(&ProfileInput { name: "Max Mustermann".into(), email: "max@example.com".into(), city: "Berlin".into(), country: "Germany".into(), place: place.into(), ..Default::default() }).unwrap()
}

fn broker(name: &str, email: &str, only: &[&str]) -> brokers::Broker {
    brokers::Broker { name: name.into(), email: email.into(), website: "https://example.com".into(), only: only.iter().map(|s| s.to_string()).collect(), ..Default::default() }
}

fn setup() -> (tempfile::TempDir, Store, State) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let mut state = State { profile: Some(me("eu")), ..Default::default() };
    let list: BTreeMap<String, brokers::Broker> = [
        ("ca-1", broker("Alpha Data", "privacy@alpha.example", &[])),
        ("ca-2", broker("Beta Leads", "dead@beta.example", &[])),
        ("ca-3", broker("Gamma Only US", "p@gamma.example", &["us_other"])),
        ("ca-4", broker("Delta No Mail", "", &[])),
        ("more-eu", broker("Epsilon EU", "dpo@epsilon.example", &["eu"])),
        ("app-x", broker("Zeta Social", "dpo@zeta.example", &[])),
    ]
    .into_iter()
    .map(|(k, b)| (k.to_string(), b))
    .collect();
    tracker::load_brokers(&mut state, list);
    (dir, store, state)
}

#[test]
fn letters_go_only_to_brokers_that_may_be_written_to() {
    let (_dir, store, mut state) = setup();
    let made = tracker::prepare(&store, &mut state, 20, "", None, NOW).unwrap();
    let names: Vec<String> = made.iter().map(|r| state.brokers[&state.requests[r].broker].name.clone()).collect();
    assert_eq!(names, ["Alpha Data", "Beta Leads", "Epsilon EU"]); // not US-only, not without email, no platform unasked
    for reference in &made {
        let r = &state.requests[reference];
        assert_eq!(r.state, RequestState::Draft);
        assert_eq!(r.law, "gdpr");
        assert!(r.subject.ends_with(&format!("[{reference}]")));
        let draft = std::fs::read_to_string(r.draft.as_ref().unwrap()).unwrap();
        assert!(draft.contains(&r.body));
    }
    // Asked once is asked: a second run writes nothing new.
    assert!(tracker::prepare(&store, &mut state, 20, "", None, NOW).unwrap().is_empty());
    // A platform only when named.
    assert_eq!(tracker::prepare(&store, &mut state, 20, "zeta", None, NOW).unwrap().len(), 1);
}

#[test]
fn limit_and_region() {
    let (_dir, store, mut state) = setup();
    assert_eq!(tracker::prepare(&store, &mut state, 1, "", None, NOW).unwrap().len(), 1);
    let europe = tracker::prepare(&store, &mut state, 20, "", Some("Europe"), NOW).unwrap();
    assert_eq!(europe.len(), 1);
    assert_eq!(state.brokers[&state.requests[&europe[0]].broker].name, "Epsilon EU");
}

#[test]
fn state_machine() {
    use RequestState::*;
    assert!(Draft.can_become(Sent));
    assert!(Draft.can_become(Bounced));
    assert!(Sent.can_become(Done));
    assert!(!Draft.can_become(Done));
    assert!(!Sent.can_become(Draft));
    assert!(!Done.can_become(Sent));

    let (_dir, store, mut state) = setup();
    let made = tracker::prepare(&store, &mut state, 1, "alpha", None, NOW).unwrap();
    let reference = &made[0];
    tracker::mark_sent(&mut state, reference, NOW).unwrap();
    let r = &state.requests[reference];
    assert_eq!(r.state, Sent);
    assert_eq!(r.sent_at, NOW);
    assert_eq!(r.due_at, NOW + 30 * clock::DAY); // GDPR: laws.DEADLINE_DAYS
    assert!(r.log.last().unwrap().contains("They have until 2027-02-14"));
    assert!(tracker::mark_sent(&mut state, reference, NOW).is_err(), "sent twice");
    assert!(tracker::unsent(&state).is_empty());
}

#[test]
fn bounce_goes_to_the_form_or_dead() {
    let (_dir, store, mut state) = setup();
    let made = tracker::prepare(&store, &mut state, 20, "beta", None, NOW).unwrap();
    tracker::mark_bounced(&mut state, &made[0], "dead@beta.example", NOW).unwrap();
    let r = &state.requests[&made[0]];
    assert_eq!(r.state, RequestState::Form); // it has a website, so its form is the way in
    assert!(r.by_form());
}

#[test]
fn save_and_load_round_trip_keeps_unknown_fields() {
    let (dir, store, mut state) = setup();
    tracker::prepare(&store, &mut state, 20, "", None, NOW).unwrap();
    state.extra.insert("lists".into(), serde_json::json!("abc123"));
    store.save(&state).unwrap();
    store.save(&state).unwrap();
    assert!(dir.path().join("state.bak").exists());
    let back = store.load().unwrap();
    assert_eq!(back, state);
    assert_eq!(back.extra["lists"], "abc123");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(dir.path().join("state.json")).unwrap().permissions().mode() & 0o777, 0o600);
    }
}

#[test]
fn reads_a_python_state_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("state.json"),
        r#"{"profile": {"name": "Max", "email": "max@example.com", "city": "", "region": "", "country": "", "place": "eu"},
            "brokers": {"ca-1": {"name": "Alpha", "email": "a@alpha.example", "website": "", "rights_url": "", "source": "california registry"}},
            "requests": {"req-00000001": {"ref": "req-00000001", "broker": "ca-1", "law": "gdpr", "state": "acknowledged", "subject": "s", "body": "b",
                         "sent_at": 1, "due_at": 2, "answers": [], "their_ref": "T-1", "log": ["2026-12-01  Sent."]}},
            "mail": [], "lists": "x", "skip": []}"#,
    )
    .unwrap();
    let state = Store::open(dir.path()).unwrap().load().unwrap();
    assert_eq!(state.requests["req-00000001"].state, RequestState::Acknowledged);
    assert_eq!(state.requests["req-00000001"].extra["their_ref"], "T-1");
}

#[test]
fn damaged_state_is_never_a_fresh_start() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("state.json"), "{ cut sho").unwrap();
    let err = Store::open(dir.path()).unwrap().load().unwrap_err();
    assert!(err.0.contains("damaged"));
}

#[test]
fn one_run_at_a_time() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let held = store.lock(Duration::from_millis(0)).unwrap();
    assert!(store.lock(Duration::from_millis(300)).is_err());
    drop(held);
    assert!(store.lock(Duration::from_millis(0)).is_ok());
}

#[test]
fn skip_throws_away_unsent_letters() {
    let (_dir, store, mut state) = setup();
    tracker::prepare(&store, &mut state, 20, "", None, NOW).unwrap();
    tracker::skip(&mut state, "ca-1", false);
    assert!(state.requests.values().all(|r| r.broker != "ca-1"));
    assert!(tracker::prepare(&store, &mut state, 20, "alpha", None, NOW).unwrap().is_empty());
}

#[test]
fn new_details_rewrite_unsent_letters() {
    let (_dir, store, mut state) = setup();
    let made = tracker::prepare(&store, &mut state, 20, "alpha", None, NOW).unwrap();
    state.profile = Some(me("uk"));
    assert_eq!(tracker::redraft(&store, &mut state, NOW).unwrap(), 1);
    assert_eq!(state.requests[&made[0]].law, "uk_gdpr");
}

/// A fake mail server: refuses one address, and stops at a sending limit after `limit` emails.
struct Fake {
    sent: Vec<String>,
    limit: usize,
}

impl Mailer for Fake {
    fn send(&mut self, mail: &Outgoing) -> Result<String, SendError> {
        if mail.to.starts_with("dead@") {
            return Err(SendError::Bounced("550 5.1.1 no such user".into()));
        }
        if self.sent.len() >= self.limit {
            return Err(SendError::Limit("421 too many messages".into()));
        }
        self.sent.push(mail.to.to_string());
        Ok(format!("<{}@example.com>", self.sent.len()))
    }
}

#[test]
fn sending_records_each_email_at_once_and_never_twice() {
    let (_dir, store, mut state) = setup();
    tracker::prepare(&store, &mut state, 20, "", None, NOW).unwrap();
    let mut server = Fake { sent: vec![], limit: 1 };
    let report = mailer::send_all(&store, &mut state, &mut server, 20, Duration::ZERO).unwrap();
    assert_eq!(report.sent.len(), 1);
    assert_eq!(report.bounced.len(), 1);
    assert!(report.stopped.contains("limits how many emails"), "{}", report.stopped);
    // What went is on disk already, so a crash now loses nothing.
    let saved = store.load().unwrap();
    assert_eq!(saved.requests.values().filter(|r| r.state == RequestState::Sent).count(), 1);
    assert_eq!(saved.requests.values().filter(|r| r.state == RequestState::Form).count(), 1);
    // The next run sends only the rest.
    server.limit = 10;
    let report = mailer::send_all(&store, &mut state, &mut server, 20, Duration::ZERO).unwrap();
    assert_eq!(report.sent.len(), 1);
    assert_eq!(server.sent, ["privacy@alpha.example", "dpo@epsilon.example"]);
    assert!(tracker::unsent(&state).is_empty());
}

#[test]
fn twenty_per_run() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let mut state = State { profile: Some(me("eu")), ..Default::default() };
    tracker::load_brokers(&mut state, (0..30).map(|i| (format!("ca-{i}"), broker(&format!("Broker {i:02}"), &format!("p{i}@b.example"), &[]))).collect());
    assert_eq!(tracker::prepare(&store, &mut state, tracker::BATCH, "", None, NOW).unwrap().len(), 20);
    tracker::prepare(&store, &mut state, tracker::BATCH, "", None, NOW).unwrap();
    let mut server = Fake { sent: vec![], limit: 100 };
    assert_eq!(mailer::send_all(&store, &mut state, &mut server, tracker::BATCH, Duration::ZERO).unwrap().sent.len(), 20);
}

#[test]
fn smtp_presets() {
    let s = mailer::SmtpSettings::default();
    assert_eq!(s.resolve("me@gmail.com").unwrap(), ("smtp.gmail.com".into(), 587, "me@gmail.com".into()));
    assert_eq!(s.resolve("me@icloud.com").unwrap().0, "smtp.mail.me.com");
    assert!(s.resolve("me@outlook.com").is_err());
    assert!(s.resolve("me@unknown.example").is_err());
    let own = mailer::SmtpSettings { host: "mail.example.org".into(), port: 465, user: "login".into() };
    assert_eq!(own.resolve("me@unknown.example").unwrap(), ("mail.example.org".into(), 465, "login".into()));
    let _: Option<Oops> = None;
}

#[test]
fn send_page_lists_waiting_letters() {
    let (_dir, store, mut state) = setup();
    tracker::prepare(&store, &mut state, 20, "", None, NOW).unwrap();
    let page = fdb_core::outbox::send_page(&state);
    assert!(page.contains("<h1>3 letters to send</h1>"));
    assert!(page.contains("mailto:privacy%40alpha.example"));
    let path = fdb_core::outbox::write_send_page(&store, &state).unwrap();
    assert!(path.ends_with("send.html"));
}
