use crate::cmd_util::hidden_cmd;
use crate::models::{AiCliAgentInfo, AiFixResult, DiagnosticsSnapshot, SystemIssueInfo};
use std::path::{Path, PathBuf};
use sysinfo::{Disks, System};

fn candidate_bin_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(path_env) = std::env::var("PATH") {
        let sep = if cfg!(target_os = "windows") { ';' } else { ':' };
        for p in path_env.split(sep) {
            if !p.trim().is_empty() {
                dirs.push(PathBuf::from(p.trim()));
            }
        }
    }
    #[cfg(unix)]
    {
        if let Ok(home) = std::env::var("HOME") {
            let h = PathBuf::from(home);
            dirs.push(h.join(".local/bin"));
            dirs.push(h.join(".npm-global/bin"));
            dirs.push(h.join(".cargo/bin"));
            dirs.push(h.join("bin"));
        }
        dirs.push(PathBuf::from("/usr/local/bin"));
        dirs.push(PathBuf::from("/usr/bin"));
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(home) = std::env::var("USERPROFILE") {
            let h = PathBuf::from(home);
            dirs.push(h.join(".local\\bin"));
            dirs.push(h.join("AppData\\Roaming\\npm"));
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
    let out = hidden_cmd(&path.to_string_lossy())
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
    ];

    specs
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
        .collect()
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
                    // Add a summary issue if there are real errors in current boot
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

#[cfg(unix)]
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}

#[cfg(unix)]
fn launch_in_terminal(agent_bin: &str, agent_id: &str, prompt: &str) -> Result<String, String> {
    // Save prompt to a temp file to avoid command-line length/escaping issues in terminal emulators
    let tmp_prompt = std::env::temp_dir().join("easytask_ai_prompt.txt");
    std::fs::write(&tmp_prompt, prompt)
        .map_err(|e| format!("Falha ao gravar arquivo temporário do prompt: {}", e))?;

    let quoted_bin = shell_quote(agent_bin);
    let quoted_file = shell_quote(&tmp_prompt.to_string_lossy());
    let shell_cmd = if agent_id == "agy" {
        format!(
            "{} -i \"$(cat {})\"; echo; echo '--- Sessão encerrada (Enter para fechar) ---'; read",
            quoted_bin, quoted_file
        )
    } else {
        format!(
            "{} \"$(cat {})\"; echo; echo '--- Sessão encerrada (Enter para fechar) ---'; read",
            quoted_bin, quoted_file
        )
    };

    let terminals: &[(&str, &[&str])] = &[
        ("kitty", &["--title", "EasyTask AI Fixer", "sh", "-c"]),
        ("alacritty", &["--title", "EasyTask AI Fixer", "-e", "sh", "-c"]),
        ("wezterm", &["start", "--", "sh", "-c"]),
        ("ghostty", &["-e", "sh", "-c"]),
        ("konsole", &["-e", "sh", "-c"]),
        ("foot", &["sh", "-c"]),
        ("gnome-terminal", &["--", "sh", "-c"]),
        ("xfce4-terminal", &["-e", "sh", "-c"]),
        ("xterm", &["-e", "sh", "-c"]),
    ];

    for (term, args) in terminals {
        if let Some(term_path) = find_binary_path(term) {
            let mut cmd = hidden_cmd(&term_path.to_string_lossy());
            cmd.args(*args);
            cmd.arg(&shell_cmd);
            if cmd.spawn().is_ok() {
                return Ok(format!(
                    "Sessão interativa de '{}' aberta no terminal ({}) com o contexto completo do erro.",
                    agent_id, term
                ));
            }
        }
    }

    Err("Nenhum emulador de terminal suportado encontrado (kitty, konsole, alacritty, gnome-terminal, xterm).".to_string())
}

pub fn run_ai_fix(
    agent_id: &str,
    custom_binary: Option<&str>,
    mode: &str,
    issue_title: &str,
    issue_details: &str,
    user_note: &str,
) -> AiFixResult {
    let default_bin = if agent_id == "claude" { "claude" } else { "agy" };
    let agent_name = if agent_id == "claude" {
        "Claude Code (claude)".to_string()
    } else {
        "Antigravity CLI (agy)".to_string()
    };

    let bin_to_use = custom_binary
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(default_bin);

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
    let prompt = build_fix_prompt(issue_title, issue_details, user_note);

    if mode == "terminal" {
        #[cfg(unix)]
        {
            match launch_in_terminal(&bin_str, agent_id, &prompt) {
                Ok(msg) => {
                    return AiFixResult {
                        ok: true,
                        agent_name,
                        mode: "terminal".to_string(),
                        output: msg,
                        command_preview: format!(
                            "{} {} <prompt>",
                            bin_str,
                            if agent_id == "agy" { "-i" } else { "" }
                        ),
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

    // Inline non-interactive diagnosis mode (`agy -p <prompt>` / `claude -p <prompt>`)
    let mut cmd = hidden_cmd(&bin_str);
    cmd.args(["-p", &prompt]);
    let preview = format!("{} -p \"{}\"", bin_str, issue_title);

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
