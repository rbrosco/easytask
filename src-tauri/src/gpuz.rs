use crate::cmd_util::hidden_cmd;
use crate::models::{DisplayOutput, GpuQuickMetric, GpuZInfo, VideoCodecSupport};

#[cfg(unix)]
use std::{fs, path::Path, sync::OnceLock};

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
struct LspciDetails {
    vendor: String,
    device: String,
    svendor: String,
    sdevice: String,
    rev: String,
}

#[cfg(unix)]
fn lspci_details_for_slot(slot: &str) -> LspciDetails {
    let mut info = LspciDetails {
        vendor: String::new(),
        device: String::new(),
        svendor: "N/D".to_string(),
        sdevice: "N/D".to_string(),
        rev: "-".to_string(),
    };
    let short = slot.strip_prefix("0000:").unwrap_or(slot);
    if let Ok(out) = hidden_cmd("lspci").args(["-s", short, "-vmm"]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("Vendor:\t") {
                info.vendor = v.trim().to_string();
            } else if let Some(d) = line.strip_prefix("Device:\t") {
                info.device = d.trim().to_string();
            } else if let Some(sv) = line.strip_prefix("SVendor:\t") {
                info.svendor = sv.trim().to_string();
            } else if let Some(sd) = line.strip_prefix("SDevice:\t") {
                info.sdevice = sd.trim().to_string();
            } else if let Some(r) = line.strip_prefix("Rev:\t") {
                info.rev = format!("0x{}", r.trim());
            }
        }
    }
    info
}

