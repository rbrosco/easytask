use crate::models::{ActionResult, TrayNiriStatus};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

const TRAY_ID: &str = "easytask-tray";
const NIRI_MARKER: &str = "// easytask-autostart";

static TRAY_ENABLED: AtomicBool = AtomicBool::new(true);
static MINIMIZE_TO_TRAY: AtomicBool = AtomicBool::new(true);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedSettings {
    tray_enabled: bool,
    minimize_to_tray: bool,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            tray_enabled: true,
            minimize_to_tray: true,
        }
    }
}

fn config_dir() -> PathBuf {
    #[cfg(unix)]
    {
        std::env::var("HOME")
            .map(|h| PathBuf::from(h).join(".config/easytask"))
            .unwrap_or_else(|_| PathBuf::from("/tmp/easytask"))
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .map(|a| PathBuf::from(a).join("easytask"))
            .unwrap_or_else(|_| std::env::temp_dir().join("easytask"))
    }
}

fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

fn load_settings() -> PersistedSettings {
    fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_settings(s: &PersistedSettings) {
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let _ = fs::write(settings_path(), json);
    }
}

pub fn should_minimize_to_tray() -> bool {
    TRAY_ENABLED.load(Ordering::Relaxed) && MINIMIZE_TO_TRAY.load(Ordering::Relaxed)
}

pub fn current_app_exec_path() -> String {
    if let Ok(appimage) = std::env::var("APPIMAGE") {
        let trimmed = appimage.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "easytask".to_string())
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn hide_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let visible = win.is_visible().unwrap_or(true);
        if visible {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.unminimize();
            let _ = win.set_focus();
        }
    }
}

fn show_and_navigate(app: &AppHandle, tab: &str) {
    show_main_window(app);
    let _ = app.emit("tray-navigate", tab);
}

