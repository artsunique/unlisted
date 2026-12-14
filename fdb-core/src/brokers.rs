//! The broker list shipped with the Python tool (brokers.json and more_brokers.json), read with serde
//! and reduced to one entry per company the way registry.usable() does.

use crate::{addresses, laws};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const BUNDLED_BROKERS: &str = include_str!("../data/brokers.json");
pub const BUNDLED_MORE: &str = include_str!("../data/more_brokers.json");

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Broker {
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub website: String,
    #[serde(default)]
    pub rights_url: String,
    #[serde(default)]
    pub source: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub business: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_as: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export_url: Option<String>,
    /// Fields this port does not know yet are kept as they are.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Broker {
    pub fn form_url(&self) -> String {
        addresses::form_url(&self.rights_url, &self.website)
    }
    /// Whether someone living in `place` may be written to by this broker ("only" lists the places it holds).
    pub fn covers(&self, place: &str) -> bool {
        self.only.is_empty() || self.only.iter().any(|p| p == place)
    }
    /// The broad regions this broker's "only" list falls into; empty for "Region unspecified".
    pub fn regions(&self) -> Vec<&'static str> {
        laws::BROKER_REGIONS
            .iter()
            .filter(|(_, places)| self.only.iter().any(|p| places.contains(&p.as_str())))
            .map(|(name, _)| *name)
            .collect()
    }
}

#[derive(Debug, Deserialize)]
struct BundledList {
    brokers: BTreeMap<String, Broker>,
}

#[derive(Debug, Default, Deserialize)]
struct Found {
    #[serde(default)]
    email: String,
    #[serde(default)]
    rights_url: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct Corrections {
    #[serde(default)]
    dead: HashMap<String, serde_json::Value>,
    #[serde(default)]
    found: HashMap<String, Found>,
    #[serde(default)]
    left_out: HashMap<String, serde_json::Value>,
}

/// Parse a brokers.json text (every entry, copies marked with same_as included).
pub fn parse_list(text: &str) -> Result<BTreeMap<String, Broker>, serde_json::Error> {
    Ok(serde_json::from_str::<BundledList>(text)?.brokers)
}

pub fn parse_corrections(text: &str) -> Result<Corrections, serde_json::Error> {
    serde_json::from_str(text)
}

/// registry.designated: Oregon's opt-out address wins unless it is another department's; otherwise the first listed.
fn designated(listed: &[(String, String)]) -> String {
    let dept = regex::Regex::new(r"account|billing|sales|tax").unwrap();
    for (registry, address) in listed {
        if registry == "or" && !dept.is_match(&address.split('@').next().unwrap_or("").to_lowercase()) {
            return address.clone();
        }
    }
    listed.first().map(|(_, a)| a.clone()).unwrap_or_default()
}

/// One entry per company: copies (same_as) folded in, dead addresses dropped, "found" addresses filled in,
/// "left_out" companies removed. Port of registry.usable().
pub fn usable(brokers: &BTreeMap<String, Broker>, fixes: &Corrections) -> BTreeMap<String, Broker> {
    let dead: HashSet<String> = fixes.dead.keys().map(|a| a.to_lowercase()).collect();
    let mut copies: HashMap<&str, Vec<&str>> = HashMap::new();
    for (key, b) in brokers {
        if let Some(same) = &b.same_as {
            copies.entry(same.as_str()).or_default().push(key.as_str());
        }
    }
    let mut out = BTreeMap::new();
    for (key, broker) in brokers {
        if broker.same_as.is_some() || fixes.left_out.contains_key(key) {
            continue;
        }
        let mut b = broker.clone();
        if !b.email.is_empty() {
            let listed: Vec<(String, String)> = std::iter::once(key.as_str())
                .chain(copies.get(key.as_str()).into_iter().flatten().copied())
                .filter_map(|k| {
                    let e = &brokers[k].email;
                    (!e.is_empty() && !dead.contains(&e.to_lowercase())).then(|| (k.split('-').next().unwrap_or("").to_string(), e.clone()))
                })
                .collect();
            b.email = designated(&listed);
        }
        out.insert(key.clone(), b);
    }
    for (key, fix) in &fixes.found {
        let email = addresses::clean_email(&fix.email);
        let page = addresses::web_address(&fix.rights_url);
        if let Some(b) = out.get_mut(key) {
            if b.email.is_empty() && (!email.is_empty() || !page.is_empty()) && !dead.contains(&email) {
                if !email.is_empty() {
                    b.email = email;
                }
                if !page.is_empty() {
                    b.rights_url = page;
                }
            }
        }
    }
    out
}

/// The list shipped with this build.
pub fn bundled() -> BTreeMap<String, Broker> {
    let all = parse_list(BUNDLED_BROKERS).expect("bundled brokers.json");
    let fixes = parse_corrections(BUNDLED_MORE).expect("bundled more_brokers.json");
    usable(&all, &fixes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_list_reads() {
        let list = bundled();
        assert!(list.len() > 900, "{}", list.len());
        assert!(list.values().all(|b| b.same_as.is_none()));
        assert!(list.values().filter(|b| !b.email.is_empty()).count() > 500);
        assert!(list.keys().any(|k| k.starts_with("more-")));
        assert!(list.values().any(|b| b.regions().contains(&"Europe")));
    }
}
