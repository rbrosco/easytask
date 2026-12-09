use crate::ai_detector::classify_ai_process;
use crate::models::{ActionResult, ProcessInfo};
use crate::process_classifier::classify_process;
use std::collections::HashMap;
use sysinfo::{ProcessesToUpdate, System, ThreadKind};

#[cfg(unix)]
use std::fs;

#[cfg(target_os = "windows")]
use crate::cmd_util::hidden_cmd;

#[cfg(unix)]
pub fn load_uid_map() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    if let Ok(content) = fs::read_to_string("/etc/passwd") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 3 {
                if let Ok(uid) = parts[2].parse::<u32>() {
                    map.insert(uid, parts[0].to_string());
                }
            }
        }
    }
    map
}

#[cfg(unix)]
struct ProcStatExtra {
    state_code: String,
    threads: u32,
    nice: i32,
    uid: u32,
}

#[cfg(unix)]
fn read_proc_extra(pid: u32) -> ProcStatExtra {
    let mut extra = ProcStatExtra {
        state_code: "S".to_string(),
        threads: 1,
        nice: 0,
        uid: 0,
    };

    if let Ok(stat) = fs::read_to_string(format!("/proc/{}/stat", pid)) {
        if let Some(rparen) = stat.rfind(')') {
            let rest = stat[rparen + 1..].trim();
            let fields: Vec<&str> = rest.split_whitespace().collect();
            if !fields.is_empty() {
                extra.state_code = fields[0].to_string();
            }
            if fields.len() > 16 {
                if let Ok(n) = fields[16].parse::<i32>() {
                    extra.nice = n;
                }
            }
            if fields.len() > 17 {
                if let Ok(t) = fields[17].parse::<u32>() {
                    extra.threads = t;
                }
            }
        }
    }

    if let Ok(status) = fs::read_to_string(format!("/proc/{}/status", pid)) {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("Uid:") {
                if let Some(first) = rest.split_whitespace().next() {
                    if let Ok(u) = first.parse::<u32>() {
                        extra.uid = u;
                    }
                }
                break;
            }
        }
    }

    extra
}

#[cfg(unix)]
fn translate_state(code: &str) -> &'static str {
    match code {
        "R" => "Executando",
        "S" => "Dormindo",
        "D" => "Travado (I/O)",
        "Z" => "Zumbi",
        "T" => "Pausado",
        "t" => "Depuração",
        "I" => "Ocioso",
        "X" | "x" => "Morto",
        _ => "Ativo",
    }
}

