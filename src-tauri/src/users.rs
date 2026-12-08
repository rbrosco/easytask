use crate::cmd_util::hidden_cmd;
use crate::models::{ActionResult, ProcessInfo, UserResourceSummary, UserSessionInfo};
use std::collections::HashMap;

#[cfg(unix)]
fn parse_session_props(session_id: &str) -> UserSessionInfo {
    let mut info = UserSessionInfo {
        session_id: session_id.to_string(),
        user: String::new(),
        uid: 0,
        seat: "-".to_string(),
        tty: "-".to_string(),
        session_type: "tty".to_string(),
        state: "active".to_string(),
        remote_host: "Local".to_string(),
        desktop: "-".to_string(),
        since: "-".to_string(),
    };

    if let Ok(out) = hidden_cmd("loginctl")
        .args([
            "show-session",
            session_id,
            "-p",
            "Name",
            "-p",
            "User",
            "-p",
            "Seat",
            "-p",
            "TTY",
            "-p",
            "Type",
            "-p",
            "State",
            "-p",
            "RemoteHost",
            "-p",
            "Desktop",
            "-p",
            "Timestamp",
        ])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let val = v.trim();
                if val.is_empty() {
                    continue;
                }
                match k {
                    "Name" => info.user = val.to_string(),
                    "User" => info.uid = val.parse().unwrap_or(0),
                    "Seat" => info.seat = val.to_string(),
                    "TTY" => info.tty = val.to_string(),
                    "Type" => info.session_type = val.to_string(),
                    "State" => info.state = val.to_string(),
                    "RemoteHost" => info.remote_host = val.to_string(),
                    "Desktop" => info.desktop = val.to_string(),
                    "Timestamp" => info.since = val.to_string(),
                    _ => {}
                }
            }
        }
    }

    info
}

fn collect_sessions() -> Vec<UserSessionInfo> {
    let mut sessions = Vec::new();

    #[cfg(unix)]
    if let Ok(out) = hidden_cmd("loginctl")
        .args(["list-sessions", "--no-legend", "--no-pager"])
        .output()
    {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 3 {
                let sid = cols[0];
                let mut s = parse_session_props(sid);
                if s.user.is_empty() {
                    s.user = cols[2].to_string();
                }
                if s.uid == 0 {
                    s.uid = cols[1].parse().unwrap_or(0);
                }
                sessions.push(s);
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = hidden_cmd("query").arg("user").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines().skip(1) {
                let clean = line.trim().trim_start_matches('>');
                let cols: Vec<&str> = clean.split_whitespace().collect();
                if cols.len() >= 4 {
                    sessions.push(UserSessionInfo {
                        session_id: cols[2].to_string(),
                        user: cols[0].to_string(),
                        uid: 0,
                        seat: "Console".to_string(),
                        tty: cols[1].to_string(),
                        session_type: if cols[1].to_lowercase().contains("rdp") {
                            "RDP".to_string()
                        } else {
                            "Console".to_string()
                        },
                        state: cols[3].to_string(),
                        remote_host: "Local".to_string(),
                        desktop: "Windows".to_string(),
                        since: cols.get(5..).map(|s| s.join(" ")).unwrap_or_else(|| "-".to_string()),
                    });
                }
            }
        }
        if sessions.is_empty() {
            if let Ok(user) = std::env::var("USERNAME") {
                sessions.push(UserSessionInfo {
                    session_id: "1".to_string(),
                    user,
                    uid: 0,
                    seat: "Console".to_string(),
                    tty: "console".to_string(),
                    session_type: "Console".to_string(),
                    state: "active".to_string(),
                    remote_host: "Local".to_string(),
                    desktop: "Windows Explorer".to_string(),
                    since: "Sessão atual".to_string(),
                });
            }
        }
    }

    sessions
}

pub fn collect_users_summary(
    processes: &[ProcessInfo],
    total_mem_bytes: u64,
) -> Vec<UserResourceSummary> {
    let sessions = collect_sessions();
    let mut sessions_by_user: HashMap<String, Vec<UserSessionInfo>> = HashMap::new();
    for s in sessions {
        sessions_by_user.entry(s.user.clone()).or_default().push(s);
    }

    let mut procs_by_user: HashMap<String, Vec<ProcessInfo>> = HashMap::new();
    let mut uid_by_user: HashMap<String, u32> = HashMap::new();
    for p in processes {
        uid_by_user.entry(p.user.clone()).or_insert(p.uid);
        procs_by_user.entry(p.user.clone()).or_default().push(p.clone());
    }

    let mut all_users: std::collections::HashSet<String> = procs_by_user.keys().cloned().collect();
    for u in sessions_by_user.keys() {
        all_users.insert(u.clone());
    }

    let total_mem_f = total_mem_bytes.max(1) as f64;
    let mut result = Vec::new();

    for user in all_users {
        let user_sessions = sessions_by_user.remove(&user).unwrap_or_default();
        let is_logged_in = !user_sessions.is_empty();
        let mut user_procs = procs_by_user.remove(&user).unwrap_or_default();
        let uid = uid_by_user
            .get(&user)
            .copied()
            .or_else(|| user_sessions.first().map(|s| s.uid))
            .unwrap_or(0);

        let total_cpu: f32 = user_procs.iter().map(|p| p.cpu_percent).sum();
        let total_mem: u64 = user_procs.iter().map(|p| p.memory_bytes).sum();
        let ai_count = user_procs.iter().filter(|p| p.is_ai).count();
        let hung_count = user_procs.iter().filter(|p| p.is_hung).count();

        user_procs.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
        let proc_count = user_procs.len();
        let top_processes = user_procs.into_iter().take(25).collect();

        result.push(UserResourceSummary {
            user,
            uid,
            is_logged_in,
            sessions: user_sessions,
            process_count: proc_count,
            ai_process_count: ai_count,
            hung_process_count: hung_count,
            total_cpu_percent: (total_cpu * 10.0).round() / 10.0,
            total_memory_bytes: total_mem,
            memory_percent: (((total_mem as f64 / total_mem_f) * 1000.0).round() / 10.0) as f32,
            top_processes,
        });
    }

    result.sort_by(|a, b| {
        b.is_logged_in
            .cmp(&a.is_logged_in)
            .then_with(|| b.total_memory_bytes.cmp(&a.total_memory_bytes))
    });

    result
}

pub fn terminate_user_session(session_id: &str) -> ActionResult {
    if session_id.is_empty()
        || !session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return ActionResult {
            ok: false,
            message: "ID de sessão inválido.".to_string(),
        };
    }

    #[cfg(unix)]
    let out = hidden_cmd("pkexec")
        .args(["loginctl", "terminate-session", session_id])
        .output();

    #[cfg(target_os = "windows")]
    let out = hidden_cmd("logoff").arg(session_id).output();

    match out {
        Ok(out) if out.status.success() => ActionResult {
            ok: true,
            message: format!("Sessão '{}' encerrada com sucesso.", session_id),
        },
        Ok(out) => ActionResult {
            ok: false,
            message: format!(
                "Falha ao encerrar sessão '{}': {}",
                session_id,
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Erro ao encerrar sessão: {}", e),
        },
    }
}
