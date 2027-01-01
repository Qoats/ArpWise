//! Per-device actions: copy, ping, traceroute, ports, browser, Wake-on-LAN.

use std::net::Ipv4Addr;

use eframe::egui;

use arpwise::Device;
use arpwise::tools::{ping_command, run_command, traceroute_command, wake_on_lan};

use crate::state::{Action, App};

impl App {
    pub(crate) fn do_action(&mut self, ctx: &egui::Context, action: Action, device: &Device) {
        let ip = device.ip;
        match action {
            Action::CopyIp => {
                ctx.copy_text(ip.to_string());
                self.status = format!("{ip} copiée dans le presse-papiers");
            }
            Action::CopyMac => {
                ctx.copy_text(device.mac.clone());
                self.status = format!("{} copiée dans le presse-papiers", device.mac);
            }
            Action::Ping => {
                let (program, args) = ping_command(ip);
                self.spawn_output(ctx, format!("Ping · {ip}"), move || {
                    run_command(program, &args)
                });
            }
            Action::Traceroute => {
                let (program, args) = traceroute_command(ip);
                self.spawn_output(ctx, format!("Traceroute · {ip}"), move || {
                    run_command(program, &args)
                });
            }
            Action::Ports => self.ports_dialog = Some(String::new()),
            Action::Browser => ctx.open_url(egui::OpenUrl::new_tab(format!("http://{ip}"))),
            Action::Wake => {
                self.status = match wake_on_lan(&device.mac, Ipv4Addr::BROADCAST) {
                    Ok(()) => format!("Paquet Wake-on-LAN envoyé à {}", device.mac),
                    Err(error) => error,
                };
            }
        }
    }
}
