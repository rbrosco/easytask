use crate::models::{
    NetworkConnection, NetworkInterfaceInfo, NetworkSnapshot, PingResult, PortCheckResult,
    RouteEntry,
};
use std::collections::HashMap;
use std::fs;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use sysinfo::Networks;

pub struct NetRateState {
    pub last_tick: Instant,
    pub prev_totals: HashMap<String, (u64, u64)>,
}

impl NetRateState {
    pub fn new() -> Self {
        Self {
            last_tick: Instant::now(),
            prev_totals: HashMap::new(),
        }
    }
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn collect_ip_addresses() -> HashMap<String, (Vec<String>, Vec<String>)> {
    let mut map: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    if let Ok(out) = Command::new("ip").args(["-o", "addr", "show"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                let iface = parts[1].to_string();
                let family = parts[2];
                let addr = parts[3].to_string();
                let entry = map.entry(iface).or_insert_with(|| (Vec::new(), Vec::new()));
                if family == "inet" {
                    entry.0.push(addr);
                } else if family == "inet6" {
                    entry.1.push(addr);
                }
            }
        }
    }
    map
}

fn collect_wifi_info(iface: &str) -> (Option<String>, Option<i32>) {
    let mut ssid = None;
    let mut signal = None;
    if let Ok(out) = Command::new("iw").args(["dev", iface, "link"]).output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let l = line.trim();
                if let Some(s) = l.strip_prefix("SSID:") {
                    ssid = Some(s.trim().to_string());
                } else if let Some(sig) = l.strip_prefix("signal:") {
                    signal = sig
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<i32>().ok());
                }
            }
        }
    }
    (ssid, signal)
}

fn classify_interface(name: &str, sys_path: &Path) -> String {
    if name == "lo" {
        return "Loopback".to_string();
    }
    if sys_path.join("wireless").exists() || name.starts_with("wl") {
        return "Wi-Fi".to_string();
    }
    if name.starts_with("wg") || name.starts_with("tun") || name.starts_with("tap") || name.starts_with("tailscale") {
        return "VPN / Túnel".to_string();
    }
    if name.starts_with("docker") || name.starts_with("br-") || name.starts_with("veth") || name.starts_with("virbr") {
        return "Virtual / Container".to_string();
    }
    "Ethernet".to_string()
}

fn split_host_port(endpoint: &str) -> (String, String) {
    if let Some(pos) = endpoint.rfind(':') {
        let host = endpoint[..pos].trim_matches(&['[', ']'][..]).to_string();
        let port = endpoint[pos + 1..].to_string();
        (host, port)
    } else {
        (endpoint.to_string(), "*".to_string())
    }
}

fn collect_connections() -> Vec<NetworkConnection> {
    let mut conns = Vec::new();
    if let Ok(out) = Command::new("ss").args(["-tunapH"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines().take(250) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() < 6 {
                continue;
            }
            let proto = cols[0].to_uppercase();
            let state = cols[1].to_string();
            let (local_addr, local_port) = split_host_port(cols[4]);
            let (remote_addr, remote_port) = split_host_port(cols[5]);

            let mut pid = None;
            let mut proc_name = String::new();
            if cols.len() >= 7 {
                let proc_col = cols[6..].join(" ");
                // Format: users:(("firefox",pid=1234,fd=45))
                if let Some(q1) = proc_col.find('"') {
                    if let Some(q2) = proc_col[q1 + 1..].find('"') {
                        proc_name = proc_col[q1 + 1..q1 + 1 + q2].to_string();
                    }
                }
                if let Some(pidx) = proc_col.find("pid=") {
                    let after = &proc_col[pidx + 4..];
                    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
                    pid = digits.parse::<u32>().ok();
                }
            }

            conns.push(NetworkConnection {
                protocol: proto,
                state,
                local_addr,
                local_port,
                remote_addr,
                remote_port,
                pid,
                process_name: if proc_name.is_empty() {
                    "Sistema / Root".to_string()
                } else {
                    proc_name
                },
            });
        }
    }
    conns
}

fn collect_dns_servers() -> Vec<String> {
    let mut servers = Vec::new();
    if let Ok(content) = fs::read_to_string("/etc/resolv.conf") {
        for line in content.lines() {
            let l = line.trim();
            if let Some(rest) = l.strip_prefix("nameserver") {
                let ip = rest.trim().to_string();
                if !ip.is_empty() && !servers.contains(&ip) {
                    servers.push(ip);
                }
            }
        }
    }
    servers
}

