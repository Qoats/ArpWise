//! Background work: scans, history, latency measurement and settings.

use std::net::Ipv4Addr;
use std::sync::atomic::Ordering;
use std::time::Instant;

use eframe::egui;

use arpwise::{
    Device,
    config::normalize_mac,
    devicetype::{guess_gateway, guess_type},
    history::{offline_devices, record_scan},
    netinfo::fetch_public_info,
    network::{Network, local_network_info, parse_network},
    scanner::scan_network,
    settings::{Settings, save_settings},
    tools::ping_all,
    vendors::{has_vendor_database, update_vendors},
};

use crate::state::{App, Msg, Row, ScanOutput};
use crate::theme::apply_style;

impl App {
    pub(crate) fn start_scan(&mut self, ctx: &egui::Context) {
        if self.scanning || self.demo {
            return;
        }
        // Re-detect: the machine may have changed network.
        self.local = local_network_info();
        self.last_scan = Instant::now();
        let detected = self.local.as_ref().map(|info| info.network);
        let network = match scan_target(&self.network_input, detected) {
            Ok(network) => network,
            Err(error) => {
                self.status = error;
                return;
            }
        };

        self.scanning = true;
        self.scan_started = Instant::now();
        self.done.store(0, Ordering::Relaxed);
        self.total.store(network.hosts().len(), Ordering::Relaxed);
        self.status = format!("Analyse de {network}…");

        let (tx, ctx, done) = (self.tx.clone(), ctx.clone(), self.done.clone());
        let ping_timeout = self.settings.ping_timeout;
        std::thread::spawn(move || {
            let report = {
                let ctx = ctx.clone();
                move |finished: usize, _total: usize| {
                    done.store(finished, Ordering::Relaxed);
                    ctx.request_repaint();
                }
            };
            let result = scan_network(&network, 1.0, Some(&report)).map(|mut devices| {
                ping_all(&mut devices, ping_timeout);
                let history = record_scan(network, &devices);
                ScanOutput {
                    network,
                    devices,
                    history,
                }
            });
            let _ = tx.send(Msg::Scan(result));
            ctx.request_repaint();
        });
    }

