//! The letters fdb-core writes, compared with what the Python tool writes for the same test profiles.
//! Regenerate the fixture with: python3 -I tools/python_fixtures.py <path to the Python src folder>

use fdb_core::person::{self, Profile, ProfileInput};
use fdb_core::templates::{self, Scope};
use fdb_core::{brokers, outbox};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/python_letters.json")).unwrap()
}

fn profile(case: &Value) -> Profile {
    serde_json::from_value(case["profile"].clone()).unwrap()
}

/// Header lines unfolded, so Python's and ours can be compared whatever the line breaks.
fn unfold(eml: &str) -> (Vec<String>, String) {
    let (head, body) = eml.split_once("\n\n").unwrap();
    let mut lines: Vec<String> = Vec::new();
    for line in head.lines() {
        if line.starts_with(' ') {
            lines.last_mut().unwrap().push_str(line);
        } else {
            lines.push(line.to_string());
        }
    }
    (lines.into_iter().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect(), body.to_string())
}

#[test]
fn every_letter_matches_python() {
    let data = fixture();
    let reference = data["ref"].as_str().unwrap();
    let broker = data["broker"]["name"].as_str().unwrap();
    let app = data["app"]["name"].as_str().unwrap();
    let cases = data["cases"].as_array().unwrap();
    assert!(cases.len() >= 40);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let me = profile(case);
        let law = case["law"].as_str().unwrap();
        assert_eq!(law, person::law_of(&me), "{id}: law");
        let (subject, body) = match case["kind"].as_str().unwrap() {
            "first" => templates::first_letter(&person::for_broker(&me, broker), broker, law, reference, Scope::Broker),
            "app_keep" => templates::first_letter(&person::for_broker(&me, app), app, law, reference, Scope::AppKeepAccount),
            "app_all" => templates::first_letter(&person::for_broker(&me, app), app, law, reference, Scope::AppEverything),
            "form" => (String::new(), templates::form_text(&me, law, reference)),
            "reminder" => {
                let r = &case["request"];
                templates::reminder_letter(
                    &me,
                    broker,
                    r["subject"].as_str().unwrap(),
                    r["ref"].as_str().unwrap(),
                    r["sent_at"].as_i64().unwrap(),
                    r["state"] == "sent",
                    case["now"].as_i64().unwrap(),
                )
            }
            other => panic!("unknown kind {other}"),
        };
        assert_eq!(subject, case["subject"].as_str().unwrap(), "{id}: subject");
        assert_eq!(body, case["body"].as_str().unwrap(), "{id}: body");

        if let Some(eml) = case["eml"].as_str() {
            let sender = case["sender"].as_str().unwrap();
            assert_eq!(person::for_broker(&me, broker).email, sender, "{id}: sender");
            let ours = outbox::make_eml(sender, data["broker"]["email"].as_str().unwrap(), &subject, &body);
            let (our_head, our_body) = unfold(&ours);
            let (py_head, py_body) = unfold(eml);
            assert_eq!(our_body, py_body, "{id}: eml body");
            if subject.is_ascii() {
                assert_eq!(our_head, py_head, "{id}: eml headers");
            } else {
                // Non-ASCII subjects are encoded (RFC 2047) differently but mean the same; the other headers match.
                let plain = |h: &[String]| h.iter().filter(|l| !l.starts_with("Subject:")).cloned().collect::<Vec<_>>();
                assert_eq!(plain(&our_head), plain(&py_head), "{id}: eml headers");
                assert!(our_head.iter().any(|l| l.starts_with("Subject: =?utf-8?b?")));
            }
        }
    }
}

#[test]
fn setup_normalises_like_python() {
    let data = fixture();
    let py: Profile = profile(&data["cases"][0]);
    let ours = person::set_profile(&ProfileInput {
        name: "Max  Mustermann".into(),
        email: "max@example.com".into(),
        city: "Berlin".into(),
        country: "Germany".into(),
        place: "eu".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(ours, py);

    let alias = data["cases"].as_array().unwrap().iter().find(|c| c["id"] == "gdpr_alias/first").unwrap();
    let ours = person::set_profile(&ProfileInput {
        name: "Max Mustermann".into(),
        email: "max@example.com".into(),
        alias_domain: "@OptOut.Example.com".into(),
        place: "eu".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(ours, profile(alias));
}

#[test]
fn setup_refuses_what_python_refuses() {
    let base = ProfileInput { name: "Max".into(), email: "max@example.com".into(), place: "eu".into(), ..Default::default() };
    assert!(person::set_profile(&ProfileInput { name: "123".into(), ..base.clone() }).is_err());
    assert!(person::set_profile(&ProfileInput { email: "not-an-address".into(), ..base.clone() }).is_err());
    assert!(person::set_profile(&ProfileInput { email2: "MAX@example.com".into(), ..base.clone() }).is_err());
    assert!(person::set_profile(&ProfileInput { place: "mars".into(), ..base.clone() }).is_err());
    assert!(person::set_profile(&ProfileInput { reply_only: true, ..base.clone() }).is_err());
    assert!(person::set_profile(&ProfileInput { alias_domain: "nodot".into(), ..base.clone() }).is_err());
    assert!(person::set_profile(&base).is_ok());
}

#[test]
fn broker_list_matches_python_usable() {
    let data = fixture();
    let ours = brokers::bundled();
    let py = data["usable"]["emails"].as_object().unwrap();
    assert_eq!(ours.len(), data["usable"]["count"].as_u64().unwrap() as usize);
    assert_eq!(ours.values().filter(|b| !b.email.is_empty()).count(), data["usable"]["with_email"].as_u64().unwrap() as usize);
    for (key, email) in py {
        assert_eq!(&ours[key].email, email.as_str().unwrap(), "{key}");
    }
}
