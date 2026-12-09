use crate::cmd_util::{clean_host_cmd, hidden_cmd};
use crate::models::{
    AiCliAgentInfo, AiFixResult, DetectedToolInfo, DiagnosticsSnapshot, SystemIssueInfo,
};
use std::path::{Path, PathBuf};
use sysinfo::{Disks, System};

fn candidate_bin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    #[cfg(unix)]
    {
        if let Ok(home) = std::env::var("HOME") {
            let h = PathBuf::from(&home);
            dirs.push(h.join(".local/bin"));
            dirs.push(h.join(".npm-global/bin"));
            dirs.push(h.join(".cargo/bin"));
            dirs.push(h.join(".bun/bin"));
            dirs.push(h.join("bin"));
            // Also scan nvm default/latest node bin if installed
            let nvm_dir = h.join(".nvm/versions/node");
            if let Ok(entries) = std::fs::read_dir(nvm_dir) {
                let mut versions: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path().join("bin"))
                    .filter(|p| p.is_dir())
                    .collect();
                versions.sort();
                versions.reverse();
                dirs.extend(versions);
            }
        }
    }
    if let Ok(path_env) = std::env::var("PATH") {
        let sep = if cfg!(target_os = "windows") { ';' } else { ':' };
        for p in path_env.split(sep) {
            let trimmed = p.trim();
            if !trimmed.is_empty() && !trimmed.contains("/tmp/.mount_") {
                let pb = PathBuf::from(trimmed);
                if !dirs.contains(&pb) {
                    dirs.push(pb);
                }
            }
        }
    }
    #[cfg(unix)]
    {
        for sys_dir in ["/usr/local/bin", "/usr/bin", "/bin", "/opt/homebrew/bin"] {
            let pb = PathBuf::from(sys_dir);
            if !dirs.contains(&pb) {
                dirs.push(pb);
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(home) = std::env::var("USERPROFILE") {
            let h = PathBuf::from(home);
            dirs.push(h.join(".local\\bin"));
            dirs.push(h.join("AppData\\Roaming\\npm"));
            dirs.push(h.join(".cargo\\bin"));
        }
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            let la = PathBuf::from(local_app);
            dirs.push(la.join("Programs\\Ollama"));
            dirs.push(la.join("Microsoft\\WindowsApps"));
        }
    }
    dirs
}

