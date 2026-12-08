use crate::cmd_util::hidden_cmd;
use crate::models::{DisplayOutput, GpuQuickMetric, GpuZInfo};

#[cfg(unix)]
use std::{fs, path::Path};

#[cfg(unix)]
fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(unix)]
fn vendor_from_id(id: &str) -> String {
    match id.to_lowercase().as_str() {
        "0x10de" => "NVIDIA".to_string(),
        "0x1002" => "AMD".to_string(),
        "0x8086" => "Intel".to_string(),
        "0x1a03" => "ASPEED".to_string(),
        "0x1234" | "0x1af4" => "VirtIO / QEMU".to_string(),
        other => other.to_string(),
    }
}

#[cfg(unix)]
fn lspci_name_for_slot(slot: &str) -> (String, String) {
    let short = slot.strip_prefix("0000:").unwrap_or(slot);
    if let Ok(out) = hidden_cmd("lspci").args(["-s", short, "-vmm"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        let mut device = String::new();
        let mut vendor = String::new();
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("Vendor:\t") {
                vendor = v.trim().to_string();
            } else if let Some(d) = line.strip_prefix("Device:\t") {
                device = d.trim().to_string();
            }
        }
        if !device.is_empty() {
            return (vendor, device);
        }
    }
    (String::new(), format!("GPU PCI {}", slot))
}

#[cfg(unix)]
fn read_hwmon_metrics(device_dir: &Path) -> (Option<f32>, Option<u64>, Option<f32>, Option<f32>) {
    let mut temp_c = None;
    let mut fan_rpm = None;
    let mut power_w = None;
    let mut power_cap_w = None;

    let hwmon_dir = device_dir.join("hwmon");
    if let Ok(entries) = fs::read_dir(&hwmon_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if temp_c.is_none() {
                if let Some(s) = read_trim(&p.join("temp1_input")) {
                    if let Ok(mc) = s.parse::<f32>() {
                        temp_c = Some((mc / 100.0).round() / 10.0);
                    }
                }
            }
            if fan_rpm.is_none() {
                if let Some(s) = read_trim(&p.join("fan1_input")) {
                    fan_rpm = s.parse::<u64>().ok();
                }
            }
            if power_w.is_none() {
                if let Some(s) = read_trim(&p.join("power1_average"))
                    .or_else(|| read_trim(&p.join("power1_input")))
                {
                    if let Ok(uw) = s.parse::<f32>() {
                        power_w = Some((uw / 100_000.0).round() / 10.0);
                    }
                }
            }
            if power_cap_w.is_none() {
                if let Some(s) = read_trim(&p.join("power1_cap")) {
                    if let Ok(uw) = s.parse::<f32>() {
                        power_cap_w = Some((uw / 100_000.0).round() / 10.0);
                    }
                }
            }
        }
    }
    (temp_c, fan_rpm, power_w, power_cap_w)
}

#[cfg(unix)]
fn read_display_outputs(card_name: &str) -> Vec<DisplayOutput> {
    let mut outputs = Vec::new();
    let prefix = format!("{}-", card_name);
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        let mut names: Vec<String> = entries
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with(&prefix) { Some(n) } else { None }
            })
            .collect();
        names.sort();
        for name in names {
            let p = Path::new("/sys/class/drm").join(&name);
            let status = read_trim(&p.join("status")).unwrap_or_else(|| "unknown".to_string());
            let enabled = read_trim(&p.join("enabled"))
                .map(|s| s == "enabled")
                .unwrap_or(false);
            let mode = read_trim(&p.join("modes"))
                .and_then(|s| s.lines().next().map(|l| l.to_string()))
                .unwrap_or_else(|| "-".to_string());
            let connector = name.strip_prefix(&prefix).unwrap_or(&name).to_string();
            outputs.push(DisplayOutput {
                connector,
                status,
                enabled,
                current_mode: mode,
            });
        }
    }
    outputs
}

fn query_nvidia_smi() -> Vec<GpuZInfo> {
    let out = hidden_cmd("nvidia-smi")
        .args([
            "--query-gpu=index,name,pci.bus_id,driver_version,vbios_version,pcie.link.gen.current,pcie.link.width.current,memory.total,memory.used,clocks.current.graphics,clocks.max.graphics,clocks.current.memory,utilization.gpu,temperature.gpu,fan.speed,power.draw,power.limit",
            "--format=csv,noheader,nounits",
        ])
        .output();

    let Ok(out) = out else { return Vec::new() };
    if !out.status.success() {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut gpus = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let cols: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if cols.len() < 17 {
            continue;
        }
        let parse_u64 = |s: &str| s.parse::<f64>().ok().map(|v| v.round() as u64);
        let parse_f32 = |s: &str| s.parse::<f32>().ok();

        gpus.push(GpuZInfo {
            index: cols[0].parse().unwrap_or(idx),
            name: cols[1].to_string(),
            vendor: "NVIDIA".to_string(),
            pci_slot: cols[2].to_string(),
            pci_id: "10de".to_string(),
            kernel_driver: "nvidia".to_string(),
            driver_version: cols[3].to_string(),
            vbios_version: cols[4].to_string(),
            pcie_link_speed: format!("PCIe Gen {}", cols[5]),
            pcie_link_width: format!("x{}", cols[6]),
            vram_total_mb: parse_u64(cols[7]),
            vram_used_mb: parse_u64(cols[8]),
            gpu_clock_mhz: parse_u64(cols[9]),
            gpu_max_clock_mhz: parse_u64(cols[10]),
            gpu_min_clock_mhz: None,
            mem_clock_mhz: parse_u64(cols[11]),
            utilization_percent: parse_f32(cols[12]),
            temperature_c: parse_f32(cols[13]),
            fan_speed_percent: parse_f32(cols[14]),
            fan_rpm: None,
            power_draw_watts: parse_f32(cols[15]),
            power_limit_watts: parse_f32(cols[16]),
            compute_apis: vec![
                "CUDA".to_string(),
                "Vulkan".to_string(),
                "DirectX 12 / OpenGL".to_string(),
                "NVENC/NVDEC".to_string(),
            ],
            outputs: Vec::new(),
        });
    }
    gpus
}

