use crate::cmd_util::hidden_cmd;
use crate::models::{ActionResult, RgbDevice, RgbSnapshot};
use std::net::{SocketAddr, TcpStream};
use std::process::Stdio;
use std::time::Duration;

#[cfg(unix)]
use std::{fs, path::Path};

fn openrgb_bin() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "OpenRGB.exe"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "openrgb"
    }
}

fn is_openrgb_installed() -> bool {
    #[cfg(target_os = "windows")]
    let check = hidden_cmd("where").arg("OpenRGB").output();
    #[cfg(not(target_os = "windows"))]
    let check = hidden_cmd("which").arg("openrgb").output();

    check.map(|o| o.status.success()).unwrap_or(false)
}

fn is_openrgb_server_running() -> bool {
    let addr: SocketAddr = "127.0.0.1:6742".parse().unwrap();
    TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok()
}

fn parse_openrgb_devices(use_client: bool) -> Vec<RgbDevice> {
    let mut cmd = hidden_cmd(openrgb_bin());
    if use_client {
        cmd.args(["--client", "127.0.0.1:6742", "--list-devices"]);
    } else {
        cmd.args(["--noautoconnect", "--list-devices"]);
    }

    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut devices = Vec::new();
    let mut cur: Option<RgbDevice> = None;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(colon) = line.find(':') {
            let prefix = &line[..colon];
            if !prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_digit()) {
                if let Some(d) = cur.take() {
                    devices.push(d);
                }
                let idx = prefix.parse::<usize>().unwrap_or(devices.len());
                let name = line[colon + 1..].trim().to_string();
                cur = Some(RgbDevice {
                    id: format!("openrgb:{}", idx),
                    backend: "openrgb".to_string(),
                    index: idx,
                    name,
                    device_type: "Controlador OpenRGB".to_string(),
                    description: String::new(),
                    led_count: 0,
                    modes: vec![
                        "Direct".to_string(),
                        "Static".to_string(),
                        "Breathing".to_string(),
                        "Rainbow Wave".to_string(),
                        "Off".to_string(),
                    ],
                    active_mode: "Static".to_string(),
                    current_color: "#4CC2FF".to_string(),
                    brightness: 100,
                    max_brightness: 100,
                    supports_color: true,
                    sysfs_path: None,
                });
                continue;
            }
        }

        if let Some(ref mut d) = cur {
            if let Some(rest) = line.strip_prefix("Type:") {
                d.device_type = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("Description:") {
                d.description = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("Modes:") {
                let parsed_modes: Vec<String> = rest
                    .split_whitespace()
                    .map(|m| m.trim_matches(&['[', ']', '\'', '"', ','][..]).to_string())
                    .filter(|m| !m.is_empty())
                    .collect();
                if !parsed_modes.is_empty() {
                    if let Some(active) = rest
                        .split_whitespace()
                        .find(|m| m.starts_with('[') && m.ends_with(']'))
                    {
                        d.active_mode = active.trim_matches(&['[', ']', '\'', '"'][..]).to_string();
                    }
                    d.modes = parsed_modes;
                }
            } else if let Some(rest) = line.strip_prefix("LEDs:") {
                let count = rest.split(',').filter(|s| !s.trim().is_empty()).count();
                d.led_count = count;
            }
        }
    }
    if let Some(d) = cur {
        devices.push(d);
    }

    devices
}