fn find_binary_path(bin: &str) -> Option<PathBuf> {
    let p = Path::new(bin);
    if p.is_absolute() && p.is_file() {
        return Some(p.to_path_buf());
    }
    let names: Vec<String> = if cfg!(target_os = "windows") {
        vec![
            bin.to_string(),
            format!("{}.exe", bin),
            format!("{}.cmd", bin),
            format!("{}.bat", bin),
        ]
    } else {
        vec![bin.to_string()]
    };
    for dir in candidate_bin_dirs() {
        for n in &names {
            let cand = dir.join(n);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn probe_agent_version(path: &Path) -> String {
    let out = clean_host_cmd(&path.to_string_lossy())
        .arg("--version")
        .output();
    if let Ok(o) = out {
        let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !s.is_empty() {
            return s.lines().next().unwrap_or(&s).to_string();
        }
        let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
        if !e.is_empty() {
            return e.lines().next().unwrap_or(&e).to_string();
        }
    }
    "Instalado".to_string()
}

pub fn detect_ai_agents() -> Vec<AiCliAgentInfo> {
    let specs = [
        ("agy", "Antigravity CLI (agy)", "agy"),
        ("claude", "Claude Code (claude)", "claude"),
        ("ollama", "Ollama Local (ollama)", "ollama"),
        ("gemini", "Gemini CLI (gemini)", "gemini"),
        ("codex", "OpenAI Codex CLI (codex)", "codex"),
        ("opencode", "OpenCode (opencode)", "opencode"),
        ("aider", "Aider (aider)", "aider"),
    ];

    let mut agents: Vec<AiCliAgentInfo> = specs
        .iter()
        .map(|(id, name, bin)| {
            let found = find_binary_path(bin);
            let available = found.is_some();
            let version = found
                .as_deref()
                .map(probe_agent_version)
                .unwrap_or_else(|| "Não encontrado".to_string());
            AiCliAgentInfo {
                id: id.to_string(),
                name: name.to_string(),
                binary: bin.to_string(),
                path: found.map(|p| p.to_string_lossy().to_string()),
                available,
                version,
            }
        })
        .collect();

    // Show installed agents first while preserving priority order among available ones
    agents.sort_by_key(|a| !a.available);
    agents
}

pub fn detect_shells() -> Vec<DetectedToolInfo> {
    #[cfg(unix)]
    {
        let env_shell = std::env::var("SHELL").unwrap_or_default();
        let env_shell_name = Path::new(&env_shell)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let specs = [
            ("bash", "GNU Bash", "bash"),
            ("zsh", "Zsh", "zsh"),
            ("fish", "Fish Shell", "fish"),
            ("sh", "POSIX sh", "sh"),
        ];

        let mut list: Vec<DetectedToolInfo> = specs
            .iter()
            .filter_map(|(id, name, bin)| {
                let path = find_binary_path(bin)?;
                let is_default = env_shell_name == *bin;
                Some(DetectedToolInfo {
                    id: id.to_string(),
                    name: name.to_string(),
                    binary: bin.to_string(),
                    path: path.to_string_lossy().to_string(),
                    is_default,
                })
            })
            .collect();

        if !list.iter().any(|s| s.is_default) {
            if let Some(first) = list.first_mut() {
                first.is_default = true;
            }
        }
        list
    }

    #[cfg(target_os = "windows")]
    {
        let specs = [
            ("pwsh", "PowerShell 7", "pwsh"),
            ("powershell", "Windows PowerShell", "powershell"),
            ("cmd", "Prompt de Comando (cmd)", "cmd"),
        ];
        let mut list: Vec<DetectedToolInfo> = specs
            .iter()
            .filter_map(|(id, name, bin)| {
                let path = find_binary_path(bin)?;
                Some(DetectedToolInfo {
                    id: id.to_string(),
                    name: name.to_string(),
                    binary: bin.to_string(),
                    path: path.to_string_lossy().to_string(),
                    is_default: false,
                })
            })
            .collect();
        if let Some(first) = list.first_mut() {
            first.is_default = true;
        }
        list
    }
}

pub fn detect_terminals() -> Vec<DetectedToolInfo> {
    #[cfg(unix)]
    {
        let env_term = std::env::var("TERMINAL").unwrap_or_default();
        let env_term_name = Path::new(&env_term)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let specs = [
            ("kitty", "Kitty", "kitty"),
            ("ghostty", "Ghostty", "ghostty"),
            ("alacritty", "Alacritty", "alacritty"),
            ("wezterm", "WezTerm", "wezterm"),
            ("foot", "Foot", "foot"),
            ("konsole", "Konsole", "konsole"),
            ("gnome-terminal", "GNOME Terminal", "gnome-terminal"),
            ("xfce4-terminal", "XFCE Terminal", "xfce4-terminal"),
            ("tilix", "Tilix", "tilix"),
            ("terminator", "Terminator", "terminator"),
            ("xterm", "XTerm", "xterm"),
        ];

        let mut list: Vec<DetectedToolInfo> = specs
            .iter()
            .filter_map(|(id, name, bin)| {
                let path = find_binary_path(bin)?;
                let is_default = env_term_name == *bin;
                Some(DetectedToolInfo {
                    id: id.to_string(),
                    name: name.to_string(),
                    binary: bin.to_string(),
                    path: path.to_string_lossy().to_string(),
                    is_default,
                })
            })
            .collect();

        if !list.iter().any(|t| t.is_default) {
            if let Some(first) = list.first_mut() {
                first.is_default = true;
            }
        }
        list
    }

    #[cfg(target_os = "windows")]
    {
        let specs = [
            ("wt", "Windows Terminal", "wt"),
            ("powershell", "PowerShell", "powershell"),
            ("cmd", "Prompt de Comando", "cmd"),
        ];
        let mut list: Vec<DetectedToolInfo> = specs
            .iter()
            .filter_map(|(id, name, bin)| {
                let path = find_binary_path(bin)?;
                Some(DetectedToolInfo {
                    id: id.to_string(),
                    name: name.to_string(),
                    binary: bin.to_string(),
                    path: path.to_string_lossy().to_string(),
                    is_default: false,
                })
            })
            .collect();
        if let Some(first) = list.first_mut() {
            first.is_default = true;
        }
        list
    }
}

pub fn collect_system_diagnostics(sys: &mut System) -> DiagnosticsSnapshot {
    let mut issues = Vec::new();
    let procs = crate::processes::collect_processes(sys);

    // 1) Hung / zombie processes
    for p in procs.iter().filter(|p| p.is_hung).take(10) {
        issues.push(SystemIssueInfo {
            id: format!("hung-{}", p.pid),
            severity: if p.state_code == "D" { "crit" } else { "warn" }.to_string(),
            source: "Processo Travado".to_string(),
            title: format!("{} (PID {}) — {}", p.display_name, p.pid, p.status),
            details: format!(
                "{}\nComando: {}\nUsuário: {} | CPU: {:.1}% | RAM: {:.1} MB",
                p.hang_reason
                    .clone()
                    .unwrap_or_else(|| "Processo em estado anormal".to_string()),
                p.cmd,
                p.user,
                p.cpu_percent,
                p.memory_bytes as f64 / 1_048_576.0
            ),
            timestamp: "Agora".to_string(),
        });
    }

    // 2) Failed services (system & user)
    #[cfg(unix)]
    {
        for scope in ["system", "user"] {
            let mut cmd = hidden_cmd("systemctl");
            if scope == "user" {
                cmd.arg("--user");
            }
            cmd.args([
                "list-units",
                "--state=failed",
                "--no-pager",
                "--no-legend",
                "--plain",
            ]);
            if let Ok(out) = cmd.output() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() < 4 {
                        continue;
                    }
                    let unit = cols[0];
                    let desc = if cols.len() > 4 {
                        cols[4..].join(" ")
                    } else {
                        unit.to_string()
                    };
                    let logs = crate::services::get_service_logs(unit, scope);
                    let tail: String = logs
                        .lines()
                        .rev()
                        .take(15)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("\n");
                    issues.push(SystemIssueInfo {
                        id: format!("svc-{}-{}", scope, unit),
                        severity: "crit".to_string(),
                        source: format!(
                            "Serviço Falho ({})",
                            if scope == "user" { "Usuário" } else { "Sistema" }
                        ),
                        title: format!("Serviço {} falhou ({})", unit, desc),
                        details: format!("Unidade: {} ({})\nÚltimos logs:\n{}", unit, scope, tail),
                        timestamp: "Boot atual".to_string(),
                    });
                }
            }
        }
    }

    // 3) Disks almost full (>= 88%)
    let disks = Disks::new_with_refreshed_list();
    for d in disks.list() {
        let total = d.total_space();
        if total < 2 * 1_073_741_824 {
            continue;
        }
        let used = total.saturating_sub(d.available_space());
        let pct = (used as f64 / total as f64) * 100.0;
        if pct >= 88.0 {
            let mount = d.mount_point().to_string_lossy().to_string();
            issues.push(SystemIssueInfo {
                id: format!("disk-{}", mount),
                severity: if pct >= 95.0 { "crit" } else { "warn" }.to_string(),
                source: "Espaço em Disco".to_string(),
                title: format!("Partição {} está {:.1}% cheia", mount, pct),
                details: format!(
                    "Livre: {:.2} GB de {:.1} GB totais ({}). Recomenda-se limpar caches, logs antigos ou arquivos grandes.",
                    d.available_space() as f64 / 1_073_741_824.0,
                    total as f64 / 1_073_741_824.0,
                    mount
                ),
                timestamp: "Agora".to_string(),
            });
        }
    }

    // 4) High temperature sensors (>= 78°C)
    let aida = crate::aida64::collect_aida64();
    for s in aida
        .sensors
        .iter()
        .filter(|s| s.category == "temperature" && s.value >= 78.0)
    {
        issues.push(SystemIssueInfo {
            id: format!("temp-{}-{}", s.chip, s.label),
            severity: if s.value >= 86.0 { "crit" } else { "warn" }.to_string(),
            source: "Temperatura Alta".to_string(),
            title: format!("{} ({}) em {:.1}°C", s.label, s.friendly_chip, s.value),
            details: format!(
                "Sensor {} ({}) registrou {:.1}°C{}. Verifique refrigeração, processos com uso alto de CPU/GPU ou pasta térmica.",
                s.label,
                s.chip,
                s.value,
                s.critical
                    .map(|c| format!(" (crítico: {}°C)", c))
                    .unwrap_or_default()
            ),
            timestamp: "Agora".to_string(),
        });
    }

    // 5) Recent system error logs (past & current)
    #[cfg(unix)]
    let recent_errors_log = {
        let out = hidden_cmd("journalctl")
            .args(["-p", "0..3", "-n", "30", "--no-pager", "-o", "short-iso"])
            .output();
        match out {
            Ok(o) => {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if s.is_empty() {
                    "Nenhum erro crítico recente registrado no journalctl (-p 0..3).".to_string()
                } else {
                    let err_lines: Vec<&str> = s
                        .lines()
                        .filter(|l| !l.starts_with("--") && !l.trim().is_empty())
                        .collect();
                    if !err_lines.is_empty() {
                        let sample = err_lines
                            .iter()
                            .rev()
                            .take(6)
                            .rev()
                            .copied()
                            .collect::<Vec<_>>()
                            .join("\n");
                        issues.push(SystemIssueInfo {
                            id: "journal-errors".to_string(),
                            severity: "info".to_string(),
                            source: "Logs de Erro (journalctl)".to_string(),
                            title: format!(
                                "{} registro(s) recentes de erro do sistema/kernel",
                                err_lines.len()
                            ),
                            details: sample,
                            timestamp: "Recente".to_string(),
                        });
                    }
                    s
                }
            }
            Err(_) => "journalctl indisponível neste sistema.".to_string(),
        }
    };

    #[cfg(target_os = "windows")]
    let recent_errors_log = {
        let script = "Get-EventLog -LogName System -EntryType Error -Newest 20 -ErrorAction SilentlyContinue | Format-Table TimeGenerated, Source, Message -AutoSize | Out-String -Width 160";
        crate::cmd_util::run_powershell(script)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Nenhum erro recente encontrado no Log de Eventos do Windows.".to_string())
    };

    DiagnosticsSnapshot {
        issues,
        recent_errors_log,
        agents: detect_ai_agents(),
        terminals: detect_terminals(),
        shells: detect_shells(),
    }
}

fn build_fix_prompt(issue_title: &str, issue_details: &str, user_note: &str) -> String {
    let os = System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_string());
    let kernel = System::kernel_version().unwrap_or_default();
    let de = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "N/D".to_string());

    let mut prompt = format!(
        "Você foi chamado pelo EasyTask para diagnosticar e ajudar a corrigir um problema real nesta máquina.\n\
         Ambiente: {} | Kernel: {} | Desktop: {}\n\n\
         Problema reportado: {}\n",
        os, kernel, de, issue_title
    );

    if !issue_details.trim().is_empty() {
        prompt.push_str(&format!("\nLogs / Detalhes técnicos:\n{}\n", issue_details.trim()));
    }
    if !user_note.trim().is_empty() {
        prompt.push_str(&format!("\nContexto adicional do usuário:\n{}\n", user_note.trim()));
    }

    prompt.push_str(
        "\nPor favor, responda em Português do Brasil de forma clara e objetiva:\n\
         1) Causa raiz provável\n\
         2) Comandos ou passos seguros para corrigir\n\
         3) Como verificar se o problema foi resolvido.",
    );
    prompt
}

