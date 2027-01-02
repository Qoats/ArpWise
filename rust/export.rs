//! Export scan results to CSV or JSON.

use std::path::Path;

use serde::Serialize;

use crate::labels::{get_label, Labels};
use crate::scanner::Device;

#[derive(Serialize)]
struct Row<'a> {
    ip: String,
    mac: &'a str,
    vendor: &'a str,
    hostname: &'a str,
    label: &'a str,
    latency_ms: Option<f64>,
}

#[derive(Serialize)]
struct CsvRow<'a> {
    ip: &'a str,
    mac: &'a str,
    vendor: String,
    hostname: String,
    label: String,
    latency_ms: Option<f64>,
}

/// Spreadsheet programs treat cells starting with these characters as
/// formulas. Prefix them with an apostrophe so hostnames, vendors or labels
/// coming from the network are always shown as plain text.
fn csv_safe(value: &str) -> String {
    match value.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{value}"),
        _ => value.to_string(),
    }
}

/// Write devices to `path`; the format comes from the file extension.
pub fn export_devices(devices: &[Device], path: &Path, labels: &Labels) -> Result<(), String> {
    let rows: Vec<Row> = devices
        .iter()
        .map(|d| Row {
            ip: d.ip.to_string(),
            mac: &d.mac,
            vendor: &d.vendor,
            hostname: &d.hostname,
            label: get_label(labels, &d.mac),
            latency_ms: d.latency_ms,
        })
        .collect();

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase);

    match extension.as_deref() {
        Some("json") => {
            let json = serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?;
            std::fs::write(path, json).map_err(|e| e.to_string())
        }
        Some("csv") => {
            // UTF-8 BOM so Excel shows accents correctly.
            let mut writer = csv::Writer::from_writer(Vec::new());
            for row in &rows {
                writer
                    .serialize(CsvRow {
                        ip: &row.ip,
                        mac: row.mac,
                        vendor: csv_safe(row.vendor),
                        hostname: csv_safe(row.hostname),
                        label: csv_safe(row.label),
                        latency_ms: row.latency_ms,
                    })
                    .map_err(|e| e.to_string())?;
            }
            let body = writer.into_inner().map_err(|e| e.to_string())?;
            let mut bytes = vec![0xEF, 0xBB, 0xBF];
            bytes.extend(body);
            std::fs::write(path, bytes).map_err(|e| e.to_string())
        }
        _ => Err("Format non pris en charge : seuls .csv et .json sont acceptés".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn csv_export_neutralizes_formula_prefixes() {
        let mut device = Device::new(Ipv4Addr::new(192, 168, 1, 10), "aa:bb:cc:dd:ee:ff".into());
        device.hostname = "=1+1".into();
        device.vendor = "+cmd".into();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("devices.csv");
        export_devices(&[device], &path, &Labels::new()).unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.contains("'=1+1"));
        assert!(text.contains("'+cmd"));
    }

    #[test]
    fn json_export_keeps_raw_values() {
        let mut device = Device::new(Ipv4Addr::new(192, 168, 1, 10), "aa:bb:cc:dd:ee:ff".into());
        device.hostname = "=1+1".into();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("devices.json");
        export_devices(&[device], &path, &Labels::new()).unwrap();
        let text = std::fs::read_to_string(path).unwrap();
        assert!(text.contains("\"=1+1\""));
    }
}