/// Parses EDID 1.3/1.4 descriptor blocks (bytes 54..126) to extract monitor model name (tag 0xFC).
#[cfg(unix)]
fn parse_edid_monitor_name(edid_path: &Path) -> Option<String> {
    let bytes = fs::read(edid_path).ok()?;
    if bytes.len() < 128 {
        return None;
    }
    // Verify EDID header
    if bytes[0..8] != [0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00] {
        return None;
    }
    for offset in [54usize, 72, 90, 108] {
        let block = &bytes[offset..offset + 18];
        if block[0] == 0x00 && block[1] == 0x00 && block[2] == 0x00 && block[3] == 0xFC {
            let raw: String = block[5..18]
                .iter()
                .take_while(|&&b| b != 0x0A && b != 0x00)
                .filter(|&&b| (0x20..=0x7E).contains(&b))
                .map(|&b| b as char)
                .collect();
            let trimmed = raw.trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

#[cfg(unix)]
struct HwmonGpuMetrics {
    temp_c: Option<f32>,
    temp_hotspot_c: Option<f32>,
    temp_mem_c: Option<f32>,
    fan_rpm: Option<u64>,
    power_w: Option<f32>,
    power_cap_w: Option<f32>,
    voltage_mv: Option<f32>,
}

#[cfg(unix)]
fn read_hwmon_metrics(device_dir: &Path) -> HwmonGpuMetrics {
    let mut m = HwmonGpuMetrics {
        temp_c: None,
        temp_hotspot_c: None,
        temp_mem_c: None,
        fan_rpm: None,
        power_w: None,
        power_cap_w: None,
        voltage_mv: None,
    };

    let hwmon_dir = device_dir.join("hwmon");
    if let Ok(entries) = fs::read_dir(&hwmon_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if m.temp_c.is_none() {
                if let Some(s) = read_trim(&p.join("temp1_input")) {
                    if let Ok(mc) = s.parse::<f32>() {
                        m.temp_c = Some((mc / 100.0).round() / 10.0);
                    }
                }
            }
            if m.temp_hotspot_c.is_none() {
                if let Some(s) = read_trim(&p.join("temp2_input")) {
                    if let Ok(mc) = s.parse::<f32>() {
                        m.temp_hotspot_c = Some((mc / 100.0).round() / 10.0);
                    }
                }
            }
            if m.temp_mem_c.is_none() {
                if let Some(s) = read_trim(&p.join("temp3_input")) {
                    if let Ok(mc) = s.parse::<f32>() {
                        m.temp_mem_c = Some((mc / 100.0).round() / 10.0);
                    }
                }
            }
            if m.fan_rpm.is_none() {
                if let Some(s) = read_trim(&p.join("fan1_input")) {
                    m.fan_rpm = s.parse::<u64>().ok();
                }
            }
            if m.power_w.is_none() {
                if let Some(s) = read_trim(&p.join("power1_average"))
                    .or_else(|| read_trim(&p.join("power1_input")))
                {
                    if let Ok(uw) = s.parse::<f32>() {
                        m.power_w = Some((uw / 100_000.0).round() / 10.0);
                    }
                }
            }
            if m.power_cap_w.is_none() {
                if let Some(s) = read_trim(&p.join("power1_cap")) {
                    if let Ok(uw) = s.parse::<f32>() {
                        m.power_cap_w = Some((uw / 100_000.0).round() / 10.0);
                    }
                }
            }
            if m.voltage_mv.is_none() {
                if let Some(s) = read_trim(&p.join("in0_input")) {
                    if let Ok(mv) = s.parse::<f32>() {
                        if mv > 0.0 {
                            m.voltage_mv = Some(mv.round());
                        }
                    }
                }
            }
        }
    }
    m
}

/// Parses AMD pp_dpm_sclk / pp_dpm_mclk to extract (current_mhz, min_mhz, max_mhz)
#[cfg(unix)]
fn parse_amd_dpm_clocks(path: &Path) -> (Option<u64>, Option<u64>, Option<u64>) {
    let Some(content) = read_trim(path) else {
        return (None, None, None);
    };
    let mut cur = None;
    let mut min_v: Option<u64> = None;
    let mut max_v: Option<u64> = None;
    for line in content.lines() {
        let is_cur = line.contains('*');
        if let Some(mhz_tok) = line.split_whitespace().find(|t| t.ends_with("Mhz") || t.ends_with("MHz")) {
            let digits = mhz_tok.trim_end_matches("Mhz").trim_end_matches("MHz");
            if let Ok(v) = digits.parse::<u64>() {
                if is_cur {
                    cur = Some(v);
                }
                min_v = Some(min_v.map(|m| m.min(v)).unwrap_or(v));
                max_v = Some(max_v.map(|m| m.max(v)).unwrap_or(v));
            }
        }
    }
    (cur, min_v, max_v)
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
            let dpms = read_trim(&p.join("dpms")).unwrap_or_else(|| "-".to_string());
            let available_modes: Vec<String> = read_trim(&p.join("modes"))
                .map(|s| {
                    let mut uniq = Vec::new();
                    for l in s.lines() {
                        let m = l.trim().to_string();
                        if !m.is_empty() && !uniq.contains(&m) {
                            uniq.push(m);
                        }
                    }
                    uniq.into_iter().take(12).collect()
                })
                .unwrap_or_default();
            let current_mode = available_modes
                .first()
                .cloned()
                .unwrap_or_else(|| "-".to_string());
            let monitor_name = if status == "connected" {
                parse_edid_monitor_name(&p.join("edid"))
            } else {
                None
            };
            let connector = name.strip_prefix(&prefix).unwrap_or(&name).to_string();
            outputs.push(DisplayOutput {
                connector,
                status,
                enabled,
                dpms,
                current_mode,
                monitor_name,
                available_modes,
            });
        }
    }
    outputs
}

#[cfg(unix)]
#[derive(Clone, Default)]
struct VulkanDeviceCap {
    vendor_id: String,
    device_id: String,
    device_name: String,
    device_type: String,
    api_version: String,
    driver_name: String,
    driver_version: String,
    driver_info: String,
    conformance: String,
}

#[cfg(unix)]
#[derive(Clone, Default)]
struct StaticGpuCaps {
    direct_rendering: bool,
    opengl_version: String,
    opengl_renderer: String,
    glsl_version: String,
    gles_version: String,
    unified_memory: bool,
    glx_video_memory_mb: Option<u64>,
    vulkan_devices: Vec<VulkanDeviceCap>,
    vaapi_driver: String,
    video_codecs: Vec<VideoCodecSupport>,
}