fn agent_display_name(agent_id: &str) -> String {
    match agent_id {
        "agy" => "Antigravity CLI (agy)".to_string(),
        "claude" => "Claude Code (claude)".to_string(),
        "ollama" => "Ollama Local (ollama)".to_string(),
        "gemini" => "Gemini CLI (gemini)".to_string(),
        "codex" => "OpenAI Codex CLI (codex)".to_string(),
        "opencode" => "OpenCode (opencode)".to_string(),
        "aider" => "Aider (aider)".to_string(),
        "bash" | "shell" => "Shell Interativo (Bash)".to_string(),
        other => format!("Agente ({})", other),
    }
}

fn first_ollama_model(ollama_bin: &str) -> Option<String> {
    let out = clean_host_cmd(ollama_bin).arg("list").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines().skip(1) {
        if let Some(model) = line.split_whitespace().next() {
            if !model.is_empty() {
                return Some(model.to_string());
            }
        }
    }
    None
}

#[cfg(unix)]
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}

#[cfg(unix)]
fn pick_terminal(preferred_id: Option<&str>) -> Option<DetectedToolInfo> {
    let all = detect_terminals();
    if let Some(pref) = preferred_id.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some(found) = all.iter().find(|t| t.id == pref || t.binary == pref) {
            return Some(found.clone());
        }
    }
    all.iter()
        .find(|t| t.is_default)
        .or_else(|| all.first())
        .cloned()
}

