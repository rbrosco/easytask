use crate::models::{
    Aida64Snapshot, BatteryInfo, CpuBenchmarkResult, PciDevice, SensorReading, StorageDeviceInfo,
    SystemSummary, UsbDevice,
};
use chrono::{DateTime, Utc};
use rayon::prelude::*;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use sysinfo::System;

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn collect_sensors() -> Vec<SensorReading> {
    let mut sensors = Vec::new();

    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        let mut dirs: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        dirs.sort();

        for dir in dirs {
            let chip = read_trim(&dir.join("name")).unwrap_or_else(|| {
                dir.file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "hwmon".to_string())
            });

            if let Ok(files) = fs::read_dir(&dir) {
                let mut file_names: Vec<String> = files
                    .flatten()
                    .map(|f| f.file_name().to_string_lossy().to_string())
                    .collect();
                file_names.sort();

                for fname in file_names {
                    if !fname.ends_with("_input") {
                        continue;
                    }
                    let prefix = fname.trim_end_matches("_input");
                    let Some(raw) = read_trim(&dir.join(&fname)) else { continue };
                    let Ok(val_raw) = raw.parse::<f64>() else { continue };

                    let label = read_trim(&dir.join(format!("{}_label", prefix)))
                        .unwrap_or_else(|| prefix.to_string());

                    let (category, value, unit, scale) = if prefix.starts_with("temp") {
                        ("temperature", val_raw / 1000.0, "°C", 1000.0)
                    } else if prefix.starts_with("fan") {
                        ("fan", val_raw, "RPM", 1.0)
                    } else if prefix.starts_with("in") {
                        ("voltage", val_raw / 1000.0, "V", 1000.0)
                    } else if prefix.starts_with("power") {
                        ("power", val_raw / 1_000_000.0, "W", 1_000_000.0)
                    } else if prefix.starts_with("curr") {
                        ("current", val_raw / 1000.0, "A", 1000.0)
                    } else {
                        continue;
                    };

                    let max = read_trim(&dir.join(format!("{}_max", prefix)))
                        .and_then(|s| s.parse::<f64>().ok())
                        .map(|v| (v / scale * 100.0).round() / 100.0);
                    let critical = read_trim(&dir.join(format!("{}_crit", prefix)))
                        .and_then(|s| s.parse::<f64>().ok())
                        .map(|v| (v / scale * 100.0).round() / 100.0);

                    sensors.push(SensorReading {
                        chip: chip.clone(),
                        label,
                        category: category.to_string(),
                        value: (value * 100.0).round() / 100.0,
                        unit: unit.to_string(),
                        max,
                        critical,
                    });
                }
            }
        }
    }

    // Add thermal zones if not already plentiful
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        let mut zones: Vec<_> = entries
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("thermal_zone"))
            .map(|e| e.path())
            .collect();
        zones.sort();

        for z in zones {
            let ztype = read_trim(&z.join("type")).unwrap_or_else(|| "thermal_zone".to_string());
            if let Some(raw) = read_trim(&z.join("temp")) {
                if let Ok(mc) = raw.parse::<f64>() {
                    let c = (mc / 1000.0 * 10.0).round() / 10.0;
                    if c > 0.0 && c < 140.0 {
                        sensors.push(SensorReading {
                            chip: "ACPI Thermal".to_string(),
                            label: ztype,
                            category: "temperature".to_string(),
                            value: c,
                            unit: "°C".to_string(),
                            max: None,
                            critical: None,
                        });
                    }
                }
            }
        }
    }

    sensors
}

