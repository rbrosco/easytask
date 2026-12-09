use crate::cmd_util::{clean_host_cmd, hidden_cmd};
use crate::models::{ActionResult, UpdateCheckResult};
use std::path::PathBuf;

const REPO_API_LATEST: &str = "https://api.github.com/repos/rbrosco/easytask/releases/latest";
const REPO_RELEASES_URL: &str = "https://github.com/rbrosco/easytask/releases";

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split(['.', '-']);
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

fn is_newer(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn fetch_json_url(url: &str) -> Result<String, String> {
    #[cfg(unix)]
    {
        let out = hidden_cmd("curl")
            .args([
                "-fsSL",
                "--max-time",
                "10",
                "-H",
                "User-Agent: EasyTask-Updater",
                "-H",
                "Accept: application/vnd.github+json",
                url,
            ])
            .output()
            .map_err(|e| format!("Falha ao executar curl: {}", e))?;

        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() {
                "Sem resposta da API do GitHub (verifique conexão com a internet).".to_string()
            } else {
                format!("Erro ao consultar GitHub: {}", err)
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    }

    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "(Invoke-RestMethod -Uri '{}' -Headers @{{'User-Agent'='EasyTask-Updater'}} -TimeoutSec 10) | ConvertTo-Json -Depth 6 -Compress",
            url
        );
        crate::cmd_util::run_powershell(&script)
            .ok_or_else(|| "Não foi possível consultar a API do GitHub.".to_string())
    }
}

pub fn check_for_updates() -> UpdateCheckResult {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let running_as_appimage = std::env::var("APPIMAGE")
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    let raw = match fetch_json_url(REPO_API_LATEST) {
        Ok(s) => s,
        Err(e) => {
            return UpdateCheckResult {
                current_version: current.clone(),
                latest_version: current,
                update_available: false,
                release_title: String::new(),
                release_notes: String::new(),
                release_url: REPO_RELEASES_URL.to_string(),
                published_at: String::new(),
                asset_name: None,
                asset_download_url: None,
                asset_size_bytes: None,
                running_as_appimage,
                error: Some(e),
            };
        }
    };

    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return UpdateCheckResult {
            current_version: current.clone(),
            latest_version: current,
            update_available: false,
            release_title: String::new(),
            release_notes: String::new(),
            release_url: REPO_RELEASES_URL.to_string(),
            published_at: String::new(),
            asset_name: None,
            asset_download_url: None,
            asset_size_bytes: None,
            running_as_appimage,
            error: Some("Resposta inválida da API do GitHub.".to_string()),
        };
    };

    let tag = val
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&current)
        .to_string();
    let latest_clean = tag.trim_start_matches('v').to_string();
    let release_title = val
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(&tag)
        .to_string();
    let release_notes = val
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let release_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(REPO_RELEASES_URL)
        .to_string();
    let published_at = val
        .get("published_at")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    // Pick best matching release asset for this platform
    let mut asset_name = None;
    let mut asset_download_url = None;
    let mut asset_size_bytes = None;

    if let Some(assets) = val.get("assets").and_then(|a| a.as_array()) {
        let preferred_exts: &[&str] = if cfg!(target_os = "windows") {
            &[".exe", ".msi", ".zip"]
        } else {
            &[".appimage", ".tar.gz", ".deb", ".rpm"]
        };

        'outer: for ext in preferred_exts {
            for a in assets {
                let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if name.to_lowercase().ends_with(ext) {
                    asset_name = Some(name.to_string());
                    asset_download_url = a
                        .get("browser_download_url")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    asset_size_bytes = a.get("size").and_then(|v| v.as_u64());
                    break 'outer;
                }
            }
        }
    }

    UpdateCheckResult {
        current_version: current.clone(),
        latest_version: latest_clean.clone(),
        update_available: is_newer(&latest_clean, &current),
        release_title,
        release_notes,
        release_url,
        published_at,
        asset_name,
        asset_download_url,
        asset_size_bytes,
        running_as_appimage,
        error: None,
    }
}

