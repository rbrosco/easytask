use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

#[cfg(unix)]
use std::{fs, path::PathBuf};

#[derive(Debug, Clone)]
pub struct ProcessClassification {
    pub display_name: String,
    pub app_group: String,
    pub process_role: Option<String>,
    pub description: String,
    pub category: String,
    pub category_label: String,
}

pub fn category_label_for(cat: &str) -> &'static str {
    match cat {
        "apps" => "Aplicativos",
        "browsers" => "Navegadores",
        "dev" => "Desenvolvimento",
        "ai" => "Inteligência Artificial",
        "media" => "Áudio, Vídeo & Jogos",
        "infra" => "Containers, Bancos & Rede",
        "background" => "Segundo Plano & Serviços",
        "system" => "Sistema & Kernel",
        _ => "Segundo Plano & Serviços",
    }
}

#[derive(Debug, Clone)]
struct DesktopAppMeta {
    name: String,
    description: String,
    category: &'static str,
}

#[derive(Debug, Default)]
struct DesktopCatalog {
    by_exec: HashMap<String, DesktopAppMeta>,
}

#[cfg(unix)]
fn parse_desktop_file(path: &Path) -> Option<HashMap<String, String>> {
    let content = fs::read_to_string(path).ok()?;
    let mut map = HashMap::new();
    let mut in_entry = false;

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            map.entry(k.trim().to_string())
                .or_insert_with(|| v.trim().to_string());
        }
    }
    if map.is_empty() {
        None
    } else {
        Some(map)
    }
}

#[cfg(unix)]
fn extract_desktop_exec_keys(exec: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let tokens: Vec<&str> = exec.split_whitespace().collect();
    let mut i = 0;

    while i < tokens.len() {
        let tok = tokens[i].trim_matches('"').trim_matches('\'');
        if tok == "env" || tok == "nohup" || tok == "nice" || tok == "ionice" {
            i += 1;
            continue;
        }
        if tok.contains('=') && !tok.starts_with('/') && !tok.starts_with('-') {
            i += 1;
            continue;
        }
        if tok == "flatpak" && i + 1 < tokens.len() && tokens[i + 1] == "run" {
            for t in &tokens[i + 2..] {
                let clean = t.trim_matches('"').trim_matches('\'');
                if !clean.starts_with('-') && !clean.starts_with('%') {
                    if let Some(last) = clean.rsplit('.').next() {
                        if last.len() >= 3 {
                            keys.push(last.to_lowercase());
                        }
                    }
                    keys.push(clean.to_lowercase());
                    break;
                }
            }
            break;
        }
        if tok.starts_with('-') || tok.starts_with('%') {
            i += 1;
            continue;
        }
        if let Some(base) = Path::new(tok).file_name().and_then(|s| s.to_str()) {
            let low = base.to_lowercase();
            if !is_generic_interpreter(&low)
                && !is_generic_script_stem(&low)
                && low != "sh"
                && low != "bash"
            {
                keys.push(low);
            }
        }
        break;
    }
    keys
}

#[cfg(unix)]
fn map_desktop_categories(cats: &str) -> &'static str {
    let low = cats.to_lowercase();
    if low.contains("webbrowser") {
        return "browsers";
    }
    if low.contains("development") || low.contains("ide;") || low.contains("debugger") {
        return "dev";
    }
    if low.contains("game")
        || low.contains("audiovideo")
        || low.contains("music")
        || low.contains("player")
        || low.contains("video")
        || low.contains("audio")
    {
        return "media";
    }
    if low.contains("remoteaccess") || low.contains("database") {
        return "infra";
    }
    "apps"
}

fn load_desktop_catalog() -> &'static DesktopCatalog {
    static CATALOG: OnceLock<DesktopCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        #[cfg(unix)]
        {
            let mut cat = DesktopCatalog::default();
            let home = std::env::var("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("/tmp"));
            let dirs = [
                home.join(".local/share/applications"),
                PathBuf::from("/usr/share/applications"),
                PathBuf::from("/usr/local/share/applications"),
                PathBuf::from("/var/lib/flatpak/exports/share/applications"),
                home.join(".local/share/flatpak/exports/share/applications"),
                PathBuf::from("/var/lib/snapd/desktop/applications"),
            ];

            for dir in dirs {
                let Ok(entries) = fs::read_dir(&dir) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                        continue;
                    }
                    let Some(map) = parse_desktop_file(&path) else {
                        continue;
                    };
                    if map.get("Type").map(|v| v.as_str()) != Some("Application") {
                        continue;
                    }
                    if map.get("NoDisplay").map(|v| v == "true").unwrap_or(false)
                        || map.get("Hidden").map(|v| v == "true").unwrap_or(false)
                    {
                        continue;
                    }
                    let Some(name) = map
                        .get("Name[pt_BR]")
                        .or_else(|| map.get("Name[pt]"))
                        .or_else(|| map.get("Name"))
                        .cloned()
                    else {
                        continue;
                    };
                    if name.trim().is_empty() {
                        continue;
                    }
                    let description = map
                        .get("GenericName[pt_BR]")
                        .or_else(|| map.get("GenericName[pt]"))
                        .or_else(|| map.get("Comment[pt_BR]"))
                        .or_else(|| map.get("Comment[pt]"))
                        .or_else(|| map.get("GenericName"))
                        .or_else(|| map.get("Comment"))
                        .cloned()
                        .unwrap_or_else(|| "Aplicativo instalado no sistema".to_string());
                    let cats = map.get("Categories").map(|s| s.as_str()).unwrap_or("");
                    let mapped_cat = map_desktop_categories(cats);

                    let meta = DesktopAppMeta {
                        name,
                        description,
                        category: mapped_cat,
                    };

                    if let Some(exec) = map.get("Exec") {
                        for k in extract_desktop_exec_keys(exec) {
                            cat.by_exec.entry(k).or_insert_with(|| meta.clone());
                        }
                    }
                    if let Some(wm_class) = map.get("StartupWMClass") {
                        let k = wm_class.trim().to_lowercase();
                        if k.len() >= 3 && !is_generic_interpreter(&k) {
                            cat.by_exec.entry(k).or_insert_with(|| meta.clone());
                        }
                    }
                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                        let low = stem.to_lowercase();
                        if !low.contains('.') && low.len() >= 3 && !is_generic_interpreter(&low) {
                            cat.by_exec.entry(low).or_insert_with(|| meta.clone());
                        }
                    }
                }
            }
            cat
        }
        #[cfg(not(unix))]
        {
            DesktopCatalog::default()
        }
    })
}

struct KnownProc {
    key: &'static str,
    display_name: &'static str,
    app_group: &'static str,
    description: &'static str,
    category: &'static str,
}