fn collect_batteries() -> Vec<BatteryInfo> {
    let mut list = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/power_supply") {
        for entry in entries.flatten() {
            let p = entry.path();
            let ptype = read_trim(&p.join("type")).unwrap_or_default();
            if ptype != "Battery" {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let status = read_trim(&p.join("status")).unwrap_or_else(|| "Desconhecido".to_string());
            let capacity = read_trim(&p.join("capacity")).and_then(|s| s.parse::<f32>().ok());
            let power = read_trim(&p.join("power_now"))
                .and_then(|s| s.parse::<f32>().ok())
                .map(|uw| (uw / 100_000.0).round() / 10.0);
            let voltage = read_trim(&p.join("voltage_now"))
                .and_then(|s| s.parse::<f32>().ok())
                .map(|uv| (uv / 10_000.0).round() / 100.0);
            let full = read_trim(&p.join("energy_full"))
                .or_else(|| read_trim(&p.join("charge_full")))
                .and_then(|s| s.parse::<f32>().ok());
            let design = read_trim(&p.join("energy_full_design"))
                .or_else(|| read_trim(&p.join("charge_full_design")))
                .and_then(|s| s.parse::<f32>().ok());
            let health = match (full, design) {
                (Some(f), Some(d)) if d > 0.0 => Some(((f / d) * 1000.0).round() / 10.0),
                _ => None,
            };
            let cycles = read_trim(&p.join("cycle_count")).and_then(|s| s.parse::<u64>().ok());

            list.push(BatteryInfo {
                name,
                status,
                capacity_percent: capacity,
                power_watts: power,
                voltage_v: voltage,
                health_percent: health,
                cycle_count: cycles,
                technology: read_trim(&p.join("technology")).unwrap_or_else(|| "N/D".to_string()),
                manufacturer: read_trim(&p.join("manufacturer")).unwrap_or_else(|| "N/D".to_string()),
            });
        }
    }
    list
}

fn collect_storage_devices() -> Vec<StorageDeviceInfo> {
    let mut devices = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/block") {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| !n.starts_with("loop") && !n.starts_with("ram") && !n.starts_with("zram"))
            .collect();
        names.sort();

        for name in names {
            let p = Path::new("/sys/block").join(&name);
            let sectors = read_trim(&p.join("size"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            if sectors == 0 {
                continue;
            }
            let size_gb = ((sectors as f64 * 512.0) / 1_073_741_824.0 * 10.0).round() / 10.0;
            let rotational = read_trim(&p.join("queue/rotational")).unwrap_or_else(|| "0".to_string());
            let media_type = if name.starts_with("nvme") {
                "NVMe SSD".to_string()
            } else if rotational == "0" {
                "SATA/Flash SSD".to_string()
            } else {
                "HDD Mecânico".to_string()
            };

            let model = read_trim(&p.join("device/model")).unwrap_or_else(|| name.clone());
            let serial = read_trim(&p.join("device/serial")).unwrap_or_else(|| "N/D".to_string());
            let scheduler = read_trim(&p.join("queue/scheduler"))
                .and_then(|s| {
                    s.split_whitespace()
                        .find(|tok| tok.starts_with('[') && tok.ends_with(']'))
                        .map(|tok| tok.trim_matches(&['[', ']'][..]).to_string())
                })
                .unwrap_or_else(|| "none".to_string());

            // Try to find temperature in /sys/block/<name>/device/hwmon*
            let mut temp_c = None;
            if let Ok(hwmons) = fs::read_dir(p.join("device")) {
                for h in hwmons.flatten() {
                    let hn = h.file_name().to_string_lossy().to_string();
                    if hn.starts_with("hwmon") {
                        if let Some(raw) = read_trim(&h.path().join("temp1_input")) {
                            if let Ok(mc) = raw.parse::<f32>() {
                                temp_c = Some((mc / 100.0).round() / 10.0);
                            }
                        }
                    }
                }
            }

            let smart_status = read_trim(&p.join("device/state"))
                .map(|s| format!("Online ({})", s))
                .unwrap_or_else(|| "Saudável".to_string());

            devices.push(StorageDeviceInfo {
                name: format!("/dev/{}", name),
                model,
                serial,
                size_gb,
                media_type,
                scheduler,
                smart_status,
                temperature_c: temp_c,
            });
        }
    }
    devices
}

fn parse_lspci_quoted(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                if !in_quotes {
                    fields.push(current.clone());
                    current.clear();
                }
            }
            ' ' if !in_quotes => {
                if !current.is_empty() {
                    fields.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        fields.push(current);
    }
    fields
}

fn collect_pci_devices() -> Vec<PciDevice> {
    let mut list = Vec::new();
    if let Ok(out) = Command::new("lspci").arg("-mm").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let f = parse_lspci_quoted(line);
            if f.len() >= 4 {
                list.push(PciDevice {
                    slot: f[0].clone(),
                    class: f[1].clone(),
                    vendor: f[2].clone(),
                    device: f[3].clone(),
                });
            }
        }
    }
    list
}

