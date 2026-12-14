//! The letters: first requests, form text and reminders (templates.py).

use crate::{clock, laws, person, person::Profile, Oops};

pub const BROKER_ASK: &str = "This request covers all records you hold about me, not just a single listing. Please locate only records matching me and the details below; do not affect people who share my name. Delete matching personal information, opt me out of its sale or sharing, and keep only the minimum suppression record needed to prevent re-listing. If you hold no matching record, please confirm that.";
pub const APP_KEEP: &str = "I am limiting this request. I hold or may hold an account with you, and I am not asking you to close it or to delete what I keep in it. Please apply the request above to the personal information you hold about me outside that account, such as information obtained from other companies, from other websites and apps, or from other people, and to any sale, sharing or use of my personal information for targeted advertising. If you hold nothing of that kind, please confirm that.";
pub const APP_ALL: &str = "This request covers everything: any account registered to the email address below, everything in it, and any other personal information you hold about me. I understand that this closes the account and cannot be undone. If you need me to confirm it from inside the account, tell me how.";

pub fn where_(profile: &Profile) -> String {
    [&profile.city, &profile.region, &profile.country].iter().filter(|s| !s.is_empty()).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
}

pub fn details(profile: &Profile) -> Vec<String> {
    let location = where_(profile);
    let emails = person::lookup_emails(profile);
    let mut out = vec![format!("  Full legal name: {}", profile.name), format!("  Email address: {}", emails[0])];
    out.extend(emails[1..].iter().map(|a| format!("  Other email address: {a}")));
    if !location.is_empty() {
        out.push(format!("  Location (no street address): {location}"));
    }
    out
}

/// Which closing paragraph a first letter carries: a broker, or a platform where you keep or close the account.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scope {
    Broker,
    AppKeepAccount,
    AppEverything,
}

pub fn first_letter(profile: &Profile, broker_name: &str, law: &str, reference: &str, scope: Scope) -> (String, String) {
    let subject = format!("{} from {} [{}]", laws::law_name(law), profile.name, reference);
    let mut parts = vec![
        format!("To the privacy contact at {broker_name},"),
        format!("I am {}. This is my own request about my own personal information.", profile.name),
        laws::law_text(law).to_string(),
        match scope {
            Scope::Broker => BROKER_ASK,
            Scope::AppKeepAccount => APP_KEEP,
            Scope::AppEverything => APP_ALL,
        }
        .to_string(),
        format!("Details, provided only so that you can locate my records:\n{}", details(profile).join("\n")),
    ];
    let note = person::reply_only_note(profile);
    if !note.is_empty() {
        parts.push(note);
    }
    parts.push("Please reply to this address with confirmation of the action taken and the date it was completed, or the specific reason any part of this request is declined. Please do not use these details for any purpose other than processing this request.".into());
    parts.push(format!("Reference {reference}."));
    parts.push(profile.name.clone());
    (subject, parts.join("\n\n"))
}

pub fn form_text(profile: &Profile, law: &str, reference: &str) -> String {
    format!(
        "{} Please locate only records matching me; do not affect people who share my name. Reference {}. {}",
        laws::law_text(law),
        reference,
        profile.name
    )
}

/// `answered` is false for a request in state "sent" (no answer at all), true once they acknowledged it.
pub fn reminder_letter(profile: &Profile, broker_name: &str, subject: &str, reference: &str, sent_at: i64, no_answer: bool, now: i64) -> (String, String) {
    let days = ((now - sent_at).div_euclid(clock::DAY)).max(1);
    (
        format!("Re: {subject}"),
        [
            format!("To the privacy contact at {broker_name},"),
            format!(
                "I sent you a privacy request on {} (reference {}). That was {} days ago{}",
                clock::day(sent_at),
                reference,
                days,
                if no_answer { " and I have no answer." } else { ", and you have not confirmed that it was carried out." }
            ),
            "Please act on it now and confirm the action taken and the date, or state the specific reason any part is declined. If you hold no record matching the details in that request, a reply saying so settles it.".into(),
            profile.name.clone(),
        ]
        .join("\n\n"),
    )
}

pub fn final_notice(profile: &Profile, broker_name: &str, law: &str, subject: &str, reference: &str, sent_at: i64, now: i64) -> Result<(String, String), Oops> {
    let (regulator, how) = laws::regulator(law);
    if regulator.is_empty() {
        return Err(Oops::new(how));
    }
    let deadline = clock::day(now + laws::NOTICE_DAYS * clock::DAY);
    Ok((
        format!("Re: {subject}"),
        [
            format!("To the privacy contact at {broker_name},"),
            format!("This concerns my privacy request {reference} of {}. You have declined it again.", clock::day(sent_at)),
            format!("I would like to settle this with you directly. Please act on the request, or reply with a way to verify it that I can complete by email, by {deadline}."),
            format!("If the request is still refused after that date, I will file a complaint about this refusal with {regulator} and will include this request and your replies."),
            "If you hold no record matching the details I provided, a reply saying so settles this request.".into(),
            profile.name.clone(),
        ]
        .join("\n\n"),
    ))
}