const KNOWN_PROCESSES: &[KnownProc] = &[
    // --- Browsers ---
    KnownProc { key: "chrome", display_name: "Google Chrome", app_group: "Google Chrome", description: "Navegador Web da Google", category: "browsers" },
    KnownProc { key: "google-chrome", display_name: "Google Chrome", app_group: "Google Chrome", description: "Navegador Web da Google", category: "browsers" },
    KnownProc { key: "google-chrome-stable", display_name: "Google Chrome", app_group: "Google Chrome", description: "Navegador Web da Google", category: "browsers" },
    KnownProc { key: "chromium", display_name: "Chromium", app_group: "Chromium", description: "Navegador Web Open-Source", category: "browsers" },
    KnownProc { key: "firefox", display_name: "Mozilla Firefox", app_group: "Mozilla Firefox", description: "Navegador Web da Mozilla", category: "browsers" },
    KnownProc { key: "firefox-bin", display_name: "Mozilla Firefox", app_group: "Mozilla Firefox", description: "Navegador Web da Mozilla", category: "browsers" },
    KnownProc { key: "firefox-esr", display_name: "Mozilla Firefox ESR", app_group: "Mozilla Firefox", description: "Navegador Web da Mozilla (ESR)", category: "browsers" },
    KnownProc { key: "brave", display_name: "Brave Browser", app_group: "Brave Browser", description: "Navegador Web focado em privacidade", category: "browsers" },
    KnownProc { key: "brave-browser", display_name: "Brave Browser", app_group: "Brave Browser", description: "Navegador Web focado em privacidade", category: "browsers" },
    KnownProc { key: "msedge", display_name: "Microsoft Edge", app_group: "Microsoft Edge", description: "Navegador Web da Microsoft", category: "browsers" },
    KnownProc { key: "microsoft-edge", display_name: "Microsoft Edge", app_group: "Microsoft Edge", description: "Navegador Web da Microsoft", category: "browsers" },
    KnownProc { key: "msedgewebview2", display_name: "Microsoft Edge WebView2", app_group: "Microsoft Edge", description: "Motor Web embutido em apps Windows", category: "browsers" },
    KnownProc { key: "opera", display_name: "Opera Browser", app_group: "Opera Browser", description: "Navegador Web Opera", category: "browsers" },
    KnownProc { key: "vivaldi-bin", display_name: "Vivaldi Browser", app_group: "Vivaldi Browser", description: "Navegador Web Vivaldi", category: "browsers" },
    KnownProc { key: "vivaldi", display_name: "Vivaldi Browser", app_group: "Vivaldi Browser", description: "Navegador Web Vivaldi", category: "browsers" },
    KnownProc { key: "zen-bin", display_name: "Zen Browser", app_group: "Zen Browser", description: "Navegador Web Zen (Gecko)", category: "browsers" },
    KnownProc { key: "librewolf", display_name: "LibreWolf", app_group: "LibreWolf", description: "Navegador Web focado em privacidade", category: "browsers" },
    KnownProc { key: "epiphany", display_name: "GNOME Web (Epiphany)", app_group: "GNOME Web", description: "Navegador Web nativo do GNOME", category: "browsers" },

    // --- Desktop Apps & Productivity ---
    KnownProc { key: "thunderbird", display_name: "Mozilla Thunderbird", app_group: "Mozilla Thunderbird", description: "Cliente de E-mail e Calendário", category: "apps" },
    KnownProc { key: "thunderbird-bin", display_name: "Mozilla Thunderbird", app_group: "Mozilla Thunderbird", description: "Cliente de E-mail e Calendário", category: "apps" },
    KnownProc { key: "easytask", display_name: "EasyTask (Este App)", app_group: "EasyTask", description: "Monitor de Sistema, Processos e Hardware", category: "apps" },
    KnownProc { key: "discord", display_name: "Discord", app_group: "Discord", description: "Aplicativo de Chat, Voz e Comunidades", category: "apps" },
    KnownProc { key: "vesktop", display_name: "Vesktop (Discord)", app_group: "Vesktop", description: "Cliente alternativo do Discord", category: "apps" },
    KnownProc { key: "telegram-desktop", display_name: "Telegram Desktop", app_group: "Telegram", description: "Mensageiro instantâneo Telegram", category: "apps" },
    KnownProc { key: "slack", display_name: "Slack", app_group: "Slack", description: "Comunicação e colaboração em equipe", category: "apps" },
    KnownProc { key: "teams", display_name: "Microsoft Teams", app_group: "Microsoft Teams", description: "Videoconferência e chat corporativo", category: "apps" },
    KnownProc { key: "ms-teams", display_name: "Microsoft Teams", app_group: "Microsoft Teams", description: "Videoconferência e chat corporativo", category: "apps" },
    KnownProc { key: "whatsapp", display_name: "WhatsApp", app_group: "WhatsApp", description: "Aplicativo de mensagens WhatsApp", category: "apps" },
    KnownProc { key: "signal-desktop", display_name: "Signal", app_group: "Signal", description: "Mensageiro criptografado Signal", category: "apps" },
    KnownProc { key: "obsidian", display_name: "Obsidian", app_group: "Obsidian", description: "Base de conhecimento e notas em Markdown", category: "apps" },
    KnownProc { key: "soffice.bin", display_name: "LibreOffice", app_group: "LibreOffice", description: "Suíte de escritório (Documentos, Planilhas)", category: "apps" },
    KnownProc { key: "dolphin", display_name: "Dolphin (Arquivos KDE)", app_group: "Dolphin", description: "Gerenciador de arquivos do KDE Plasma", category: "apps" },
    KnownProc { key: "nautilus", display_name: "Arquivos (GNOME Nautilus)", app_group: "Nautilus", description: "Gerenciador de arquivos do GNOME", category: "apps" },
    KnownProc { key: "thunar", display_name: "Thunar (Arquivos)", app_group: "Thunar", description: "Gerenciador de arquivos XFCE", category: "apps" },
    KnownProc { key: "gimp", display_name: "GIMP", app_group: "GIMP", description: "Editor de imagens avançado", category: "apps" },
    KnownProc { key: "inkscape", display_name: "Inkscape", app_group: "Inkscape", description: "Editor de gráficos vetoriais SVG", category: "apps" },
    KnownProc { key: "blender", display_name: "Blender 3D", app_group: "Blender", description: "Modelagem, animação e renderização 3D", category: "apps" },
    KnownProc { key: "okular", display_name: "Okular", app_group: "Okular", description: "Visualizador de documentos e PDFs", category: "apps" },
    KnownProc { key: "evince", display_name: "Visualizador de Documentos", app_group: "Evince", description: "Leitor de PDFs do GNOME", category: "apps" },
    KnownProc { key: "kate", display_name: "Kate Editor", app_group: "Kate", description: "Editor de texto avançado do KDE", category: "apps" },
    KnownProc { key: "spectacle", display_name: "Spectacle (Captura de Tela)", app_group: "Spectacle", description: "Ferramenta de print screen do KDE", category: "apps" },
    KnownProc { key: "flameshot", display_name: "Flameshot (Captura de Tela)", app_group: "Flameshot", description: "Ferramenta de captura e anotação de tela", category: "apps" },
    KnownProc { key: "bitwarden", display_name: "Bitwarden", app_group: "Bitwarden", description: "Gerenciador de senhas", category: "apps" },
    KnownProc { key: "keepassxc", display_name: "KeePassXC", app_group: "KeePassXC", description: "Cofre local de senhas", category: "apps" },
    KnownProc { key: "qbittorrent", display_name: "qBittorrent", app_group: "qBittorrent", description: "Cliente BitTorrent", category: "apps" },
    KnownProc { key: "taskmgr", display_name: "Gerenciador de Tarefas (Windows)", app_group: "Task Manager", description: "Gerenciador de tarefas nativo do Windows", category: "apps" },
    KnownProc { key: "notepad", display_name: "Bloco de Notas", app_group: "Bloco de Notas", description: "Editor de texto simples do Windows", category: "apps" },

    // --- Development, IDEs & Terminals ---
    KnownProc { key: "code", display_name: "Visual Studio Code", app_group: "Visual Studio Code", description: "Editor de código da Microsoft (IDE)", category: "dev" },
    KnownProc { key: "code-insiders", display_name: "VS Code Insiders", app_group: "VS Code Insiders", description: "Versão Insiders do Visual Studio Code", category: "dev" },
    KnownProc { key: "codium", display_name: "VSCodium", app_group: "VSCodium", description: "Editor de código Open-Source (VS Code)", category: "dev" },
    KnownProc { key: "zed", display_name: "Zed Editor", app_group: "Zed", description: "Editor de código de alta performance em Rust", category: "dev" },
    KnownProc { key: "zed-editor", display_name: "Zed Editor", app_group: "Zed", description: "Editor de código de alta performance em Rust", category: "dev" },
    KnownProc { key: "idea", display_name: "IntelliJ IDEA", app_group: "IntelliJ IDEA", description: "IDE JetBrains para Java/Kotlin", category: "dev" },
    KnownProc { key: "pycharm", display_name: "PyCharm", app_group: "PyCharm", description: "IDE JetBrains para Python", category: "dev" },
    KnownProc { key: "webstorm", display_name: "WebStorm", app_group: "WebStorm", description: "IDE JetBrains para JavaScript/TypeScript", category: "dev" },
    KnownProc { key: "rustrover", display_name: "RustRover", app_group: "RustRover", description: "IDE JetBrains para Rust", category: "dev" },
    KnownProc { key: "nvim", display_name: "Neovim", app_group: "Neovim", description: "Editor de código no terminal", category: "dev" },
    KnownProc { key: "vim", display_name: "Vim", app_group: "Vim", description: "Editor de texto/código no terminal", category: "dev" },
    KnownProc { key: "kitty", display_name: "Kitty Terminal", app_group: "Kitty Terminal", description: "Emulador de terminal acelerado por GPU", category: "dev" },
    KnownProc { key: "kitten", display_name: "Kitty Terminal", app_group: "Kitty Terminal", description: "Processo auxiliar do emulador Kitty", category: "dev" },
    KnownProc { key: "alacritty", display_name: "Alacritty Terminal", app_group: "Alacritty", description: "Emulador de terminal acelerado por GPU", category: "dev" },
    KnownProc { key: "wezterm-gui", display_name: "WezTerm Terminal", app_group: "WezTerm", description: "Emulador de terminal em Rust", category: "dev" },
    KnownProc { key: "ghostty", display_name: "Ghostty Terminal", app_group: "Ghostty", description: "Emulador de terminal acelerado por GPU", category: "dev" },
    KnownProc { key: "konsole", display_name: "Konsole (Terminal KDE)", app_group: "Konsole", description: "Emulador de terminal do KDE Plasma", category: "dev" },
    KnownProc { key: "gnome-terminal-server", display_name: "Terminal GNOME", app_group: "Terminal GNOME", description: "Emulador de terminal do GNOME", category: "dev" },
    KnownProc { key: "foot", display_name: "Foot Terminal", app_group: "Foot Terminal", description: "Emulador de terminal Wayland leve", category: "dev" },
    KnownProc { key: "windowsterminal", display_name: "Windows Terminal", app_group: "Windows Terminal", description: "Terminal moderno do Windows", category: "dev" },
    KnownProc { key: "wt", display_name: "Windows Terminal", app_group: "Windows Terminal", description: "Terminal moderno do Windows", category: "dev" },
    KnownProc { key: "conhost", display_name: "Host de Console (Windows)", app_group: "Console Windows", description: "Host de janela de linha de comando", category: "dev" },
    KnownProc { key: "powershell", display_name: "PowerShell", app_group: "PowerShell", description: "Shell de automação do Windows", category: "dev" },
    KnownProc { key: "pwsh", display_name: "PowerShell Core", app_group: "PowerShell", description: "Shell PowerShell multiplataforma", category: "dev" },
    KnownProc { key: "cmd", display_name: "Prompt de Comando (CMD)", app_group: "Prompt de Comando", description: "Interpretador de comandos do Windows", category: "dev" },
    KnownProc { key: "tmux", display_name: "Tmux", app_group: "Tmux", description: "Multiplexador de sessões de terminal", category: "dev" },
    KnownProc { key: "cargo", display_name: "Cargo (Rust)", app_group: "Rust Toolchain", description: "Gerenciador de pacotes e build Rust", category: "dev" },
    KnownProc { key: "rustc", display_name: "Compilador Rust (rustc)", app_group: "Rust Toolchain", description: "Compilador da linguagem Rust", category: "dev" },
    KnownProc { key: "rust-analyzer", display_name: "Rust Analyzer (LSP)", app_group: "Rust Toolchain", description: "Servidor de inteligência de código Rust", category: "dev" },
    KnownProc { key: "clangd", display_name: "Clangd (LSP C/C++)", app_group: "Clang/LLVM", description: "Servidor de linguagem C/C++", category: "dev" },
    KnownProc { key: "gopls", display_name: "Gopls (LSP Go)", app_group: "Go Toolchain", description: "Servidor de linguagem Go", category: "dev" },
    KnownProc { key: "git", display_name: "Git", app_group: "Git", description: "Sistema de controle de versão", category: "dev" },
    KnownProc { key: "pnpm", display_name: "pnpm (Node.js)", app_group: "Node.js / pnpm", description: "Gerenciador de pacotes JavaScript", category: "dev" },
    KnownProc { key: "npm", display_name: "npm (Node.js)", app_group: "Node.js / npm", description: "Gerenciador de pacotes JavaScript", category: "dev" },
    KnownProc { key: "yarn", display_name: "Yarn (Node.js)", app_group: "Node.js / Yarn", description: "Gerenciador de pacotes JavaScript", category: "dev" },
    KnownProc { key: "supervisord", display_name: "Supervisor (Processos)", app_group: "Supervisor", description: "Controlador e monitor de daemons/processos", category: "dev" },
    KnownProc { key: "postman", display_name: "Postman", app_group: "Postman", description: "Cliente de testes de APIs HTTP/REST", category: "dev" },
    KnownProc { key: "insomnia", display_name: "Insomnia", app_group: "Insomnia", description: "Cliente de testes de APIs REST/GraphQL", category: "dev" },
    KnownProc { key: "dbeaver", display_name: "DBeaver", app_group: "DBeaver", description: "Cliente universal de bancos de dados SQL", category: "dev" },

    // --- Media, Audio, Video & Games ---
    KnownProc { key: "pipewire", display_name: "PipeWire (Áudio/Vídeo)", app_group: "PipeWire", description: "Servidor moderno de áudio e vídeo Linux", category: "media" },
    KnownProc { key: "pipewire-pulse", display_name: "PipeWire PulseAudio", app_group: "PipeWire", description: "Camada de compatibilidade PulseAudio no PipeWire", category: "media" },
    KnownProc { key: "pipewire-media-session", display_name: "PipeWire Media Session", app_group: "PipeWire", description: "Gerenciador de sessão multimídia PipeWire", category: "media" },
    KnownProc { key: "wireplumber", display_name: "WirePlumber (Áudio)", app_group: "PipeWire", description: "Gerenciador de políticas de áudio/vídeo do PipeWire", category: "media" },
    KnownProc { key: "pulseaudio", display_name: "PulseAudio (Som)", app_group: "PulseAudio", description: "Servidor de som do sistema", category: "media" },
    KnownProc { key: "audiodg", display_name: "Isolamento de Áudio (Windows)", app_group: "Áudio Windows", description: "Motor de processamento de áudio do Windows", category: "media" },
    KnownProc { key: "spotify", display_name: "Spotify", app_group: "Spotify", description: "Reprodutor de música em streaming", category: "media" },
    KnownProc { key: "vlc", display_name: "VLC Media Player", app_group: "VLC", description: "Reprodutor multimídia universal", category: "media" },
    KnownProc { key: "mpv", display_name: "MPV Player", app_group: "MPV", description: "Reprodutor de vídeo acelerado por hardware", category: "media" },
    KnownProc { key: "obs", display_name: "OBS Studio", app_group: "OBS Studio", description: "Gravação de tela e transmissão ao vivo", category: "media" },
    KnownProc { key: "kdenlive", display_name: "Kdenlive", app_group: "Kdenlive", description: "Editor de vídeo não-linear", category: "media" },
    KnownProc { key: "audacity", display_name: "Audacity", app_group: "Audacity", description: "Editor e gravador de áudio", category: "media" },
    KnownProc { key: "steam", display_name: "Steam", app_group: "Steam", description: "Plataforma de jogos da Valve", category: "media" },
    KnownProc { key: "steamwebhelper", display_name: "Steam WebHelper", app_group: "Steam", description: "Interface web e loja integrada da Steam", category: "media" },
    KnownProc { key: "lutris", display_name: "Lutris", app_group: "Lutris", description: "Gerenciador de jogos no Linux", category: "media" },
    KnownProc { key: "heroic", display_name: "Heroic Games Launcher", app_group: "Heroic Games", description: "Launcher para Epic Games, GOG e Amazon", category: "media" },
    KnownProc { key: "gamescope", display_name: "Gamescope", app_group: "Gamescope", description: "Micro-compositor Wayland para jogos", category: "media" },
    KnownProc { key: "wineserver", display_name: "Wine / Proton", app_group: "Wine / Proton", description: "Camada de compatibilidade para apps/jogos Windows", category: "media" },

    // --- Containers, Databases, Servers & Network ---
    KnownProc { key: "dockerd", display_name: "Docker Engine", app_group: "Docker", description: "Daemon principal de gerenciamento de containers", category: "infra" },
    KnownProc { key: "docker-proxy", display_name: "Docker Network Proxy", app_group: "Docker", description: "Encaminhamento de portas de containers Docker", category: "infra" },
    KnownProc { key: "containerd", display_name: "Containerd Runtime", app_group: "Containerd / Docker", description: "Motor de execução de containers OCI", category: "infra" },
    KnownProc { key: "podman", display_name: "Podman", app_group: "Podman", description: "Gerenciador de containers sem daemon", category: "infra" },
    KnownProc { key: "conmon", display_name: "Conmon (Containers)", app_group: "Podman", description: "Monitor de containers OCI", category: "infra" },
    KnownProc { key: "postgres", display_name: "PostgreSQL", app_group: "PostgreSQL", description: "Servidor de banco de dados relacional SQL", category: "infra" },
    KnownProc { key: "mysqld", display_name: "MySQL Server", app_group: "MySQL", description: "Servidor de banco de dados relacional MySQL", category: "infra" },
    KnownProc { key: "mariadbd", display_name: "MariaDB Server", app_group: "MariaDB", description: "Servidor de banco de dados MariaDB", category: "infra" },
    KnownProc { key: "redis-server", display_name: "Redis", app_group: "Redis", description: "Banco de dados e cache em memória (Chave-Valor)", category: "infra" },
    KnownProc { key: "mongod", display_name: "MongoDB", app_group: "MongoDB", description: "Servidor de banco de dados NoSQL orientado a documentos", category: "infra" },
    KnownProc { key: "nginx", display_name: "Nginx", app_group: "Nginx", description: "Servidor Web e Proxy Reverso", category: "infra" },
    KnownProc { key: "caddy", display_name: "Caddy Server", app_group: "Caddy", description: "Servidor Web moderno com HTTPS automático", category: "infra" },
    KnownProc { key: "apache2", display_name: "Apache HTTP Server", app_group: "Apache", description: "Servidor Web Apache", category: "infra" },
    KnownProc { key: "httpd", display_name: "Apache HTTP Server", app_group: "Apache", description: "Servidor Web HTTP", category: "infra" },
    KnownProc { key: "networkmanager", display_name: "NetworkManager (Rede)", app_group: "NetworkManager", description: "Gerenciador de conexões Ethernet, Wi-Fi e VPN", category: "infra" },
    KnownProc { key: "nm-applet", display_name: "Ícone de Rede (NetworkManager)", app_group: "NetworkManager", description: "Indicador de rede na bandeja do sistema", category: "infra" },
    KnownProc { key: "wpa_supplicant", display_name: "WPA Supplicant (Wi-Fi)", app_group: "Rede Wi-Fi", description: "Autenticação e criptografia de redes Wi-Fi", category: "infra" },
    KnownProc { key: "iwd", display_name: "iNet Wireless Daemon (Wi-Fi)", app_group: "Rede Wi-Fi", description: "Daemon de gerenciamento Wi-Fi Linux", category: "infra" },
    KnownProc { key: "sshd", display_name: "OpenSSH Server", app_group: "OpenSSH", description: "Servidor de acesso remoto seguro via SSH", category: "infra" },
    KnownProc { key: "ssh-agent", display_name: "SSH Agent (Chaves)", app_group: "OpenSSH", description: "Gerenciador de chaves privadas SSH em memória", category: "infra" },
    KnownProc { key: "tailscaled", display_name: "Tailscale VPN", app_group: "Tailscale", description: "Serviço de rede privada virtual Mesh (WireGuard)", category: "infra" },
    KnownProc { key: "openvpn", display_name: "OpenVPN", app_group: "OpenVPN", description: "Túnel de rede privada VPN", category: "infra" },
    KnownProc { key: "avahi-daemon", display_name: "Avahi (Descoberta Local)", app_group: "Avahi mDNS", description: "Descoberta automática de dispositivos na rede local", category: "infra" },
    KnownProc { key: "bluetoothd", display_name: "Bluetooth Daemon (BlueZ)", app_group: "Bluetooth", description: "Serviço do sistema para dispositivos Bluetooth", category: "infra" },
    KnownProc { key: "blueman-applet", display_name: "Blueman (Bandeja Bluetooth)", app_group: "Bluetooth", description: "Gerenciador gráfico Bluetooth na bandeja", category: "infra" },
    KnownProc { key: "blueman-tray", display_name: "Blueman (Bandeja Bluetooth)", app_group: "Bluetooth", description: "Ícone Bluetooth na bandeja do sistema", category: "infra" },
    KnownProc { key: "remmina", display_name: "Remmina (Acesso Remoto)", app_group: "Remmina", description: "Cliente de área de trabalho remota (RDP/VNC/SSH)", category: "infra" },
    KnownProc { key: "anydesk", display_name: "AnyDesk (Acesso Remoto)", app_group: "AnyDesk", description: "Acesso e suporte remoto de área de trabalho", category: "infra" },
    KnownProc { key: "rustdesk", display_name: "RustDesk (Acesso Remoto)", app_group: "RustDesk", description: "Área de trabalho remota open-source", category: "infra" },
    KnownProc { key: "firewalld", display_name: "Firewalld", app_group: "Firewall", description: "Gerenciador de regras de firewall do sistema", category: "infra" },
    KnownProc { key: "dnsmasq", display_name: "Dnsmasq (DNS/DHCP)", app_group: "Dnsmasq", description: "Cache DNS e servidor DHCP local", category: "infra" },
    KnownProc { key: "syncthing", display_name: "Syncthing", app_group: "Syncthing", description: "Sincronização contínua de arquivos P2P", category: "infra" },

    // --- Background Services & Desktop Helpers ---
    KnownProc { key: "dbus-daemon", display_name: "D-Bus (Barramento IPC)", app_group: "D-Bus", description: "Comunicação interna entre aplicativos e serviços", category: "background" },
    KnownProc { key: "dbus-broker", display_name: "D-Bus Broker (IPC)", app_group: "D-Bus", description: "Roteador de mensagens IPC entre apps e sistema", category: "background" },
    KnownProc { key: "dbus-broker-launch", display_name: "D-Bus Launcher", app_group: "D-Bus", description: "Inicializador do barramento D-Bus", category: "background" },
    KnownProc { key: "polkitd", display_name: "Polkit (Autorização)", app_group: "Polkit", description: "Controle de permissões administrativas no sistema", category: "background" },
    KnownProc { key: "polkit-kde-authentication-agent-1", display_name: "Polkit KDE (Senha Admin)", app_group: "Polkit", description: "Janela de autenticação de senha do KDE", category: "background" },
    KnownProc { key: "polkit-gnome-authentication-agent-1", display_name: "Polkit GNOME (Senha Admin)", app_group: "Polkit", description: "Janela de autenticação de senha do GNOME", category: "background" },
    KnownProc { key: "kdeconnectd", display_name: "KDE Connect", app_group: "KDE Connect", description: "Sincronização e notificações com smartphone", category: "background" },
    KnownProc { key: "kactivitymanagerd", display_name: "KDE Gerenciador de Atividades", app_group: "KDE Serviços", description: "Rastreia atividades e arquivos recentes do KDE", category: "background" },
    KnownProc { key: "kded5", display_name: "KDE Daemon de Serviços", app_group: "KDE Serviços", description: "Serviços de fundo do ambiente KDE Plasma", category: "background" },
    KnownProc { key: "kded6", display_name: "KDE Daemon de Serviços (6)", app_group: "KDE Serviços", description: "Serviços de fundo do ambiente KDE Plasma 6", category: "background" },
    KnownProc { key: "kioworker", display_name: "KDE KIO Worker", app_group: "KDE Serviços", description: "Acesso modular a arquivos, miniaturas e protocolos", category: "background" },
    KnownProc { key: "kwalletd5", display_name: "KDE Wallet (Senhas)", app_group: "KDE Serviços", description: "Cofre criptografado de credenciais do KDE", category: "background" },
    KnownProc { key: "kwalletd6", display_name: "KDE Wallet (Senhas)", app_group: "KDE Serviços", description: "Cofre criptografado de credenciais do KDE", category: "background" },
    KnownProc { key: "kglobalacceld", display_name: "KDE Atalhos Globais", app_group: "KDE Serviços", description: "Monitora atalhos de teclado do sistema", category: "background" },
    KnownProc { key: "plasma-browser-integration-host", display_name: "Integração KDE com Navegador", app_group: "KDE Serviços", description: "Conecta controles de mídia e downloads ao Plasma", category: "background" },
    KnownProc { key: "msm_kde_notifier", display_name: "Manjaro Settings Notifier", app_group: "Manjaro Settings", description: "Notificações de kernels e drivers do Manjaro", category: "background" },
    KnownProc { key: "kde-material-you-colors", display_name: "KDE Material You Colors", app_group: "KDE Serviços", description: "Adapta cores do tema ao papel de parede", category: "background" },
    KnownProc { key: "gnome-keyring-daemon", display_name: "GNOME Keyring (Senhas)", app_group: "GNOME Serviços", description: "Cofre seguro de senhas, chaves e segredos", category: "background" },
    KnownProc { key: "at-spi-bus-launcher", display_name: "AT-SPI (Acessibilidade)", app_group: "Acessibilidade (AT-SPI)", description: "Barramento de acessibilidade de interface", category: "background" },
    KnownProc { key: "at-spi2-registryd", display_name: "AT-SPI Registry", app_group: "Acessibilidade (AT-SPI)", description: "Registro de componentes de acessibilidade", category: "background" },
    KnownProc { key: "xdg-document-portal", display_name: "Portal XDG (Documentos)", app_group: "Portais XDG", description: "Acesso seguro a arquivos para apps em sandbox", category: "background" },
    KnownProc { key: "xdg-permission-store", display_name: "Portal XDG (Permissões)", app_group: "Portais XDG", description: "Armazena permissões de aplicativos sandboxed", category: "background" },
    KnownProc { key: "udisksd", display_name: "UDisks (Montagem de Discos)", app_group: "UDisks", description: "Detecta e monta pendrives e partições automaticamente", category: "background" },
    KnownProc { key: "upowerd", display_name: "UPower (Energia e Bateria)", app_group: "UPower", description: "Monitoramento de bateria e status de energia", category: "background" },
    KnownProc { key: "rtkit-daemon", display_name: "RTKit (Prioridade Tempo Real)", app_group: "RTKit", description: "Concede prioridade em tempo real para áudio sem travar", category: "background" },
    KnownProc { key: "cupsd", display_name: "CUPS (Servidor de Impressão)", app_group: "Impressão (CUPS)", description: "Gerenciamento de filas e impressoras", category: "background" },
    KnownProc { key: "cups-browsed", display_name: "CUPS Descoberta de Impressoras", app_group: "Impressão (CUPS)", description: "Descobre impressoras disponíveis na rede", category: "background" },
    KnownProc { key: "thermald", display_name: "ThermalD (Controle Térmico)", app_group: "Energia & Térmico", description: "Previne superaquecimento ajustando frequência", category: "background" },
    KnownProc { key: "power-profiles-daemon", display_name: "Perfis de Energia", app_group: "Energia & Térmico", description: "Alterna entre Economia, Balanceado e Desempenho", category: "background" },
    KnownProc { key: "accounts-daemon", display_name: "Serviço de Contas", app_group: "Contas do Sistema", description: "Gerencia perfis e avatares de usuários", category: "background" },
    KnownProc { key: "colord", display_name: "ColorD (Perfis de Cor ICC)", app_group: "Gerenciamento de Cor", description: "Calibração de cores para monitores e impressoras", category: "background" },
    KnownProc { key: "cron", display_name: "Cron (Agendador de Tarefas)", app_group: "Agendador Cron", description: "Executa tarefas agendadas periodicamente", category: "background" },
    KnownProc { key: "crond", display_name: "Cron (Agendador de Tarefas)", app_group: "Agendador Cron", description: "Executa tarefas agendadas periodicamente", category: "background" },
    KnownProc { key: "snapd", display_name: "Snapd (Pacotes Snap)", app_group: "Snapd", description: "Gerenciador de aplicativos em formato Snap", category: "background" },
    KnownProc { key: "flatpak-session-helper", display_name: "Flatpak Session Helper", app_group: "Flatpak", description: "Suporte de sessão para aplicativos Flatpak", category: "background" },
    KnownProc { key: "openrgb", display_name: "OpenRGB (Iluminação LED)", app_group: "OpenRGB", description: "Controlador de LEDs e periféricos RGB", category: "background" },
    KnownProc { key: "svchost", display_name: "Host de Serviço do Windows", app_group: "Serviços do Windows", description: "Container compartilhado para serviços internos do Windows", category: "background" },
    KnownProc { key: "runtimebroker", display_name: "Runtime Broker (Windows)", app_group: "Serviços do Windows", description: "Gerencia permissões de aplicativos da Microsoft Store", category: "background" },
    KnownProc { key: "searchhost", display_name: "Pesquisa do Windows", app_group: "Pesquisa Windows", description: "Interface de busca do Menu Iniciar", category: "background" },
    KnownProc { key: "searchindexer", display_name: "Indexador de Busca (Windows)", app_group: "Pesquisa Windows", description: "Indexa arquivos para pesquisa rápida", category: "background" },
    KnownProc { key: "onedrive", display_name: "Microsoft OneDrive", app_group: "OneDrive", description: "Sincronização de arquivos na nuvem", category: "background" },
    KnownProc { key: "spoolsv", display_name: "Spooler de Impressão", app_group: "Impressão Windows", description: "Gerenciador de fila de impressão do Windows", category: "background" },

    // --- System, Display Servers, Desktop Shells & Login Managers ---
    KnownProc { key: "systemd", display_name: "Systemd", app_group: "Systemd", description: "Gerenciador central de sistema e serviços Linux", category: "system" },
    KnownProc { key: "systemd-journald", display_name: "Systemd Journal (Logs)", app_group: "Systemd", description: "Coleta e armazena logs do kernel e serviços", category: "system" },
    KnownProc { key: "systemd-udevd", display_name: "Systemd Udev (Dispositivos)", app_group: "Systemd", description: "Detecta hardware, USBs e carrega drivers", category: "system" },
    KnownProc { key: "systemd-logind", display_name: "Systemd Login (Sessões)", app_group: "Systemd", description: "Gerencia sessões de usuário, energia e bloqueio", category: "system" },
    KnownProc { key: "systemd-resolved", display_name: "Systemd DNS Resolver", app_group: "Systemd", description: "Resolução local de nomes DNS", category: "system" },
    KnownProc { key: "systemd-timesyncd", display_name: "Systemd Relógio (NTP)", app_group: "Systemd", description: "Sincronização automática de data e hora", category: "system" },
    KnownProc { key: "systemd-oomd", display_name: "Systemd OOM Guard", app_group: "Systemd", description: "Proteção contra falta crítica de memória RAM", category: "system" },
    KnownProc { key: "systemd-machined", display_name: "Systemd Machines", app_group: "Systemd", description: "Registro de VMs e containers locais", category: "system" },
    KnownProc { key: "xorg", display_name: "Xorg (Servidor Gráfico X11)", app_group: "Servidor Gráfico", description: "Servidor gráfico de janelas X11", category: "system" },
    KnownProc { key: "xwayland", display_name: "Xwayland (Compatibilidade X11)", app_group: "Servidor Gráfico", description: "Executa aplicativos X11 dentro do Wayland", category: "system" },
    KnownProc { key: "kwin_wayland", display_name: "KWin Wayland (Compositor)", app_group: "Interface Gráfica", description: "Compositor e gerenciador de janelas do KDE", category: "system" },
    KnownProc { key: "kwin_x11", display_name: "KWin X11 (Compositor)", app_group: "Interface Gráfica", description: "Gerenciador de janelas X11 do KDE", category: "system" },
    KnownProc { key: "plasmashell", display_name: "KDE Plasma (Área de Trabalho)", app_group: "Interface Gráfica", description: "Painel, widgets e papel de parede do KDE", category: "system" },
    KnownProc { key: "gnome-shell", display_name: "GNOME Shell (Área de Trabalho)", app_group: "Interface Gráfica", description: "Compositor e interface gráfica do GNOME", category: "system" },
    KnownProc { key: "mutter", display_name: "Mutter (Compositor GNOME)", app_group: "Interface Gráfica", description: "Compositor de janelas Wayland/X11 do GNOME", category: "system" },
    KnownProc { key: "hyprland", display_name: "Hyprland (Compositor Wayland)", app_group: "Interface Gráfica", description: "Compositor Wayland dinâmico com animações", category: "system" },
    KnownProc { key: "sway", display_name: "Sway (Compositor Wayland)", app_group: "Interface Gráfica", description: "Gerenciador de janelas tiling Wayland", category: "system" },
    KnownProc { key: "niri", display_name: "Niri (Compositor Wayland)", app_group: "Interface Gráfica", description: "Compositor Wayland rolável", category: "system" },
    KnownProc { key: "noctalia", display_name: "Noctalia (Desktop Shell)", app_group: "Interface Gráfica", description: "Barra de status e shell visual do desktop", category: "system" },
    KnownProc { key: "waybar", display_name: "Waybar (Barra de Status)", app_group: "Interface Gráfica", description: "Barra superior/inferior personalizável Wayland", category: "system" },
    KnownProc { key: "waywallen", display_name: "Waywallen (Papel de Parede)", app_group: "Waywallen", description: "Motor de papel de parede dinâmico Wayland", category: "system" },
    KnownProc { key: "sddm", display_name: "SDDM (Gerenciador de Login)", app_group: "Gerenciador de Login", description: "Tela de login gráfica do sistema", category: "system" },
    KnownProc { key: "sddm-helper", display_name: "SDDM Helper (Sessão)", app_group: "Gerenciador de Login", description: "Autenticação e inicialização de sessão gráfica", category: "system" },
    KnownProc { key: "gdm", display_name: "GDM (Gerenciador de Login)", app_group: "Gerenciador de Login", description: "Tela de login do GNOME", category: "system" },
    KnownProc { key: "gdm3", display_name: "GDM (Gerenciador de Login)", app_group: "Gerenciador de Login", description: "Tela de login do GNOME", category: "system" },
    KnownProc { key: "lightdm", display_name: "LightDM (Gerenciador de Login)", app_group: "Gerenciador de Login", description: "Tela de login leve", category: "system" },
    KnownProc { key: "agetty", display_name: "Console Virtual (TTY)", app_group: "Sistema Linux", description: "Terminal de login em modo texto (TTY)", category: "system" },
    KnownProc { key: "login", display_name: "Sessão de Login", app_group: "Sistema Linux", description: "Autenticação de usuário em console", category: "system" },
    KnownProc { key: "explorer", display_name: "Explorador do Windows (Shell)", app_group: "Interface Windows", description: "Área de trabalho, barra de tarefas e arquivos", category: "system" },
    KnownProc { key: "dwm", display_name: "Gerenciador de Janelas (DWM)", app_group: "Interface Windows", description: "Composição gráfica e transparência da área de trabalho", category: "system" },
    KnownProc { key: "startmenuexperiencehost", display_name: "Menu Iniciar (Windows)", app_group: "Interface Windows", description: "Interface do Menu Iniciar do Windows", category: "system" },
    KnownProc { key: "shellexperiencehost", display_name: "Experiência Shell (Windows)", app_group: "Interface Windows", description: "Central de notificações, relógio e menus", category: "system" },
    KnownProc { key: "csrss", display_name: "Subsistema Runtime (CSRSS)", app_group: "Núcleo Windows", description: "Processo crítico de execução do Windows", category: "system" },
    KnownProc { key: "lsass", display_name: "Autoridade de Segurança (LSASS)", app_group: "Núcleo Windows", description: "Autenticação de login e políticas de segurança", category: "system" },
    KnownProc { key: "wininit", display_name: "Inicialização Windows (WinInit)", app_group: "Núcleo Windows", description: "Inicializa serviços essenciais do Windows", category: "system" },
    KnownProc { key: "winlogon", display_name: "Login do Windows (WinLogon)", app_group: "Núcleo Windows", description: "Gerencia tela de bloqueio, logon e Ctrl+Alt+Del", category: "system" },
    KnownProc { key: "smss", display_name: "Gerenciador de Sessão (SMSS)", app_group: "Núcleo Windows", description: "Inicia sessões do núcleo do Windows", category: "system" },
    KnownProc { key: "services", display_name: "Controlador de Serviços (SCM)", app_group: "Núcleo Windows", description: "Gerencia ciclo de vida dos serviços Windows", category: "system" },
    KnownProc { key: "msmpeng", display_name: "Windows Defender Antivírus", app_group: "Segurança Windows", description: "Proteção em tempo real contra malware", category: "system" },
    KnownProc { key: "nissrv", display_name: "Windows Defender Rede", app_group: "Segurança Windows", description: "Inspeção de rede do Windows Defender", category: "system" },
    KnownProc { key: "system", display_name: "Kernel do Windows (System)", app_group: "Kernel Windows", description: "Núcleo do sistema operacional Windows", category: "system" },
    KnownProc { key: "registry", display_name: "Registro do Windows (Kernel)", app_group: "Kernel Windows", description: "Cache de chaves do Registro em memória", category: "system" },
    KnownProc { key: "memory compression", display_name: "Compressão de Memória RAM", app_group: "Kernel Windows", description: "Comprime páginas de memória para economizar RAM", category: "system" },
];

