//! Persistent device history: first/last seen and new-device detection.

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::net::Ipv4Addr;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::{config_dir, normalize_mac};
use crate::network::Network;
use crate::scanner::Device;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Entry {
    pub first_seen: String,
    pub last_seen: String,
    pub last_ip: String,
    pub hostname: String,
    pub vendor: String,
}

pub type History = BTreeMap<String, Entry>;

fn read_history(path: &Path) -> io::Result<Option<History>> {
    match File::open(path) {
        Ok(file) => serde_json::from_reader(io::BufReader::new(file))
            .map(Some)
            .map_err(io::Error::from),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn save_history(path: &Path, dir: &Path, history: &History) -> io::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(file.as_file_mut(), history)?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

fn now() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Record a scan for one subnet. The first scan without prior history flags no devices.
pub fn record_scan(network: Network, devices: &[Device]) -> io::Result<(HashSet<String>, History)> {
    record_scan_in(&config_dir(), network, devices)
}

fn record_scan_in(
    config: &Path,
    network: Network,
    devices: &[Device],
) -> io::Result<(HashSet<String>, History)> {
    let dir = config.join("history");
    fs::create_dir_all(&dir)?;
    let stem = format!("{}-{}", network.base_addr(), network.prefix());
    let path = dir.join(format!("{stem}.json"));

    // Keep the lock on a separate file so it survives replacement of the JSON file.
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(format!("{stem}.lock")))?;
    lock.lock()?;

    // A saved history file counts as known history even when it is empty:
    // a first scan that found nothing must not hide the next new device.
    let (mut history, has_history) = match read_history(&path)? {
        Some(history) => (history, true),
        None => {
            let mut legacy = read_history(&config.join("history.json"))?.unwrap_or_default();
            legacy.retain(|_, entry| {
                entry
                    .last_ip
                    .parse::<Ipv4Addr>()
                    .is_ok_and(|ip| network.contains(ip))
            });
            let has_legacy = !legacy.is_empty();
            (legacy, has_legacy)
        }
    };
    let first_run = !has_history;
    let stamp = now();
    let mut new_macs = HashSet::new();

    for device in devices {
        let mac = normalize_mac(&device.mac);
        if !history.contains_key(&mac) && !first_run {
            new_macs.insert(mac.clone());
        }
        let entry = history.entry(mac).or_insert_with(|| Entry {
            first_seen: stamp.clone(),
            ..Entry::default()
        });
        entry.last_seen = stamp.clone();
        entry.last_ip = device.ip.to_string();
        entry.hostname = device.hostname.clone();
        entry.vendor = device.vendor.clone();
    }

    save_history(&path, &dir, &history)?;
    Ok((new_macs, history))
}

/// Known devices that did not answer this time, most recently seen first.
pub fn offline_devices(devices: &[Device], history: &History) -> Vec<(String, Entry)> {
    let online: HashSet<String> = devices.iter().map(|d| normalize_mac(&d.mac)).collect();
    let mut offline: Vec<(String, Entry)> = history
        .iter()
        .filter(|(mac, _)| !online.contains(*mac))
        .map(|(mac, entry)| (mac.clone(), entry.clone()))
        .collect();
    offline.sort_by(|a, b| b.1.last_seen.cmp(&a.1.last_seen));
    offline
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::parse_network;

    fn device(a: u8, b: u8, mac: &str) -> Device {
        Device::new(Ipv4Addr::new(192, 168, a, b), mac.to_string())
    }

    #[test]
    fn records_new_and_offline_devices_within_their_subnet() {
        let config = tempfile::tempdir().unwrap();
        let home = parse_network("192.168.1.0/24").unwrap();
        let work = parse_network("192.168.2.0/24").unwrap();
        let laptop = device(1, 2, "02:00:00:00:00:01");
        let printer = device(1, 3, "02:00:00:00:00:02");
        let (new, _) = record_scan_in(config.path(), home, &[laptop]).unwrap();
        assert!(new.is_empty());

        let (new, history) = record_scan_in(config.path(), work, &[]).unwrap();
        assert!(new.is_empty());
        assert!(history.is_empty());

        let (new, history) =
            record_scan_in(config.path(), home, std::slice::from_ref(&printer)).unwrap();
        assert!(new.contains(&printer.mac));
        let offline = offline_devices(&[printer], &history);
        assert_eq!(offline.len(), 1);
        assert_eq!(offline[0].1.last_ip, "192.168.1.2");
    }

    #[test]
    fn imports_matching_legacy_devices_and_preserves_the_original_file() {
        let config = tempfile::tempdir().unwrap();
        let path = config.path().join("history.json");
        let legacy = History::from([
            ("02:00:00:00:00:01".into(), Entry {
                last_ip: "192.168.1.2".into(),
                first_seen: "2026-01-01T12:00:00".into(),
                ..Entry::default()
            }),
            ("02:00:00:00:00:02".into(), Entry {
                last_ip: "192.168.2.3".into(),
                ..Entry::default()
            }),
        ]);
        let original = serde_json::to_vec(&legacy).unwrap();
        fs::write(&path, &original).unwrap();

        let network = parse_network("192.168.1.0/24").unwrap();
        let (_, history) = record_scan_in(config.path(), network, &[]).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history["02:00:00:00:00:01"].first_seen, "2026-01-01T12:00:00");
        assert_eq!(fs::read(path).unwrap(), original);
    }

    #[test]
    fn flags_new_devices_after_an_empty_history_was_saved() {
        let config = tempfile::tempdir().unwrap();
        let home = parse_network("192.168.1.0/24").unwrap();
        let (new, _) = record_scan_in(config.path(), home, &[]).unwrap();
        assert!(new.is_empty());

        let laptop = device(1, 2, "02:00:00:00:00:01");
        let (new, _) = record_scan_in(config.path(), home, std::slice::from_ref(&laptop)).unwrap();
        assert!(new.contains(&laptop.mac));
    }

    #[test]
    fn reports_a_damaged_history_without_overwriting_it() {
        let config = tempfile::tempdir().unwrap();
        let network = parse_network("192.168.1.0/24").unwrap();
        record_scan_in(config.path(), network, &[]).unwrap();
        let path = config.path().join("history/192.168.1.0-24.json");
        fs::write(&path, b"invalid JSON").unwrap();

        assert!(record_scan_in(config.path(), network, &[]).is_err());
        assert_eq!(fs::read(path).unwrap(), b"invalid JSON");
    }
}