fn collect_routes() -> (String, Vec<RouteEntry>) {
    let mut default_gw = "N/D".to_string();
    let mut routes = Vec::new();
    if let Ok(out) = Command::new("ip").args(["route", "show"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            let dest = parts[0].to_string();
            let mut gw = "-".to_string();
            let mut iface = "-".to_string();
            let mut metric = "-".to_string();

            let mut i = 1;
            while i + 1 < parts.len() {
                match parts[i] {
                    "via" => {
                        gw = parts[i + 1].to_string();
                        i += 2;
                    }
                    "dev" => {
                        iface = parts[i + 1].to_string();
                        i += 2;
                    }
                    "metric" => {
                        metric = parts[i + 1].to_string();
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
            if dest == "default" && gw != "-" {
                default_gw = format!("{} ({})", gw, iface);
            }
            routes.push(RouteEntry {
                destination: dest,
                gateway: gw,
                interface: iface,
                metric,
            });
        }
    }
    (default_gw, routes)
}

pub fn collect_network_snapshot(
    networks: &mut Networks,
    state: &mut NetRateState,
) -> NetworkSnapshot {
    let elapsed = state.last_tick.elapsed().as_secs_f64().max(0.2);
    state.last_tick = Instant::now();
    networks.refresh(true);

    let ip_map = collect_ip_addresses();
    let mut interfaces = Vec::new();
    let mut total_rx_per_sec = 0u64;
    let mut total_tx_per_sec = 0u64;

    let mut iface_names: Vec<String> = networks.iter().map(|(k, _)| k.clone()).collect();
    iface_names.sort();

    for name in iface_names {
        let Some(data) = networks.get(&name) else { continue };
        let sys_path = Path::new("/sys/class/net").join(&name);

        let rx_total = data.total_received();
        let tx_total = data.total_transmitted();
        let (rx_bps, tx_bps) = if let Some(&(prx, ptx)) = state.prev_totals.get(&name) {
            (
                (rx_total.saturating_sub(prx) as f64 / elapsed) as u64,
                (tx_total.saturating_sub(ptx) as f64 / elapsed) as u64,
            )
        } else {
            (0, 0)
        };
        state.prev_totals.insert(name.clone(), (rx_total, tx_total));

        if name != "lo" {
            total_rx_per_sec += rx_bps;
            total_tx_per_sec += tx_bps;
        }

        let kind = classify_interface(&name, &sys_path);
        let operstate = read_trim(&sys_path.join("operstate")).unwrap_or_else(|| "unknown".to_string());
        let mac = read_trim(&sys_path.join("address")).unwrap_or_else(|| "00:00:00:00:00:00".to_string());
        let mtu = read_trim(&sys_path.join("mtu"))
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1500);
        let speed_mbps = read_trim(&sys_path.join("speed"))
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|&v| v > 0);
        let duplex = read_trim(&sys_path.join("duplex")).unwrap_or_else(|| "-".to_string());

        let (ipv4, ipv6) = ip_map
            .get(&name)
            .cloned()
            .unwrap_or_else(|| (Vec::new(), Vec::new()));

        let (wifi_ssid, wifi_signal_dbm) = if kind == "Wi-Fi" {
            collect_wifi_info(&name)
        } else {
            (None, None)
        };

        interfaces.push(NetworkInterfaceInfo {
            name,
            kind,
            state: operstate,
            mac,
            ipv4,
            ipv6,
            mtu,
            speed_mbps,
            duplex,
            rx_bytes_per_sec: rx_bps,
            tx_bytes_per_sec: tx_bps,
            total_rx_bytes: rx_total,
            total_tx_bytes: tx_total,
            rx_packets: data.total_packets_received(),
            tx_packets: data.total_packets_transmitted(),
            rx_errors: data.total_errors_on_received(),
            tx_errors: data.total_errors_on_transmitted(),
            wifi_ssid,
            wifi_signal_dbm,
        });
    }

    let connections = collect_connections();
    let established_count = connections.iter().filter(|c| c.state == "ESTAB").count();
    let listening_count = connections.iter().filter(|c| c.state == "LISTEN").count();
    let dns_servers = collect_dns_servers();
    let (default_gateway, routes) = collect_routes();

    NetworkSnapshot {
        interfaces,
        connections,
        dns_servers,
        default_gateway,
        routes,
        total_rx_per_sec,
        total_tx_per_sec,
        established_count,
        listening_count,
    }
}

pub fn run_ping_host(host: &str) -> PingResult {
    let clean_host = host.trim();
    // Basic validation to avoid shell/flag injection
    if clean_host.is_empty()
        || clean_host.starts_with('-')
        || !clean_host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':')
    {
        return PingResult {
            host: clean_host.to_string(),
            reachable: false,
            packets_sent: 0,
            packets_received: 0,
            packet_loss_percent: 100.0,
            min_ms: None,
            avg_ms: None,
            max_ms: None,
            raw_output: "Host inválido. Use um domínio ou endereço IP válido.".to_string(),
        };
    }

    let out = Command::new("ping")
        .args(["-c", "4", "-i", "0.25", "-W", "2", clean_host])
        .output();

    let Ok(out) = out else {
        return PingResult {
            host: clean_host.to_string(),
            reachable: false,
            packets_sent: 0,
            packets_received: 0,
            packet_loss_percent: 100.0,
            min_ms: None,
            avg_ms: None,
            max_ms: None,
            raw_output: "Comando ping não disponível no sistema.".to_string(),
        };
    };

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let raw = if stdout.is_empty() { stderr } else { stdout.clone() };

    let mut sent = 4u32;
    let mut received = 0u32;
    let mut loss = 100.0f32;
    let mut min_ms = None;
    let mut avg_ms = None;
    let mut max_ms = None;

    for line in stdout.lines() {
        if line.contains("packets transmitted") {
            let parts: Vec<&str> = line.split(',').collect();
            if let Some(p0) = parts.first() {
                sent = p0.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(4);
            }
            if let Some(p1) = parts.get(1) {
                received = p1.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
            }
            if let Some(p2) = parts.iter().find(|p| p.contains("packet loss")) {
                loss = p2
                    .split_whitespace()
                    .next()
                    .and_then(|s| s.trim_end_matches('%').parse().ok())
                    .unwrap_or(100.0);
            }
        } else if line.contains("min/avg/max") {
            if let Some(eq) = line.split('=').nth(1) {
                let nums: Vec<&str> = eq.trim().split('/').collect();
                if nums.len() >= 3 {
                    min_ms = nums[0].parse::<f64>().ok();
                    avg_ms = nums[1].parse::<f64>().ok();
                    max_ms = nums[2].parse::<f64>().ok();
                }
            }
        }
    }

    PingResult {
        host: clean_host.to_string(),
        reachable: out.status.success() && received > 0,
        packets_sent: sent,
        packets_received: received,
        packet_loss_percent: loss,
        min_ms,
        avg_ms,
        max_ms,
        raw_output: raw,
    }
}

