use crate::models::{
    ActionResult, CronJobInfo, InstalledAppInfo, SchedulerSnapshot, StartupAppInfo,
    SystemdTimerInfo,
};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const DISABLED_PREFIX: &str = "#EASYTASK_DISABLED# ";

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

fn clean_desktop_exec(exec: &str) -> String {
    let mut out = Vec::new();
    for tok in exec.split_whitespace() {
        if matches!(
            tok,
            "%u" | "%U" | "%f" | "%F" | "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m"
        ) {
            continue;
        }
        out.push(tok);
    }
    out.join(" ")
}

fn parse_desktop_entry(path: &Path) -> Option<HashMap<String, String>> {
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

pub fn launch_application(command: &str, workdir: Option<&str>, as_root: bool) -> ActionResult {
    let clean = clean_desktop_exec(command.trim());
    if clean.is_empty() {
        return ActionResult {
            ok: false,
            message: "Informe um comando ou aplicativo para executar.".to_string(),
        };
    }

    let mut cmd = if as_root {
        let mut c = Command::new("pkexec");
        c.args(["sh", "-c", &clean]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", &clean]);
        c
    };

    if let Some(wd) = workdir {
        let trimmed = wd.trim();
        if !trimmed.is_empty() && Path::new(trimmed).is_dir() {
            cmd.current_dir(trimmed);
        }
    }

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    match cmd.spawn() {
        Ok(child) => ActionResult {
            ok: true,
            message: format!("Aplicativo iniciado (PID {}): {}", child.id(), clean),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao iniciar '{}': {}", clean, e),
        },
    }
}

pub fn list_installed_apps() -> Vec<InstalledAppInfo> {
    let dirs = [
        home_dir().join(".local/share/applications"),
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];

    let mut seen = HashMap::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Some(fname) = path.file_name().map(|s| s.to_string_lossy().to_string()) else {
                continue;
            };
            if seen.contains_key(&fname) {
                continue;
            }
            let Some(map) = parse_desktop_entry(&path) else {
                continue;
            };
            if map.get("NoDisplay").map(|v| v == "true").unwrap_or(false)
                || map.get("Hidden").map(|v| v == "true").unwrap_or(false)
            {
                continue;
            }
            if map.get("Type").map(|v| v.as_str()) != Some("Application") {
                continue;
            }
            let Some(name) = map.get("Name").cloned() else {
                continue;
            };
            let Some(exec_raw) = map.get("Exec").cloned() else {
                continue;
            };
            let exec = clean_desktop_exec(&exec_raw);
            if exec.is_empty() {
                continue;
            }
            let comment = map
                .get("Comment[pt_BR]")
                .or_else(|| map.get("Comment"))
                .cloned()
                .unwrap_or_default();
            let categories = map.get("Categories").cloned().unwrap_or_default();

            seen.insert(
                fname.clone(),
                InstalledAppInfo {
                    name,
                    exec,
                    comment,
                    categories,
                    desktop_file: fname,
                },
            );
        }
    }

    let mut apps: Vec<InstalledAppInfo> = seen.into_values().collect();
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

pub fn list_startup_apps() -> Vec<StartupAppInfo> {
    let user_dir = home_dir().join(".config/autostart");
    let sys_dir = PathBuf::from("/etc/xdg/autostart");

    let mut by_id: HashMap<String, StartupAppInfo> = HashMap::new();

    // Load system autostart entries first
    if let Ok(entries) = fs::read_dir(&sys_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let id = entry.file_name().to_string_lossy().to_string();
            let Some(map) = parse_desktop_entry(&path) else {
                continue;
            };
            let name = map.get("Name").cloned().unwrap_or_else(|| id.clone());
            let exec = map.get("Exec").cloned().unwrap_or_default();
            let comment = map.get("Comment").cloned().unwrap_or_default();
            let hidden = map.get("Hidden").map(|v| v == "true").unwrap_or(false);
            let gnome_off = map
                .get("X-GNOME-Autostart-enabled")
                .map(|v| v.eq_ignore_ascii_case("false"))
                .unwrap_or(false);

            by_id.insert(
                id.clone(),
                StartupAppInfo {
                    id,
                    name,
                    exec,
                    comment,
                    enabled: !hidden && !gnome_off,
                    scope: "system".to_string(),
                    path: path.to_string_lossy().to_string(),
                },
            );
        }
    }

    // Load user autostart entries (overrides system entries with same filename)
    if let Ok(entries) = fs::read_dir(&user_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let id = entry.file_name().to_string_lossy().to_string();
            let Some(map) = parse_desktop_entry(&path) else {
                continue;
            };
            let hidden = map.get("Hidden").map(|v| v == "true").unwrap_or(false);
            let gnome_off = map
                .get("X-GNOME-Autostart-enabled")
                .map(|v| v.eq_ignore_ascii_case("false"))
                .unwrap_or(false);

            if let Some(existing) = by_id.get_mut(&id) {
                existing.enabled = !hidden && !gnome_off;
                if let Some(n) = map.get("Name") {
                    existing.name = n.clone();
                }
                if let Some(e) = map.get("Exec") {
                    existing.exec = e.clone();
                }
                if let Some(c) = map.get("Comment") {
                    existing.comment = c.clone();
                }
                existing.path = path.to_string_lossy().to_string();
            } else {
                let name = map.get("Name").cloned().unwrap_or_else(|| id.clone());
                let exec = map.get("Exec").cloned().unwrap_or_default();
                let comment = map.get("Comment").cloned().unwrap_or_default();
                by_id.insert(
                    id.clone(),
                    StartupAppInfo {
                        id,
                        name,
                        exec,
                        comment,
                        enabled: !hidden && !gnome_off,
                        scope: "user".to_string(),
                        path: path.to_string_lossy().to_string(),
                    },
                );
            }
        }
    }

    let mut list: Vec<StartupAppInfo> = by_id.into_values().collect();
    list.sort_by(|a, b| {
        b.enabled
            .cmp(&a.enabled)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

fn sanitize_desktop_id(id: &str) -> Option<String> {
    if id.is_empty() || id.contains('/') || id.contains("..") {
        return None;
    }
    Some(id.to_string())
}

pub fn toggle_startup_app(id: &str, enabled: bool) -> ActionResult {
    let Some(clean_id) = sanitize_desktop_id(id) else {
        return ActionResult {
            ok: false,
            message: "Identificador de aplicativo inválido.".to_string(),
        };
    };

    let user_dir = home_dir().join(".config/autostart");
    if let Err(e) = fs::create_dir_all(&user_dir) {
        return ActionResult {
            ok: false,
            message: format!("Erro ao criar ~/.config/autostart: {}", e),
        };
    }

    let user_file = user_dir.join(&clean_id);
    let sys_file = PathBuf::from("/etc/xdg/autostart").join(&clean_id);

    let base_content = if user_file.exists() {
        fs::read_to_string(&user_file).unwrap_or_default()
    } else if sys_file.exists() {
        fs::read_to_string(&sys_file).unwrap_or_default()
    } else {
        return ActionResult {
            ok: false,
            message: format!("Arquivo de inicialização '{}' não encontrado.", clean_id),
        };
    };

    let mut lines: Vec<String> = base_content
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.starts_with("Hidden=") && !t.starts_with("X-GNOME-Autostart-enabled=")
        })
        .map(|s| s.to_string())
        .collect();

    if !lines.iter().any(|l| l.trim() == "[Desktop Entry]") {
        lines.insert(0, "[Desktop Entry]".to_string());
    }
    lines.push(format!("Hidden={}", if enabled { "false" } else { "true" }));
    lines.push(format!(
        "X-GNOME-Autostart-enabled={}",
        if enabled { "true" } else { "false" }
    ));

    match fs::write(&user_file, format!("{}\n", lines.join("\n"))) {
        Ok(()) => ActionResult {
            ok: true,
            message: format!(
                "Inicialização de '{}' {}.",
                clean_id,
                if enabled { "habilitada" } else { "desabilitada" }
            ),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Erro ao salvar '{}': {}", user_file.display(), e),
        },
    }
}

