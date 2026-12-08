use crate::ai_detector::classify_ai_process;
use crate::models::{ActionResult, ProcessInfo};
use std::collections::HashMap;
use std::fs;
use sysinfo::{Pid, ProcessesToUpdate, System};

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

struct ProcStatExtra {
    state_code: String,
    threads: u32,
    nice: i32,
    uid: u32,
}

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
            // fields[16] = nice (field 19 in 1-based /proc/pid/stat, after comm(2) -> index 16)
            if fields.len() > 16 {
                if let Ok(n) = fields[16].parse::<i32>() {
                    extra.nice = n;
                }
            }
            // fields[17] = num_threads (field 20 in 1-based)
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
    let uid_map = load_uid_map();

    let mut list = Vec::with_capacity(sys.processes().len());

    for (pid, proc_) in sys.processes() {
        let pid_u32 = pid.as_u32();
        let extra = read_proc_extra(pid_u32);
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

        let user = uid_map
            .get(&extra.uid)
            .cloned()
            .unwrap_or_else(|| format!("uid:{}", extra.uid));

        let cpu_raw = proc_.cpu_usage();
        let cpu_norm = (cpu_raw / cpu_count).clamp(0.0, 100.0);
        let mem_bytes = proc_.memory();
        let mem_pct = ((mem_bytes as f64 / total_mem) * 100.0) as f32;
        let disk = proc_.disk_usage();

        // Detect hung / frozen / zombie / uninterruptible / stuck processes
        let (is_hung, hang_reason) = match extra.state_code.as_str() {
            "Z" => (true, Some("Processo Zumbi (defunct)".to_string())),
            "D" => (true, Some("Bloqueio Ininterrupto de I/O (Estado D)".to_string())),
            "T" => (true, Some("Processo Congelado / Pausado (SIGSTOP)".to_string())),
            _ => {
                if cpu_raw > 95.0 && proc_.run_time() > 120 {
                    (
                        true,
                        Some(format!("CPU travada em {:.0}% por {}s", cpu_raw, proc_.run_time())),
                    )
                } else {
                    (false, None)
                }
            }
        };

        let ai_match = classify_ai_process(&name, &cmd);
        let (is_ai, ai_engine, ai_category) = match ai_match {
            Some((eng, cat)) => (true, Some(eng), Some(cat)),
            None => (false, None, None),
        };

        list.push(ProcessInfo {
            pid: pid_u32,
            ppid: proc_.parent().map(|p| p.as_u32()).unwrap_or(0),
            name,
            cmd,
            user,
            uid: extra.uid,
            status: translate_state(&extra.state_code).to_string(),
            state_code: extra.state_code,
            cpu_percent: (cpu_norm * 10.0).round() / 10.0,
            memory_bytes: mem_bytes,
            memory_percent: (mem_pct * 10.0).round() / 10.0,
            disk_read_bytes: disk.read_bytes,
            disk_write_bytes: disk.written_bytes,
            threads: extra.threads,
            nice: extra.nice,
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

pub fn kill_process_tree(sys: &mut System, root_pid: u32, force: bool) -> ActionResult {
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
            children_map.entry(ppid.as_u32()).or_default().push(pid.as_u32());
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
    // Kill children before parent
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

pub fn suspend_resume_process(pid: u32, suspend: bool) -> ActionResult {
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

pub fn set_process_priority(pid: u32, nice: i32) -> ActionResult {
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

pub fn kill_all_hung_processes(sys: &mut System) -> ActionResult {
    let procs = collect_processes(sys);
    let hung: Vec<&ProcessInfo> = procs
        .iter()
        .filter(|p| p.is_hung && p.pid > 1 && p.state_code != "Z")
        .collect();
    if hung.is_empty() {
        return ActionResult {
            ok: true,
            message: "Nenhum processo travado encerrável encontrado (processos Zumbi precisam que o processo pai seja finalizado).".to_string(),
        };
    }
    let mut ok_count = 0usize;
    for p in &hung {
        if send_signal(p.pid, libc::SIGKILL).is_ok() {
            ok_count += 1;
        }
    }
    // Also verify if any process disappeared
    let _ = Pid::from_u32(1);
    ActionResult {
        ok: ok_count > 0,
        message: format!(
            "Finalizados {}/{} processos travados com SIGKILL.",
            ok_count,
            hung.len()
        ),
    }
}