fn lookup_known(key: &str) -> Option<&'static KnownProc> {
    let k = strip_exe_suffix(key);
    KNOWN_PROCESSES.iter().find(|p| p.key == k)
}

fn strip_exe_suffix(s: &str) -> String {
    let low = s.to_lowercase();
    low.strip_suffix(".exe").unwrap_or(&low).to_string()
}

fn is_generic_interpreter(bin: &str) -> bool {
    let b = strip_exe_suffix(bin);
    matches!(
        b.as_str(),
        "python"
            | "python2"
            | "python3"
            | "node"
            | "nodejs"
            | "deno"
            | "bun"
            | "ruby"
            | "perl"
            | "php"
            | "java"
            | "javaw"
            | "dotnet"
            | "electron"
            | "bash"
            | "sh"
            | "zsh"
            | "fish"
            | "dash"
            | "ash"
            | "env"
    ) || b.starts_with("python3.")
}

fn is_generic_script_stem(stem: &str) -> bool {
    matches!(
        stem,
        "index"
            | "main"
            | "app"
            | "server"
            | "agent"
            | "tray"
            | "worker"
            | "cli"
            | "run"
            | "start"
            | "daemon"
            | "service"
            | "applet"
            | "bot"
            | "__main__"
            | "manage"
            | "entry"
            | "launcher"
            | "bootstrap"
            | "bundle"
    )
}

