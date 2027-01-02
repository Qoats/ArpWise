//! MAC vendor lookup from the IEEE OUI registry.
//!
//! The registry is not bundled: `update_vendors` downloads the public IEEE
//! `oui.csv` once and caches it in the config folder.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::config::config_dir;

const OUI_URL: &str = "https://standards-oui.ieee.org/oui/oui.csv";
pub const PRIVATE_MAC: &str = "Adresse privée (aléatoire)";

fn cache() -> &'static Mutex<Option<HashMap<String, String>>> {
    static CACHE: OnceLock<Mutex<Option<HashMap<String, String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn oui_file() -> std::path::PathBuf {
    config_dir().join("oui.csv")
}

/// Uppercase hexadecimal digits of a MAC address, without separators.
fn hex_digits(mac: &str) -> String {
    mac.chars()
        .filter(char::is_ascii_hexdigit)
        .collect::<String>()
        .to_uppercase()
}

/// True if the "locally administered" bit is set (phones randomise MACs).
pub fn is_randomized(mac: &str) -> bool {
    let hex = hex_digits(mac);
    hex.len() >= 2 && u8::from_str_radix(&hex[..2], 16).is_ok_and(|b| b & 0x02 != 0)
}

/// Parse an IEEE OUI registry. Assignments are MA-L (6 hex digits, /24),
/// MA-M (7 hex digits, /28) or MA-S (9 hex digits, /36).
fn parse_registry(raw: &str) -> HashMap<String, String> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(raw.as_bytes());
    let mut table = HashMap::new();
    for record in reader.records().flatten() {
        let (Some(assignment), Some(organization)) = (record.get(1), record.get(2)) else {
            continue;
        };
        let key: String = assignment
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_uppercase();
        let organization = organization.trim();
        if matches!(key.len(), 6 | 7 | 9) && !organization.is_empty() {
            table.insert(key, organization.to_string());
        }
    }
    table
}

/// Longest-prefix lookup: MA-S first, then MA-M, then MA-L.
fn lookup_registry(table: &HashMap<String, String>, mac: &str) -> Option<String> {
    let hex = hex_digits(mac);
    for length in [9, 7, 6] {
        if let Some(vendor) = hex.get(..length).and_then(|prefix| table.get(prefix)) {
            return Some(vendor.clone());
        }
    }
    None
}

pub fn has_vendor_database() -> bool {
    oui_file().exists()
}

/// Vendor name for a MAC, or an empty string if unknown.
pub fn lookup_vendor(mac: &str) -> String {
    if is_randomized(mac) {
        return PRIVATE_MAC.to_string();
    }

    let mut guard = cache().lock().unwrap();
    let table = guard.get_or_insert_with(|| {
        std::fs::read_to_string(oui_file())
            .map(|raw| parse_registry(&raw))
            .unwrap_or_default()
    });
    lookup_registry(table, mac).unwrap_or_default()
}

/// Download the IEEE registry. Returns the number of entries.
pub fn update_vendors() -> Result<usize, String> {
    let raw = ureq::get(OUI_URL)
        .header("User-Agent", concat!("ArpWise/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|e| format!("Téléchargement impossible : {e}"))?
        .body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("Téléchargement impossible : {e}"))?;

    let table = parse_registry(&raw);
    if table.len() < 1000 {
        return Err("Fichier OUI reçu invalide ou incomplet.".into());
    }
    std::fs::write(oui_file(), &raw).map_err(|e| e.to_string())?;
    let count = table.len();
    *cache().lock().unwrap() = Some(table);
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_randomized_macs() {
        assert!(is_randomized("da:a1:19:00:00:00"));
        assert!(!is_randomized("3c:22:fb:00:00:00"));
    }

    #[test]
    fn parses_registry_rows() {
        let raw = "Registry,Assignment,Organization Name,Organization Address\n\
                   MA-L,3C22FB,\"Acme, Inc.\",Somewhere\n";
        let table = parse_registry(raw);
        assert_eq!(table.get("3C22FB").map(String::as_str), Some("Acme, Inc."));
    }

    #[test]
    fn matches_longer_registry_prefixes() {
        let raw = "Registry,Assignment,Organization Name,Organization Address\n\
                   MA-L,3C22FB,\"Acme, Inc.\",Somewhere\n\
                   MA-M,3C22FB1,Acme Mobile,Somewhere\n\
                   MA-S,3C22FB123,Acme Tiny,Somewhere\n";
        let table = parse_registry(raw);
        assert_eq!(
            lookup_registry(&table, "3c:22:fb:aa:bb:cc").as_deref(),
            Some("Acme, Inc.")
        );
        assert_eq!(
            lookup_registry(&table, "3c:22:fb:1a:bb:cc").as_deref(),
            Some("Acme Mobile")
        );
        assert_eq!(
            lookup_registry(&table, "3c:22:fb:12:3b:cc").as_deref(),
            Some("Acme Tiny")
        );
    }
}