#[cfg(unix)]
fn probe_static_gpu_caps() -> &'static StaticGpuCaps {
    static CAPS: OnceLock<StaticGpuCaps> = OnceLock::new();
    CAPS.get_or_init(|| {
        let mut caps = StaticGpuCaps {
            direct_rendering: true,
            opengl_version: "N/D".to_string(),
            opengl_renderer: "N/D".to_string(),
            glsl_version: "N/D".to_string(),
            gles_version: "N/D".to_string(),
            unified_memory: false,
            glx_video_memory_mb: None,
            vulkan_devices: Vec::new(),
            vaapi_driver: "N/D".to_string(),
            video_codecs: Vec::new(),
        };

        // 1) Probe OpenGL via glxinfo -B
        if let Ok(out) = hidden_cmd("glxinfo").arg("-B").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    let t = line.trim();
                    if let Some(v) = t.strip_prefix("direct rendering:") {
                        caps.direct_rendering = v.trim().eq_ignore_ascii_case("yes");
                    } else if let Some(v) = t.strip_prefix("Video memory:") {
                        let digits: String = v.chars().filter(|c| c.is_ascii_digit()).collect();
                        if let Ok(mb) = digits.parse::<u64>() {
                            if mb > 0 {
                                caps.glx_video_memory_mb = Some(mb);
                            }
                        }
                    } else if let Some(v) = t.strip_prefix("Unified memory:") {
                        caps.unified_memory = v.trim().eq_ignore_ascii_case("yes");
                    } else if let Some(v) = t.strip_prefix("OpenGL renderer string:") {
                        caps.opengl_renderer = v.trim().to_string();
                    } else if let Some(v) = t.strip_prefix("OpenGL core profile version string:") {
                        caps.opengl_version = v.trim().to_string();
                    } else if let Some(v) = t.strip_prefix("OpenGL version string:") {
                        if caps.opengl_version == "N/D" {
                            caps.opengl_version = v.trim().to_string();
                        }
                    } else if let Some(v) = t.strip_prefix("OpenGL core profile shading language version string:") {
                        caps.glsl_version = v.trim().to_string();
                    } else if let Some(v) = t.strip_prefix("OpenGL ES profile version string:") {
                        caps.gles_version = v.trim().to_string();
                    }
                }
            }
        }

        // 2) Probe Vulkan via vulkaninfo --summary
        if let Ok(out) = hidden_cmd("vulkaninfo").arg("--summary").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                let mut current: Option<VulkanDeviceCap> = None;
                for line in text.lines() {
                    let t = line.trim();
                    if t.starts_with("GPU") && t.ends_with(':') {
                        if let Some(prev) = current.take() {
                            caps.vulkan_devices.push(prev);
                        }
                        current = Some(VulkanDeviceCap::default());
                        continue;
                    }
                    if let Some(ref mut dev) = current {
                        if let Some((k, v)) = t.split_once('=') {
                            let key = k.trim();
                            let val = v.trim().to_string();
                            match key {
                                "apiVersion" => dev.api_version = val,
                                "driverVersion" => dev.driver_version = val,
                                "vendorID" => dev.vendor_id = val.to_lowercase(),
                                "deviceID" => dev.device_id = val.to_lowercase(),
                                "deviceType" => dev.device_type = val,
                                "deviceName" => dev.device_name = val,
                                "driverName" => dev.driver_name = val,
                                "driverInfo" => dev.driver_info = val,
                                "conformanceVersion" => dev.conformance = val,
                                _ => {}
                            }
                        }
                    }
                }
                if let Some(prev) = current.take() {
                    caps.vulkan_devices.push(prev);
                }
            }
        }

        // 3) Probe Hardware Video Codecs via vainfo
        if let Ok(out) = hidden_cmd("vainfo").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut va_ver = String::new();
            let mut drv_ver = String::new();

            let mut codec_map: std::collections::BTreeMap<&'static str, (bool, bool, Vec<String>)> =
                std::collections::BTreeMap::new();

            for line in text.lines() {
                let t = line.trim();
                if let Some(v) = t.strip_prefix("vainfo: VA-API version:") {
                    va_ver = v.trim().to_string();
                } else if let Some(v) = t.strip_prefix("vainfo: Driver version:") {
                    drv_ver = v.trim().to_string();
                } else if t.starts_with("VAProfile") {
                    if let Some((prof, ep)) = t.split_once(':') {
                        let p = prof.trim();
                        let e = ep.trim();
                        let is_dec = e.contains("VLD");
                        let is_enc = e.contains("Enc");
                        if !is_dec && !is_enc {
                            continue;
                        }
                        let family = if p.contains("H264") {
                            Some("H.264 / AVC")
                        } else if p.contains("HEVC") {
                            Some("HEVC / H.265")
                        } else if p.contains("AV1") {
                            Some("AV1")
                        } else if p.contains("VP9") {
                            Some("VP9")
                        } else if p.contains("VP8") {
                            Some("VP8")
                        } else if p.contains("MPEG2") {
                            Some("MPEG-2")
                        } else if p.contains("VC1") {
                            Some("VC-1")
                        } else if p.contains("JPEG") {
                            Some("JPEG")
                        } else {
                            None
                        };
                        if let Some(fam) = family {
                            let entry = codec_map.entry(fam).or_insert((false, false, Vec::new()));
                            if is_dec {
                                entry.0 = true;
                            }
                            if is_enc {
                                entry.1 = true;
                            }
                            let short_p = p.trim_start_matches("VAProfile").to_string();
                            if !entry.2.contains(&short_p) && entry.2.len() < 4 {
                                entry.2.push(short_p);
                            }
                        }
                    }
                }
            }

            if !drv_ver.is_empty() || !va_ver.is_empty() {
                caps.vaapi_driver = if !drv_ver.is_empty() && !va_ver.is_empty() {
                    format!("{} (VA-API {})", drv_ver, va_ver)
                } else if !drv_ver.is_empty() {
                    drv_ver
                } else {
                    format!("VA-API {}", va_ver)
                };
            }

            for (codec, (dec, enc, profiles)) in codec_map {
                caps.video_codecs.push(VideoCodecSupport {
                    codec: codec.to_string(),
                    decode: dec,
                    encode: enc,
                    details: profiles.join(", "),
                });
            }
        }

        caps
    })
}