fn humanize_identifier(raw: &str) -> String {
    let cleaned = raw
        .trim()
        .trim_end_matches(".exe")
        .trim_end_matches(".bin")
        .trim_end_matches(".sh")
        .trim_end_matches(".py")
        .trim_end_matches(".js")
        .trim_end_matches(".mjs")
        .trim_end_matches(".cjs")
        .trim_end_matches(".ts");

    if cleaned.is_empty() {
        return raw.to_string();
    }

    let words: Vec<String> = cleaned
        .split(['-', '_', '.'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let low = w.to_lowercase();
            match low.as_str() {
                "kde" => "KDE".to_string(),
                "gtk" => "GTK".to_string(),
                "gnome" => "GNOME".to_string(),
                "xdg" => "XDG".to_string(),
                "gpu" => "GPU".to_string(),
                "cpu" => "CPU".to_string(),
                "usb" => "USB".to_string(),
                "ssh" => "SSH".to_string(),
                "vpn" => "VPN".to_string(),
                "dns" => "DNS".to_string(),
                "http" => "HTTP".to_string(),
                "api" => "API".to_string(),
                "cli" => "CLI".to_string(),
                "ui" => "UI".to_string(),
                "ai" | "ia" => "IA".to_string(),
                "db" => "DB".to_string(),
                "sql" => "SQL".to_string(),
                "rgb" => "RGB".to_string(),
                "ipc" => "IPC".to_string(),
                "kio" => "KIO".to_string(),
                "nm" => "NM".to_string(),
                "io" => "I/O".to_string(),
                _ => {
                    let mut chars = w.chars();
                    match chars.next() {
                        Some(first) => {
                            format!("{}{}", first.to_uppercase(), chars.as_str())
                        }
                        None => String::new(),
                    }
                }
            }
        })
        .collect();

    if words.is_empty() {
        raw.to_string()
    } else {
        words.join(" ")
    }
}