#[cfg(unix)]
fn pick_shell(preferred_id: Option<&str>) -> DetectedToolInfo {
    let all = detect_shells();
    if let Some(pref) = preferred_id.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        if let Some(found) = all.iter().find(|s| s.id == pref || s.binary == pref) {
            return found.clone();
        }
    }
    all.iter()
        .find(|s| s.is_default)
        .or_else(|| all.first())
        .cloned()
        .unwrap_or_else(|| DetectedToolInfo {
            id: "bash".to_string(),
            name: "GNU Bash".to_string(),
            binary: "bash".to_string(),
            path: "/bin/sh".to_string(),
            is_default: true,
        })
}

#[cfg(unix)]
fn launch_in_terminal(
    agent_bin: Option<&str>,
    agent_id: &str,
    agent_name: &str,
    issue_title: &str,
    prompt: &str,
    preferred_terminal: Option<&str>,
    preferred_shell: Option<&str>,
) -> Result<(String, String), String> {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Stdio;

    let Some(term) = pick_terminal(preferred_terminal) else {
        return Err(
            "Nenhum emulador de terminal suportado encontrado (kitty, ghostty, alacritty, wezterm, konsole, foot, gnome-terminal, xterm)."
                .to_string(),
        );
    };

    let user_shell = pick_shell(preferred_shell);
    let runner_bash = find_binary_path("bash")
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "/bin/sh".to_string());

    let pid = std::process::id();
    let tmp_prompt = std::env::temp_dir().join(format!("easytask_ai_prompt_{}.txt", pid));
    let tmp_script = std::env::temp_dir().join(format!("easytask_ai_session_{}.sh", pid));

    std::fs::write(&tmp_prompt, prompt)
        .map_err(|e| format!("Falha ao gravar arquivo temporário do prompt: {}", e))?;

    let quoted_prompt = shell_quote(&tmp_prompt.to_string_lossy());
    let quoted_shell = shell_quote(&user_shell.path);
    let quoted_title = shell_quote(issue_title);
    let quoted_agent_name = shell_quote(agent_name);

    let agent_exec_block = if let Some(bin) = agent_bin {
        let qbin = shell_quote(bin);
        match agent_id {
            "agy" => format!("{qbin} -i \"$PROMPT_CONTENT\""),
            "claude" => format!("{qbin} \"$PROMPT_CONTENT\""),
            "gemini" => format!("{qbin} -i \"$PROMPT_CONTENT\""),
            "codex" => format!("{qbin} \"$PROMPT_CONTENT\""),
            "opencode" => format!("{qbin} \"$PROMPT_CONTENT\""),
            "aider" => format!("{qbin} --message \"$PROMPT_CONTENT\""),
            "ollama" => {
                if let Some(model) = first_ollama_model(bin) {
                    let qm = shell_quote(&model);
                    format!("echo \"Modelo Ollama selecionado: {model}\"\n{qbin} run {qm} \"$PROMPT_CONTENT\"")
                } else {
                    format!("echo \"Nenhum modelo local encontrado no Ollama. Modelos disponíveis:\"\n{qbin} list\necho \"Dica: baixe um modelo com: ollama pull llama3.2\"")
                }
            }
            _ => format!("{qbin} \"$PROMPT_CONTENT\""),
        }
    } else {
        // Pure diagnostic shell mode (no AI agent invocation, just print context and open shell)
        "echo \"$PROMPT_CONTENT\"".to_string()
    };

    let script_body = format!(
        "#!/usr/bin/env bash\n\
         export PATH=\"$HOME/.local/bin:$HOME/.npm-global/bin:$HOME/.cargo/bin:/usr/local/bin:/usr/bin:/bin:$PATH\"\n\
         [ -f \"$HOME/.profile\" ] && . \"$HOME/.profile\" 2>/dev/null || true\n\
         clear\n\
         printf '\\033[1;36m==============================================================\\033[0m\\n'\n\
         printf '\\033[1;35m  EasyTask — Terminal de Diagnóstico & Correção com IA\\033[0m\\n'\n\
         printf '  Agente : %s\\n' {quoted_agent_name}\n\
         printf '  Shell  : %s\\n' {quoted_shell}\n\
         printf '  Assunto: %s\\n' {quoted_title}\n\
         printf '\\033[1;36m==============================================================\\033[0m\\n\\n'\n\
         PROMPT_CONTENT=\"$(cat {quoted_prompt})\"\n\
         {agent_exec_block}\n\
         EXIT_CODE=$?\n\
         printf '\\n\\033[1;33m--------------------------------------------------------------\\033[0m\\n'\n\
         printf '  Sessão concluída (código %s). Shell interativo pronto abaixo:\\n' \"$EXIT_CODE\"\n\
         printf '\\033[1;33m--------------------------------------------------------------\\033[0m\\n\\n'\n\
         exec {quoted_shell} -l\n"
    );

    std::fs::write(&tmp_script, &script_body)
        .map_err(|e| format!("Falha ao gravar script de sessão bash: {}", e))?;
    let _ = std::fs::set_permissions(&tmp_script, std::fs::Permissions::from_mode(0o755));

    let script_str = tmp_script.to_string_lossy().to_string();
    let mut cmd = clean_host_cmd(&term.path);

    // Invoke via runner_bash <script> so it works even if /tmp is mounted noexec
    match term.id.as_str() {
        "kitty" => {
            cmd.args(["--title", "EasyTask AI Fixer", &runner_bash, &script_str]);
        }
        "ghostty" => {
            cmd.args(["-e", &runner_bash, &script_str]);
        }
        "alacritty" => {
            cmd.args(["--title", "EasyTask AI Fixer", "-e", &runner_bash, &script_str]);
        }
        "wezterm" => {
            cmd.args(["start", "--", &runner_bash, &script_str]);
        }
        "foot" => {
            cmd.args(["--title", "EasyTask AI Fixer", &runner_bash, &script_str]);
        }
        "gnome-terminal" => {
            cmd.args(["--", &runner_bash, &script_str]);
        }
        "terminator" => {
            cmd.args(["-x", &runner_bash, &script_str]);
        }
        "xterm" => {
            cmd.args(["-T", "EasyTask AI Fixer", "-e", &runner_bash, &script_str]);
        }
        _ => {
            // konsole, xfce4-terminal, tilix, etc.
            cmd.args(["-e", &runner_bash, &script_str]);
        }
    }

    if let Ok(home) = std::env::var("HOME") {
        if Path::new(&home).is_dir() {
            cmd.current_dir(home);
        }
    }

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let preview = format!("{} -> {} ({})", term.name, user_shell.name, agent_id);

    cmd.spawn()
        .map(|_| {
            (
                format!(
                    "Terminal '{}' iniciado com {} ({}) e contexto completo carregado.",
                    term.name, user_shell.name, agent_name
                ),
                preview,
            )
        })
        .map_err(|e| format!("Falha ao abrir terminal '{}' ({}): {}", term.name, term.path, e))
}