pub fn add_startup_app(name: &str, exec: &str, comment: &str) -> ActionResult {
    let n = name.trim();
    let e = exec.trim();
    if n.is_empty() || e.is_empty() {
        return ActionResult {
            ok: false,
            message: "Nome e comando são obrigatórios.".to_string(),
        };
    }

    let user_dir = home_dir().join(".config/autostart");
    if let Err(err) = fs::create_dir_all(&user_dir) {
        return ActionResult {
            ok: false,
            message: format!("Erro ao criar diretório autostart: {}", err),
        };
    }

    let slug: String = n
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let filename = format!("easytask-{}.desktop", slug.trim_matches('-'));
    let path = user_dir.join(&filename);

    let content = format!(
        "[Desktop Entry]\nType=Application\nVersion=1.0\nName={}\nExec={}\nComment={}\nTerminal=false\nHidden=false\nX-GNOME-Autostart-enabled=true\n",
        n,
        e,
        comment.trim()
    );

    match fs::write(&path, content) {
        Ok(()) => ActionResult {
            ok: true,
            message: format!("Aplicativo '{}' adicionado à inicialização ({}).", n, filename),
        },
        Err(err) => ActionResult {
            ok: false,
            message: format!("Falha ao gravar arquivo .desktop: {}", err),
        },
    }
}