fn extract_basename(path_or_arg: &str) -> Option<String> {
    let trimmed = path_or_arg.trim().trim_matches('"').trim_matches('\'');
    if trimmed.is_empty() {
        return None;
    }
    let trimmed = trimmed.trim_start_matches('-'); // login shell like "-zsh"
    let base = trimmed
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(trimmed)
        .trim();
    if base.is_empty() {
        None
    } else {
        Some(base.to_string())
    }
}

fn detect_chromium_role(cmd_l: &str, is_browser: bool) -> Option<String> {
    if cmd_l.contains("--type=gpu-process") {
        return Some("Aceleração GPU".to_string());
    }
    if cmd_l.contains("--type=renderer") {
        if cmd_l.contains("--extension-process") {
            return Some("Extensão".to_string());
        }
        if cmd_l.contains("--top-chrome-webui") {
            return Some("Interface (WebUI)".to_string());
        }
        return Some(if is_browser {
            "Aba / Conteúdo Web".to_string()
        } else {
            "Janela / Renderizador".to_string()
        });
    }
    if cmd_l.contains("--type=utility") {
        if cmd_l.contains("network.mojom.networkservice") {
            return Some("Serviço de Rede".to_string());
        }
        if cmd_l.contains("storage.mojom.storageservice") {
            return Some("Armazenamento".to_string());
        }
        if cmd_l.contains("audio.mojom.audioservice") {
            return Some("Serviço de Áudio".to_string());
        }
        if cmd_l.contains("video_capture") {
            return Some("Captura de Vídeo".to_string());
        }
        if cmd_l.contains("data_decoder") {
            return Some("Decodificador de Dados".to_string());
        }
        if cmd_l.contains("file_util") {
            return Some("Utilitário de Arquivos".to_string());
        }
        return Some("Utilitário Interno".to_string());
    }
    if cmd_l.contains("--type=zygote") {
        return Some("Gerenciador de Subprocessos".to_string());
    }
    if cmd_l.contains("--type=crashpad-handler") || cmd_l.contains("crashpad_handler") {
        return Some("Monitor de Falhas".to_string());
    }
    if cmd_l.contains("--type=broker") {
        return Some("Intermediador (Broker)".to_string());
    }
    if cmd_l.contains("--type=ppapi") {
        return Some("Plugin".to_string());
    }
    if cmd_l.contains("--utility-sub-type=") {
        return Some("Serviço Auxiliar".to_string());
    }
    None
}

fn detect_gecko_role(raw_name: &str, cmd_l: &str) -> Option<String> {
    let n = raw_name.to_lowercase();
    if n.starts_with("isolated web") {
        return Some("Conteúdo Web Isolado".to_string());
    }
    if n.starts_with("web content") {
        return Some("Conteúdo Web".to_string());
    }
    if n.starts_with("privileged cont") {
        return Some("Conteúdo Privilegiado".to_string());
    }
    if n.starts_with("webextensions") {
        return Some("Extensões".to_string());
    }
    if n.starts_with("rdd process") || cmd_l.ends_with(" rdd") {
        return Some("Decodificador de Mídia (RDD)".to_string());
    }
    if n.starts_with("socket process") || cmd_l.ends_with(" socket") {
        return Some("Processo de Rede (Socket)".to_string());
    }
    if n.starts_with("utility process") || cmd_l.ends_with(" utility") {
        return Some("Utilitário de Mídia".to_string());
    }
    if n.starts_with("gpu process") || cmd_l.ends_with(" gpu") {
        return Some("Aceleração GPU".to_string());
    }
    if n.starts_with("fork server") {
        return Some("Fork Server".to_string());
    }
    if cmd_l.contains("-contentproc") {
        if cmd_l.ends_with(" tab") {
            return Some("Conteúdo / Aba".to_string());
        }
        return Some("Subprocesso de Conteúdo".to_string());
    }
    None
}

