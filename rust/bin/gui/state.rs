//! Application state: rows, messages, enums and data helpers.

use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use eframe::egui::{self, Color32};

use arpwise::{
    Device,
    config::normalize_mac,
    devicetype::{DeviceType, guess_type},
    export::export_devices,
    history::History,
    labels::{Labels, get_label, load_labels},
    netinfo::PublicInfo,
    network::{LocalInfo, Network, local_network_info},
    settings::{Settings, load_settings},
};

use crate::theme::apply_style;
use crate::window::{load_app_icon, load_logo};

/// One table row: a device seen now, or a known one that did not answer.
#[derive(Clone)]
pub(crate) struct Row {
    pub(crate) device: Device,
    pub(crate) kind: DeviceType,
    pub(crate) online: bool,
    pub(crate) first_seen: String,
    pub(crate) last_seen: String,
}

pub(crate) struct ScanOutput {
    pub(crate) network: Network,
    pub(crate) devices: Vec<Device>,
    pub(crate) history: std::io::Result<(HashSet<String>, History)>,
}

pub(crate) enum Msg {
    Scan(Result<ScanOutput, String>),
    Public(Result<PublicInfo, String>),
    Vendors(Result<usize, String>),
    Output {
        title: String,
        result: Result<String, String>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SortBy {
    Ip,
    Mac,
    Vendor,
    Host,
    Latency,
    Label,
    Type,
    Status,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Filter {
    All,
    New,
    Slow,
    NoPing,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    List,
    Map,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    Device,
    Network,
    Settings,
}

#[derive(Clone, Copy)]
pub(crate) enum MenuAct {
    ExportCsv,
    ExportJson,
    Quit,
    Rescan,
    UpdateVendors,
    WolDialog,
    HostTool,
    Shortcuts,
    About,
    OpenData,
    ResetSettings,
}

#[derive(Default)]
pub(crate) struct HostTool {
    pub(crate) ip: String,
    pub(crate) ports: String,
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    CopyIp,
    CopyMac,
    Ping,
    Traceroute,
    Ports,
    Browser,
    Wake,
}

pub(crate) struct App {
    pub(crate) tx: Sender<Msg>,
    pub(crate) rx: Receiver<Msg>,

    pub(crate) network_input: String,
    pub(crate) local: Option<LocalInfo>,
    pub(crate) public: Option<Result<PublicInfo, String>>,
    pub(crate) public_loading: bool,

    pub(crate) rows: Vec<Row>,
    pub(crate) new_macs: HashSet<String>,
    pub(crate) labels: Labels,
    pub(crate) selected_mac: Option<String>,
    pub(crate) label_edit: String,

    pub(crate) search: String,
    pub(crate) search_id: egui::Id,
    pub(crate) filter: Filter,
    pub(crate) type_filter: Option<DeviceType>,
    pub(crate) view: View,
    pub(crate) sort: SortBy,
    pub(crate) sort_desc: bool,
    pub(crate) tab: Tab,
    pub(crate) settings: Settings,
    pub(crate) gateway: Option<Ipv4Addr>,
    pub(crate) latency_history: HashMap<String, Vec<f64>>,
    pub(crate) scan_started: Instant,
    pub(crate) scan_secs: f64,
    pub(crate) wol_dialog: Option<String>,
    pub(crate) host_dialog: Option<HostTool>,
    pub(crate) show_shortcuts: bool,
    pub(crate) show_about: bool,
    /// Fake data for screenshots (ARPWISE_DEMO=1); never scans or writes files.
    pub(crate) demo: bool,
    pub(crate) splash_start: Instant,
    pub(crate) splash_done: bool,
    pub(crate) splash_centered: bool,
    pub(crate) splash_closing: u8,
    pub(crate) logo: egui::TextureHandle,
    pub(crate) app_icon: egui::TextureHandle,
    pub(crate) splash_bg: Color32,

    pub(crate) scanning: bool,
    pub(crate) busy: bool,
    pub(crate) last_scan: Instant,
    pub(crate) done: Arc<AtomicUsize>,
    pub(crate) total: Arc<AtomicUsize>,
    pub(crate) status: String,

    pub(crate) ports_dialog: Option<String>,
    pub(crate) output: Option<(String, String)>,
}

impl App {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Demo mode must not touch the real configuration folder at all.
        let demo = std::env::var_os("ARPWISE_DEMO").is_some();
        let settings = if demo {
            Settings::default()
        } else {
            load_settings()
        };
        apply_style(&cc.egui_ctx, settings.dark_theme);
        let (logo, splash_bg) = load_logo(&cc.egui_ctx);
        let app_icon = load_app_icon(&cc.egui_ctx);
        let (show_splash, scan_on_start, scale) = (
            settings.show_splash,
            settings.scan_on_start,
            settings.ui_scale,
        );
        let (tx, rx) = channel();
        let local = local_network_info();
        let mut app = Self {
            tx,
            rx,
            network_input: String::new(),
            local,
            public: None,
            public_loading: false,
            rows: Vec::new(),
            new_macs: HashSet::new(),
            labels: if demo { Labels::new() } else { load_labels() },
            selected_mac: None,
            label_edit: String::new(),
            search: String::new(),
            search_id: egui::Id::unique("arpwise-search"),
            filter: Filter::All,
            type_filter: None,
            view: if settings.map_view {
                View::Map
            } else {
                View::List
            },
            gateway: None,
            latency_history: HashMap::new(),
            scan_started: Instant::now(),
            scan_secs: 0.0,
            wol_dialog: None,
            host_dialog: None,
            show_shortcuts: false,
            show_about: false,
            demo,
            splash_start: Instant::now(),
            splash_done: !show_splash,
            splash_centered: false,
            splash_closing: 0,
            logo,
            app_icon,
            splash_bg,
            sort: SortBy::Ip,
            sort_desc: false,
            tab: Tab::Device,
            settings,
            scanning: false,
            busy: false,
            last_scan: Instant::now(),
            done: Arc::new(AtomicUsize::new(0)),
            total: Arc::new(AtomicUsize::new(0)),
            status: "Prêt".into(),
            ports_dialog: None,
            output: None,
        };
        if app.demo {
            app.load_demo();
        } else if scan_on_start {
            app.start_scan(&cc.egui_ctx);
        }
        if !show_splash {
            cc.egui_ctx.set_zoom_factor(scale);
        }

        // Test hooks, compiled into debug builds only.
        #[cfg(debug_assertions)]
        {
            match std::env::var("ARPWISE_TAB").as_deref() {
                Ok("settings") => app.tab = Tab::Settings,
                Ok("network") => app.tab = Tab::Network,
                _ => {}
            }
            match std::env::var("ARPWISE_DIALOG").as_deref() {
                Ok("about") => app.show_about = true,
                Ok("shortcuts") => app.show_shortcuts = true,
                Ok("tools") => app.host_dialog = Some(HostTool::default()),
                Ok("wol") => app.wol_dialog = Some(String::new()),
                _ => {}
            }
        }
        app
    }

    /// Fill the window with made-up devices, so screenshots never show a
    /// real network. Enabled with the `ARPWISE_DEMO` environment variable.
    fn load_demo(&mut self) {
        let network = Network::new(Ipv4Addr::new(192, 168, 1, 0), 24).expect("valid demo network");
        self.local = Some(LocalInfo {
            interface: "Wi-Fi".into(),
            ip: Ipv4Addr::new(192, 168, 1, 23),
            netmask: Ipv4Addr::new(255, 255, 255, 0),
            network,
        });
        self.network_input = "192.168.1.0/24".into();
        self.public = Some(Ok(PublicInfo {
            ip: "203.0.113.42".into(),
            city: "Exampleville".into(),
            region: "Demo Region".into(),
            country: "Nowhere".into(),
            latitude: "0.0".into(),
            longitude: "0.0".into(),
            timezone: "UTC".into(),
            asn: "AS64496".into(),
            organization: "Example Telecom".into(),
        }));

        // (last octet, mac, hostname, vendor, latency, online)
        let demo: [(u8, &str, &str, &str, Option<f64>, bool); 11] = [
            (
                1,
                "9c:3d:cf:1a:2b:3c",
                "box-salon",
                "Netgear",
                Some(1.0),
                true,
            ),
            (
                12,
                "f8:bc:12:4d:5e:6f",
                "laptop-alice",
                "Dell Inc.",
                Some(2.0),
                true,
            ),
            (
                15,
                "da:7f:3a:11:22:33",
                "iphone-de-bob",
                "",
                Some(5.0),
                true,
            ),
            (
                18,
                "a8:5b:b7:34:56:78",
                "galaxy-s24",
                "Samsung Electronics",
                Some(121.0),
                true,
            ),
            (
                20,
                "00:1b:a9:9a:bc:de",
                "printer-bureau",
                "Brother Industries",
                Some(6.0),
                true,
            ),
            (
                24,
                "ac:9b:0a:12:34:56",
                "tv-salon",
                "Sony Corporation",
                Some(9.0),
                true,
            ),
            (
                30,
                "dc:a6:32:78:9a:bc",
                "pi-nas",
                "Raspberry Pi Trading",
                Some(1.0),
                true,
            ),
            (
                31,
                "24:6f:28:de:f0:12",
                "esp-thermostat",
                "Espressif Inc.",
                Some(46.0),
                true,
            ),
            (
                40,
                "6c:4c:bc:5f:2c:9d",
                "switch-bureau",
                "TP-Link Systems",
                Some(2.0),
                true,
            ),
            (52, "3c:22:fb:aa:bb:cc", "", "", Some(18.0), true),
            (77, "b0:7d:64:00:11:22", "old-tablet", "Lenovo", None, false),
        ];

        let gateway = Ipv4Addr::new(192, 168, 1, 1);
        self.gateway = Some(gateway);
        self.new_macs.insert("3c:22:fb:aa:bb:cc".into());

        let mut seed: u32 = 7;
        self.rows = demo
            .iter()
            .map(|(octet, mac, host, vendor, latency, online)| {
                let mut device = Device::new(Ipv4Addr::new(192, 168, 1, *octet), mac.to_string());
                device.hostname = host.to_string();
                device.vendor = if vendor.is_empty() && *octet == 15 {
                    "Adresse privée (aléatoire)".into()
                } else {
                    vendor.to_string()
                };
                device.latency_ms = *latency;

                if let Some(base) = latency {
                    let series = (0..36)
                        .map(|_| {
                            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                            let wobble = ((seed >> 16) % 100) as f64 / 100.0;
                            (base * (0.6 + wobble * 0.9)).max(1.0).round()
                        })
                        .collect();
                    self.latency_history.insert(mac.to_string(), series);
                }

                let new_device = *octet == 52;
                Row {
                    kind: guess_type(&device, Some(gateway)),
                    device,
                    online: *online,
                    first_seen: if new_device {
                        "2026-11-18T17:58:40".into()
                    } else {
                        "2026-10-02T09:14:07".into()
                    },
                    last_seen: if *online {
                        "2026-11-18T18:02:11".into()
                    } else {
                        "2026-11-17T21:30:52".into()
                    },
                }
            })
            .collect();

        self.selected_mac = Some("f8:bc:12:4d:5e:6f".into());
        self.sync_label_edit();
        self.scan_secs = 3.4;
        self.status = "10 appareil(s) en ligne · 192.168.1.0/24 · 1 nouveau · scan en 3.4 s".into();
    }

    pub(crate) fn sync_label_edit(&mut self) {
        self.label_edit = self
            .selected_mac
            .as_deref()
            .map(|mac| get_label(&self.labels, mac).to_string())
            .unwrap_or_default();
    }

    pub(crate) fn selected(&self) -> Option<&Row> {
        let mac = self.selected_mac.as_ref()?;
        self.rows.iter().find(|r| &r.device.mac == mac)
    }
    pub(crate) fn is_new(&self, device: &Device) -> bool {
        self.new_macs.contains(&normalize_mac(&device.mac))
    }
    fn online_devices(&self) -> Vec<Device> {
        self.rows
            .iter()
            .filter(|r| r.online)
            .map(|r| r.device.clone())
            .collect()
    }
    /// Indices into `self.rows`, filtered and sorted for display.
    pub(crate) fn visible(&self) -> Vec<usize> {
        let query = self.search.trim().to_lowercase();
        let mut indices: Vec<usize> = (0..self.rows.len())
            .filter(|&i| {
                let row = &self.rows[i];
                let d = &row.device;
                if !row.online && !self.settings.show_offline {
                    return false;
                }
                if self.type_filter.is_some_and(|kind| kind != row.kind) {
                    return false;
                }
                let keep = match self.filter {
                    Filter::All => true,
                    Filter::New => self.is_new(d),
                    Filter::Slow => {
                        row.online && d.latency_ms.is_some_and(|ms| ms >= self.settings.slow_ms)
                    }
                    Filter::NoPing => row.online && d.latency_ms.is_none(),
                };
                keep && (query.is_empty()
                    || format!(
                        "{} {} {} {} {}",
                        d.ip,
                        d.mac,
                        d.vendor,
                        d.hostname,
                        get_label(&self.labels, &d.mac)
                    )
                    .to_lowercase()
                    .contains(&query))
            })
            .collect();

        indices.sort_by(|&a, &b| {
            let (ra, rb) = (&self.rows[a], &self.rows[b]);
            let (da, db) = (&ra.device, &rb.device);
            let ordering = match self.sort {
                SortBy::Ip => u32::from(da.ip).cmp(&u32::from(db.ip)),
                SortBy::Mac => da.mac.cmp(&db.mac),
                SortBy::Vendor => da.vendor.to_lowercase().cmp(&db.vendor.to_lowercase()),
                SortBy::Host => da.hostname.to_lowercase().cmp(&db.hostname.to_lowercase()),
                SortBy::Latency => da
                    .latency_ms
                    .unwrap_or(f64::MAX)
                    .total_cmp(&db.latency_ms.unwrap_or(f64::MAX)),
                SortBy::Label => get_label(&self.labels, &da.mac)
                    .to_lowercase()
                    .cmp(&get_label(&self.labels, &db.mac).to_lowercase()),
                SortBy::Type => ra.kind.label().cmp(rb.kind.label()),
                SortBy::Status => self.is_new(db).cmp(&self.is_new(da)),
            };
            // Offline devices always go last, whichever the direction.
            ra.online.cmp(&rb.online).reverse().then(if self.sort_desc {
                ordering.reverse()
            } else {
                ordering
            })
        });
        indices
    }

    pub(crate) fn export(&mut self) {
        self.export_as(None);
    }
    /// Save the online devices; `ext` picks the format ("csv" or "json").
    pub(crate) fn export_as(&mut self, ext: Option<&str>) {
        if self.demo {
            self.status = "Export indisponible en mode démo.".into();
            return;
        }
        let devices = self.online_devices();
        if devices.is_empty() {
            self.status = "Aucun appareil à exporter.".into();
            return;
        }
        let mut dialog = rfd::FileDialog::new();
        dialog = match ext {
            Some("json") => dialog
                .set_file_name("arpwise.json")
                .add_filter("JSON", &["json"]),
            Some(_) => dialog
                .set_file_name("arpwise.csv")
                .add_filter("CSV", &["csv"]),
            None => dialog
                .set_file_name("arpwise.csv")
                .add_filter("CSV", &["csv"])
                .add_filter("JSON", &["json"]),
        };
        let Some(path) = dialog.save_file() else {
            return;
        };
        self.status = match export_devices(&devices, &path, &self.labels) {
            Ok(()) => format!(
                "{} appareil(s) exporté(s) : {}",
                devices.len(),
                path.display()
            ),
            Err(error) => error,
        };
    }
}