fn collect_sysfs_leds() -> Vec<RgbDevice> {
    let mut devices = Vec::new();
    #[cfg(unix)]
    {
        let base = Path::new("/sys/class/leds");
        let Ok(entries) = fs::read_dir(base) else {
            return devices;
        };

        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();

        for (idx, name) in names.into_iter().enumerate() {
            let p = base.join(&name);
            let cur_b = fs::read_to_string(p.join("brightness"))
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .unwrap_or(0);
            let max_b = fs::read_to_string(p.join("max_brightness"))
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .unwrap_or(1)
                .max(1);

            let brightness_pct = ((cur_b as f32 / max_b as f32) * 100.0).round() as u8;
            let has_multicolor = p.join("multi_intensity").exists();
            let lower = name.to_lowercase();

            let dev_type = if has_multicolor || lower.contains("rgb") {
                "LED Multicolor RGB (sysfs)"
            } else if lower.contains("kbd") || lower.contains("backlight") {
                "Backlight Teclado (sysfs)"
            } else {
                "LED Hardware (sysfs)"
            };

            let mut current_color = if cur_b > 0 { "#4CC2FF" } else { "#1F222A" }.to_string();
            if has_multicolor {
                if let Ok(multi) = fs::read_to_string(p.join("multi_intensity")) {
                    let rgb: Vec<u8> = multi
                        .split_whitespace()
                        .filter_map(|s| s.parse::<u8>().ok())
                        .collect();
                    if rgb.len() >= 3 {
                        current_color = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                    }
                }
            }

            devices.push(RgbDevice {
                id: format!("sysfs:{}", name),
                backend: "sysfs".to_string(),
                index: idx,
                name: name.clone(),
                device_type: dev_type.to_string(),
                description: format!("Controlador de LED do Kernel Linux (/sys/class/leds/{})", name),
                led_count: 1,
                modes: if has_multicolor {
                    vec!["Static".to_string(), "Off".to_string()]
                } else {
                    vec!["On".to_string(), "Off".to_string()]
                },
                active_mode: if cur_b > 0 { "On".to_string() } else { "Off".to_string() },
                current_color,
                brightness: brightness_pct,
                max_brightness: max_b,
                supports_color: has_multicolor,
                sysfs_path: Some(p.to_string_lossy().to_string()),
            });
        }
    }
    devices
}

pub fn collect_rgb_snapshot() -> RgbSnapshot {
    let openrgb_installed = is_openrgb_installed();
    let openrgb_server_running = is_openrgb_server_running();

    let mut devices = Vec::new();
    if openrgb_installed {
        let orgb_devs = if openrgb_server_running {
            parse_openrgb_devices(true)
        } else {
            parse_openrgb_devices(false)
        };
        devices.extend(orgb_devs);
    }

    devices.extend(collect_sysfs_leds());

    let status_message = if openrgb_server_running {
        format!(
            "OpenRGB SDK Server conectado na porta 6742 — {} dispositivos encontrados.",
            devices.len()
        )
    } else if openrgb_installed {
        format!(
            "OpenRGB instalado. {} dispositivos detectados. Você pode iniciar o servidor SDK para sincronização instantânea.",
            devices.len()
        )
    } else {
        format!(
            "{} LEDs detectados. Instale o OpenRGB e ative o SDK Server (porta 6742) para controlar placas-mãe, RAM, GPUs e periféricos RGB.",
            devices.len()
        )
    };

    RgbSnapshot {
        openrgb_installed,
        openrgb_server_running,
        devices,
        status_message,
    }
}

fn parse_hex_color(hex: &str) -> Result<(u8, u8, u8, String), String> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 || !clean.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("Cor hexadecimal inválida: {}", hex));
    }
    let r = u8::from_str_radix(&clean[0..2], 16).map_err(|e| e.to_string())?;
    let g = u8::from_str_radix(&clean[2..4], 16).map_err(|e| e.to_string())?;
    let b = u8::from_str_radix(&clean[4..6], 16).map_err(|e| e.to_string())?;
    Ok((r, g, b, clean.to_uppercase()))
}