fn classify_kernel_thread(raw_name: &str) -> ProcessClassification {
    let low = raw_name.to_lowercase();
    let (display_name, role, description) = if low.starts_with("kworker") {
        (
            "Kernel Worker".to_string(),
            Some(raw_name.to_string()),
            "Thread de tarefas assíncronas do Kernel Linux".to_string(),
        )
    } else if low.starts_with("ksoftirqd") {
        (
            "Kernel SoftIRQ".to_string(),
            Some(raw_name.to_string()),
            "Processamento de interrupções de software do Kernel".to_string(),
        )
    } else if low.starts_with("migration") {
        (
            "Kernel Migration".to_string(),
            Some(raw_name.to_string()),
            "Balanceamento de tarefas entre núcleos da CPU".to_string(),
        )
    } else if low.starts_with("rcu_") || low.starts_with("rcuog") || low.starts_with("rcuos") {
        (
            "Kernel RCU".to_string(),
            Some(raw_name.to_string()),
            "Sincronização de memória Read-Copy-Update do Kernel".to_string(),
        )
    } else if low.starts_with("kswapd") {
        (
            "Kernel Memory Swap".to_string(),
            Some(raw_name.to_string()),
            "Gerenciamento de páginas de RAM e Swap".to_string(),
        )
    } else if low.starts_with("kcompactd") {
        (
            "Kernel Memory Compaction".to_string(),
            Some(raw_name.to_string()),
            "Desfragmentação de memória física do Kernel".to_string(),
        )
    } else if low.starts_with("irq/") {
        (
            "Kernel IRQ Handler".to_string(),
            Some(raw_name.to_string()),
            "Controlador de interrupções de hardware".to_string(),
        )
    } else if low == "kthreadd" {
        (
            "Kernel Thread Daemon".to_string(),
            None,
            "Processo pai de todas as threads do Kernel Linux".to_string(),
        )
    } else if low.starts_with("jbd2/") || low.starts_with("ext4") {
        (
            "Kernel Ext4 Journal".to_string(),
            Some(raw_name.to_string()),
            "Transações de integridade do sistema de arquivos Ext4".to_string(),
        )
    } else if low.starts_with("btrfs") {
        (
            "Kernel Btrfs".to_string(),
            Some(raw_name.to_string()),
            "Operações internas do sistema de arquivos Btrfs".to_string(),
        )
    } else if low.starts_with("nvme") || low.starts_with("scsi_") || low.starts_with("dmcrypt") {
        (
            "Kernel Armazenamento".to_string(),
            Some(raw_name.to_string()),
            "Driver de disco e I/O do Kernel Linux".to_string(),
        )
    } else if low.starts_with("watchdog") {
        (
            "Kernel Watchdog".to_string(),
            Some(raw_name.to_string()),
            "Monitor de travamento de núcleos da CPU".to_string(),
        )
    } else if low.starts_with("cpuhp/") {
        (
            "Kernel CPU Hotplug".to_string(),
            Some(raw_name.to_string()),
            "Gerenciador de estados de núcleos da CPU".to_string(),
        )
    } else if low.starts_with("amdgpu")
        || low.starts_with("i915")
        || low.starts_with("nvidia")
        || low.starts_with("gfx_")
        || low.starts_with("sdma")
        || low.starts_with("vcn_")
    {
        (
            "Driver Gráfico (Kernel)".to_string(),
            Some(raw_name.to_string()),
            "Thread de driver de vídeo GPU no Kernel".to_string(),
        )
    } else {
        (
            format!("Kernel ({})", raw_name),
            Some(raw_name.to_string()),
            "Thread interna do Kernel Linux".to_string(),
        )
    };

    ProcessClassification {
        display_name,
        app_group: "Kernel Linux".to_string(),
        process_role: role,
        description,
        category: "system".to_string(),
        category_label: category_label_for("system").to_string(),
    }
}

fn classify_interpreter_process(
    interp_bin: &str,
    cmd_args: &[String],
    desktop: &DesktopCatalog,
) -> Option<ProcessClassification> {
    let interp_l = strip_exe_suffix(interp_bin);
    let runtime_label = match interp_l.as_str() {
        "node" | "nodejs" => "Node.js",
        "deno" => "Deno",
        "bun" => "Bun",
        "ruby" => "Ruby",
        "perl" => "Perl",
        "php" => "PHP",
        "java" | "javaw" => "Java",
        "dotnet" => ".NET",
        "bash" => "Bash",
        "sh" | "dash" | "ash" => "Shell",
        "zsh" => "Zsh",
        "fish" => "Fish",
        "electron" => "Electron",
        _ if interp_l.starts_with("python") => "Python",
        _ => "Script",
    };

    // Interactive shell with no script arguments
    if matches!(interp_l.as_str(), "bash" | "sh" | "zsh" | "fish" | "dash" | "ash") {
        let script_arg = cmd_args
            .iter()
            .skip(1)
            .find(|a| !a.starts_with('-') && (a.ends_with(".sh") || a.contains('/')));
        if script_arg.is_none() {
            return Some(ProcessClassification {
                display_name: format!("Shell {}", runtime_label),
                app_group: format!("Terminal ({})", runtime_label),
                process_role: Some("Sessão Interativa".to_string()),
                description: format!("Interpretador de comandos {}", runtime_label),
                category: "dev".to_string(),
                category_label: category_label_for("dev").to_string(),
            });
        }
    }

    // Look through args for -m <module>, -jar <file>, or script path
    let mut i = 1usize;
    let mut module_name: Option<String> = None;
    let mut script_path: Option<String> = None;

    while i < cmd_args.len() {
        let arg = cmd_args[i].as_str();
        if arg == "-m" && i + 1 < cmd_args.len() {
            module_name = Some(cmd_args[i + 1].clone());
            break;
        }
        if arg == "-jar" && i + 1 < cmd_args.len() {
            script_path = Some(cmd_args[i + 1].clone());
            break;
        }
        if matches!(arg, "-c" | "-e" | "--eval" | "-r" | "--require" | "-I" | "-cp" | "-classpath") {
            i += 2;
            continue;
        }
        if arg.starts_with('-') {
            i += 1;
            continue;
        }
        script_path = Some(arg.to_string());
        break;
    }

    if let Some(mod_name) = module_name {
        let pretty = humanize_identifier(&mod_name);
        return Some(ProcessClassification {
            display_name: format!("{} ({})", pretty, runtime_label),
            app_group: pretty.clone(),
            process_role: Some(format!("Módulo {} ({})", mod_name, runtime_label)),
            description: format!("Módulo {} em execução via {}", mod_name, runtime_label),
            category: "dev".to_string(),
            category_label: category_label_for("dev").to_string(),
        });
    }

    if let Some(sp) = script_path {
        let p = Path::new(&sp);
        let file_name = p
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&sp)
            .to_string();
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(&file_name)
            .to_lowercase();

        // 1) Check if script stem itself is a known process (e.g. blueman-applet, supervisord, kde-material-you-colors)
        if let Some(known) = lookup_known(&stem) {
            let role = if known.key == "supervisord" {
                // Try to extract config project from -c /opt/xxx/supervisord.conf
                cmd_args
                    .windows(2)
                    .find(|w| w[0] == "-c" || w[0] == "--configuration")
                    .and_then(|w| Path::new(&w[1]).parent())
                    .and_then(|dir| dir.file_name())
                    .and_then(|n| n.to_str())
                    .map(|proj| format!("Config: {}", proj))
            } else {
                None
            };
            return Some(ProcessClassification {
                display_name: known.display_name.to_string(),
                app_group: known.app_group.to_string(),
                process_role: role,
                description: known.description.to_string(),
                category: known.category.to_string(),
                category_label: category_label_for(known.category).to_string(),
            });
        }

        // 2) Check desktop catalog for non-generic script stems
        if !is_generic_script_stem(&stem) {
            if let Some(desk) = desktop.by_exec.get(&stem) {
                return Some(ProcessClassification {
                    display_name: desk.name.clone(),
                    app_group: desk.name.clone(),
                    process_role: Some(format!("{} ({})", file_name, runtime_label)),
                    description: desk.description.clone(),
                    category: desk.category.to_string(),
                    category_label: category_label_for(desk.category).to_string(),
                });
            }
        }

        // 3) Special well-known script paths
        let sp_l = sp.to_lowercase();
        if sp_l.contains("system-config-printer") {
            return Some(ProcessClassification {
                display_name: "Monitor de Impressoras".to_string(),
                app_group: "Impressão (CUPS)".to_string(),
                process_role: Some("Bandeja de Impressão".to_string()),
                description: "Notificações e status de filas de impressão".to_string(),
                category: "background".to_string(),
                category_label: category_label_for("background").to_string(),
            });
        }
        if sp_l.contains("tsserver") {
            return Some(ProcessClassification {
                display_name: "TypeScript Language Server".to_string(),
                app_group: "TypeScript / Node.js".to_string(),
                process_role: Some("Análise de Código (LSP)".to_string()),
                description: "Servidor de autocompletar e tipos TypeScript".to_string(),
                category: "dev".to_string(),
                category_label: category_label_for("dev").to_string(),
            });
        }
        if sp_l.contains("vite") {
            return Some(ProcessClassification {
                display_name: "Vite Dev Server".to_string(),
                app_group: "Vite / Node.js".to_string(),
                process_role: Some("Servidor de Desenvolvimento".to_string()),
                description: "Bundler e servidor de hot-reload Vite".to_string(),
                category: "dev".to_string(),
                category_label: category_label_for("dev").to_string(),
            });
        }
        if sp_l.contains("eslint") {
            return Some(ProcessClassification {
                display_name: "ESLint Server".to_string(),
                app_group: "ESLint / Node.js".to_string(),
                process_role: Some("Linter de Código".to_string()),
                description: "Verificação de qualidade JavaScript/TypeScript".to_string(),
                category: "dev".to_string(),
                category_label: category_label_for("dev").to_string(),
            });
        }
        if sp_l.contains("next") && sp_l.contains("node_modules") {
            return Some(ProcessClassification {
                display_name: "Next.js Server".to_string(),
                app_group: "Next.js / Node.js".to_string(),
                process_role: Some("Servidor Web".to_string()),
                description: "Aplicação web Next.js em execução".to_string(),
                category: "dev".to_string(),
                category_label: category_label_for("dev").to_string(),
            });
        }

        // 4) Smart folder-based naming when script name is generic (e.g. /opt/vpanel-agent/agent.js -> "Vpanel Agent")
        let parent_dir = p
            .parent()
            .and_then(|d| d.file_name())
            .and_then(|s| s.to_str())
            .filter(|d| !matches!(*d, "bin" | "sbin" | "lib" | "dist" | "build" | "src" | "usr" | "opt" | "share" | "scripts"));

        if is_generic_script_stem(&stem) {
            if let Some(folder) = parent_dir {
                let app_pretty = humanize_identifier(folder);
                let role = match stem.as_str() {
                    "tray" => format!("Bandeja ({})", file_name),
                    "agent" => format!("Agente ({})", file_name),
                    "server" => format!("Servidor ({})", file_name),
                    "worker" => format!("Worker ({})", file_name),
                    "daemon" => format!("Daemon ({})", file_name),
                    "applet" => format!("Applet ({})", file_name),
                    _ => format!("{} ({})", file_name, runtime_label),
                };
                let cat = if matches!(stem.as_str(), "agent" | "daemon" | "service" | "tray" | "applet") {
                    "background"
                } else {
                    "dev"
                };
                return Some(ProcessClassification {
                    display_name: app_pretty.clone(),
                    app_group: app_pretty,
                    process_role: Some(role),
                    description: format!("Aplicação {} ({})", runtime_label, sp),
                    category: cat.to_string(),
                    category_label: category_label_for(cat).to_string(),
                });
            }
        }

        let pretty_script = humanize_identifier(&stem);
        let group = parent_dir
            .filter(|f| f.len() >= 3 && *f != "home" && *f != "tmp")
            .map(humanize_identifier)
            .unwrap_or_else(|| pretty_script.clone());

        return Some(ProcessClassification {
            display_name: format!("{} ({})", pretty_script, runtime_label),
            app_group: group,
            process_role: Some(file_name),
            description: format!("Script {} em execução: {}", runtime_label, sp),
            category: "dev".to_string(),
            category_label: category_label_for("dev").to_string(),
        });
    }

    // Bare interpreter with no script arg
    Some(ProcessClassification {
        display_name: format!("Runtime {}", runtime_label),
        app_group: runtime_label.to_string(),
        process_role: None,
        description: format!("Interpretador / Runtime {}", runtime_label),
        category: "dev".to_string(),
        category_label: category_label_for("dev").to_string(),
    })
}

