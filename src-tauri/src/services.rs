use crate::models::{ActionResult, ServiceInfo};
use std::collections::HashMap;
use std::process::Command;

fn valid_unit_name(unit: &str) -> bool {
    !unit.is_empty()
        && !unit.starts_with('-')
        && unit
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | ':'))
}

pub fn list_services(scope: &str) -> Vec<ServiceInfo> {
    let is_user = scope == "user";

    // Map unit -> enabled state
    let mut enabled_map: HashMap<String, String> = HashMap::new();
    let mut uf_cmd = Command::new("systemctl");
    if is_user {
        uf_cmd.arg("--user");
    }
    uf_cmd.args([
        "list-unit-files",
        "--type=service",
        "--no-pager",
        "--no-legend",
        "--plain",
    ]);
    if let Ok(out) = uf_cmd.output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 2 {
                enabled_map.insert(cols[0].to_string(), cols[1].to_string());
            }
        }
    }

    let mut cmd = Command::new("systemctl");
    if is_user {
        cmd.arg("--user");
    }
    cmd.args([
        "list-units",
        "--type=service",
        "--all",
        "--no-pager",
        "--no-legend",
        "--plain",
    ]);

    let mut services = Vec::new();
    if let Ok(out) = cmd.output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() < 4 {
                continue;
            }
            let name = cols[0].to_string();
            let load_state = cols[1].to_string();
            let active_state = cols[2].to_string();
            let sub_state = cols[3].to_string();
            let description = if cols.len() > 4 {
                cols[4..].join(" ")
            } else {
                String::new()
            };
            let enabled_state = enabled_map
                .get(&name)
                .cloned()
                .unwrap_or_else(|| "static".to_string());

            services.push(ServiceInfo {
                name,
                load_state,
                active_state,
                sub_state,
                enabled_state,
                description,
                scope: if is_user { "user".to_string() } else { "system".to_string() },
            });
        }
    }

    services.sort_by(|a, b| {
        let rank = |s: &str| match s {
            "active" => 0,
            "failed" => 1,
            "activating" => 2,
            _ => 3,
        };
        rank(&a.active_state)
            .cmp(&rank(&b.active_state))
            .then_with(|| a.name.cmp(&b.name))
    });

    services
}

pub fn control_service(unit: &str, action: &str, scope: &str) -> ActionResult {
    if !valid_unit_name(unit) {
        return ActionResult {
            ok: false,
            message: "Nome de serviço inválido.".to_string(),
        };
    }

    let allowed = ["start", "stop", "restart", "reload", "enable", "disable"];
    if !allowed.contains(&action) {
        return ActionResult {
            ok: false,
            message: format!("Ação '{}' não permitida.", action),
        };
    }

    let is_user = scope == "user";
    let output = if is_user {
        Command::new("systemctl")
            .args(["--user", action, unit])
            .output()
    } else {
        // Use pkexec for system units so GUI password prompt appears cleanly
        Command::new("pkexec")
            .args(["systemctl", action, unit])
            .output()
    };

    match output {
        Ok(out) if out.status.success() => ActionResult {
            ok: true,
            message: format!("Serviço '{}' — ação '{}' executada com sucesso.", unit, action),
        },
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            ActionResult {
                ok: false,
                message: if err.is_empty() {
                    format!("Falha ao executar '{}' em '{}' (código {:?}).", action, unit, out.status.code())
                } else {
                    format!("Erro ao executar '{}' em '{}': {}", action, unit, err)
                },
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao invocar systemctl/pkexec: {}", e),
        },
    }
}

pub fn get_service_logs(unit: &str, scope: &str) -> String {
    if !valid_unit_name(unit) {
        return "Nome de unidade inválido.".to_string();
    }
    let mut cmd = Command::new("journalctl");
    if scope == "user" {
        cmd.arg("--user");
    }
    cmd.args(["-u", unit, "-n", "80", "--no-pager", "-o", "short-iso"]);

    match cmd.output() {
        Ok(out) => {
            let s = String::from_utf8_lossy(&out.stdout).to_string();
            if s.trim().is_empty() {
                "Nenhum log encontrado para este serviço no journald (ou permissão insuficiente).".to_string()
            } else {
                s
            }
        }
        Err(e) => format!("Erro ao consultar journalctl: {}", e),
    }
}
