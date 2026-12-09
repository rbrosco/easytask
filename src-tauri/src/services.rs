use crate::models::{ActionResult, ServiceInfo};
use crate::service_classifier::classify_service;

#[cfg(unix)]
use crate::cmd_util::hidden_cmd;
#[cfg(unix)]
use std::collections::HashMap;

fn valid_unit_name(unit: &str) -> bool {
    !unit.is_empty()
        && !unit.starts_with('-')
        && unit
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@' | ':' | ' '))
}

pub fn list_services(scope: &str) -> Vec<ServiceInfo> {
    #[cfg(unix)]
    {
        let is_user = scope == "user";

        let mut enabled_map: HashMap<String, String> = HashMap::new();
        let mut uf_cmd = hidden_cmd("systemctl");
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

        let mut cmd = hidden_cmd("systemctl");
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

                let cls = classify_service(
                    &name,
                    &load_state,
                    &active_state,
                    &sub_state,
                    &enabled_state,
                    &description,
                );

                services.push(ServiceInfo {
                    name,
                    display_name: cls.display_name,
                    summary: cls.summary,
                    category: cls.category,
                    category_label: cls.category_label,
                    is_installed: cls.is_installed,
                    load_state,
                    active_state,
                    status_label: cls.status_label,
                    sub_state,
                    enabled_state,
                    boot_label: cls.boot_label,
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
        return services;
    }

    #[cfg(target_os = "windows")]
    {
        let _ = scope;
        let script = r#"@(Get-Service | Select-Object Name, DisplayName, @{N='Status';E={$_.Status.ToString()}}, @{N='StartType';E={$_.StartType.ToString()}}) | ConvertTo-Json -Compress"#;
        let mut services = Vec::new();
        if let Some(raw) = crate::cmd_util::run_powershell(script) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let arr: Vec<&serde_json::Value> = match &val {
                    serde_json::Value::Array(a) => a.iter().collect(),
                    serde_json::Value::Object(_) => vec![&val],
                    _ => Vec::new(),
                };
                for item in arr {
                    let name = item
                        .get("Name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if name.is_empty() {
                        continue;
                    }
                    let st = item
                        .get("Status")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Stopped");
                    let active_state = if st.eq_ignore_ascii_case("Running") {
                        "active"
                    } else {
                        "inactive"
                    };
                    let start_type = item
                        .get("StartType")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Manual");
                    let enabled_state = match start_type {
                        "Automatic" => "enabled",
                        "Disabled" => "disabled",
                        _ => "manual",
                    };
                    let description = item
                        .get("DisplayName")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let sub_state = st.to_lowercase();
                    let cls = classify_service(
                        &name,
                        "loaded",
                        active_state,
                        &sub_state,
                        enabled_state,
                        &description,
                    );
                    services.push(ServiceInfo {
                        name,
                        display_name: cls.display_name,
                        summary: cls.summary,
                        category: cls.category,
                        category_label: cls.category_label,
                        is_installed: cls.is_installed,
                        load_state: "loaded".to_string(),
                        active_state: active_state.to_string(),
                        status_label: cls.status_label,
                        sub_state,
                        enabled_state: enabled_state.to_string(),
                        boot_label: cls.boot_label,
                        description,
                        scope: "system".to_string(),
                    });
                }
            }
        }
        services.sort_by(|a, b| {
            a.active_state
                .cmp(&b.active_state)
                .then_with(|| a.name.cmp(&b.name))
        });
        services
    }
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

    #[cfg(unix)]
    {
        let is_user = scope == "user";
        let output = if is_user {
            hidden_cmd("systemctl")
                .args(["--user", action, unit])
                .output()
        } else {
            hidden_cmd("pkexec")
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
                        format!(
                            "Falha ao executar '{}' em '{}' (código {:?}).",
                            action,
                            unit,
                            out.status.code()
                        )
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

    #[cfg(target_os = "windows")]
    {
        let _ = scope;
        let ps = match action {
            "start" => format!("Start-Service -Name '{}' -ErrorAction Stop", unit),
            "stop" => format!("Stop-Service -Name '{}' -Force -ErrorAction Stop", unit),
            "restart" | "reload" => {
                format!("Restart-Service -Name '{}' -Force -ErrorAction Stop", unit)
            }
            "enable" => format!(
                "Set-Service -Name '{}' -StartupType Automatic -ErrorAction Stop",
                unit
            ),
            "disable" => format!(
                "Set-Service -Name '{}' -StartupType Disabled -ErrorAction Stop",
                unit
            ),
            _ => return ActionResult { ok: false, message: "Ação inválida".to_string() },
        };

        match crate::cmd_util::run_powershell(&ps) {
            Some(_) => ActionResult {
                ok: true,
                message: format!("Serviço Windows '{}' — ação '{}' executada.", unit, action),
            },
            None => ActionResult {
                ok: false,
                message: format!(
                    "Falha ao executar '{}' no serviço '{}' (execute o EasyTask como Administrador).",
                    action, unit
                ),
            },
        }
    }
}

pub fn get_service_logs(unit: &str, scope: &str) -> String {
    if !valid_unit_name(unit) {
        return "Nome de unidade inválido.".to_string();
    }

    #[cfg(unix)]
    {
        let mut cmd = hidden_cmd("journalctl");
        if scope == "user" {
            cmd.arg("--user");
        }
        cmd.args(["-u", unit, "-n", "80", "--no-pager", "-o", "short-iso"]);

        match cmd.output() {
            Ok(out) => {
                let s = String::from_utf8_lossy(&out.stdout).to_string();
                if s.trim().is_empty() {
                    "Nenhum log encontrado para este serviço no journald (ou permissão insuficiente)."
                        .to_string()
                } else {
                    s
                }
            }
            Err(e) => format!("Erro ao consultar journalctl: {}", e),
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = scope;
        let script = format!(
            "Get-EventLog -LogName System -Newest 60 -ErrorAction SilentlyContinue | Where-Object {{ $_.Message -like '*{}*' -or $_.Source -like '*{}*' }} | Format-Table TimeGenerated, EntryType, Source, Message -AutoSize | Out-String -Width 160",
            unit, unit
        );
        crate::cmd_util::run_powershell(&script)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Nenhum evento recente encontrado no Visualizador de Eventos do Windows para este serviço.".to_string())
    }
}