pub fn run_ai_fix(
    agent_id: &str,
    custom_binary: Option<&str>,
    terminal_id: Option<&str>,
    shell_id: Option<&str>,
    mode: &str,
    issue_title: &str,
    issue_details: &str,
    user_note: &str,
) -> AiFixResult {
    let agent_name = agent_display_name(agent_id);
    let prompt = build_fix_prompt(issue_title, issue_details, user_note);

    // Pure diagnostic shell mode (opens detected terminal + bash/zsh/fish directly with logs)
    if mode == "shell" || agent_id == "bash" || agent_id == "shell" {
        #[cfg(unix)]
        {
            return match launch_in_terminal(
                None,
                "bash",
                "Shell de Diagnóstico",
                issue_title,
                &prompt,
                terminal_id,
                shell_id,
            ) {
                Ok((msg, preview)) => AiFixResult {
                    ok: true,
                    agent_name: "Shell de Diagnóstico".to_string(),
                    mode: "terminal".to_string(),
                    output: msg,
                    command_preview: preview,
                },
                Err(e) => AiFixResult {
                    ok: false,
                    agent_name: "Shell de Diagnóstico".to_string(),
                    mode: "terminal".to_string(),
                    output: e,
                    command_preview: "bash".to_string(),
                },
            };
        }
        #[cfg(target_os = "windows")]
        {
            let _ = (terminal_id, shell_id);
            let tmp = std::env::temp_dir().join("easytask_ai_prompt.txt");
            let _ = std::fs::write(&tmp, &prompt);
            let ps_cmd = format!(
                "Start-Process powershell -ArgumentList '-NoExit','-Command','Get-Content -Raw \"{}\"'",
                tmp.to_string_lossy().replace('"', "")
            );
            let ok = crate::cmd_util::run_powershell(&ps_cmd).is_some();
            return AiFixResult {
                ok,
                agent_name: "PowerShell".to_string(),
                mode: "terminal".to_string(),
                output: if ok {
                    "PowerShell aberto com o contexto de diagnóstico.".to_string()
                } else {
                    "Falha ao abrir PowerShell.".to_string()
                },
                command_preview: "powershell".to_string(),
            };
        }
    }

    let bin_to_use = custom_binary
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(agent_id);

    let Some(resolved_path) = find_binary_path(bin_to_use) else {
        return AiFixResult {
            ok: false,
            agent_name,
            mode: mode.to_string(),
            output: format!(
                "Binário '{}' não encontrado no PATH ou em ~/.local/bin.\nVerifique se está instalado ou informe o caminho completo na configuração do agente.",
                bin_to_use
            ),
            command_preview: format!("{} -p <prompt>", bin_to_use),
        };
    };

    let bin_str = resolved_path.to_string_lossy().to_string();

    if mode == "terminal" {
        #[cfg(unix)]
        {
            match launch_in_terminal(
                Some(&bin_str),
                agent_id,
                &agent_name,
                issue_title,
                &prompt,
                terminal_id,
                shell_id,
            ) {
                Ok((msg, preview)) => {
                    return AiFixResult {
                        ok: true,
                        agent_name,
                        mode: "terminal".to_string(),
                        output: msg,
                        command_preview: preview,
                    };
                }
                Err(e) => {
                    return AiFixResult {
                        ok: false,
                        agent_name,
                        mode: "terminal".to_string(),
                        output: e,
                        command_preview: bin_str,
                    };
                }
            }
        }
        #[cfg(target_os = "windows")]
        {
            let _ = (terminal_id, shell_id);
            let tmp = std::env::temp_dir().join("easytask_ai_prompt.txt");
            let _ = std::fs::write(&tmp, &prompt);
            let ps_cmd = format!(
                "Start-Process powershell -ArgumentList '-NoExit','-Command','& \"{}\" (Get-Content -Raw \"{}\")'",
                bin_str.replace('"', ""),
                tmp.to_string_lossy().replace('"', "")
            );
            let ok = crate::cmd_util::run_powershell(&ps_cmd).is_some();
            return AiFixResult {
                ok,
                agent_name,
                mode: "terminal".to_string(),
                output: if ok {
                    "Terminal PowerShell aberto com a sessão interativa do agente.".to_string()
                } else {
                    "Falha ao abrir PowerShell para o agente.".to_string()
                },
                command_preview: bin_str,
            };
        }
    }

    // Inline non-interactive diagnosis mode (sanitized host environment so AppImage never breaks it)
    let mut cmd = clean_host_cmd(&bin_str);
    let preview = match agent_id {
        "ollama" => {
            if let Some(model) = first_ollama_model(&bin_str) {
                cmd.args(["run", &model, &prompt]);
                format!("{} run {} \"{}\"", bin_str, model, issue_title)
            } else {
                return AiFixResult {
                    ok: false,
                    agent_name,
                    mode: "inline".to_string(),
                    output: "Ollama instalado, mas nenhum modelo local foi baixado ainda. Execute 'ollama pull llama3.2' no terminal.".to_string(),
                    command_preview: format!("{} list", bin_str),
                };
            }
        }
        "aider" => {
            cmd.args(["--message", &prompt, "--yes-always"]);
            format!("{} --message \"{}\"", bin_str, issue_title)
        }
        _ => {
            // agy, claude, gemini, codex, opencode all support `-p <prompt>`
            cmd.args(["-p", &prompt]);
            format!("{} -p \"{}\"", bin_str, issue_title)
        }
    };

    match cmd.output() {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if out.status.success() && !stdout.is_empty() {
                AiFixResult {
                    ok: true,
                    agent_name,
                    mode: "inline".to_string(),
                    output: stdout,
                    command_preview: preview,
                }
            } else {
                let combined = if !stdout.is_empty() {
                    format!("{}\n\n[stderr]\n{}", stdout, stderr)
                } else if !stderr.is_empty() {
                    stderr
                } else {
                    format!("Agente encerrou com código {:?} sem saída.", out.status.code())
                };
                AiFixResult {
                    ok: out.status.success(),
                    agent_name,
                    mode: "inline".to_string(),
                    output: combined,
                    command_preview: preview,
                }
            }
        }
        Err(e) => AiFixResult {
            ok: false,
            agent_name,
            mode: "inline".to_string(),
            output: format!("Falha ao executar '{}': {}", bin_str, e),
            command_preview: preview,
        },
    }
}