pub fn collect_gpuz() -> Vec<GpuZInfo> {
    let mut gpus = query_nvidia_smi();

    #[cfg(unix)]
    {
        let mut nvidia_slots: Vec<String> = gpus.iter().map(|g| g.pci_slot.to_lowercase()).collect();

        if let Ok(entries) = fs::read_dir("/sys/class/drm") {
            let mut cards: Vec<String> = entries
                .flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n.starts_with("card") && !n.contains('-') {
                        Some(n)
                    } else {
                        None
                    }
                })
                .collect();
            cards.sort();

            for card in cards {
                let card_path = Path::new("/sys/class/drm").join(&card);
                let dev_path = card_path.join("device");
                if !dev_path.exists() {
                    continue;
                }

                let pci_slot = fs::canonicalize(&dev_path)
                    .ok()
                    .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
                    .unwrap_or_else(|| card.clone());

                let outputs = read_display_outputs(&card);

                if let Some(pos) = nvidia_slots
                    .iter()
                    .position(|s| s.ends_with(&pci_slot.to_lowercase()))
                {
                    gpus[pos].outputs = outputs;
                    continue;
                }

                let vendor_hex = read_trim(&dev_path.join("vendor")).unwrap_or_default();
                let device_hex = read_trim(&dev_path.join("device")).unwrap_or_default();
                let vendor = vendor_from_id(&vendor_hex);

                let (lspci_vendor, lspci_dev) = lspci_name_for_slot(&pci_slot);
                let name = if lspci_dev.is_empty() {
                    format!("{} GPU ({})", vendor, card)
                } else {
                    lspci_dev
                };
                let vendor_final = if vendor.starts_with("0x") && !lspci_vendor.is_empty() {
                    lspci_vendor
                } else {
                    vendor
                };

                let kernel_driver = fs::read_link(dev_path.join("driver"))
                    .ok()
                    .and_then(|p| p.file_name().map(|s| s.to_string_lossy().to_string()))
                    .unwrap_or_else(|| "drm".to_string());

                let vbios_version = read_trim(&dev_path.join("vbios_version"))
                    .unwrap_or_else(|| "Integrada / N/D".to_string());

                let pcie_link_speed = read_trim(&dev_path.join("current_link_speed"))
                    .unwrap_or_else(|| "Integrado / PCIe".to_string());
                let pcie_link_width = read_trim(&dev_path.join("current_link_width"))
                    .map(|w| format!("x{}", w))
                    .unwrap_or_else(|| "-".to_string());

                let vram_total_mb = read_trim(&dev_path.join("mem_info_vram_total"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|b| b / 1_048_576);
                let vram_used_mb = read_trim(&dev_path.join("mem_info_vram_used"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|b| b / 1_048_576);
                let amd_busy = read_trim(&dev_path.join("gpu_busy_percent"))
                    .and_then(|s| s.parse::<f32>().ok());

                let intel_cur = read_trim(&card_path.join("gt_cur_freq_mhz"))
                    .or_else(|| read_trim(&card_path.join("gt_act_freq_mhz")))
                    .and_then(|s| s.parse::<u64>().ok());
                let intel_max = read_trim(&card_path.join("gt_RP0_freq_mhz"))
                    .or_else(|| read_trim(&card_path.join("gt_max_freq_mhz")))
                    .and_then(|s| s.parse::<u64>().ok());
                let intel_min = read_trim(&card_path.join("gt_RPn_freq_mhz"))
                    .or_else(|| read_trim(&card_path.join("gt_min_freq_mhz")))
                    .and_then(|s| s.parse::<u64>().ok());

                let utilization_percent = amd_busy.or_else(|| match (intel_cur, intel_min, intel_max) {
                    (Some(cur), Some(min), Some(max)) if max > min => {
                        let pct = ((cur.saturating_sub(min)) as f32 / (max - min) as f32) * 100.0;
                        Some((pct.clamp(0.0, 100.0) * 10.0).round() / 10.0)
                    }
                    _ => None,
                });

                let (temp_c, fan_rpm, power_draw_watts, power_limit_watts) =
                    read_hwmon_metrics(&dev_path);

                let mut compute_apis = vec!["OpenGL (Mesa)".to_string(), "Vulkan".to_string()];
                if vendor_final == "Intel" {
                    compute_apis.push("VA-API".to_string());
                    compute_apis.push("OpenVINO / QuickSync".to_string());
                } else if vendor_final == "AMD" {
                    compute_apis.push("VA-API".to_string());
                    if Path::new("/dev/kfd").exists() {
                        compute_apis.push("ROCm / HIP".to_string());
                    }
                }

                let driver_version = read_trim(&Path::new("/proc/sys/kernel/osrelease"))
                    .map(|k| format!("{} (Linux {})", kernel_driver, k))
                    .unwrap_or_else(|| kernel_driver.clone());

                nvidia_slots.push(pci_slot.to_lowercase());
                gpus.push(GpuZInfo {
                    index: gpus.len(),
                    name,
                    vendor: vendor_final,
                    pci_slot,
                    pci_id: format!("{}:{}", vendor_hex, device_hex),
                    kernel_driver,
                    driver_version,
                    vbios_version,
                    pcie_link_speed,
                    pcie_link_width,
                    vram_total_mb,
                    vram_used_mb,
                    gpu_clock_mhz: intel_cur,
                    gpu_max_clock_mhz: intel_max,
                    gpu_min_clock_mhz: intel_min,
                    mem_clock_mhz: None,
                    utilization_percent,
                    temperature_c: temp_c,
                    fan_speed_percent: None,
                    fan_rpm,
                    power_draw_watts,
                    power_limit_watts,
                    compute_apis,
                    outputs,
                });
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_VideoController | Select-Object Name, AdapterCompatibility, DriverVersion, AdapterRAM, PNPDeviceID, VideoModeDescription) | ConvertTo-Json -Compress"#;
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for item in arr {
                    let name = item
                        .get("Name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("GPU Windows")
                        .to_string();
                    if gpus
                        .iter()
                        .any(|g| g.name.to_lowercase() == name.to_lowercase())
                    {
                        continue;
                    }
                    let vendor_raw = item
                        .get("AdapterCompatibility")
                        .and_then(|v| v.as_str())
                        .unwrap_or("GPU");
                    let vendor = if vendor_raw.to_lowercase().contains("nvidia") {
                        "NVIDIA"
                    } else if vendor_raw.to_lowercase().contains("amd")
                        || vendor_raw.to_lowercase().contains("ati")
                    {
                        "AMD"
                    } else if vendor_raw.to_lowercase().contains("intel") {
                        "Intel"
                    } else {
                        vendor_raw
                    }
                    .to_string();

                    let vram_mb = item
                        .get("AdapterRAM")
                        .and_then(|v| v.as_u64())
                        .filter(|&b| b > 0)
                        .map(|b| b / 1_048_576);
                    let driver_version = item
                        .get("DriverVersion")
                        .and_then(|v| v.as_str())
                        .unwrap_or("WDDM")
                        .to_string();
                    let pnp = item
                        .get("PNPDeviceID")
                        .and_then(|v| v.as_str())
                        .unwrap_or("-")
                        .to_string();
                    let mode = item
                        .get("VideoModeDescription")
                        .and_then(|v| v.as_str())
                        .unwrap_or("-")
                        .to_string();

                    gpus.push(GpuZInfo {
                        index: gpus.len(),
                        name,
                        vendor,
                        pci_slot: "PCIe / WDDM".to_string(),
                        pci_id: pnp,
                        kernel_driver: "WDDM".to_string(),
                        driver_version,
                        vbios_version: "N/D".to_string(),
                        pcie_link_speed: "PCIe".to_string(),
                        pcie_link_width: "-".to_string(),
                        vram_total_mb: vram_mb,
                        vram_used_mb: None,
                        gpu_clock_mhz: None,
                        gpu_max_clock_mhz: None,
                        gpu_min_clock_mhz: None,
                        mem_clock_mhz: None,
                        utilization_percent: None,
                        temperature_c: None,
                        fan_speed_percent: None,
                        fan_rpm: None,
                        power_draw_watts: None,
                        power_limit_watts: None,
                        compute_apis: vec![
                            "DirectX 12".to_string(),
                            "Vulkan".to_string(),
                            "OpenGL".to_string(),
                        ],
                        outputs: vec![DisplayOutput {
                            connector: "Monitor Principal".to_string(),
                            status: "connected".to_string(),
                            enabled: true,
                            current_mode: mode,
                        }],
                    });
                }
            }
        }
    }

    gpus
}

pub fn collect_quick_gpus() -> Vec<GpuQuickMetric> {
    collect_gpuz()
        .into_iter()
        .map(|g| GpuQuickMetric {
            index: g.index,
            name: g.name,
            vendor: g.vendor,
            utilization_percent: g.utilization_percent,
            vram_used_mb: g.vram_used_mb,
            vram_total_mb: g.vram_total_mb,
            temperature_c: g.temperature_c,
            clock_mhz: g.gpu_clock_mhz,
            power_watts: g.power_draw_watts,
        })
        .collect()
}