fn classify_prefix_patterns(
    bin_l: &str,
    raw_name: &str,
    cmd: &str,
    cmd_args: &[String],
) -> Option<ProcessClassification> {
    // PM2 Node.js Process Manager (comm starts with "PM2 v...")
    if raw_name.starts_with("PM2 ") || cmd.starts_with("PM2 ") {
        return Some(ProcessClassification {
            display_name: "PM2 (Gerenciador Node.js)".to_string(),
            app_group: "PM2".to_string(),
            process_role: Some("God Daemon".to_string()),
            description: "Orquestrador de processos Node.js em produção".to_string(),
            category: "dev".to_string(),
            category_label: category_label_for("dev").to_string(),
        });
    }

    // Waywallen family
    if bin_l.starts_with("waywallen") {
        let role = if bin_l.contains("image-renderer") || bin_l.contains("image") {
            Some("Renderizador de Imagem".to_string())
        } else if bin_l.contains("layer-shell") || bin_l.contains("layer") {
            Some("Camada Wayland (Layer Shell)".to_string())
        } else if bin_l.contains("video") {
            Some("Renderizador de Vídeo".to_string())
        } else {
            Some("Controlador Principal".to_string())
        };
        return Some(ProcessClassification {
            display_name: "Waywallen (Papel de Parede)".to_string(),
            app_group: "Waywallen".to_string(),
            process_role: role,
            description: "Motor de papel de parede dinâmico para Wayland".to_string(),
            category: "system".to_string(),
            category_label: category_label_for("system").to_string(),
        });
    }

    // XDG Desktop Portals
    if bin_l.starts_with("xdg-desktop-portal") {
        let backend = if bin_l.contains("gnome") {
            "Backend GNOME"
        } else if bin_l.contains("kde") {
            "Backend KDE"
        } else if bin_l.contains("gtk") {
            "Backend GTK"
        } else if bin_l.contains("hyprland") {
            "Backend Hyprland"
        } else if bin_l.contains("wlr") {
            "Backend wlroots"
        } else {
            "Serviço Principal"
        };
        return Some(ProcessClassification {
            display_name: format!("Portal de Desktop XDG ({})", backend.replace("Backend ", "")),
            app_group: "Portais XDG".to_string(),
            process_role: Some(backend.to_string()),
            description: "Integra seletores de arquivo, captura de tela e temas com apps".to_string(),
            category: "background".to_string(),
            category_label: category_label_for("background").to_string(),
        });
    }

    // GVFS virtual filesystems
    if bin_l.starts_with("gvfs") {
        let suffix = bin_l.trim_start_matches("gvfsd-").trim_start_matches("gvfs-");
        let role = if suffix.is_empty() || suffix == "gvfsd" {
            Some("Serviço Principal".to_string())
        } else {
            Some(humanize_identifier(suffix))
        };
        return Some(ProcessClassification {
            display_name: "GVFS (Arquivos Virtuais)".to_string(),
            app_group: "GVFS".to_string(),
            process_role: role,
            description: "Montagem virtual de lixeira, rede SMB/SFTP e metadados".to_string(),
            category: "background".to_string(),
            category_label: category_label_for("background").to_string(),
        });
    }

    // GNOME Settings Daemon (gsd-*)
    if bin_l.starts_with("gsd-") {
        let module = humanize_identifier(bin_l.trim_start_matches("gsd-"));
        return Some(ProcessClassification {
            display_name: format!("GNOME Settings ({})", module),
            app_group: "GNOME Serviços".to_string(),
            process_role: Some(module),
            description: "Serviço de configurações do ambiente GNOME".to_string(),
            category: "background".to_string(),
            category_label: category_label_for("background").to_string(),
        });
    }

    // Containerd shims
    if bin_l.starts_with("containerd-shim") {
        return Some(ProcessClassification {
            display_name: "Containerd Shim".to_string(),
            app_group: "Containerd / Docker".to_string(),
            process_role: Some("Supervisor de Container".to_string()),
            description: "Monitora o ciclo de vida de um container em execução".to_string(),
            category: "infra".to_string(),
            category_label: category_label_for("infra").to_string(),
        });
    }

    // systemd-* catch-all
    if bin_l.starts_with("systemd-") {
        let part = humanize_identifier(bin_l.trim_start_matches("systemd-"));
        return Some(ProcessClassification {
            display_name: format!("Systemd ({})", part),
            app_group: "Systemd".to_string(),
            process_role: Some(part),
            description: "Serviço interno de infraestrutura do Systemd".to_string(),
            category: "system".to_string(),
            category_label: category_label_for("system").to_string(),
        });
    }

    // KIO Worker with plugin inspection
    if bin_l == "kioworker" || bin_l.starts_with("kio_") {
        let plugin = cmd_args
            .iter()
            .find(|a| a.ends_with(".so"))
            .and_then(|a| Path::new(a).file_stem())
            .and_then(|s| s.to_str())
            .map(|p| format!("Plugin: {}", p));
        return Some(ProcessClassification {
            display_name: "KDE KIO Worker".to_string(),
            app_group: "KDE Serviços".to_string(),
            process_role: plugin,
            description: "Worker modular do KDE para arquivos, tags e miniaturas".to_string(),
            category: "background".to_string(),
            category_label: category_label_for("background").to_string(),
        });
    }

    // Kitty kitten helper
    if bin_l == "kitten" {
        let sub = cmd_args.get(1).map(|s| s.trim_matches('_').replace('_', " "));
        return Some(ProcessClassification {
            display_name: "Kitty Terminal".to_string(),
            app_group: "Kitty Terminal".to_string(),
            process_role: sub.map(|s| format!("Auxiliar ({})", s)),
            description: "Processo auxiliar de configuração/sessão do Kitty Terminal".to_string(),
            category: "dev".to_string(),
            category_label: category_label_for("dev").to_string(),
        });
    }

    // Chrome / Electron crashpad handler
    if bin_l.contains("crashpad") {
        let cmd_l = cmd.to_lowercase();
        let (app, cat) = if cmd_l.contains("google/chrome") || cmd_l.contains("google-chrome") {
            ("Google Chrome", "browsers")
        } else if cmd_l.contains("brave") {
            ("Brave Browser", "browsers")
        } else if cmd_l.contains("edge") {
            ("Microsoft Edge", "browsers")
        } else if cmd_l.contains("chromium") {
            ("Chromium", "browsers")
        } else if cmd_l.contains("discord") {
            ("Discord", "apps")
        } else if cmd_l.contains("code") {
            ("Visual Studio Code", "dev")
        } else {
            ("Monitor de Falhas (Crashpad)", "background")
        };
        return Some(ProcessClassification {
            display_name: app.to_string(),
            app_group: app.to_string(),
            process_role: Some("Monitor de Falhas (Crashpad)".to_string()),
            description: "Captura relatórios de encerramento inesperado do aplicativo".to_string(),
            category: cat.to_string(),
            category_label: category_label_for(cat).to_string(),
        });
    }

    None
}