fn query_nvidia_smi() -> Vec<GpuZInfo> {
    let out = hidden_cmd("nvidia-smi")
        .args([
            "--query-gpu=index,name,pci.bus_id,driver_version,vbios_version,pcie.link.gen.current,pcie.link.width.current,pcie.link.gen.max,pcie.link.width.max,memory.total,memory.used,clocks.current.graphics,clocks.max.graphics,clocks.current.memory,clocks.max.memory,utilization.gpu,utilization.memory,temperature.gpu,fan.speed,power.draw,power.limit,pstate",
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
        if cols.len() < 22 {
            continue;
        }
        let parse_u64 = |s: &str| s.parse::<f64>().ok().map(|v| v.round() as u64);
        let parse_f32 = |s: &str| s.parse::<f32>().ok();

        gpus.push(GpuZInfo {
            index: cols[0].parse().unwrap_or(idx),
            name: cols[1].to_string(),
            vendor: "NVIDIA".to_string(),
            gpu_type: "GPU Dedicada (dGPU)".to_string(),
            subsystem_vendor: "NVIDIA".to_string(),
            subsystem_device: "N/D".to_string(),
            pci_slot: cols[2].to_string(),
            pci_id: "0x10de".to_string(),
            pci_revision: "-".to_string(),
            drm_card: format!("nvidia{}", idx),
            render_node: "/dev/nvidia0".to_string(),
            kernel_driver: "nvidia".to_string(),
            driver_version: cols[3].to_string(),
            vbios_version: cols[4].to_string(),
            pcie_link_speed: format!("PCIe Gen {}", cols[5]),
            pcie_link_width: format!("x{}", cols[6]),
            pcie_max_link_speed: format!("PCIe Gen {}", cols[7]),
            pcie_max_link_width: format!("x{}", cols[8]),
            resizable_bar: None,
            vram_total_mb: parse_u64(cols[9]),
            vram_used_mb: parse_u64(cols[10]),
            shared_vram_mb: None,
            unified_memory: false,
            gpu_clock_mhz: parse_u64(cols[11]),
            gpu_max_clock_mhz: parse_u64(cols[12]),
            gpu_min_clock_mhz: None,
            mem_clock_mhz: parse_u64(cols[13]),
            mem_max_clock_mhz: parse_u64(cols[14]),
            utilization_percent: parse_f32(cols[15]),
            mem_utilization_percent: parse_f32(cols[16]),
            temperature_c: parse_f32(cols[17]),
            temp_hotspot_c: None,
            temp_mem_c: None,
            voltage_mv: None,
            fan_speed_percent: parse_f32(cols[18]),
            fan_rpm: None,
            power_draw_watts: parse_f32(cols[19]),
            power_limit_watts: parse_f32(cols[20]),
            pstate: Some(cols[21].to_string()),
            direct_rendering: true,
            opengl_version: "OpenGL 4.6 (NVIDIA)".to_string(),
            opengl_renderer: cols[1].to_string(),
            glsl_version: "4.60".to_string(),
            gles_version: "OpenGL ES 3.2".to_string(),
            vulkan_version: "Vulkan 1.3+".to_string(),
            vulkan_driver: format!("NVIDIA {}", cols[3]),
            vulkan_conformance: "N/D".to_string(),
            vaapi_driver: "NVIDIA NVENC / NVDEC".to_string(),
            compute_apis: vec![
                "CUDA".to_string(),
                "Vulkan".to_string(),
                "OpenGL 4.6".to_string(),
                "DirectX 12 / OpenCL".to_string(),
                "NVENC / NVDEC".to_string(),
            ],
            video_codecs: vec![
                VideoCodecSupport { codec: "H.264 / AVC".to_string(), decode: true, encode: true, details: "NVDEC / NVENC".to_string() },
                VideoCodecSupport { codec: "HEVC / H.265".to_string(), decode: true, encode: true, details: "NVDEC / NVENC".to_string() },
                VideoCodecSupport { codec: "VP9".to_string(), decode: true, encode: false, details: "NVDEC".to_string() },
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
        let caps = probe_static_gpu_caps();
        let mut nvidia_slots: Vec<String> = gpus.iter().map(|g| g.pci_slot.to_lowercase()).collect();

        // Enrich NVIDIA GPUs with probed Vulkan/OpenGL/lspci details if present
        for g in &mut gpus {
            if let Some(vk) = caps.vulkan_devices.iter().find(|v| v.vendor_id == "0x10de") {
                if !vk.api_version.is_empty() {
                    g.vulkan_version = vk.api_version.clone();
                }
                if !vk.driver_name.is_empty() {
                    g.vulkan_driver = format!("{} ({})", vk.driver_name, vk.driver_info);
                }
                if !vk.conformance.is_empty() {
                    g.vulkan_conformance = vk.conformance.clone();
                }
            }
            let lspci = lspci_details_for_slot(&g.pci_slot);
            if lspci.svendor != "N/D" {
                g.subsystem_vendor = lspci.svendor;
                g.subsystem_device = lspci.sdevice;
            }
            if lspci.rev != "-" {
                g.pci_revision = lspci.rev;
            }
        }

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
                    gpus[pos].drm_card = card.clone();
                    continue;
                }

                let vendor_hex = read_trim(&dev_path.join("vendor")).unwrap_or_default();
                let device_hex = read_trim(&dev_path.join("device")).unwrap_or_default();
                let vendor = vendor_from_id(&vendor_hex);
                let lspci = lspci_details_for_slot(&pci_slot);

                let vk_match = caps.vulkan_devices.iter().find(|v| {
                    v.vendor_id == vendor_hex.to_lowercase()
                        && (v.device_id == device_hex.to_lowercase() || device_hex.is_empty())
                });

                let name = if let Some(vk) = vk_match.filter(|v| !v.device_name.is_empty()) {
                    vk.device_name.clone()
                } else if !lspci.device.is_empty() {
                    lspci.device.clone()
                } else {
                    format!("{} GPU ({})", vendor, card)
                };

                let vendor_final = if vendor.starts_with("0x") && !lspci.vendor.is_empty() {
                    lspci.vendor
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
                    .unwrap_or_else(|| "Integrado (CPU/SoC)".to_string());
                let pcie_link_width = read_trim(&dev_path.join("current_link_width"))
                    .map(|w| format!("x{}", w))
                    .unwrap_or_else(|| "-".to_string());
                let pcie_max_link_speed = read_trim(&dev_path.join("max_link_speed"))
                    .unwrap_or_else(|| pcie_link_speed.clone());
                let pcie_max_link_width = read_trim(&dev_path.join("max_link_width"))
                    .map(|w| format!("x{}", w))
                    .unwrap_or_else(|| pcie_link_width.clone());

                let vram_total_mb = read_trim(&dev_path.join("mem_info_vram_total"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|b| b / 1_048_576);
                let vram_used_mb = read_trim(&dev_path.join("mem_info_vram_used"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|b| b / 1_048_576);
                let amd_busy = read_trim(&dev_path.join("gpu_busy_percent"))
                    .and_then(|s| s.parse::<f32>().ok());
                let amd_mem_busy = read_trim(&dev_path.join("mem_busy_percent"))
                    .and_then(|s| s.parse::<f32>().ok());
                let amd_perf_level = read_trim(&dev_path.join("power_dpm_force_performance_level"));

                let (amd_sclk_cur, amd_sclk_min, amd_sclk_max) =
                    parse_amd_dpm_clocks(&dev_path.join("pp_dpm_sclk"));
                let (amd_mclk_cur, _, amd_mclk_max) =
                    parse_amd_dpm_clocks(&dev_path.join("pp_dpm_mclk"));

                let intel_cur = read_trim(&card_path.join("gt_act_freq_mhz"))
                    .or_else(|| read_trim(&card_path.join("gt_cur_freq_mhz")))
                    .and_then(|s| s.parse::<u64>().ok());
                let intel_max = read_trim(&card_path.join("gt_RP0_freq_mhz"))
                    .or_else(|| read_trim(&card_path.join("gt_max_freq_mhz")))
                    .and_then(|s| s.parse::<u64>().ok());
                let intel_min = read_trim(&card_path.join("gt_RPn_freq_mhz"))
                    .or_else(|| read_trim(&card_path.join("gt_min_freq_mhz")))
                    .and_then(|s| s.parse::<u64>().ok());

                let gpu_clock_mhz = amd_sclk_cur.or(intel_cur);
                let gpu_max_clock_mhz = amd_sclk_max.or(intel_max);
                let gpu_min_clock_mhz = amd_sclk_min.or(intel_min);

                let utilization_percent = amd_busy.or_else(|| match (intel_cur, intel_min, intel_max) {
                    (Some(cur), Some(min), Some(max)) if max > min => {
                        let pct = ((cur.saturating_sub(min)) as f32 / (max - min) as f32) * 100.0;
                        Some((pct.clamp(0.0, 100.0) * 10.0).round() / 10.0)
                    }
                    _ => None,
                });

                let hw = read_hwmon_metrics(&dev_path);
                let pci_revision = read_trim(&dev_path.join("revision"))
                    .unwrap_or_else(|| lspci.rev.clone());

                let resizable_bar = if dev_path.join("resource0_resize").exists()
                    || dev_path.join("resource2_resize").exists()
                {
                    Some(vram_total_mb.map(|m| m >= 2048).unwrap_or(false))
                } else {
                    None
                };

                let gpu_type = if let Some(vk) = vk_match {
                    if vk.device_type.contains("DISCRETE") {
                        "GPU Dedicada (dGPU)".to_string()
                    } else if vk.device_type.contains("INTEGRATED") {
                        "GPU Integrada (iGPU)".to_string()
                    } else if vk.device_type.contains("VIRTUAL") {
                        "GPU Virtual".to_string()
                    } else {
                        "GPU".to_string()
                    }
                } else if vram_total_mb.map(|m| m >= 1024).unwrap_or(false) {
                    "GPU Dedicada (dGPU)".to_string()
                } else {
                    "GPU Integrada (iGPU)".to_string()
                };

                let render_node = if Path::new("/dev/dri/renderD128").exists() {
                    "/dev/dri/renderD128".to_string()
                } else {
                    "N/D".to_string()
                };

                let mut compute_apis = Vec::new();
                if caps.opengl_version != "N/D" {
                    compute_apis.push("OpenGL 4.6 (Mesa)".to_string());
                } else {
                    compute_apis.push("OpenGL (Mesa)".to_string());
                }
                if let Some(vk) = vk_match {
                    compute_apis.push(format!("Vulkan {}", vk.api_version));
                } else {
                    compute_apis.push("Vulkan".to_string());
                }
                if caps.gles_version != "N/D" {
                    compute_apis.push("OpenGL ES 3.2".to_string());
                }
                if caps.vaapi_driver != "N/D" {
                    compute_apis.push("VA-API (Vídeo HW)".to_string());
                }
                if vendor_final == "Intel" {
                    compute_apis.push("Intel QuickSync".to_string());
                    compute_apis.push("OpenVINO".to_string());
                } else if vendor_final == "AMD" {
                    if Path::new("/dev/kfd").exists() {
                        compute_apis.push("ROCm / HIP".to_string());
                    }
                }

                let driver_version = if let Some(vk) = vk_match.filter(|v| !v.driver_info.is_empty()) {
                    format!("{} · {}", kernel_driver, vk.driver_info)
                } else {
                    read_trim(&Path::new("/proc/sys/kernel/osrelease"))
                        .map(|k| format!("{} (Linux {})", kernel_driver, k))
                        .unwrap_or_else(|| kernel_driver.clone())
                };

                nvidia_slots.push(pci_slot.to_lowercase());
                gpus.push(GpuZInfo {
                    index: gpus.len(),
                    name,
                    vendor: vendor_final,
                    gpu_type,
                    subsystem_vendor: lspci.svendor,
                    subsystem_device: lspci.sdevice,
                    pci_slot,
                    pci_id: format!("{}:{}", vendor_hex, device_hex),
                    pci_revision,
                    drm_card: card,
                    render_node,
                    kernel_driver,
                    driver_version,
                    vbios_version,
                    pcie_link_speed,
                    pcie_link_width,
                    pcie_max_link_speed,
                    pcie_max_link_width,
                    resizable_bar,
                    vram_total_mb,
                    vram_used_mb,
                    shared_vram_mb: caps.glx_video_memory_mb,
                    unified_memory: caps.unified_memory || vram_total_mb.is_none(),
                    gpu_clock_mhz,
                    gpu_max_clock_mhz,
                    gpu_min_clock_mhz,
                    mem_clock_mhz: amd_mclk_cur,
                    mem_max_clock_mhz: amd_mclk_max,
                    utilization_percent,
                    mem_utilization_percent: amd_mem_busy,
                    temperature_c: hw.temp_c,
                    temp_hotspot_c: hw.temp_hotspot_c,
                    temp_mem_c: hw.temp_mem_c,
                    voltage_mv: hw.voltage_mv,
                    fan_speed_percent: None,
                    fan_rpm: hw.fan_rpm,
                    power_draw_watts: hw.power_w,
                    power_limit_watts: hw.power_cap_w,
                    pstate: amd_perf_level,
                    direct_rendering: caps.direct_rendering,
                    opengl_version: caps.opengl_version.clone(),
                    opengl_renderer: caps.opengl_renderer.clone(),
                    glsl_version: caps.glsl_version.clone(),
                    gles_version: caps.gles_version.clone(),
                    vulkan_version: vk_match
                        .map(|v| v.api_version.clone())
                        .unwrap_or_else(|| "N/D".to_string()),
                    vulkan_driver: vk_match
                        .map(|v| format!("{} ({})", v.driver_name, v.driver_version))
                        .unwrap_or_else(|| "N/D".to_string()),
                    vulkan_conformance: vk_match
                        .map(|v| v.conformance.clone())
                        .unwrap_or_else(|| "N/D".to_string()),
                    vaapi_driver: caps.vaapi_driver.clone(),
                    compute_apis,
                    video_codecs: caps.video_codecs.clone(),
                    outputs,
                });
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"@(Get-CimInstance Win32_VideoController | Select-Object Name, AdapterCompatibility, DriverVersion, AdapterRAM, PNPDeviceID, VideoModeDescription, CurrentRefreshRate, VideoProcessor) | ConvertTo-Json -Compress"#;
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
                    let refresh = item
                        .get("CurrentRefreshRate")
                        .and_then(|v| v.as_u64())
                        .map(|hz| format!(" ({} Hz)", hz))
                        .unwrap_or_default();

                    gpus.push(GpuZInfo {
                        index: gpus.len(),
                        name: name.clone(),
                        vendor,
                        gpu_type: if vram_mb.map(|m| m >= 2048).unwrap_or(false) {
                            "GPU Dedicada (dGPU)".to_string()
                        } else {
                            "GPU Integrada / WDDM".to_string()
                        },
                        subsystem_vendor: vendor_raw.to_string(),
                        subsystem_device: "N/D".to_string(),
                        pci_slot: "PCIe / WDDM".to_string(),
                        pci_id: pnp,
                        pci_revision: "-".to_string(),
                        drm_card: "WDDM".to_string(),
                        render_node: "DirectX / WDDM".to_string(),
                        kernel_driver: "WDDM".to_string(),
                        driver_version,
                        vbios_version: "N/D".to_string(),
                        pcie_link_speed: "PCIe".to_string(),
                        pcie_link_width: "-".to_string(),
                        pcie_max_link_speed: "PCIe".to_string(),
                        pcie_max_link_width: "-".to_string(),
                        resizable_bar: None,
                        vram_total_mb: vram_mb,
                        vram_used_mb: None,
                        shared_vram_mb: None,
                        unified_memory: vram_mb.is_none(),
                        gpu_clock_mhz: None,
                        gpu_max_clock_mhz: None,
                        gpu_min_clock_mhz: None,
                        mem_clock_mhz: None,
                        mem_max_clock_mhz: None,
                        utilization_percent: None,
                        mem_utilization_percent: None,
                        temperature_c: None,
                        temp_hotspot_c: None,
                        temp_mem_c: None,
                        voltage_mv: None,
                        fan_speed_percent: None,
                        fan_rpm: None,
                        power_draw_watts: None,
                        power_limit_watts: None,
                        pstate: None,
                        direct_rendering: true,
                        opengl_version: "OpenGL (WDDM)".to_string(),
                        opengl_renderer: name,
                        glsl_version: "N/D".to_string(),
                        gles_version: "N/D".to_string(),
                        vulkan_version: "Vulkan / DirectX 12".to_string(),
                        vulkan_driver: "WDDM".to_string(),
                        vulkan_conformance: "N/D".to_string(),
                        vaapi_driver: "DXVA2 / D3D11 Video".to_string(),
                        compute_apis: vec![
                            "DirectX 12".to_string(),
                            "DirectML".to_string(),
                            "Vulkan".to_string(),
                            "OpenGL".to_string(),
                        ],
                        video_codecs: vec![
                            VideoCodecSupport { codec: "H.264 / AVC".to_string(), decode: true, encode: true, details: "DXVA2 / Media Foundation".to_string() },
                            VideoCodecSupport { codec: "HEVC / H.265".to_string(), decode: true, encode: true, details: "DXVA2 / Media Foundation".to_string() },
                        ],
                        outputs: vec![DisplayOutput {
                            connector: "Monitor Principal".to_string(),
                            status: "connected".to_string(),
                            enabled: true,
                            dpms: "On".to_string(),
                            current_mode: format!("{}{}", mode, refresh),
                            monitor_name: None,
                            available_modes: Vec::new(),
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