pub fn collect_processes(sys: &mut System) -> Vec<ProcessInfo> {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.refresh_memory();

    let total_mem = sys.total_memory().max(1) as f64;
    let cpu_count = sys.cpus().len().max(1) as f32;

    #[cfg(unix)]
    let uid_map = load_uid_map();

    #[cfg(target_os = "windows")]
    let users_info = sysinfo::Users::new_with_refreshed_list();

    let mut list = Vec::with_capacity(sys.processes().len());

    // Pre-index executable basenames by PID for O(1) parent-app inheritance (e.g. WebKit/helpers)
    let pid_bins: HashMap<u32, String> = sys
        .processes()
        .iter()
        .map(|(pid, p)| {
            let bin = p
                .exe()
                .and_then(|e| e.file_name())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| p.name().to_string_lossy().to_string());
            (pid.as_u32(), bin)
        })
        .collect();

    for (pid, proc_) in sys.processes() {
        // Skip OS userland sub-threads (LWPs inside /proc/<pid>/task) so we list real processes
        // without duplicating RSS memory or showing cryptic internal thread names (e.g. ThreadPoolForeg).
        if matches!(proc_.thread_kind(), Some(ThreadKind::Userland)) {
            continue;
        }
        let pid_u32 = pid.as_u32();
        let ppid_u32 = proc_.parent().map(|p| p.as_u32()).unwrap_or(0);
        let name = proc_.name().to_string_lossy().to_string();
        let cmd_parts: Vec<String> = proc_
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().to_string())
            .collect();
        let cmd = if cmd_parts.is_empty() {
            format!("[{}]", name)
        } else {
            cmd_parts.join(" ")
        };

        #[cfg(unix)]
        let (state_code, status, threads, nice, uid, user) = {
            let extra = read_proc_extra(pid_u32);
            let u = uid_map
                .get(&extra.uid)
                .cloned()
                .unwrap_or_else(|| format!("uid:{}", extra.uid));
            let st = translate_state(&extra.state_code).to_string();
            (extra.state_code, st, extra.threads, extra.nice, extra.uid, u)
        };

        #[cfg(target_os = "windows")]
        let (state_code, status, threads, nice, uid, user) = {
            let (sc, st) = match proc_.status() {
                sysinfo::ProcessStatus::Run => ("R", "Executando"),
                sysinfo::ProcessStatus::Sleep => ("S", "Ativo"),
                sysinfo::ProcessStatus::Stop => ("T", "Pausado"),
                sysinfo::ProcessStatus::Zombie => ("Z", "Zumbi"),
                sysinfo::ProcessStatus::UninterruptibleDiskSleep => ("D", "Travado (I/O)"),
                _ => ("S", "Ativo"),
            };
            let u = proc_
                .user_id()
                .and_then(|id| users_info.get_user_by_id(id))
                .map(|usr| usr.name().to_string())
                .unwrap_or_else(|| "SYSTEM".to_string());
            (sc.to_string(), st.to_string(), 1u32, 0i32, 0u32, u)
        };

        let cpu_raw = proc_.cpu_usage();
        let cpu_norm = (cpu_raw / cpu_count).clamp(0.0, 100.0);
        let mem_bytes = proc_.memory();
        let mem_pct = ((mem_bytes as f64 / total_mem) * 100.0) as f32;
        let disk = proc_.disk_usage();

        let (is_hung, hang_reason) = match state_code.as_str() {
            "Z" => (true, Some("Processo Zumbi (defunct)".to_string())),
            "D" => (true, Some("Bloqueio Ininterrupto de I/O (Estado D)".to_string())),
            "T" => (true, Some("Processo Congelado / Pausado".to_string())),
            _ => {
                if cpu_raw > 95.0 && proc_.run_time() > 120 {
                    (
                        true,
                        Some(format!(
                            "CPU travada em {:.0}% por {}s",
                            cpu_raw,
                            proc_.run_time()
                        )),
                    )
                } else {
                    (false, None)
                }
            }
        };

        let ai_match = classify_ai_process(&name, &cmd);
        let parent_bin = pid_bins.get(&ppid_u32).map(|s| s.as_str());
        let cls = classify_process(
            pid_u32,
            ppid_u32,
            uid,
            &name,
            proc_.exe(),
            &cmd_parts,
            &cmd,
            parent_bin,
            ai_match.as_ref(),
        );
        let (is_ai, ai_engine, ai_category) = match ai_match {
            Some((eng, cat)) => (true, Some(eng), Some(cat)),
            None => (false, None, None),
        };

        list.push(ProcessInfo {
            pid: pid_u32,
            ppid: ppid_u32,
            name,
            display_name: cls.display_name,
            app_group: cls.app_group,
            process_role: cls.process_role,
            description: cls.description,
            category: cls.category,
            category_label: cls.category_label,
            cmd,
            user,
            uid,
            status,
            state_code,
            cpu_percent: (cpu_norm * 10.0).round() / 10.0,
            memory_bytes: mem_bytes,
            memory_percent: (mem_pct * 10.0).round() / 10.0,
            disk_read_bytes: disk.read_bytes,
            disk_write_bytes: disk.written_bytes,
            threads,
            nice,
            run_time_secs: proc_.run_time(),
            is_hung,
            hang_reason,
            is_ai,
            ai_category,
            ai_engine,
        });
    }

    list.sort_by(|a, b| {
        b.cpu_percent
            .partial_cmp(&a.cpu_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.memory_bytes.cmp(&a.memory_bytes))
    });

    list
}

