//! Email and web addresses, read the way registries write them (addresses.py).

use regex::Regex;
use std::sync::LazyLock;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap());

/// The first address in a value, lower case, or "".
pub fn clean_email(value: &str) -> String {
    // The regex crate has no look-behind; matches start at the beginning of a run of address letters anyway,
    // because the leftmost match is taken and the run is greedy from its first letter.
    EMAIL.find(value).map(|m| m.as_str().to_lowercase()).unwrap_or_default()
}

pub fn email_domain(address: &str) -> String {
    let found = clean_email(address);
    found.rsplit_once('@').map(|(_, d)| d.to_string()).unwrap_or_default()
}

pub fn web_address(value: &str) -> String {
    let mut url = value.trim().trim_end_matches([';', ',', '.']).to_string();
    let scheme = Regex::new(r"(?i)^https?://").unwrap();
    let bare = Regex::new(r#"^[A-Za-z0-9][A-Za-z0-9.-]*\.[A-Za-z]{2,}(?:[/?#][^\s"<>]*)?$"#).unwrap();
    if !url.is_empty() && !scheme.is_match(&url) && bare.is_match(&url) {
        url = format!("https://{url}");
    }
    if Regex::new(r#"(?i)^https?://[^\s"<>]+$"#).unwrap().is_match(&url) {
        url
    } else {
        String::new()
    }
}

/// Where the broker takes privacy requests: its privacy page, or failing that its website. Always https.
pub fn form_url(rights_url: &str, website: &str) -> String {
    let url = match web_address(rights_url) {
        u if !u.is_empty() => u,
        _ => web_address(website),
    };
    Regex::new(r"(?i)^http://").unwrap().replace(&url, "https://").into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        assert_eq!(clean_email("Privacy <Privacy@Acme.Example>;"), "privacy@acme.example");
        assert_eq!(web_address("www.acme.com;"), "https://www.acme.com");
        assert_eq!(form_url("", "http://acme.com"), "https://acme.com");
        assert_eq!(web_address("not a url"), "");
    }
}
