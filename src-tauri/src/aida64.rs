use crate::models::{
    Aida64Snapshot, BatteryInfo, CpuBenchmarkResult, PciDevice, SensorReading, StorageDeviceInfo,
    SystemSummary, UsbDevice,
};
use chrono::{DateTime, Utc};
use rayon::prelude::*;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use sysinfo::System;

#[cfg(unix)]
use crate::cmd_util::hidden_cmd;
#[cfg(unix)]
use std::{fs, path::Path};

#[cfg(unix)]
fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn collect_sensors() -> Vec<SensorReading> {
    let mut sensors = Vec::new();

    #[cfg(unix)]
    {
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
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature -ErrorAction SilentlyContinue | Select-Object InstanceName, CurrentTemperature) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for (idx, item) in arr.into_iter().enumerate() {
                    if let Some(tk) = item.get("CurrentTemperature").and_then(|v| v.as_f64()) {
                        let c = ((tk / 10.0 - 273.15) * 10.0).round() / 10.0;
                        if c > 0.0 && c < 130.0 {
                            sensors.push(SensorReading {
                                chip: "ACPI WMI".to_string(),
                                label: format!("Thermal Zone {}", idx),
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
    }

    sensors
}

fn collect_batteries() -> Vec<BatteryInfo> {
    let mut list = Vec::new();
    #[cfg(unix)]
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

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object Name, EstimatedChargeRemaining, DesignVoltage, Status) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for item in arr {
                    list.push(BatteryInfo {
                        name: item
                            .get("Name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Bateria")
                            .to_string(),
                        status: item
                            .get("Status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("OK")
                            .to_string(),
                        capacity_percent: item
                            .get("EstimatedChargeRemaining")
                            .and_then(|v| v.as_f64())
                            .map(|f| f as f32),
                        power_watts: None,
                        voltage_v: item
                            .get("DesignVoltage")
                            .and_then(|v| v.as_f64())
                            .map(|mv| (mv / 1000.0) as f32),
                        health_percent: None,
                        cycle_count: None,
                        technology: "Li-Ion".to_string(),
                        manufacturer: "Windows ACPI".to_string(),
                    });
                }
            }
        }
    }

    list
}

fn collect_storage_devices() -> Vec<StorageDeviceInfo> {
    let mut devices = Vec::new();

    #[cfg(unix)]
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
            let removable = read_trim(&p.join("removable")).as_deref() == Some("1");
            let rotational =
                read_trim(&p.join("queue/rotational")).unwrap_or_else(|| "0".to_string());
            let media_type = if removable {
                "USB / Removível".to_string()
            } else if name.starts_with("nvme") {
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

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_DiskDrive | Select-Object DeviceID, Model, SerialNumber, Size, InterfaceType, Status) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for item in arr {
                    let size_b = item.get("Size").and_then(|v| v.as_u64()).unwrap_or(0);
                    devices.push(StorageDeviceInfo {
                        name: item
                            .get("DeviceID")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Disk")
                            .to_string(),
                        model: item
                            .get("Model")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Disco Windows")
                            .trim()
                            .to_string(),
                        serial: item
                            .get("SerialNumber")
                            .and_then(|v| v.as_str())
                            .unwrap_or("N/D")
                            .trim()
                            .to_string(),
                        size_gb: ((size_b as f64 / 1_073_741_824.0) * 10.0).round() / 10.0,
                        media_type: item
                            .get("InterfaceType")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Disk")
                            .to_string(),
                        scheduler: "Windows".to_string(),
                        smart_status: item
                            .get("Status")
                            .and_then(|v| v.as_str())
                            .unwrap_or("OK")
                            .to_string(),
                        temperature_c: None,
                    });
                }
            }
        }
    }

    devices
}

#[cfg(unix)]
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
    #[cfg(unix)]
    if let Ok(out) = hidden_cmd("lspci").arg("-mm").output() {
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

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_PnPEntity -Filter "DeviceID LIKE 'PCI%'" | Select-Object -First 40 PNPClass, Manufacturer, Name, DeviceID) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for item in arr {
                    list.push(PciDevice {
                        slot: "PCI".to_string(),
                        class: item
                            .get("PNPClass")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Device")
                            .to_string(),
                        vendor: item
                            .get("Manufacturer")
                            .and_then(|v| v.as_str())
                            .unwrap_or("-")
                            .to_string(),
                        device: item
                            .get("Name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("PCI Device")
                            .to_string(),
                    });
                }
            }
        }
    }

    list
}

fn collect_usb_devices() -> Vec<UsbDevice> {
    let mut list = Vec::new();
    #[cfg(unix)]
    if let Ok(out) = hidden_cmd("lsusb").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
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

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_PnPEntity -Filter "DeviceID LIKE 'USB%'" | Select-Object -First 40 Name, DeviceID) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for (i, item) in arr.into_iter().enumerate() {
                    list.push(UsbDevice {
                        bus: "USB".to_string(),
                        device: format!("{:02}", i + 1),
                        id: item
                            .get("DeviceID")
                            .and_then(|v| v.as_str())
                            .unwrap_or("-")
                            .chars()
                            .take(24)
                            .collect(),
                        description: item
                            .get("Name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Dispositivo USB")
                            .to_string(),
                    });
                }
            }
        }
    }

    list
}

fn collect_system_summary() -> SystemSummary {
    #[cfg(unix)]
    let distro = {
        let mut d = System::long_os_version().unwrap_or_else(|| "Linux".to_string());
        if let Ok(os_rel) = fs::read_to_string("/etc/os-release") {
            for line in os_rel.lines() {
                if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                    d = rest.trim_matches('"').to_string();
                    break;
                }
            }
        }
        d
    };

    #[cfg(not(unix))]
    let distro = System::long_os_version().unwrap_or_else(|| "Windows".to_string());

    let hostname = System::host_name().unwrap_or_else(|| "localhost".to_string());
    let kernel = System::kernel_version().unwrap_or_else(|| std::env::consts::OS.to_string());
    let uptime_secs = System::uptime();

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let boot_epoch = now_secs.saturating_sub(uptime_secs) as i64;
    let boot_time_utc = DateTime::<Utc>::from_timestamp(boot_epoch, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string())
        .unwrap_or_else(|| "N/D".to_string());

    #[cfg(unix)]
    let (desktop_env, display_server) = {
        let de = std::env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("DESKTOP_SESSION"))
            .unwrap_or_else(|_| "Linux Desktop".to_string());
        let ds = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| {
            if std::env::var("WAYLAND_DISPLAY").is_ok() {
                "wayland".to_string()
            } else if std::env::var("DISPLAY").is_ok() {
                "x11".to_string()
            } else {
                "tty".to_string()
            }
        });
        (de, ds)
    };

    #[cfg(target_os = "windows")]
    let (desktop_env, display_server) = ("Windows Explorer / DWM".to_string(), "DWM (DirectX)".to_string());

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

    let single_core_score = (single_ops / 18_000).max(100);
    let multi_core_score = (multi_ops / 18_000).max(100);
    let fp64_mflops =
        ((iters_single as f64 * 4.0 * threads as f64) / multi_secs / 1_000_000.0 * 10.0).round()
            / 10.0;

    CpuBenchmarkResult {
        single_core_score,
        multi_core_score,
        threads_used: threads,
        elapsed_ms: total_elapsed_ms,
        sha_ops_per_sec: multi_ops,
        fp64_mflops,
    }
}