pub fn remove_startup_app(id: &str) -> ActionResult {
    let Some(clean_id) = sanitize_desktop_id(id) else {
        return ActionResult {
            ok: false,
            message: "Identificador inválido.".to_string(),
        };
    };
    let user_file = home_dir().join(".config/autostart").join(&clean_id);
    if !user_file.exists() {
        return ActionResult {
            ok: false,
            message: "Apenas entradas do usuário podem ser removidas (use Desabilitar para itens do sistema).".to_string(),
        };
    }
    match fs::remove_file(&user_file) {
        Ok(()) => ActionResult {
            ok: true,
            message: format!("Entrada de inicialização '{}' removida.", clean_id),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao remover '{}': {}", clean_id, e),
        },
    }
}

// ---------- CRON & SYSTEMD TIMERS SCHEDULER ----------

fn is_crontab_available() -> bool {
    Command::new("which")
        .arg("crontab")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn read_raw_crontab_lines() -> Vec<String> {
    let Ok(out) = Command::new("crontab").arg("-l").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|s| s.to_string())
        .collect()
}

fn write_raw_crontab_lines(lines: &[String]) -> Result<(), String> {
    let mut child = Command::new("crontab")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Falha ao executar crontab: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        let body = if lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", lines.join("\n"))
        };
        stdin
            .write_all(body.as_bytes())
            .map_err(|e| format!("Falha ao gravar crontab: {}", e))?;
    }

    let out = child
        .wait_with_output()
        .map_err(|e| format!("Erro aguardando crontab: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Crontab rejeitou a expressão: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn parse_cron_line(line: &str) -> Option<(String, String, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Separate inline comment "# tag" at end if present via " # "
    let (body, comment) = match trimmed.split_once(" # ") {
        Some((left, right)) => (left.trim(), right.trim().to_string()),
        None => (trimmed, String::new()),
    };

    if body.starts_with('@') {
        let mut parts = body.splitn(2, char::is_whitespace);
        let sched = parts.next()?.trim().to_string();
        let cmd = parts.next()?.trim().to_string();
        if cmd.is_empty() {
            return None;
        }
        return Some((sched, cmd, comment));
    }

    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.len() < 6 {
        return None;
    }
    let sched = tokens[0..5].join(" ");
    let cmd = tokens[5..].join(" ");
    Some((sched, cmd, comment))
}

fn humanize_schedule(sched: &str) -> String {
    match sched {
        "@reboot" => "Ao iniciar o sistema".to_string(),
        "@hourly" => "A cada hora".to_string(),
        "@daily" | "@midnight" => "Diariamente à 00:00".to_string(),
        "@weekly" => "Semanalmente (Domingo 00:00)".to_string(),
        "@monthly" => "Mensalmente (dia 1)".to_string(),
        "@yearly" | "@annually" => "Anualmente".to_string(),
        other => {
            let p: Vec<&str> = other.split_whitespace().collect();
            if p.len() == 5 {
                if p[0].starts_with("*/") && p[1] == "*" && p[2] == "*" && p[3] == "*" && p[4] == "*" {
                    return format!("A cada {} minuto(s)", &p[0][2..]);
                }
                if p[0] == "0" && p[1].starts_with("*/") && p[2] == "*" && p[3] == "*" && p[4] == "*" {
                    return format!("A cada {} hora(s)", &p[1][2..]);
                }
                if p[0].chars().all(|c| c.is_ascii_digit())
                    && p[1].chars().all(|c| c.is_ascii_digit())
                    && p[2] == "*"
                    && p[3] == "*"
                    && p[4] == "*"
                {
                    return format!(
                        "Todo dia às {:0>2}:{:0>2}",
                        p[1], p[0]
                    );
                }
            }
            format!("Expressão cron: {}", other)
        }
    }
}

fn collect_systemd_timers(scope: &str) -> Vec<SystemdTimerInfo> {
    let mut cmd = Command::new("systemctl");
    if scope == "user" {
        cmd.arg("--user");
    }
    cmd.args(["list-timers", "--all", "--no-pager", "--no-legend"]);

    let Ok(out) = cmd.output() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut timers = Vec::new();

    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        // Last two tokens are UNIT and ACTIVATES
        let toks: Vec<&str> = l.split_whitespace().collect();
        if toks.len() < 3 {
            continue;
        }
        let activates = toks[toks.len() - 1].to_string();
        let unit = toks[toks.len() - 2].to_string();
        if !unit.ends_with(".timer") {
            continue;
        }

        // Extract next / left / last nicely
        let prefix = toks[..toks.len() - 2].join(" ");
        let (next_run, left, last_run) = if let Some(ago_pos) = prefix.find("ago") {
            let _ = ago_pos;
            // Format typically: "Tue 2026-12-08 17:08:31 -03 21min Tue 2026-12-08 16:08:31 -03 38min ago"
            let p_toks: Vec<&str> = prefix.split_whitespace().collect();
            if p_toks.len() >= 10 && p_toks[0] != "n/a" {
                (
                    p_toks[0..4].join(" "),
                    p_toks[4].to_string(),
                    p_toks[5..9].join(" "),
                )
            } else {
                (prefix.clone(), "-".to_string(), "-".to_string())
            }
        } else {
            (prefix.clone(), "-".to_string(), "-".to_string())
        };

        timers.push(SystemdTimerInfo {
            unit,
            activates,
            next_run,
            left,
            last_run,
            scope: scope.to_string(),
        });
    }

    timers
}

