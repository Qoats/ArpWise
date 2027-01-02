//! ARP-based device discovery using native OS features.

use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::network::Network;
use crate::vendors;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Device {
    pub ip: Ipv4Addr,
    pub mac: String,
    pub hostname: String,
    pub vendor: String,
    pub latency_ms: Option<f64>,
}

impl Device {
    pub fn new(ip: Ipv4Addr, mac: String) -> Self {
        Self {
            ip,
            mac,
            hostname: String::new(),
            vendor: String::new(),
            latency_ms: None,
        }
    }
}

/// Progress callback: `(done, total)`.
pub type Progress<'a> = &'a (dyn Fn(usize, usize) + Sync);

/// Run `job` over `items` on up to `workers` threads, keeping results.
pub(crate) fn parallel_map<T, R, F>(items: &[T], workers: usize, job: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<R>> = Mutex::new(Vec::new());
    let workers = workers.clamp(1, items.len().max(1));

    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else { break };
                    let value = job(item);
                    results.lock().unwrap().push(value);
                }
            });
        }
    });

    results.into_inner().unwrap()
}

pub fn resolve_hostname(ip: Ipv4Addr) -> String {
    dns_lookup::lookup_addr(&IpAddr::V4(ip)).unwrap_or_default()
}

fn sort_devices(devices: &mut [Device]) {
    devices.sort_by_key(|d| u32::from(d.ip));
}

#[cfg(windows)]
fn discover(
    network: &Network,
    _timeout: Duration,
    progress: Option<Progress<'_>>,
) -> Result<Vec<Device>, String> {
    use windows_sys::Win32::NetworkManagement::IpHelper::SendARP;

    let hosts = network.hosts();
    let total = hosts.len();
    let done = AtomicUsize::new(0);

    // SendARP blocks for seconds on empty addresses; threads are cheap, so
    // probe a whole /24 at once.
    let found = parallel_map(&hosts, 256, |ip| {
        let destination = u32::from_ne_bytes(ip.octets());
        let mut mac = [0u8; 8];
        let mut length: u32 = 8;
        // SAFETY: `mac` and `length` outlive the call and `length` matches
        // the buffer size, as SendARP requires.
        let result = unsafe {
            SendARP(destination, 0, mac.as_mut_ptr().cast(), &mut length)
        };
        let finished = done.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(report) = progress {
            report(finished, total);
        }
        if result != 0 || length == 0 {
            return None;
        }
        let text = mac[..length.min(8) as usize]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(":");
        Some(Device::new(*ip, text))
    });

    Ok(found.into_iter().flatten().collect())
}

/// On large subnets the kernel cannot keep every unresolved neighbour queued
/// at once. Pacing the probes in small batches keeps them from being dropped
/// (and hosts from being missed) without noticeably slowing down a /24.
#[cfg(all(unix, not(target_os = "macos")))]
const DISCOVERY_BATCH: usize = 64;
#[cfg(all(unix, not(target_os = "macos")))]
const DISCOVERY_BATCH_PAUSE: Duration = Duration::from_millis(15);

#[cfg(all(unix, not(target_os = "macos")))]
fn discover(
    network: &Network,
    timeout: Duration,
    progress: Option<Progress<'_>>,
) -> Result<Vec<Device>, String> {
    use std::net::UdpSocket;

    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    socket.set_nonblocking(true).map_err(|e| e.to_string())?;

    let hosts = network.hosts();
    let total = hosts.len();
    for (index, ip) in hosts.iter().enumerate() {
        // The port does not need to be open: the kernel resolves the
        // neighbour with ARP before sending.
        let _ = socket.send_to(&[0u8], (*ip, 9));
        if let Some(report) = progress {
            report(index + 1, total);
        }
        let sent = index + 1;
        if sent.is_multiple_of(DISCOVERY_BATCH) && sent < total {
            thread::sleep(DISCOVERY_BATCH_PAUSE);
        }
    }
    thread::sleep(timeout);

    let table = std::fs::read_to_string("/proc/net/arp")
        .map_err(|_| "La table ARP /proc/net/arp est indisponible.".to_string())?;

    let mut devices = Vec::new();
    for line in table.lines().skip(1) {
        let columns: Vec<&str> = line.split_whitespace().collect();
        if columns.len() < 6 {
            continue;
        }
        let (Ok(ip), flags, mac) = (columns[0].parse::<Ipv4Addr>(), columns[2], columns[3]) else {
            continue;
        };
        // 0x2 means the entry is complete.
        if network.contains(ip) && flags == "0x2" && mac != "00:00:00:00:00:00" {
            devices.push(Device::new(ip, mac.to_lowercase()));
        }
    }
    Ok(devices)
}