    pub(crate) fn refresh_public(&mut self, ctx: &egui::Context) {
        self.public_loading = true;
        self.public = None;
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Public(fetch_public_info()));
            ctx.request_repaint();
        });
    }

    pub(crate) fn spawn_output<F>(&mut self, ctx: &egui::Context, title: String, job: F)
    where
        F: FnOnce() -> Result<String, String> + Send + 'static,
    {
        self.busy = true;
        self.status = format!("{title} en cours…");
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = job();
            let _ = tx.send(Msg::Output { title, result });
            ctx.request_repaint();
        });
    }

    pub(crate) fn poll_messages(&mut self) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Msg::Scan(Ok(output)) => self.scan_done(output),
                Msg::Scan(Err(error)) => {
                    self.scanning = false;
                    self.status = format!("Échec du scan : {error}");
                }
                Msg::Public(result) => {
                    self.public_loading = false;
                    self.public = Some(result);
                }
                Msg::Vendors(result) => {
                    self.busy = false;
                    self.status = match result {
                        Ok(count) => format!(
                            "Base des fabricants mise à jour ({count} entrées). Un nouveau scan est nécessaire."
                        ),
                        Err(error) => error,
                    };
                }
                Msg::Output { title, result } => {
                    self.busy = false;
                    match result {
                        Ok(text) => {
                            self.status = format!("{title} terminé");
                            self.output = Some((title, text));
                        }
                        Err(error) => self.status = format!("{title} : {error}"),
                    }
                }
            }
        }
    }

    fn scan_done(&mut self, output: ScanOutput) {
        self.scanning = false;
        self.last_scan = Instant::now();
        self.scan_secs = self.scan_started.elapsed().as_secs_f64();
        self.gateway = guess_gateway(&output.devices);
        let gateway = self.gateway;
        let history_error = output.history.as_ref().err().map(ToString::to_string);
        let (new_macs, history) = output.history.unwrap_or_default();

        for device in &output.devices {
            if let Some(ms) = device.latency_ms {
                let series = self.latency_history.entry(device.mac.clone()).or_default();
                series.push(ms);
                if series.len() > 120 {
                    series.remove(0);
                }
            }
        }

        let stamp = |mac: &str| -> (String, String) {
            history
                .get(&normalize_mac(mac))
                .map(|e| (e.first_seen.clone(), e.last_seen.clone()))
                .unwrap_or_default()
        };

        let mut rows: Vec<Row> = output
            .devices
            .iter()
            .map(|d| {
                let (first_seen, last_seen) = stamp(&d.mac);
                Row {
                    kind: guess_type(d, gateway),
                    device: d.clone(),
                    online: true,
                    first_seen,
                    last_seen,
                }
            })
            .collect();

        for (mac, entry) in offline_devices(&output.devices, &history) {
            if let Ok(ip) = entry.last_ip.parse::<Ipv4Addr>() {
                let mut device = Device::new(ip, mac);
                device.hostname = entry.hostname.clone();
                device.vendor = entry.vendor.clone();
                rows.push(Row {
                    kind: guess_type(&device, gateway),
                    device,
                    online: false,
                    first_seen: entry.first_seen.clone(),
                    last_seen: entry.last_seen.clone(),
                });
            }
        }

        let online = output.devices.len();
        self.status = format!(
            "{online} appareil(s) en ligne · {} · scan en {:.1} s",
            output.network, self.scan_secs
        );
        if !new_macs.is_empty() {
            self.status += &format!(" · {} nouveau(x)", new_macs.len());
        }
        if !has_vendor_database() {
            self.status += " · le bouton « Fabricants » permet d’identifier les marques";
        }
        if let Some(error) = history_error {
            self.status += &format!(" · Historique indisponible : {error}");
        }

        self.rows = rows;
        self.new_macs = new_macs;

        let still_there = self
            .selected_mac
            .as_ref()
            .is_some_and(|mac| self.rows.iter().any(|r| &r.device.mac == mac));
        if !still_there {
            self.selected_mac = self.rows.first().map(|r| r.device.mac.clone());
            self.sync_label_edit();
        }
    }

    pub(crate) fn update_vendors_async(&mut self, ctx: &egui::Context) {
        if self.busy || self.demo {
            return;
        }
        self.busy = true;
        self.status = "Téléchargement de la base des fabricants…".into();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Vendors(update_vendors()));
            ctx.request_repaint();
        });
    }

    /// Apply and save a settings change.
    pub(crate) fn settings_changed(&mut self, ctx: &egui::Context, before: &Settings) {
        if self.settings == *before {
            return;
        }
        if self.settings.dark_theme != before.dark_theme {
            apply_style(ctx, self.settings.dark_theme);
        }
        if self.settings.ui_scale != before.ui_scale {
            ctx.set_zoom_factor(self.settings.ui_scale);
        }
        if self.settings.always_on_top != before.always_on_top {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                if self.settings.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                },
            ));
        }
        if !self.demo {
            save_settings(&self.settings);
        }
    }
}

/// Resolve the network to scan: the manual input wins over auto-detection.
fn scan_target(input: &str, detected: Option<Network>) -> Result<Network, String> {
    if input.trim().is_empty() {
        detected.ok_or_else(|| "Aucun réseau IPv4 privé utilisable n'a été détecté.".to_string())
    } else {
        parse_network(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_network_takes_precedence_over_detection() {
        let detected = Some(parse_network("192.168.1.0/24").unwrap());
        let manual = parse_network("192.168.2.0/24").unwrap();
        assert_eq!(scan_target("192.168.2.12/24", detected), Ok(manual));
        assert_eq!(scan_target(" ", detected), Ok(detected.unwrap()));
        assert!(scan_target("10.0.0.0/8", detected).is_err());
        assert!(scan_target("", None).is_err());
    }
}