#[cfg(unix)]
fn write_sysfs_value(path: &Path, val: &str) -> Result<(), String> {
    if fs::write(path, val).is_ok() {
        return Ok(());
    }
    let mut child = hidden_cmd("pkexec")
        .args(["tee", &path.to_string_lossy()])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Falha ao invocar pkexec: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = stdin.write_all(val.as_bytes());
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("Erro aguardando pkexec: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Permissão negada ao gravar em {}: {}",
            path.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

pub fn apply_rgb_setting(
    device_id: &str,
    color_hex: &str,
    mode: &str,
    brightness: u8,
) -> ActionResult {
    let (_r, _g, _b, clean_hex) = match parse_hex_color(color_hex) {
        Ok(v) => v,
        Err(e) => return ActionResult { ok: false, message: e },
    };

    if let Some(idx_str) = device_id.strip_prefix("openrgb:") {
        let mut cmd = hidden_cmd(openrgb_bin());
        if is_openrgb_server_running() {
            cmd.args(["--client", "127.0.0.1:6742"]);
        } else {
            cmd.arg("--noautoconnect");
        }
        if idx_str != "all" {
            cmd.args(["--device", idx_str]);
        }
        if mode.eq_ignore_ascii_case("off") {
            cmd.args(["--mode", "Static", "--color", "000000"]);
        } else {
            cmd.args([
                "--mode",
                mode,
                "--color",
                &clean_hex,
                "--brightness",
                &brightness.min(100).to_string(),
            ]);
        }

        match cmd.output() {
            Ok(out) if out.status.success() => ActionResult {
                ok: true,
                message: format!(
                    "RGB aplicado em {} — Cor #{}, Modo {}, Brilho {}%.",
                    device_id, clean_hex, mode, brightness
                ),
            },
            Ok(out) => ActionResult {
                ok: false,
                message: format!(
                    "OpenRGB retornou erro: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Falha ao executar OpenRGB: {}", e),
            },
        }
    } else {
        #[cfg(unix)]
        if let Some(led_name) = device_id.strip_prefix("sysfs:") {
            if led_name.contains("..") || led_name.contains('/') {
                return ActionResult {
                    ok: false,
                    message: "Nome de dispositivo sysfs inválido.".to_string(),
                };
            }
            let dir = Path::new("/sys/class/leds").join(led_name);
            if !dir.exists() {
                return ActionResult {
                    ok: false,
                    message: format!("LED {} não encontrado em /sys/class/leds.", led_name),
                };
            }

            let max_b = fs::read_to_string(dir.join("max_brightness"))
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
                .unwrap_or(1)
                .max(1);

            let target_b = if mode.eq_ignore_ascii_case("off") || brightness == 0 {
                0
            } else {
                ((brightness.min(100) as f32 / 100.0) * max_b as f32)
                    .round()
                    .max(1.0) as u32
            };

            if dir.join("multi_intensity").exists() {
                let rgb_str = format!("{} {} {}", _r, _g, _b);
                if let Err(e) = write_sysfs_value(&dir.join("multi_intensity"), &rgb_str) {
                    return ActionResult { ok: false, message: e };
                }
            }

            return match write_sysfs_value(&dir.join("brightness"), &target_b.to_string()) {
                Ok(()) => ActionResult {
                    ok: true,
                    message: format!(
                        "LED sysfs '{}' atualizado (brilho {}/{}).",
                        led_name, target_b, max_b
                    ),
                },
                Err(e) => ActionResult { ok: false, message: e },
            };
        }

        ActionResult {
            ok: false,
            message: format!("Backend RGB desconhecido: {}", device_id),
        }
    }
}

pub fn start_openrgb_server() -> ActionResult {
    if is_openrgb_server_running() {
        return ActionResult {
            ok: true,
            message: "Servidor OpenRGB SDK já está rodando na porta 6742.".to_string(),
        };
    }
    if !is_openrgb_installed() {
        return ActionResult {
            ok: false,
            message: "OpenRGB não encontrado no PATH do sistema.".to_string(),
        };
    }
    match hidden_cmd(openrgb_bin())
        .args(["--server", "--server-port", "6742"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(_) => ActionResult {
            ok: true,
            message: "OpenRGB SDK Server iniciado em segundo plano (porta 6742). Atualize em 2 segundos.".to_string(),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao iniciar OpenRGB Server: {}", e),
        },
    }
}