#[cfg(unix)]
fn send_signal(pid: u32, sig: i32) -> Result<(), String> {
    if pid <= 1 {
        return Err("Não é permitido enviar sinal para PID 0/1 (init/systemd)".to_string());
    }
    let res = unsafe { libc::kill(pid as libc::pid_t, sig) };
    if res == 0 {
        Ok(())
    } else {
        let err = std::io::Error::last_os_error();
        Err(format!("Falha ao sinalizar PID {}: {}", pid, err))
    }
}

pub fn kill_process(pid: u32, force: bool) -> ActionResult {
    #[cfg(unix)]
    {
        let sig = if force { libc::SIGKILL } else { libc::SIGTERM };
        let label = if force { "SIGKILL (forçado)" } else { "SIGTERM" };
        match send_signal(pid, sig) {
            Ok(()) => ActionResult {
                ok: true,
                message: format!("Sinal {} enviado com sucesso para o processo PID {}.", label, pid),
            },
            Err(e) => ActionResult { ok: false, message: e },
        }
    }

    #[cfg(target_os = "windows")]
    {
        if pid <= 4 {
            return ActionResult {
                ok: false,
                message: "Não é permitido encerrar processos críticos do sistema (PID <= 4).".to_string(),
            };
        }
        let mut cmd = hidden_cmd("taskkill");
        cmd.args(["/PID", &pid.to_string()]);
        if force {
            cmd.arg("/F");
        }
        match cmd.output() {
            Ok(out) if out.status.success() => ActionResult {
                ok: true,
                message: format!("Processo PID {} encerrado com sucesso.", pid),
            },
            Ok(out) => ActionResult {
                ok: false,
                message: format!(
                    "Falha ao encerrar PID {}: {}",
                    pid,
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Falha ao executar taskkill: {}", e),
            },
        }
    }
}

pub fn kill_process_tree(sys: &mut System, root_pid: u32, force: bool) -> ActionResult {
    #[cfg(unix)]
    {
        if root_pid <= 1 {
            return ActionResult {
                ok: false,
                message: "Não é permitido encerrar a árvore do PID 1.".to_string(),
            };
        }
        sys.refresh_processes(ProcessesToUpdate::All, true);
        let mut children_map: HashMap<u32, Vec<u32>> = HashMap::new();
        for (pid, p) in sys.processes() {
            if let Some(ppid) = p.parent() {
                children_map
                    .entry(ppid.as_u32())
                    .or_default()
                    .push(pid.as_u32());
            }
        }

        let mut targets = Vec::new();
        let mut stack = vec![root_pid];
        while let Some(curr) = stack.pop() {
            targets.push(curr);
            if let Some(kids) = children_map.get(&curr) {
                for &k in kids {
                    stack.push(k);
                }
            }
        }
        targets.reverse();
        let sig = if force { libc::SIGKILL } else { libc::SIGTERM };
        let mut killed = 0usize;
        for t in &targets {
            if send_signal(*t, sig).is_ok() {
                killed += 1;
            }
        }

        ActionResult {
            ok: killed > 0,
            message: format!(
                "Árvore de processos encerrada: {}/{} processos finalizados (raiz PID {}).",
                killed,
                targets.len(),
                root_pid
            ),
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = sys;
        if root_pid <= 4 {
            return ActionResult {
                ok: false,
                message: "Não é permitido encerrar processos críticos do sistema.".to_string(),
            };
        }
        let mut cmd = hidden_cmd("taskkill");
        cmd.args(["/PID", &root_pid.to_string(), "/T"]);
        if force {
            cmd.arg("/F");
        }
        match cmd.output() {
            Ok(out) if out.status.success() => ActionResult {
                ok: true,
                message: format!("Árvore de processos do PID {} finalizada.", root_pid),
            },
            Ok(out) => ActionResult {
                ok: false,
                message: format!(
                    "Falha ao finalizar árvore do PID {}: {}",
                    root_pid,
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Erro ao chamar taskkill: {}", e),
            },
        }
    }
}

pub fn suspend_resume_process(pid: u32, suspend: bool) -> ActionResult {
    #[cfg(unix)]
    {
        let sig = if suspend { libc::SIGSTOP } else { libc::SIGCONT };
        let action = if suspend { "Congelado (SIGSTOP)" } else { "Retomado (SIGCONT)" };
        match send_signal(pid, sig) {
            Ok(()) => ActionResult {
                ok: true,
                message: format!("Processo PID {} {}.", pid, action),
            },
            Err(e) => ActionResult { ok: false, message: e },
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = (pid, suspend);
        ActionResult {
            ok: false,
            message: "Congelar/Retomar via sinal POSIX não é suportado diretamente no Windows; use Finalizar ou Alterar Prioridade.".to_string(),
        }
    }
}

pub fn set_process_priority(pid: u32, nice: i32) -> ActionResult {
    #[cfg(unix)]
    {
        let clamped = nice.clamp(-20, 19);
        let res = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as libc::id_t, clamped) };
        if res == 0 {
            ActionResult {
                ok: true,
                message: format!("Prioridade (nice) do PID {} ajustada para {}.", pid, clamped),
            }
        } else {
            let err = std::io::Error::last_os_error();
            ActionResult {
                ok: false,
                message: format!(
                    "Não foi possível ajustar nice do PID {} para {}: {} (valores negativos exigem root)",
                    pid, clamped, err
                ),
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let win_class = if nice <= -10 {
            "High"
        } else if nice < 0 {
            "AboveNormal"
        } else if nice == 0 {
            "Normal"
        } else if nice <= 10 {
            "BelowNormal"
        } else {
            "Idle"
        };
        let script = format!(
            "(Get-Process -Id {}).PriorityClass = '{}'",
            pid, win_class
        );
        match crate::cmd_util::run_powershell(&script) {
            Some(_) => ActionResult {
                ok: true,
                message: format!("Prioridade do PID {} ajustada para {}.", pid, win_class),
            },
            None => ActionResult {
                ok: false,
                message: format!(
                    "Falha ao alterar prioridade do PID {} para {} (pode exigir Administrador).",
                    pid, win_class
                ),
            },
        }
    }
}

pub fn kill_all_hung_processes(sys: &mut System) -> ActionResult {
    let procs = collect_processes(sys);
    let hung: Vec<&ProcessInfo> = procs
        .iter()
        .filter(|p| p.is_hung && p.pid > 4 && p.state_code != "Z")
        .collect();
    if hung.is_empty() {
        return ActionResult {
            ok: true,
            message: "Nenhum processo travado encerrável encontrado.".to_string(),
        };
    }
    let mut ok_count = 0usize;
    for p in &hung {
        if kill_process(p.pid, true).ok {
            ok_count += 1;
        }
    }
    ActionResult {
        ok: ok_count > 0,
        message: format!(
            "Finalizados {}/{} processos travados.",
            ok_count,
            hung.len()
        ),
    }
}

pub fn kill_processes_batch(pids: &[u32], force: bool) -> ActionResult {
    let safe_pids: Vec<u32> = pids.iter().copied().filter(|&p| p > 4).collect();
    if safe_pids.is_empty() {
        return ActionResult {
            ok: false,
            message: "Nenhum processo encerrável selecionado no grupo.".to_string(),
        };
    }
    let mut ok_count = 0usize;
    for pid in &safe_pids {
        if kill_process(*pid, force).ok {
            ok_count += 1;
        }
    }
    ActionResult {
        ok: ok_count > 0,
        message: format!(
            "Grupo encerrado: {}/{} processo(s) sinalizado(s) com {}.",
            ok_count,
            safe_pids.len(),
            if force { "SIGKILL (-9)" } else { "SIGTERM" }
        ),
    }
}
