use crate::models::{
    Aida64Snapshot, AudioDeviceInfo, BatteryInfo, CpuBenchmarkResult, KernelModuleInfo,
    MemoryBenchmarkResult, PciDevice, SensorReading, StorageDeviceInfo, SystemSummary, UsbDevice,
};
use chrono::{DateTime, Utc};
use rayon::prelude::*;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use sysinfo::System;

#[cfg(unix)]
use crate::cmd_util::hidden_cmd;
#[cfg(unix)]
use std::{collections::HashMap, fs, path::Path};

#[cfg(unix)]
fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn friendly_chip_name(chip: &str) -> String {
    let low = chip.to_lowercase();
    if low.contains("coretemp") {
        "Processador Intel (coretemp)".to_string()
    } else if low.contains("k10temp") || low.contains("zenpower") {
        "Processador AMD (k10temp)".to_string()
    } else if low.contains("acpitz") || low.contains("acpi thermal") {
        "Placa-Mãe / ACPI".to_string()
    } else if low.contains("nvme") {
        "SSD NVMe".to_string()
    } else if low.contains("drivetemp") {
        "Disco SATA/HDD".to_string()
    } else if low.contains("amdgpu") {
        "Placa de Vídeo AMD".to_string()
    } else if low.contains("nouveau") || low.contains("nvidia") {
        "Placa de Vídeo NVIDIA".to_string()
    } else if low.contains("i915") || low.contains("xe") {
        "Gráficos Intel".to_string()
    } else if low.contains("iwlwifi") || low.contains("mt79") || low.contains("rtw") {
        "Placa Wi-Fi".to_string()
    } else if low.contains("nct") || low.contains("it87") || low.contains("w836") || low.contains("asus") || low.contains("gigabyte") {
        format!("Super I/O Placa-Mãe ({})", chip)
    } else if low.contains("bat") {
        format!("Bateria ({})", chip)
    } else {
        chip.to_string()
    }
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
                let friendly_chip = friendly_chip_name(&chip);

                if let Ok(files) = fs::read_dir(&dir) {
                    let mut file_names: Vec<String> = files
                        .flatten()
                        .map(|f| f.file_name().to_string_lossy().to_string())
                        .collect();
                    file_names.sort();

                    for fname in &file_names {
                        if !fname.ends_with("_input") && !fname.ends_with("_average") {
                            continue;
                        }
                        if fname.ends_with("_average") {
                            let alt = fname.replace("_average", "_input");
                            if file_names.contains(&alt) {
                                continue;
                            }
                        }
                        let prefix = fname
                            .trim_end_matches("_input")
                            .trim_end_matches("_average");
                        let Some(raw) = read_trim(&dir.join(fname)) else { continue };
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

                        let min = read_trim(&dir.join(format!("{}_min", prefix)))
                            .and_then(|s| s.parse::<f64>().ok())
                            .map(|v| (v / scale * 100.0).round() / 100.0);
                        let max = read_trim(&dir.join(format!("{}_max", prefix)))
                            .and_then(|s| s.parse::<f64>().ok())
                            .map(|v| (v / scale * 100.0).round() / 100.0);
                        let critical = read_trim(&dir.join(format!("{}_crit", prefix)))
                            .and_then(|s| s.parse::<f64>().ok())
                            .map(|v| (v / scale * 100.0).round() / 100.0);

                        sensors.push(SensorReading {
                            chip: chip.clone(),
                            friendly_chip: friendly_chip.clone(),
                            label,
                            category: category.to_string(),
                            value: (value * 100.0).round() / 100.0,
                            unit: unit.to_string(),
                            min,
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
                                friendly_chip: "Zonas Térmicas ACPI".to_string(),
                                label: ztype,
                                category: "temperature".to_string(),
                                value: c,
                                unit: "°C".to_string(),
                                min: None,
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
                                friendly_chip: "Zonas Térmicas ACPI (Windows)".to_string(),
                                label: format!("Thermal Zone {}", idx),
                                category: "temperature".to_string(),
                                value: c,
                                unit: "°C".to_string(),
                                min: None,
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

            let transport = if name.starts_with("nvme") {
                "NVMe / PCIe".to_string()
            } else if removable {
                "USB".to_string()
            } else if name.starts_with("vd") {
                "VirtIO".to_string()
            } else if name.starts_with("mmcblk") {
                "eMMC / SD".to_string()
            } else {
                "SATA / AHCI".to_string()
            };

            let vendor = read_trim(&p.join("device/vendor")).unwrap_or_else(|| "-".to_string());
            let model = read_trim(&p.join("device/model")).unwrap_or_else(|| name.clone());
            let serial = read_trim(&p.join("device/serial")).unwrap_or_else(|| "N/D".to_string());
            let firmware_rev = read_trim(&p.join("device/firmware_rev"))
                .or_else(|| read_trim(&p.join("device/rev")))
                .unwrap_or_else(|| "-".to_string());
            let logical_block_size = read_trim(&p.join("queue/logical_block_size"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(512);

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
                vendor,
                model,
                serial,
                firmware_rev,
                size_gb,
                media_type,
                transport,
                logical_block_size,
                scheduler,
                smart_status,
                temperature_c: temp_c,
            });
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_DiskDrive | Select-Object DeviceID, Manufacturer, Model, SerialNumber, FirmwareRevision, Size, InterfaceType, BytesPerSector, Status) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for item in arr {
                    let size_b = item.get("Size").and_then(|v| v.as_u64()).unwrap_or(0);
                    let iface = item
                        .get("InterfaceType")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Disk")
                        .to_string();
                    devices.push(StorageDeviceInfo {
                        name: item
                            .get("DeviceID")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Disk")
                            .to_string(),
                        vendor: item
                            .get("Manufacturer")
                            .and_then(|v| v.as_str())
                            .unwrap_or("-")
                            .trim()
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
                        firmware_rev: item
                            .get("FirmwareRevision")
                            .and_then(|v| v.as_str())
                            .unwrap_or("-")
                            .trim()
                            .to_string(),
                        size_gb: ((size_b as f64 / 1_073_741_824.0) * 10.0).round() / 10.0,
                        media_type: iface.clone(),
                        transport: iface,
                        logical_block_size: item
                            .get("BytesPerSector")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(512),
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

fn collect_audio_devices() -> Vec<AudioDeviceInfo> {
    let mut list = Vec::new();

    #[cfg(unix)]
    {
        let mut pcm_by_card: HashMap<String, Vec<String>> = HashMap::new();
        if let Ok(pcm) = fs::read_to_string("/proc/asound/pcm") {
            for line in pcm.lines() {
                // Format: 00-00: ALC662 rev3 Analog : ALC662 rev3 Analog : playback 1 : capture 1
                let parts: Vec<&str> = line.split(':').map(|s| s.trim()).collect();
                if parts.len() >= 2 {
                    if let Some((card_num, _dev_num)) = parts[0].split_once('-') {
                        let card_idx = card_num.parse::<u32>().map(|n| n.to_string()).unwrap_or_else(|_| card_num.to_string());
                        let caps = if parts.len() > 3 {
                            format!(" ({})", parts[3..].join(" / "))
                        } else {
                            String::new()
                        };
                        pcm_by_card
                            .entry(card_idx)
                            .or_default()
                            .push(format!("{}{}", parts[1], caps));
                    }
                }
            }
        }

        if let Ok(cards) = fs::read_to_string("/proc/asound/cards") {
            let lines: Vec<&str> = cards.lines().collect();
            let mut i = 0;
            while i < lines.len() {
                let l = lines[i].trim();
                if let Some((idx_str, rest)) = l.split_once(' ') {
                    if idx_str.chars().all(|c| c.is_ascii_digit()) {
                        let driver = rest
                            .split(':')
                            .next()
                            .unwrap_or(rest)
                            .trim()
                            .to_string();
                        let name = lines
                            .get(i + 1)
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| rest.trim().to_string());
                        let devices = pcm_by_card.remove(idx_str).unwrap_or_default();
                        list.push(AudioDeviceInfo {
                            card: format!("Card #{}", idx_str),
                            name,
                            driver,
                            devices,
                        });
                        i += 2;
                        continue;
                    }
                }
                i += 1;
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_SoundDevice -ErrorAction SilentlyContinue | Select-Object Name, Manufacturer, Status) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for (i, item) in arr.into_iter().enumerate() {
                    list.push(AudioDeviceInfo {
                        card: format!("Áudio #{}", i),
                        name: item.get("Name").and_then(|v| v.as_str()).unwrap_or("Dispositivo de Áudio").to_string(),
                        driver: item.get("Manufacturer").and_then(|v| v.as_str()).unwrap_or("Windows").to_string(),
                        devices: vec![item.get("Status").and_then(|v| v.as_str()).unwrap_or("OK").to_string()],
                    });
                }
            }
        }
    }

    list
}

fn categorize_module(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if n.contains("nvidia") || n.contains("amdgpu") || n.contains("i915") || n.contains("drm") || n.contains("xe") || n.contains("nouveau") || n.contains("radeon") {
        "Vídeo / GPU"
    } else if n.contains("snd") || n.contains("hda") || n.contains("audio") || n.contains("alsa") {
        "Áudio"
    } else if n.contains("iwl") || n.contains("wifi") || n.contains("wl") || n.contains("ath") || n.contains("rtw") || n.contains("r816") || n.contains("e1000") || n.contains("igb") || n.contains("bt") || n.contains("blue") || n.contains("nf_") || n.contains("ip_") || n.contains("wireguard") || n.contains("tun") {
        "Rede / Bluetooth"
    } else if n.contains("nvme") || n.contains("ahci") || n.contains("sata") || n.contains("scsi") || n.contains("sd_") || n.contains("ext4") || n.contains("btrfs") || n.contains("xfs") || n.contains("fat") || n.contains("ntfs") || n.contains("fuse") || n.contains("dm_") {
        "Disco / FS"
    } else if n.contains("kvm") || n.contains("virtio") || n.contains("vbox") || n.contains("overlay") || n.contains("br_netfilter") {
        "Virtualização"
    } else if n.contains("usb") || n.contains("hid") || n.contains("xhci") || n.contains("ehci") || n.contains("uvc") || n.contains("input") {
        "USB / Periféricos"
    } else {
        "Kernel / Sistema"
    }
}

fn collect_kernel_modules() -> (usize, Vec<KernelModuleInfo>) {
    #[cfg(unix)]
    {
        let Ok(content) = fs::read_to_string("/proc/modules") else {
            return (0, Vec::new());
        };
        let mut mods = Vec::new();
        for line in content.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() < 3 {
                continue;
            }
            let name = cols[0].to_string();
            let size_bytes = cols[1].parse::<u64>().unwrap_or(0);
            let used_by = cols[2].parse::<u32>().unwrap_or(0);
            let category = categorize_module(&name).to_string();
            mods.push(KernelModuleInfo {
                name,
                size_kb: (size_bytes / 1024).max(1),
                used_by_count: used_by,
                category,
            });
        }
        let total = mods.len();
        mods.sort_by(|a, b| b.size_kb.cmp(&a.size_kb));
        mods.truncate(80);
        return (total, mods);
    }

    #[cfg(not(unix))]
    {
        (0, Vec::new())
    }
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

#[cfg(unix)]
fn pci_driver_for_slot(slot: &str) -> String {
    let full = if slot.matches(':').count() == 1 {
        format!("0000:{}", slot)
    } else {
        slot.to_string()
    };
    let drv_link = Path::new("/sys/bus/pci/devices").join(full).join("driver");
    fs::read_link(drv_link)
        .ok()
        .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
        .unwrap_or_else(|| "-".to_string())
}

fn collect_pci_devices() -> Vec<PciDevice> {
    let mut list = Vec::new();
    #[cfg(unix)]
    if let Ok(out) = hidden_cmd("lspci").arg("-mm").output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let f = parse_lspci_quoted(line);
            if f.len() >= 4 {
                let driver = pci_driver_for_slot(&f[0]);
                list.push(PciDevice {
                    slot: f[0].clone(),
                    class: f[1].clone(),
                    vendor: f[2].clone(),
                    device: f[3].clone(),
                    driver,
                });
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_PnPEntity -Filter "DeviceID LIKE 'PCI%'" | Select-Object -First 50 PNPClass, Manufacturer, Name, Service) | ConvertTo-Json -Compress"#;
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
                        driver: item
                            .get("Service")
                            .and_then(|v| v.as_str())
                            .unwrap_or("-")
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

fn collect_system_summary(loaded_modules_count: usize) -> SystemSummary {
    let mut sys = System::new();
    sys.refresh_cpu_list(sysinfo::CpuRefreshKind::everything());
    sys.refresh_memory();

    let cpu_summary = sys
        .cpus()
        .first()
        .map(|c| format!("{} ({} threads)", c.brand().trim(), sys.cpus().len()))
        .unwrap_or_else(|| "CPU".to_string());
    let ram_total_gb = (sys.total_memory() as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
    let ram_used_gb = (sys.used_memory() as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
    let ram_summary = format!("{:.1} GB usados / {:.1} GB totais", ram_used_gb, ram_total_gb);

    let gpus = crate::gpuz::collect_gpuz();
    let gpu_summary = if gpus.is_empty() {
        "Nenhuma GPU detectada".to_string()
    } else {
        gpus.iter()
            .map(|g| g.name.clone())
            .collect::<Vec<_>>()
            .join(" + ")
    };

    #[cfg(unix)]
    let (distro, kernel_full, boot_mode, init_system, desktop_env, display_server, username, shell, locale, kernel_cmdline, board_summary) = {
        let mut d = System::long_os_version().unwrap_or_else(|| "Linux".to_string());
        if let Ok(os_rel) = fs::read_to_string("/etc/os-release") {
            for line in os_rel.lines() {
                if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                    d = rest.trim_matches('"').to_string();
                    break;
                }
            }
        }
        let kfull = read_trim(Path::new("/proc/version"))
            .unwrap_or_else(|| System::kernel_version().unwrap_or_else(|| "Linux".to_string()));
        let bmode = if Path::new("/sys/firmware/efi").exists() {
            "UEFI (GPT)".to_string()
        } else {
            "Legacy BIOS".to_string()
        };
        let init = if Path::new("/run/systemd/system").exists() {
            "systemd".to_string()
        } else {
            "init".to_string()
        };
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
        let user = std::env::var("USER").unwrap_or_else(|_| "N/D".to_string());
        let sh = std::env::var("SHELL").unwrap_or_else(|_| "N/D".to_string());
        let loc = std::env::var("LANG").unwrap_or_else(|_| "N/D".to_string());
        let cmdline = read_trim(Path::new("/proc/cmdline")).unwrap_or_else(|| "N/D".to_string());
        let bv = read_trim(Path::new("/sys/devices/virtual/dmi/id/board_vendor")).unwrap_or_default();
        let bn = read_trim(Path::new("/sys/devices/virtual/dmi/id/board_name")).unwrap_or_default();
        let board = format!("{} {}", bv, bn).trim().to_string();
        let board_s = if board.is_empty() { "N/D".to_string() } else { board };
        (d, kfull, bmode, init, de, ds, user, sh, loc, cmdline, board_s)
    };

    #[cfg(target_os = "windows")]
    let (distro, kernel_full, boot_mode, init_system, desktop_env, display_server, username, shell, locale, kernel_cmdline, board_summary) = {
        let d = System::long_os_version().unwrap_or_else(|| "Windows".to_string());
        let kfull = System::kernel_version().unwrap_or_else(|| "Windows NT".to_string());
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "Windows".to_string());
        (
            d,
            kfull,
            "UEFI / Windows Boot".to_string(),
            "Windows SCM".to_string(),
            "Windows Explorer / DWM".to_string(),
            "DWM (DirectX)".to_string(),
            user,
            "PowerShell / CMD".to_string(),
            "pt-BR".to_string(),
            "N/D".to_string(),
            "Placa-Mãe Windows".to_string(),
        )
    };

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

    SystemSummary {
        hostname,
        distro,
        kernel,
        kernel_full,
        arch: std::env::consts::ARCH.to_string(),
        boot_mode,
        init_system,
        desktop_env,
        display_server,
        username,
        shell,
        locale,
        uptime_secs,
        boot_time_utc,
        kernel_cmdline,
        loaded_modules_count,
        cpu_summary,
        gpu_summary,
        ram_summary,
        board_summary,
    }
}

pub fn collect_aida64() -> Aida64Snapshot {
    let (loaded_modules_count, kernel_modules) = collect_kernel_modules();
    Aida64Snapshot {
        system: collect_system_summary(loaded_modules_count),
        sensors: collect_sensors(),
        batteries: collect_batteries(),
        storage_devices: collect_storage_devices(),
        audio_devices: collect_audio_devices(),
        pci_devices: collect_pci_devices(),
        usb_devices: collect_usb_devices(),
        kernel_modules,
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
    let integer_mops =
        ((iters_single as f64 * 6.0 * threads as f64) / multi_secs / 1_000_000.0 * 10.0).round()
            / 10.0;
    let scaling_efficiency_pct = ((multi_core_score as f64
        / (single_core_score as f64 * threads as f64))
        * 1000.0)
        .round()
        / 10.0;

    CpuBenchmarkResult {
        single_core_score,
        multi_core_score,
        threads_used: threads,
        elapsed_ms: total_elapsed_ms,
        sha_ops_per_sec: multi_ops,
        fp64_mflops,
        integer_mops,
        scaling_efficiency_pct: scaling_efficiency_pct.clamp(0.0, 100.0),
    }
}

/// Native AIDA64-style Cache & Memory Bandwidth + Pointer-Chase Latency Benchmark
pub fn run_memory_benchmark() -> MemoryBenchmarkResult {
    let t_start = Instant::now();
    let buffer_mb: usize = 64;
    let elems = (buffer_mb * 1024 * 1024) / std::mem::size_of::<u64>(); // 8M u64 = 64 MB
    let bytes_f = (elems * std::mem::size_of::<u64>()) as f64;
    let passes = 4u32;

    let mut buf_a: Vec<u64> = vec![0xA5A5_5A5A_1234_5678u64; elems];
    let mut buf_b: Vec<u64> = vec![0u64; elems];

    // 1) Write throughput
    let tw = Instant::now();
    for p in 0..passes {
        let val = 0x1122_3344_5566_7788u64.wrapping_add(p as u64);
        buf_a.fill(val);
        std::hint::black_box(&buf_a);
    }
    let write_s = tw.elapsed().as_secs_f64().max(0.0001);
    let write_gb_s = (((bytes_f * passes as f64) / write_s) / 1e9 * 100.0).round() / 100.0;

    // 2) Copy throughput (reads buf_a + writes buf_b => 2x bytes moved; AIDA64 reports copy buffer rate)
    let tc = Instant::now();
    for _ in 0..passes {
        buf_b.copy_from_slice(&buf_a);
        std::hint::black_box(&buf_b);
    }
    let copy_s = tc.elapsed().as_secs_f64().max(0.0001);
    let copy_gb_s = (((bytes_f * passes as f64) / copy_s) / 1e9 * 100.0).round() / 100.0;

    // 3) Read throughput (unrolled sum across chunks)
    let tr = Instant::now();
    let mut acc = 0u64;
    for _ in 0..passes {
        for chunk in buf_b.chunks_exact(8) {
            acc = acc
                .wrapping_add(chunk[0])
                .wrapping_add(chunk[1])
                .wrapping_add(chunk[2])
                .wrapping_add(chunk[3])
                .wrapping_add(chunk[4])
                .wrapping_add(chunk[5])
                .wrapping_add(chunk[6])
                .wrapping_add(chunk[7]);
        }
    }
    std::hint::black_box(acc);
    let read_s = tr.elapsed().as_secs_f64().max(0.0001);
    let read_gb_s = (((bytes_f * passes as f64) / read_s) / 1e9 * 100.0).round() / 100.0;

    // 4) Pointer-chase L1 latency (16 KB ring, fits inside L1d)
    let l1_n = 2048usize; // 2048 * 8 = 16 KB
    let mut l1_ring: Vec<usize> = (0..l1_n).map(|i| (i * 17 + 13) % l1_n).collect();
    // Build single full cycle via stride coprime with power of two
    for i in 0..l1_n {
        l1_ring[i] = (i + 37) & (l1_n - 1);
    }
    let l1_hops = 4_000_000usize;
    let tl1 = Instant::now();
    let mut idx = 0usize;
    for _ in 0..l1_hops {
        idx = unsafe { *l1_ring.get_unchecked(idx) };
    }
    std::hint::black_box(idx);
    let l1_ns = ((tl1.elapsed().as_nanos() as f64 / l1_hops as f64) * 100.0).round() / 100.0;

    // 5) Pointer-chase RAM latency (32 MB ring, exceeds L3 cache)
    let ram_n = 4 * 1024 * 1024; // 4M * 8B = 32 MB
    let mut ram_ring: Vec<usize> = vec![0; ram_n];
    // Stride of 1048579 (prime, coprime with 2^22) visits every cache line unpredictably
    let stride = 1_048_579usize;
    for i in 0..ram_n {
        ram_ring[i] = (i.wrapping_add(stride)) & (ram_n - 1);
    }
    let ram_hops = 1_000_000usize;
    let tram = Instant::now();
    let mut ridx = 0usize;
    for _ in 0..ram_hops {
        ridx = unsafe { *ram_ring.get_unchecked(ridx) };
    }
    std::hint::black_box(ridx);
    let ram_ns = ((tram.elapsed().as_nanos() as f64 / ram_hops as f64) * 10.0).round() / 10.0;

    MemoryBenchmarkResult {
        read_gb_s,
        write_gb_s,
        copy_gb_s,
        l1_latency_ns: l1_ns,
        ram_latency_ns: ram_ns,
        buffer_mb,
        elapsed_ms: t_start.elapsed().as_millis() as u64,
    }
}