fn build_tray_icon(app: &AppHandle) -> Result<(), String> {
    if app.tray_by_id(TRAY_ID).is_some() {
        return Ok(());
    }

    let item_show = MenuItem::with_id(
        app,
        "tray_show",
        "Abrir / Mostrar EasyTask",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let item_hide = MenuItem::with_id(
        app,
        "tray_hide",
        "Ocultar para Bandeja",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let sep1 = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;
    let item_procs = MenuItem::with_id(app, "nav_processes", "Processos", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let item_perf = MenuItem::with_id(app, "nav_performance", "Desempenho", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let item_cpu = MenuItem::with_id(app, "nav_cpuz", "CPU — Processador", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let item_gpu = MenuItem::with_id(app, "nav_gpuz", "GPU — Placa de Vídeo", true, None::<&str>)
        .map_err(|e| e.to_string())?;
    let item_sensors = MenuItem::with_id(
        app,
        "nav_aida64",
        "Sensores & Stress",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let item_fixer = MenuItem::with_id(
        app,
        "nav_aifixer",
        "Corrigir Erros com IA",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let item_settings = MenuItem::with_id(
        app,
        "nav_settings",
        "Bandeja, Niri & Atualizações",
        true,
        None::<&str>,
    )
    .map_err(|e| e.to_string())?;
    let sep2 = PredefinedMenuItem::separator(app).map_err(|e| e.to_string())?;
    let item_quit = MenuItem::with_id(app, "tray_quit", "Sair do EasyTask", true, None::<&str>)
        .map_err(|e| e.to_string())?;

    let menu = Menu::with_items(
        app,
        &[
            &item_show,
            &item_hide,
            &sep1,
            &item_procs,
            &item_perf,
            &item_cpu,
            &item_gpu,
            &item_sensors,
            &item_fixer,
            &item_settings,
            &sep2,
            &item_quit,
        ],
    )
    .map_err(|e| e.to_string())?;

    // Dedicated transparent high-contrast 64x64 tray pulse icon (crisp on dark & light bars)
    let icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))
        .map_err(|e| format!("Falha ao carregar ícone da bandeja: {}", e))?;

    let builder = TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("EasyTask — Monitor de Sistema & Hardware")
        .menu(&menu)
        // On Linux AppIndicator/SNI, menu-on-click is the native standard; on Windows left-click toggles window
        .show_menu_on_left_click(cfg!(unix))
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_show" => show_main_window(app),
            "tray_hide" => hide_main_window(app),
            "nav_processes" => show_and_navigate(app, "processes"),
            "nav_performance" => show_and_navigate(app, "performance"),
            "nav_cpuz" => show_and_navigate(app, "cpuz"),
            "nav_gpuz" => show_and_navigate(app, "gpuz"),
            "nav_aida64" => show_and_navigate(app, "aida64"),
            "nav_aifixer" => show_and_navigate(app, "aifixer"),
            "nav_settings" => show_and_navigate(app, "settings"),
            "tray_quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });

    builder
        .build(app)
        .map_err(|e| format!("Falha ao criar ícone na barra de notificação: {}", e))?;

    Ok(())
}

pub fn init_tray_on_startup(app: &AppHandle) {
    let saved = load_settings();
    TRAY_ENABLED.store(saved.tray_enabled, Ordering::Relaxed);
    MINIMIZE_TO_TRAY.store(saved.minimize_to_tray, Ordering::Relaxed);
    if saved.tray_enabled {
        let _ = build_tray_icon(app);
    }
}

pub fn hide_to_tray(app: &AppHandle) -> ActionResult {
    if !TRAY_ENABLED.load(Ordering::Relaxed) {
        let res = set_tray_enabled(app, true);
        if !res.ok {
            return res;
        }
    }
    hide_main_window(app);
    ActionResult {
        ok: true,
        message: "EasyTask ocultado na barra de notificação.".to_string(),
    }
}

pub fn set_tray_enabled(app: &AppHandle, enabled: bool) -> ActionResult {
    TRAY_ENABLED.store(enabled, Ordering::Relaxed);
    save_settings(&PersistedSettings {
        tray_enabled: enabled,
        minimize_to_tray: MINIMIZE_TO_TRAY.load(Ordering::Relaxed),
    });

    if enabled {
        match build_tray_icon(app) {
            Ok(()) => ActionResult {
                ok: true,
                message: "Ícone ativado na barra de notificação (StatusNotifierItem / Bandeja)."
                    .to_string(),
            },
            Err(e) => ActionResult {
                ok: false,
                message: e,
            },
        }
    } else {
        // Properly destroy the tray icon so Linux SNI hosts (Noctalia/Waybar) remove the slot completely
        if let Some(removed) = app.remove_tray_by_id(TRAY_ID) {
            let _ = removed.set_visible(false);
        }
        ActionResult {
            ok: true,
            message: "Ícone removido da barra de notificação.".to_string(),
        }
    }
}

pub fn set_minimize_to_tray(enabled: bool) -> ActionResult {
    MINIMIZE_TO_TRAY.store(enabled, Ordering::Relaxed);
    save_settings(&PersistedSettings {
        tray_enabled: TRAY_ENABLED.load(Ordering::Relaxed),
        minimize_to_tray: enabled,
    });
    ActionResult {
        ok: true,
        message: if enabled {
            "Fechar a janela (X) agora oculta o EasyTask para a barra de notificação.".to_string()
        } else {
            "Fechar a janela (X) agora encerra o EasyTask completamente.".to_string()
        },
    }
}

#[cfg(unix)]
fn niri_config_file() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let p = PathBuf::from(home).join(".config/niri/config.kdl");
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

#[cfg(unix)]
fn detect_sni_host() -> Option<String> {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let known = [
        ("noctalia", "Noctalia Shell (Wayland Tray)"),
        ("waybar", "Waybar (StatusNotifier)"),
        ("plasmashell", "KDE Plasma Panel"),
        ("xapp-sn-watcher", "XApp StatusNotifier"),
        ("ags", "AGS / Astal Shell"),
        ("qs", "Quickshell"),
        ("polybar", "Polybar"),
        ("xfce4-panel", "XFCE Panel"),
        ("gnome-shell", "GNOME Shell"),
    ];
    for p in sys.processes().values() {
        let n = p.name().to_string_lossy().to_lowercase();
        for (needle, label) in known {
            if n.contains(needle) {
                return Some(label.to_string());
            }
        }
    }
    None
}

pub fn get_tray_niri_status() -> TrayNiriStatus {
    let tray_enabled = TRAY_ENABLED.load(Ordering::Relaxed);
    let minimize_to_tray = MINIMIZE_TO_TRAY.load(Ordering::Relaxed);
    let app_exec_path = current_app_exec_path();

    #[cfg(unix)]
    {
        let desktop_env = std::env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| std::env::var("DESKTOP_SESSION"))
            .unwrap_or_else(|_| "Linux".to_string());
        let display_server = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| {
            if std::env::var("WAYLAND_DISPLAY").is_ok() {
                "wayland".to_string()
            } else {
                "x11".to_string()
            }
        });
        let is_niri = desktop_env.to_lowercase().contains("niri")
            || std::env::var("NIRI_SOCKET").is_ok();
        let niri_cfg = niri_config_file();
        let niri_autostart_enabled = niri_cfg
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .map(|c| c.contains(NIRI_MARKER) || (c.contains("spawn-at-startup") && c.to_lowercase().contains("easytask")))
            .unwrap_or(false);

        let xdg_autostart_enabled = std::env::var("HOME")
            .map(|h| PathBuf::from(h).join(".config/autostart/easytask.desktop").exists())
            .unwrap_or(false);

        TrayNiriStatus {
            tray_enabled,
            minimize_to_tray,
            desktop_env,
            display_server,
            is_niri,
            niri_config_path: niri_cfg.map(|p| p.to_string_lossy().to_string()),
            niri_autostart_enabled,
            xdg_autostart_enabled,
            sni_host_detected: detect_sni_host(),
            app_exec_path,
        }
    }

    #[cfg(target_os = "windows")]
    {
        TrayNiriStatus {
            tray_enabled,
            minimize_to_tray,
            desktop_env: "Windows Desktop".to_string(),
            display_server: "DWM".to_string(),
            is_niri: false,
            niri_config_path: None,
            niri_autostart_enabled: false,
            xdg_autostart_enabled: false,
            sni_host_detected: Some("Área de Notificação do Windows".to_string()),
            app_exec_path,
        }
    }
}

pub fn toggle_niri_autostart(enable: bool) -> ActionResult {
    #[cfg(unix)]
    {
        let Some(cfg_path) = niri_config_file() else {
            return ActionResult {
                ok: false,
                message: "Arquivo ~/.config/niri/config.kdl não encontrado.".to_string(),
            };
        };

        let Ok(content) = fs::read_to_string(&cfg_path) else {
            return ActionResult {
                ok: false,
                message: "Não foi possível ler ~/.config/niri/config.kdl.".to_string(),
            };
        };

        // Always keep a safety backup before modifying Niri config
        let backup_path = cfg_path.with_extension("kdl.easytask.bak");
        let _ = fs::write(&backup_path, &content);

        let mut lines: Vec<String> = content
            .lines()
            .filter(|l| !l.contains(NIRI_MARKER))
            .map(|s| s.to_string())
            .collect();

        if enable {
            let exec = current_app_exec_path().replace('"', "\\\"");
            lines.push(format!("spawn-at-startup \"{}\" {}", exec, NIRI_MARKER));
        }

        match fs::write(&cfg_path, format!("{}\n", lines.join("\n"))) {
            Ok(()) => ActionResult {
                ok: true,
                message: if enable {
                    "EasyTask adicionado ao spawn-at-startup do Niri (backup salvo em config.kdl.easytask.bak).".to_string()
                } else {
                    "EasyTask removido do spawn-at-startup do Niri.".to_string()
                },
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Erro ao salvar ~/.config/niri/config.kdl: {}", e),
            },
        }
    }

    #[cfg(not(unix))]
    {
        let _ = enable;
        ActionResult {
            ok: false,
            message: "Integração Niri disponível apenas no Linux Wayland.".to_string(),
        }
    }
}

pub fn toggle_xdg_autostart(enable: bool) -> ActionResult {
    #[cfg(unix)]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        let dir = PathBuf::from(home).join(".config/autostart");
        let file = dir.join("easytask.desktop");
        if enable {
            let _ = fs::create_dir_all(&dir);
            let exec = current_app_exec_path();
            let body = format!(
                "[Desktop Entry]\nType=Application\nVersion=1.0\nName=EasyTask\nComment=Monitor de Sistema, Hardware e IA\nExec=\"{}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
                exec
            );
            match fs::write(&file, body) {
                Ok(()) => ActionResult {
                    ok: true,
                    message: format!("Autostart XDG criado em {}", file.display()),
                },
                Err(e) => ActionResult {
                    ok: false,
                    message: format!("Falha ao gravar autostart XDG: {}", e),
                },
            }
        } else if file.exists() {
            match fs::remove_file(&file) {
                Ok(()) => ActionResult {
                    ok: true,
                    message: "Autostart XDG do EasyTask removido.".to_string(),
                },
                Err(e) => ActionResult {
                    ok: false,
                    message: format!("Falha ao remover autostart XDG: {}", e),
                },
            }
        } else {
            ActionResult {
                ok: true,
                message: "Autostart XDG já estava desativado.".to_string(),
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if enable {
            crate::startup_scheduler::add_startup_app("EasyTask", &current_app_exec_path(), "EasyTask")
        } else {
            crate::startup_scheduler::remove_startup_app("EasyTask")
        }
    }
}