pub fn check_tcp_port(host: &str, port: u16) -> PortCheckResult {
    let clean_host = host.trim();
    let target = format!("{}:{}", clean_host, port);
    let t0 = Instant::now();

    let resolved: Vec<_> = match target.to_socket_addrs() {
        Ok(iter) => iter.collect(),
        Err(e) => {
            return PortCheckResult {
                host: clean_host.to_string(),
                port,
                open: false,
                latency_ms: t0.elapsed().as_millis() as u64,
                resolved_ips: Vec::new(),
                message: format!("Falha na resolução DNS: {}", e),
            };
        }
    };

    let resolved_ips: Vec<String> = resolved.iter().map(|a| a.ip().to_string()).collect();

    if let Some(addr) = resolved.first() {
        match TcpStream::connect_timeout(addr, Duration::from_secs(2)) {
            Ok(_) => PortCheckResult {
                host: clean_host.to_string(),
                port,
                open: true,
                latency_ms: t0.elapsed().as_millis() as u64,
                resolved_ips,
                message: format!("Porta {} ABERTA em {} ({} ms)", port, addr.ip(), t0.elapsed().as_millis()),
            },
            Err(e) => PortCheckResult {
                host: clean_host.to_string(),
                port,
                open: false,
                latency_ms: t0.elapsed().as_millis() as u64,
                resolved_ips,
                message: format!("Porta {} FECHADA/FILTRADA: {}", port, e),
            },
        }
    } else {
        PortCheckResult {
            host: clean_host.to_string(),
            port,
            open: false,
            latency_ms: t0.elapsed().as_millis() as u64,
            resolved_ips,
            message: "Nenhum endereço IP resolvido para o host.".to_string(),
        }
    }
}