pub fn get_scheduler_snapshot() -> SchedulerSnapshot {
    let crontab_available = is_crontab_available();
    let lines = if crontab_available {
        read_raw_crontab_lines()
    } else {
        Vec::new()
    };

    let mut cron_jobs = Vec::new();
    for (idx, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (enabled, parse_target) = if let Some(rest) = trimmed.strip_prefix(DISABLED_PREFIX) {
            (false, rest)
        } else if trimmed.starts_with('#') {
            continue;
        } else {
            (true, trimmed)
        };

        if let Some((schedule, command, comment)) = parse_cron_line(parse_target) {
            let human_schedule = humanize_schedule(&schedule);
            cron_jobs.push(CronJobInfo {
                index: idx,
                schedule,
                command,
                comment,
                enabled,
                human_schedule,
            });
        }
    }

    let mut systemd_timers = collect_systemd_timers("user");
    systemd_timers.extend(collect_systemd_timers("system"));

    SchedulerSnapshot {
        cron_jobs,
        systemd_timers,
        crontab_available,
    }
}

pub fn add_cron_job(schedule: &str, command: &str, comment: &str) -> ActionResult {
    let sched = schedule.trim();
    let cmd = command.trim();
    if sched.is_empty() || cmd.is_empty() {
        return ActionResult {
            ok: false,
            message: "Expressão de agendamento e comando são obrigatórios.".to_string(),
        };
    }
    if sched.contains('\n') || cmd.contains('\n') {
        return ActionResult {
            ok: false,
            message: "Quebras de linha não são permitidas em tarefas cron.".to_string(),
        };
    }

    // Validate basic cron structure
    let valid_sched = sched.starts_with('@') || sched.split_whitespace().count() == 5;
    if !valid_sched {
        return ActionResult {
            ok: false,
            message: "Expressão cron inválida. Use 5 campos (ex: '*/15 * * * *') ou '@reboot', '@hourly', '@daily'.".to_string(),
        };
    }

    let mut lines = read_raw_crontab_lines();
    let new_line = if comment.trim().is_empty() {
        format!("{} {}", sched, cmd)
    } else {
        format!("{} {} # {}", sched, cmd, comment.trim().replace('\n', " "))
    };
    lines.push(new_line);

    match write_raw_crontab_lines(&lines) {
        Ok(()) => ActionResult {
            ok: true,
            message: format!("Agendamento adicionado ({}): {}", sched, cmd),
        },
        Err(e) => ActionResult { ok: false, message: e },
    }
}

pub fn toggle_cron_job(index: usize) -> ActionResult {
    let mut lines = read_raw_crontab_lines();
    if index >= lines.len() {
        return ActionResult {
            ok: false,
            message: "Índice de tarefa cron não encontrado.".to_string(),
        };
    }

    let trimmed = lines[index].trim().to_string();
    let now_enabled = if let Some(rest) = trimmed.strip_prefix(DISABLED_PREFIX) {
        lines[index] = rest.to_string();
        true
    } else {
        lines[index] = format!("{}{}", DISABLED_PREFIX, trimmed);
        false
    };

    match write_raw_crontab_lines(&lines) {
        Ok(()) => ActionResult {
            ok: true,
            message: format!(
                "Tarefa agendada {}.",
                if now_enabled { "ativada" } else { "pausada" }
            ),
        },
        Err(e) => ActionResult { ok: false, message: e },
    }
}

pub fn remove_cron_job(index: usize) -> ActionResult {
    let mut lines = read_raw_crontab_lines();
    if index >= lines.len() {
        return ActionResult {
            ok: false,
            message: "Índice de tarefa cron não encontrado.".to_string(),
        };
    }
    lines.remove(index);

    match write_raw_crontab_lines(&lines) {
        Ok(()) => ActionResult {
            ok: true,
            message: "Tarefa agendada removida do crontab.".to_string(),
        },
        Err(e) => ActionResult { ok: false, message: e },
    }
}