pub fn classify_process(
    pid: u32,
    ppid: u32,
    uid: u32,
    raw_name: &str,
    exe_path: Option<&Path>,
    cmd_args: &[String],
    cmd: &str,
    parent_bin: Option<&str>,
    ai_match: Option<&(String, String)>,
) -> ProcessClassification {
    // 1) Linux Kernel Threads (PID 2, child of kthreadd, or bracketed kernel cmd)
    #[cfg(unix)]
    {
        if pid == 2 || ppid == 2 || (cmd_args.is_empty() && uid == 0 && pid != 1) {
            return classify_kernel_thread(raw_name);
        }
    }

    let desktop = load_desktop_catalog();
    let cmd_l = cmd.to_lowercase();

    // Recover full non-truncated binary name from exe_path or argv[0]
    let exe_base = exe_path
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .map(|s| s.to_string());
    let argv0_base = cmd_args.first().and_then(|a| extract_basename(a));

    let effective_bin = exe_base
        .clone()
        .or_else(|| argv0_base.clone())
        .unwrap_or_else(|| raw_name.to_string());
    let effective_bin_l = strip_exe_suffix(&effective_bin);
    let raw_name_l = strip_exe_suffix(raw_name);

    // 2) AI Workloads get top priority in the "ai" category with characteristic names
    if let Some((engine, ai_cat)) = ai_match {
        let mut role = None;
        if cmd_l.contains("serve") {
            role = Some("Servidor de Inferência".to_string());
        } else if cmd_l.contains("daemon") {
            role = Some("Daemon em Segundo Plano".to_string());
        } else if let Some(cr) = detect_chromium_role(&cmd_l, false) {
            role = Some(cr);
        } else if effective_bin_l == "agy" {
            role = Some("CLI / Agente Interativo".to_string());
        }

        return ProcessClassification {
            display_name: engine.clone(),
            app_group: engine.clone(),
            process_role: role,
            description: format!("{} ({})", ai_cat, effective_bin),
            category: "ai".to_string(),
            category_label: category_label_for("ai").to_string(),
        };
    }

    // 3) WebKitGTK subprocesses (e.g. Tauri apps like EasyTask, GNOME Web)
    if effective_bin_l.starts_with("webkit") {
        let role = if effective_bin_l.contains("web") {
            "Renderizador WebKit"
        } else if effective_bin_l.contains("network") {
            "Serviço de Rede WebKit"
        } else if effective_bin_l.contains("gpu") {
            "Aceleração GPU WebKit"
        } else {
            "Subprocesso WebKit"
        };
        if let Some(pbin) = parent_bin {
            let pbin_l = strip_exe_suffix(pbin);
            if let Some(known) = lookup_known(&pbin_l) {
                return ProcessClassification {
                    display_name: known.display_name.to_string(),
                    app_group: known.app_group.to_string(),
                    process_role: Some(role.to_string()),
                    description: known.description.to_string(),
                    category: known.category.to_string(),
                    category_label: category_label_for(known.category).to_string(),
                };
            }
            if let Some(desk) = desktop.by_exec.get(&pbin_l) {
                return ProcessClassification {
                    display_name: desk.name.clone(),
                    app_group: desk.name.clone(),
                    process_role: Some(role.to_string()),
                    description: desk.description.clone(),
                    category: desk.category.to_string(),
                    category_label: category_label_for(desk.category).to_string(),
                };
            }
        }
        return ProcessClassification {
            display_name: "Motor WebKitGTK".to_string(),
            app_group: "WebKitGTK".to_string(),
            process_role: Some(role.to_string()),
            description: "Motor de renderização web usado por aplicativos desktop".to_string(),
            category: "apps".to_string(),
            category_label: category_label_for("apps").to_string(),
        };
    }

    // 4) Special prefix/family patterns (PM2, waywallen, xdg-desktop-portal, gvfs, gsd, kioworker, crashpad, etc.)
    if let Some(prefixed) = classify_prefix_patterns(&effective_bin_l, raw_name, cmd, cmd_args) {
        return prefixed;
    }

    // 5) Script / Interpreter resolution (node, python, java, bash, etc.)
    if is_generic_interpreter(&effective_bin_l) {
        if let Some(interp_cls) = classify_interpreter_process(&effective_bin, cmd_args, desktop) {
            return interp_cls;
        }
    }

    // 6) Curated Known Process lookup (check full binary first, then argv0, then raw_name)
    if let Some(known) = lookup_known(&effective_bin_l)
        .or_else(|| argv0_base.as_deref().and_then(lookup_known))
        .or_else(|| lookup_known(&raw_name_l))
    {
        let is_browser = known.category == "browsers";
        let mut role = detect_chromium_role(&cmd_l, is_browser)
            .or_else(|| detect_gecko_role(raw_name, &cmd_l));

        // Extra helpful roles for specific known processes
        if role.is_none() {
            if known.key == "systemd" {
                role = if pid == 1 {
                    Some("Init do Sistema (PID 1)".to_string())
                } else if cmd_l.contains("--user") {
                    Some("Gerenciador da Sessão do Usuário".to_string())
                } else {
                    None
                };
            } else if known.key == "anydesk" && cmd_l.contains("--service") {
                role = Some("Serviço em Segundo Plano".to_string());
            } else if known.key == "remmina" && cmd_l.contains(" -i") {
                role = Some("Ícone na Bandeja".to_string());
            } else if known.key == "postgres" && raw_name_l != "postgres" {
                role = Some(raw_name.to_string());
            } else if known.key == "chrome"
                || known.key == "google-chrome"
                || known.key == "chromium"
                || known.key == "brave"
                || known.key == "msedge"
                || known.key == "firefox"
                || known.key == "firefox-bin"
                || known.key == "thunderbird"
                || known.key == "thunderbird-bin"
            {
                role = Some("Processo Principal".to_string());
            }
        }

        return ProcessClassification {
            display_name: known.display_name.to_string(),
            app_group: known.app_group.to_string(),
            process_role: role,
            description: known.description.to_string(),
            category: known.category.to_string(),
            category_label: category_label_for(known.category).to_string(),
        };
    }

    // 7) Installed .desktop Application Catalog lookup (Linux)
    if let Some(desk) = desktop
        .by_exec
        .get(&effective_bin_l)
        .or_else(|| {
            argv0_base
                .as_deref()
                .map(strip_exe_suffix)
                .and_then(|k| desktop.by_exec.get(&k))
        })
        .or_else(|| desktop.by_exec.get(&raw_name_l))
    {
        let role = detect_chromium_role(&cmd_l, desk.category == "browsers")
            .or_else(|| detect_gecko_role(raw_name, &cmd_l));
        return ProcessClassification {
            display_name: desk.name.clone(),
            app_group: desk.name.clone(),
            process_role: role,
            description: desk.description.clone(),
            category: desk.category.to_string(),
            category_label: category_label_for(desk.category).to_string(),
        };
    }

    // 8) Smart Fallback (always non-truncated, humanized name + sensible category!)
    let best_raw = if effective_bin.len() > raw_name.len() && !effective_bin.contains(' ') {
        effective_bin.as_str()
    } else {
        raw_name
    };
    let pretty = humanize_identifier(best_raw);

    let (category, description) = infer_fallback_category(&effective_bin_l, &cmd_l, uid);
    let role = detect_chromium_role(&cmd_l, false).or_else(|| detect_gecko_role(raw_name, &cmd_l));

    ProcessClassification {
        display_name: pretty.clone(),
        app_group: pretty,
        process_role: role,
        description,
        category: category.to_string(),
        category_label: category_label_for(category).to_string(),
    }
}

fn infer_fallback_category(bin_l: &str, cmd_l: &str, uid: u32) -> (&'static str, String) {
    if cmd_l.contains("docker") || cmd_l.contains("container") || bin_l.contains("sql") || bin_l.contains("db") {
        return ("infra", "Serviço de dados, rede ou containers".to_string());
    }
    if bin_l.contains("audio") || bin_l.contains("sound") || bin_l.contains("pulse") || bin_l.contains("game") {
        return ("media", "Processo de áudio, vídeo ou jogos".to_string());
    }
    if bin_l.contains("daemon")
        || bin_l.ends_with("d")
        || bin_l.contains("agent")
        || bin_l.contains("helper")
        || bin_l.contains("notifier")
        || bin_l.contains("applet")
        || bin_l.contains("tray")
        || bin_l.contains("service")
        || bin_l.contains("portal")
        || cmd_l.contains("--daemon")
        || cmd_l.contains("--service")
    {
        return ("background", "Serviço ou agente em segundo plano".to_string());
    }

    #[cfg(unix)]
    {
        if uid == 0 || uid < 1000 {
            if cmd_l.starts_with("/usr/lib/systemd") || cmd_l.starts_with("/sbin") || cmd_l.starts_with("/usr/sbin") {
                return ("system", "Processo administrativo do sistema".to_string());
            }
            return ("background", "Serviço de sistema em segundo plano".to_string());
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = uid;
        if cmd_l.contains("\\windows\\system32\\") {
            return ("system", "Componente nativo do Windows".to_string());
        }
    }

    ("apps", "Aplicativo em execução do usuário".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_characteristic_names_and_categories() {
        // 1) Thunderbird cryptic "Isolated Web Co" subprocess
        let args = vec![
            "/usr/lib/thunderbird/thunderbird".to_string(),
            "-contentproc".to_string(),
            "tab".to_string(),
        ];
        let c = classify_process(
            7526,
            7111,
            1000,
            "Isolated Web Co",
            Some(&PathBuf::from("/usr/lib/thunderbird/thunderbird")),
            &args,
            &args.join(" "),
            Some("thunderbird"),
            None,
        );
        assert_eq!(c.display_name, "Mozilla Thunderbird");
        assert_eq!(c.app_group, "Mozilla Thunderbird");
        assert_eq!(c.process_role.as_deref(), Some("Conteúdo Web Isolado"));
        assert_eq!(c.category, "apps");

        // 2) Chrome GPU subprocess
        let args = vec![
            "/opt/google/chrome/chrome".to_string(),
            "--type=gpu-process".to_string(),
        ];
        let c = classify_process(
            5940,
            5894,
            1000,
            "chrome",
            Some(&PathBuf::from("/opt/google/chrome/chrome")),
            &args,
            &args.join(" "),
            Some("chrome"),
            None,
        );
        assert_eq!(c.display_name, "Google Chrome");
        assert_eq!(c.process_role.as_deref(), Some("Aceleração GPU"));
        assert_eq!(c.category, "browsers");

        // 3) Node.js script with generic filename uses parent folder
        let args = vec![
            "/usr/bin/node".to_string(),
            "/opt/vpanel-agent/agent.js".to_string(),
        ];
        let c = classify_process(
            1742,
            999,
            0,
            "node",
            Some(&PathBuf::from("/usr/bin/node")),
            &args,
            &args.join(" "),
            Some("supervisord"),
            None,
        );
        assert_eq!(c.display_name, "Vpanel Agent");
        assert_eq!(c.app_group, "Vpanel Agent");
        assert_eq!(c.process_role.as_deref(), Some("Agente (agent.js)"));
        assert_eq!(c.category, "background");

        // 4) Truncated comm "xdg-desktop-por" recovered from exe path
        let args = vec!["/usr/lib/xdg-desktop-portal-gnome".to_string()];
        let c = classify_process(
            4702,
            658,
            1000,
            "xdg-desktop-por",
            Some(&PathBuf::from("/usr/lib/xdg-desktop-portal-gnome")),
            &args,
            &args.join(" "),
            Some("systemd"),
            None,
        );
        assert_eq!(c.display_name, "Portal de Desktop XDG (GNOME)");
        assert_eq!(c.app_group, "Portais XDG");
        assert_eq!(c.category, "background");

        // 5) AI process
        let ai = ("Ollama".to_string(), "LLM Local".to_string());
        let args = vec!["/usr/local/bin/ollama".to_string(), "serve".to_string()];
        let c = classify_process(
            706,
            658,
            1000,
            "ollama",
            Some(&PathBuf::from("/usr/local/bin/ollama")),
            &args,
            &args.join(" "),
            Some("systemd"),
            Some(&ai),
        );
        assert_eq!(c.display_name, "Ollama");
        assert_eq!(c.category, "ai");
        assert_eq!(c.process_role.as_deref(), Some("Servidor de Inferência"));

        // 6) Windows process naming
        let args = vec!["C:\\Windows\\System32\\dwm.exe".to_string()];
        let c = classify_process(
            1200,
            400,
            0,
            "dwm.exe",
            None,
            &args,
            &args.join(" "),
            None,
            None,
        );
        assert_eq!(c.display_name, "Gerenciador de Janelas (DWM)");
        assert_eq!(c.category, "system");
    }
}