pub fn download_and_apply_update(download_url: &str, asset_name: &str) -> ActionResult {
    if !download_url.starts_with("https://github.com/rbrosco/easytask/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return ActionResult {
            ok: false,
            message: "URL de download não pertence ao repositório oficial do EasyTask.".to_string(),
        };
    }

    let safe_name: String = asset_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    let safe_name = if safe_name.is_empty() {
        "EasyTask_update".to_string()
    } else {
        safe_name
    };

    // If running inside an AppImage and downloading an AppImage, replace in-place atomically!
    #[cfg(unix)]
    if let Ok(appimage_env) = std::env::var("APPIMAGE") {
        let appimage_path = PathBuf::from(appimage_env.trim());
        if !appimage_env.trim().is_empty()
            && appimage_path.exists()
            && safe_name.to_lowercase().ends_with(".appimage")
        {
            let tmp_path = appimage_path.with_extension("AppImage.new");
            let out = hidden_cmd("curl")
                .args([
                    "-fSL",
                    "--max-time",
                    "180",
                    "-o",
                    &tmp_path.to_string_lossy(),
                    download_url,
                ])
                .output();

            return match out {
                Ok(o) if o.status.success() => {
                    let meta_ok = std::fs::metadata(&tmp_path)
                        .map(|m| m.len() > 1_000_000)
                        .unwrap_or(false);
                    if !meta_ok {
                        let _ = std::fs::remove_file(&tmp_path);
                        return ActionResult {
                            ok: false,
                            message: "Arquivo baixado parece incompleto. Atualização cancelada.".to_string(),
                        };
                    }
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o755));
                    match std::fs::rename(&tmp_path, &appimage_path) {
                        Ok(()) => ActionResult {
                            ok: true,
                            message: format!(
                                "AppImage atualizado com sucesso em {}! Clique em 'Reiniciar EasyTask' para abrir a nova versão.",
                                appimage_path.display()
                            ),
                        },
                        Err(e) => {
                            let _ = std::fs::remove_file(&tmp_path);
                            ActionResult {
                                ok: false,
                                message: format!("Falha ao substituir AppImage: {}", e),
                            }
                        }
                    }
                }
                Ok(o) => ActionResult {
                    ok: false,
                    message: format!(
                        "Falha ao baixar atualização: {}",
                        String::from_utf8_lossy(&o.stderr).trim()
                    ),
                },
                Err(e) => ActionResult {
                    ok: false,
                    message: format!("Erro ao invocar curl: {}", e),
                },
            };
        }
    }

    // Standard download to ~/Downloads
    let downloads_dir = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(|h| PathBuf::from(h).join("Downloads"))
        .unwrap_or_else(|_| std::env::temp_dir());
    let _ = std::fs::create_dir_all(&downloads_dir);
    let dest = downloads_dir.join(&safe_name);

    #[cfg(unix)]
    {
        let out = hidden_cmd("curl")
            .args([
                "-fSL",
                "--max-time",
                "180",
                "-o",
                &dest.to_string_lossy(),
                download_url,
            ])
            .output();
        match out {
            Ok(o) if o.status.success() => {
                if safe_name.to_lowercase().ends_with(".appimage") {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755));
                }
                ActionResult {
                    ok: true,
                    message: format!("Nova versão baixada em: {}", dest.display()),
                }
            }
            Ok(o) => ActionResult {
                ok: false,
                message: format!(
                    "Falha no download: {}",
                    String::from_utf8_lossy(&o.stderr).trim()
                ),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Erro ao baixar com curl: {}", e),
            },
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = format!(
            "Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing",
            download_url.replace('\'', "''"),
            dest.to_string_lossy().replace('\'', "''")
        );
        match crate::cmd_util::run_powershell(&script) {
            Some(_) => ActionResult {
                ok: true,
                message: format!("Instalador baixado em: {}", dest.display()),
            },
            None => ActionResult {
                ok: false,
                message: "Falha ao baixar o instalador do GitHub.".to_string(),
            },
        }
    }
}

pub fn open_url_in_browser(url: &str) -> ActionResult {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return ActionResult {
            ok: false,
            message: "URL inválida.".to_string(),
        };
    }

    #[cfg(unix)]
    let res = clean_host_cmd("xdg-open").arg(url).spawn();

    #[cfg(target_os = "windows")]
    let res = hidden_cmd("cmd").args(["/C", "start", "", url]).spawn();

    match res {
        Ok(_) => ActionResult {
            ok: true,
            message: format!("Abrindo {} no navegador.", url),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao abrir navegador: {}", e),
        },
    }
}

pub fn restart_application(app: &tauri::AppHandle) -> ActionResult {
    let exe_path = std::env::var("APPIMAGE")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok());

    let Some(path) = exe_path else {
        return ActionResult {
            ok: false,
            message: "Não foi possível localizar o executável atual para reiniciar.".to_string(),
        };
    };

    match clean_host_cmd(&path.to_string_lossy()).spawn() {
        Ok(_) => {
            app.exit(0);
            ActionResult {
                ok: true,
                message: "Reiniciando EasyTask...".to_string(),
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao reiniciar {}: {}", path.display(), e),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer("1.2.2", "1.2.1"));
        assert!(is_newer("v1.10.0", "1.2.1"));
        assert!(is_newer("2.0.0", "1.9.9"));
        assert!(!is_newer("1.2.1", "1.2.1"));
        assert!(!is_newer("1.1.0", "1.2.1"));
    }
}
