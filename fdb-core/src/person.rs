//! You: the details a letter carries (person.py).

use crate::{laws, Oops};
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub name: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub email2: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alias_domain: String,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub country: String,
    pub place: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reply_only: bool,
}

/// What the setup form sends; validated by [`set_profile`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProfileInput {
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub email2: String,
    #[serde(default)]
    pub reply_only: bool,
    #[serde(default)]
    pub alias_domain: String,
    #[serde(default)]
    pub city: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub country: String,
    pub place: String,
}

fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Checks and normalises the details, as person.set_profile does.
pub fn set_profile(input: &ProfileInput) -> Result<Profile, Oops> {
    let name = squash(&input.name);
    let email = input.email.trim().to_string();
    let alias_domain = input.alias_domain.trim().to_lowercase().trim_start_matches('@').to_string();
    let others: Vec<String> = input.email2.split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
    let email2 = others.join(", ");
    let address = Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").unwrap();
    let domain = Regex::new(r"^([a-z0-9-]+\.)+[a-z]{2,}$").unwrap();
    let checks: [(bool, &str); 6] = [
        (name.chars().any(char::is_alphabetic), "Enter your full legal name as you use it."),
        (std::iter::once(&email).chain(others.iter()).all(|a| address.is_match(a)), "That does not look like an email address."),
        (!others.iter().any(|a| a.to_lowercase() == email.to_lowercase()), "The other email has to be different from the first one."),
        (laws::is_place(&input.place), "Where you live must be one of the listed places."),
        (!email2.is_empty() || !input.reply_only, "An address used only for privacy requests needs the address brokers know as the other email, so they can find you."),
        (alias_domain.is_empty() || domain.is_match(&alias_domain), "That does not look like a domain, such as optout.example.com."),
    ];
    if let Some((_, why)) = checks.iter().find(|(fine, _)| !fine) {
        return Err(Oops::new(*why));
    }
    Ok(Profile {
        name,
        email,
        email2,
        alias_domain,
        city: squash(&input.city),
        region: squash(&input.region),
        country: squash(&input.country),
        place: input.place.clone(),
        reply_only: input.reply_only,
    })
}

pub fn own_emails(email: &str, email2: &str) -> Vec<String> {
    std::iter::once(email)
        .chain(email2.split(','))
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty())
        .collect()
}

/// The addresses a broker is given to find you by; a reply-only mailbox is never one of them.
pub fn lookup_emails(profile: &Profile) -> Vec<String> {
    if profile.reply_only && !profile.email2.is_empty() {
        own_emails("", &profile.email2)
    } else {
        own_emails(&profile.email, &profile.email2)
    }
}

const LEGAL: &[&str] = &[
    "inc", "llc", "ltd", "pty", "limited", "co", "corp", "corporation", "lp", "llp", "plc", "gmbh", "bv", "sa", "and", "its", "the", "of",
    "subsidiaries", "affiliates", "formerly",
];

/// With your own catch-all domain, each broker is written from an address of its own, named after it.
pub fn for_broker(profile: &Profile, broker_name: &str) -> Profile {
    if profile.alias_domain.is_empty() {
        return profile.clone();
    }
    let words_re = Regex::new(r"[a-z0-9]+").unwrap();
    let lower = broker_name.to_lowercase().replace('.', "");
    let words: Vec<&str> = words_re.find_iter(&lower).map(|m| m.as_str()).filter(|w| !LEGAL.contains(w)).take(3).collect();
    let mut local: String = words.join("-").chars().take(40).collect();
    local = local.trim_matches('-').to_string();
    if local.is_empty() {
        local = "broker".into();
    }
    Profile {
        email: format!("{local}@{}", profile.alias_domain),
        email2: lookup_emails(profile).join(", "),
        reply_only: true,
        ..profile.clone()
    }
}

pub fn reply_only_note(profile: &Profile) -> String {
    if !profile.reply_only {
        return String::new();
    }
    format!(
        "I am writing from {}, an address I use only for privacy requests. It is not in your records; please do not add it to them or link it to me, and use it only to reply to this request.",
        profile.email
    )
}

pub fn law_of(profile: &Profile) -> &'static str {
    laws::law_of_place(&profile.place).unwrap_or("policy")
}