#[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
fn discover(
    _network: &Network,
    _timeout: Duration,
    _progress: Option<Progress<'_>>,
) -> Result<Vec<Device>, String> {
    Err("Système non pris en charge : ArpWise fonctionne sous Windows et Linux.".into())
}

/// Discover devices on `network`: ARP, then hostnames and vendors.
pub fn scan_network(
    network: &Network,
    timeout: f64,
    progress: Option<Progress<'_>>,
) -> Result<Vec<Device>, String> {
    network.validate_scan()?;
    let timeout = Duration::try_from_secs_f64(timeout)
        .ok()
        .filter(|timeout| !timeout.is_zero())
        .ok_or_else(|| "Le délai de scan doit être positif, fini et représentable.".to_string())?;
    let debug = std::env::var_os("ARPWISE_DEBUG").is_some();
    let started = Instant::now();

    let mut devices = discover(network, timeout, progress)?;
    if debug {
        eprintln!("[arpwise] discovery: {:.1}s", started.elapsed().as_secs_f32());
    }

    resolve_hostnames(&mut devices, HOSTNAME_BUDGET);
    if debug {
        eprintln!("[arpwise] hostnames: {:.1}s", started.elapsed().as_secs_f32());
    }

    for device in &mut devices {
        device.vendor = vendors::lookup_vendor(&device.mac);
    }

    sort_devices(&mut devices);
    Ok(devices)
}

/// Reverse DNS can hang for many seconds on a home network. Lookups run on a
/// small pool of worker threads and we only wait this long for all of them
/// together; devices that did not answer in time simply show no hostname.
const HOSTNAME_BUDGET: Duration = Duration::from_millis(1200);
/// Upper bound on lookup threads per scan, so a hostile network cannot make
/// the scanner spawn thousands of threads at once.
const HOSTNAME_WORKERS: usize = 16;

fn resolve_hostnames(devices: &mut [Device], budget: Duration) {
    if devices.is_empty() {
        return;
    }
    let ips: Arc<Vec<Ipv4Addr>> = Arc::new(devices.iter().map(|device| device.ip).collect());
    let next = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let workers = ips.len().min(HOSTNAME_WORKERS);

    for _ in 0..workers {
        let tx = tx.clone();
        let ips = Arc::clone(&ips);
        let next = Arc::clone(&next);
        let stop = Arc::clone(&stop);
        thread::spawn(move || loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(&ip) = ips.get(index) else {
                break;
            };
            let name = resolve_hostname(ip);
            if stop.load(Ordering::Relaxed) || tx.send((ip, name)).is_err() {
                break;
            }
        });
    }
    drop(tx);

    let deadline = Instant::now() + budget;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok((ip, name)) => {
                if let Some(device) = devices.iter_mut().find(|d| d.ip == ip) {
                    device.hostname = name;
                }
            }
            // Timed out, or every lookup has answered.
            Err(_) => break,
        }
    }
    // Let idle workers exit instead of continuing through the queue.
    stop.store(true, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_requests_before_discovery() {
        let oversized = Network::new(Ipv4Addr::new(10, 0, 0, 1), 8).unwrap();
        assert!(scan_network(&oversized, 1.0, None).is_err());

        // A /16 is now too large as well: 65 534 hosts cannot be scanned reliably.
        let still_oversized = Network::new(Ipv4Addr::new(10, 0, 0, 1), 16).unwrap();
        assert!(scan_network(&still_oversized, 1.0, None).is_err());

        let network = Network::new(Ipv4Addr::new(10, 0, 0, 1), 24).unwrap();
        for timeout in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::MAX] {
            assert!(scan_network(&network, timeout, None).is_err());
        }
    }
}