fn collect_usb_devices() -> Vec<UsbDevice> {
    let mut list = Vec::new();
    if let Ok(out) = Command::new("lsusb").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            // Bus 001 Device 002: ID 8087:8001 Intel Corp. ...
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 6 {
                let bus = parts[1].to_string();
                let device = parts[3].trim_end_matches(':').to_string();
                let id = parts[5].to_string();
                let desc = if parts.len() > 6 {
                    parts[6..].join(" ")
                } else {
                    "Dispositivo USB".to_string()
                };
                list.push(UsbDevice {
                    bus,
                    device,
                    id,
                    description: desc,
                });
            }
        }
    }
    list
}

fn collect_system_summary() -> SystemSummary {
    let mut distro = "Linux".to_string();
    if let Ok(os_rel) = fs::read_to_string("/etc/os-release") {
        for line in os_rel.lines() {
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                distro = rest.trim_matches('"').to_string();
                break;
            }
        }
    }

    let hostname = System::host_name().unwrap_or_else(|| "localhost".to_string());
    let kernel = System::kernel_version().unwrap_or_else(|| "Linux".to_string());
    let uptime_secs = System::uptime();

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let boot_epoch = now_secs.saturating_sub(uptime_secs) as i64;
    let boot_time_utc = DateTime::<Utc>::from_timestamp(boot_epoch, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
        .unwrap_or_else(|| "N/D".to_string());

    let desktop_env = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "Desconhecido".to_string());
    let display_server = std::env::var("XDG_SESSION_TYPE")
        .unwrap_or_else(|_| {
            if std::env::var("WAYLAND_DISPLAY").is_ok() {
                "wayland".to_string()
            } else if std::env::var("DISPLAY").is_ok() {
                "x11".to_string()
            } else {
                "tty".to_string()
            }
        });

    SystemSummary {
        hostname,
        distro,
        kernel,
        arch: std::env::consts::ARCH.to_string(),
        desktop_env,
        display_server,
        uptime_secs,
        boot_time_utc,
    }
}

pub fn collect_aida64() -> Aida64Snapshot {
    Aida64Snapshot {
        system: collect_system_summary(),
        sensors: collect_sensors(),
        batteries: collect_batteries(),
        storage_devices: collect_storage_devices(),
        pci_devices: collect_pci_devices(),
        usb_devices: collect_usb_devices(),
    }
}

fn compute_kernel(seed: u64, iterations: u64) -> (u64, f64) {
    let mut hash: u64 = 0xcbf29ce484222325 ^ seed;
    let mut acc: f64 = 1.000001 + (seed as f64) * 1e-6;
    for i in 0..iterations {
        hash ^= i.wrapping_mul(0x9e3779b97f4a7c15);
        hash = hash.rotate_left(13).wrapping_mul(0x100000001b3);
        acc = (acc * 1.0000003 + 0.0000007).sin().abs() + 1.0;
    }
    (hash, acc)
}

pub fn run_cpu_benchmark() -> CpuBenchmarkResult {
    let threads = rayon::current_num_threads().max(1);
    let iters_single: u64 = 1_500_000;

    let t0 = Instant::now();
    let (h1, a1) = compute_kernel(42, iters_single);
    let single_secs = t0.elapsed().as_secs_f64().max(0.001);
    std::hint::black_box((h1, a1));

    let t1 = Instant::now();
    let multi_res: Vec<(u64, f64)> = (0..threads)
        .into_par_iter()
        .map(|tid| compute_kernel(100 + tid as u64, iters_single))
        .collect();
    let multi_secs = t1.elapsed().as_secs_f64().max(0.001);
    std::hint::black_box(&multi_res);

    let total_elapsed_ms = (t0.elapsed().as_millis()) as u64;
    let single_ops = (iters_single as f64 / single_secs) as u64;
    let multi_ops = ((iters_single as f64 * threads as f64) / multi_secs) as u64;

    // Normalized AIDA-style points
    let single_core_score = (single_ops / 18_000).max(100);
    let multi_core_score = (multi_ops / 18_000).max(100);
    let fp64_mflops = ((iters_single as f64 * 4.0 * threads as f64) / multi_secs / 1_000_000.0 * 10.0).round() / 10.0;

    CpuBenchmarkResult {
        single_core_score,
        multi_core_score,
        threads_used: threads,
        elapsed_ms: total_elapsed_ms,
        sha_ops_per_sec: multi_ops,
        fp64_mflops,
    }
}
