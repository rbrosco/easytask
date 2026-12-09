pub mod aida64;
pub mod ai_detector;
pub mod ai_fixer;
pub mod cmd_util;
pub mod cpuz;
pub mod disks;
pub mod gpuz;
pub mod models;
pub mod network;
pub mod performance;
pub mod process_classifier;
pub mod processes;
pub mod rgb;
pub mod service_classifier;
pub mod services;
pub mod startup_scheduler;
pub mod stress_bench;
pub mod tray_niri;
pub mod updater;
pub mod users;

use disks::DiskDetailState;
use models::*;
use network::NetRateState;
use performance::TelemetryRates;
use std::sync::Mutex;
use sysinfo::{Disks, Networks, System};
use tauri::{AppHandle, State, WindowEvent};

pub struct AppState {
    pub sys: Mutex<System>,
    pub disks: Mutex<Disks>,
    pub detail_disks: Mutex<Disks>,
    pub disk_detail_state: Mutex<DiskDetailState>,
    pub perf_networks: Mutex<Networks>,
    pub net_networks: Mutex<Networks>,
    pub telemetry_rates: Mutex<TelemetryRates>,
    pub net_rates: Mutex<NetRateState>,
}

impl AppState {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            sys: Mutex::new(sys),
            disks: Mutex::new(Disks::new_with_refreshed_list()),
            detail_disks: Mutex::new(Disks::new_with_refreshed_list()),
            disk_detail_state: Mutex::new(DiskDetailState::new()),
            perf_networks: Mutex::new(Networks::new_with_refreshed_list()),
            net_networks: Mutex::new(Networks::new_with_refreshed_list()),
            telemetry_rates: Mutex::new(TelemetryRates::new()),
            net_rates: Mutex::new(NetRateState::new()),
        }
    }
}

#[tauri::command]
fn get_processes(state: State<'_, AppState>) -> Vec<ProcessInfo> {
    let mut sys = state.sys.lock().unwrap();
    processes::collect_processes(&mut sys)
}

#[tauri::command]
fn kill_process(pid: u32, force: bool) -> ActionResult {
    processes::kill_process(pid, force)
}

#[tauri::command]
fn kill_process_tree(state: State<'_, AppState>, pid: u32, force: bool) -> ActionResult {
    let mut sys = state.sys.lock().unwrap();
    processes::kill_process_tree(&mut sys, pid, force)
}

#[tauri::command]
fn suspend_resume_process(pid: u32, suspend: bool) -> ActionResult {
    processes::suspend_resume_process(pid, suspend)
}

#[tauri::command]
fn set_process_priority(pid: u32, nice: i32) -> ActionResult {
    processes::set_process_priority(pid, nice)
}

#[tauri::command]
fn kill_all_hung(state: State<'_, AppState>) -> ActionResult {
    let mut sys = state.sys.lock().unwrap();
    processes::kill_all_hung_processes(&mut sys)
}

#[tauri::command]
fn kill_processes_batch(pids: Vec<u32>, force: bool) -> ActionResult {
    processes::kill_processes_batch(&pids, force)
}

#[tauri::command]
fn get_performance(state: State<'_, AppState>) -> PerformanceSnapshot {
    let mut sys = state.sys.lock().unwrap();
    let mut disks = state.disks.lock().unwrap();
    let mut nets = state.perf_networks.lock().unwrap();
    let mut rates = state.telemetry_rates.lock().unwrap();
    performance::collect_performance(&mut sys, &mut disks, &mut nets, &mut rates)
}

#[tauri::command]
fn get_disks_detail(state: State<'_, AppState>) -> DisksSnapshot {
    let mut sys = state.sys.lock().unwrap();
    let procs = processes::collect_processes(&mut sys);
    drop(sys);
    let mut d = state.detail_disks.lock().unwrap();
    let mut st = state.disk_detail_state.lock().unwrap();
    disks::collect_disks_snapshot(&mut d, &mut st, &procs)
}

#[tauri::command]
fn open_mount_point(path: String) -> ActionResult {
    disks::open_mount_point(&path)
}

#[tauri::command]
async fn sync_filesystems() -> ActionResult {
    tauri::async_runtime::spawn_blocking(disks::sync_filesystems)
        .await
        .unwrap_or(ActionResult {
            ok: false,
            message: "Erro ao sincronizar buffers.".to_string(),
        })
}

#[tauri::command]
fn get_cpuz(state: State<'_, AppState>) -> CpuZInfo {
    let mut sys = state.sys.lock().unwrap();
    cpuz::collect_cpuz(&mut sys)
}

#[tauri::command]
fn get_gpuz() -> Vec<GpuZInfo> {
    gpuz::collect_gpuz()
}

#[tauri::command]
fn get_aida64() -> Aida64Snapshot {
    aida64::collect_aida64()
}

#[tauri::command]
async fn run_cpu_benchmark() -> CpuBenchmarkResult {
    tauri::async_runtime::spawn_blocking(aida64::run_cpu_benchmark)
        .await
        .unwrap_or(CpuBenchmarkResult {
            single_core_score: 0,
            multi_core_score: 0,
            threads_used: 1,
            elapsed_ms: 0,
            sha_ops_per_sec: 0,
            fp64_mflops: 0.0,
            integer_mops: 0.0,
            scaling_efficiency_pct: 0.0,
        })
}

#[tauri::command]
async fn run_memory_benchmark() -> MemoryBenchmarkResult {
    tauri::async_runtime::spawn_blocking(aida64::run_memory_benchmark)
        .await
        .unwrap_or(MemoryBenchmarkResult {
            read_gb_s: 0.0,
            write_gb_s: 0.0,
            copy_gb_s: 0.0,
            l1_latency_ns: 0.0,
            ram_latency_ns: 0.0,
            buffer_mb: 64,
            elapsed_ms: 0,
        })
}

#[tauri::command]
fn start_stress_test(config: StressConfig) -> ActionResult {
    stress_bench::start_stress_test(config)
}

#[tauri::command]
fn stop_stress_test(state: State<'_, AppState>) -> StressSnapshot {
    let mut sys = state.sys.lock().unwrap();
    stress_bench::stop_stress_test(&mut sys)
}

#[tauri::command]
fn get_stress_status(state: State<'_, AppState>) -> StressSnapshot {
    let mut sys = state.sys.lock().unwrap();
    stress_bench::get_stress_status(&mut sys)
}

#[tauri::command]
fn get_network(state: State<'_, AppState>) -> NetworkSnapshot {
    let mut nets = state.net_networks.lock().unwrap();
    let mut rates = state.net_rates.lock().unwrap();
    network::collect_network_snapshot(&mut nets, &mut rates)
}

#[tauri::command]
async fn ping_host(host: String) -> PingResult {
    tauri::async_runtime::spawn_blocking(move || network::run_ping_host(&host))
        .await
        .unwrap_or(PingResult {
            host: String::new(),
            reachable: false,
            packets_sent: 0,
            packets_received: 0,
            packet_loss_percent: 100.0,
            min_ms: None,
            avg_ms: None,
            max_ms: None,
            raw_output: "Erro interno ao executar ping.".to_string(),
        })
}

#[tauri::command]
async fn check_port(host: String, port: u16) -> PortCheckResult {
    tauri::async_runtime::spawn_blocking(move || network::check_tcp_port(&host, port))
        .await
        .unwrap_or(PortCheckResult {
            host: String::new(),
            port,
            open: false,
            latency_ms: 0,
            resolved_ips: Vec::new(),
            message: "Erro interno ao testar porta.".to_string(),
        })
}

#[tauri::command]
fn get_ai_radar(state: State<'_, AppState>) -> AiRadarSnapshot {
    let mut sys = state.sys.lock().unwrap();
    let procs = processes::collect_processes(&mut sys);
    ai_detector::build_ai_radar(&procs)
}

#[tauri::command]
async fn get_rgb_devices() -> RgbSnapshot {
    tauri::async_runtime::spawn_blocking(rgb::collect_rgb_snapshot)
        .await
        .unwrap_or(RgbSnapshot {
            openrgb_installed: false,
            openrgb_server_running: false,
            devices: Vec::new(),
            status_message: "Erro ao consultar dispositivos RGB.".to_string(),
        })
}

#[tauri::command]
async fn apply_rgb(
    device_id: String,
    color_hex: String,
    mode: String,
    brightness: u8,
) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        rgb::apply_rgb_setting(&device_id, &color_hex, &mode, brightness)
    })
    .await
    .unwrap_or(ActionResult {
        ok: false,
        message: "Erro interno ao aplicar RGB.".to_string(),
    })
}

#[tauri::command]
async fn start_openrgb_server() -> ActionResult {
    tauri::async_runtime::spawn_blocking(rgb::start_openrgb_server)
        .await
        .unwrap_or(ActionResult {
            ok: false,
            message: "Erro interno ao iniciar OpenRGB Server.".to_string(),
        })
}

#[tauri::command]
async fn get_services(scope: String) -> Vec<ServiceInfo> {
    tauri::async_runtime::spawn_blocking(move || services::list_services(&scope))
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn control_service(unit: String, action: String, scope: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || services::control_service(&unit, &action, &scope))
        .await
        .unwrap_or(ActionResult {
            ok: false,
            message: "Erro interno ao controlar serviço.".to_string(),
        })
}

#[tauri::command]
async fn get_service_logs(unit: String, scope: String) -> String {
    tauri::async_runtime::spawn_blocking(move || services::get_service_logs(&unit, &scope))
        .await
        .unwrap_or_else(|_| "Erro interno ao carregar logs.".to_string())
}

#[tauri::command]
fn get_users(state: State<'_, AppState>) -> Vec<UserResourceSummary> {
    let mut sys = state.sys.lock().unwrap();
    let procs = processes::collect_processes(&mut sys);
    let total_mem = sys.total_memory();
    users::collect_users_summary(&procs, total_mem)
}

#[tauri::command]
async fn terminate_session(session_id: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || users::terminate_user_session(&session_id))
        .await
        .unwrap_or(ActionResult {
            ok: false,
            message: "Erro interno ao encerrar sessão.".to_string(),
        })
}

// ---------- LAUNCH, STARTUP & SCHEDULER ----------

#[tauri::command]
fn launch_application(command: String, workdir: Option<String>, as_root: bool) -> ActionResult {
    startup_scheduler::launch_application(&command, workdir.as_deref(), as_root)
}

#[tauri::command]
async fn get_installed_apps() -> Vec<InstalledAppInfo> {
    tauri::async_runtime::spawn_blocking(startup_scheduler::list_installed_apps)
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn get_startup_apps() -> Vec<StartupAppInfo> {
    startup_scheduler::list_startup_apps()
}

#[tauri::command]
fn toggle_startup_app(id: String, enabled: bool) -> ActionResult {
    startup_scheduler::toggle_startup_app(&id, enabled)
}

#[tauri::command]
fn add_startup_app(name: String, exec: String, comment: String) -> ActionResult {
    startup_scheduler::add_startup_app(&name, &exec, &comment)
}

#[tauri::command]
fn remove_startup_app(id: String) -> ActionResult {
    startup_scheduler::remove_startup_app(&id)
}

#[tauri::command]
async fn get_scheduler() -> SchedulerSnapshot {
    tauri::async_runtime::spawn_blocking(startup_scheduler::get_scheduler_snapshot)
        .await
        .unwrap_or(SchedulerSnapshot {
            cron_jobs: Vec::new(),
            systemd_timers: Vec::new(),
            crontab_available: false,
        })
}

#[tauri::command]
fn add_cron_job(schedule: String, command: String, comment: String) -> ActionResult {
    startup_scheduler::add_cron_job(&schedule, &command, &comment)
}

#[tauri::command]
fn toggle_cron_job(index: usize) -> ActionResult {
    startup_scheduler::toggle_cron_job(index)
}

#[tauri::command]
fn remove_cron_job(index: usize) -> ActionResult {
    startup_scheduler::remove_cron_job(index)
}

// ---------- UPDATER ----------

#[tauri::command]
async fn check_for_updates() -> UpdateCheckResult {
    tauri::async_runtime::spawn_blocking(updater::check_for_updates)
        .await
        .unwrap_or_else(|_| UpdateCheckResult {
            current_version: env!("CARGO_PKG_VERSION").to_string(),
            latest_version: env!("CARGO_PKG_VERSION").to_string(),
            update_available: false,
            release_title: String::new(),
            release_notes: String::new(),
            release_url: "https://github.com/rbrosco/easytask/releases".to_string(),
            published_at: String::new(),
            asset_name: None,
            asset_download_url: None,
            asset_size_bytes: None,
            running_as_appimage: false,
            error: Some("Erro interno ao verificar atualizações.".to_string()),
        })
}

#[tauri::command]
async fn download_and_apply_update(download_url: String, asset_name: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        updater::download_and_apply_update(&download_url, &asset_name)
    })
    .await
    .unwrap_or(ActionResult {
        ok: false,
        message: "Erro interno ao baixar atualização.".to_string(),
    })
}

#[tauri::command]
fn open_url_in_browser(url: String) -> ActionResult {
    updater::open_url_in_browser(&url)
}

#[tauri::command]
fn restart_application(app: AppHandle) -> ActionResult {
    updater::restart_application(&app)
}

// ---------- AI TROUBLESHOOTER (AGY / CLAUDE) ----------

#[tauri::command]
fn get_system_diagnostics(state: State<'_, AppState>) -> DiagnosticsSnapshot {
    let mut sys = state.sys.lock().unwrap();
    ai_fixer::collect_system_diagnostics(&mut sys)
}

#[tauri::command]
async fn run_ai_fix(
    agent_id: String,
    custom_binary: Option<String>,
    terminal_id: Option<String>,
    shell_id: Option<String>,
    mode: String,
    issue_title: String,
    issue_details: String,
    user_note: String,
) -> AiFixResult {
    tauri::async_runtime::spawn_blocking(move || {
        ai_fixer::run_ai_fix(
            &agent_id,
            custom_binary.as_deref(),
            terminal_id.as_deref(),
            shell_id.as_deref(),
            &mode,
            &issue_title,
            &issue_details,
            &user_note,
        )
    })
    .await
    .unwrap_or(AiFixResult {
        ok: false,
        agent_name: "Agente IA".to_string(),
        mode: "inline".to_string(),
        output: "Erro interno ao executar o agente de IA.".to_string(),
        command_preview: String::new(),
    })
}

// ---------- SYSTEM TRAY & NIRI INTEGRATION ----------

#[tauri::command]
fn get_tray_niri_status() -> TrayNiriStatus {
    tray_niri::get_tray_niri_status()
}

#[tauri::command]
fn set_tray_enabled(app: AppHandle, enabled: bool) -> ActionResult {
    tray_niri::set_tray_enabled(&app, enabled)
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) -> ActionResult {
    tray_niri::hide_to_tray(&app)
}

#[tauri::command]
fn set_minimize_to_tray(enabled: bool) -> ActionResult {
    tray_niri::set_minimize_to_tray(enabled)
}

#[tauri::command]
fn toggle_niri_autostart(enable: bool) -> ActionResult {
    tray_niri::toggle_niri_autostart(enable)
}

#[tauri::command]
fn toggle_xdg_autostart(enable: bool) -> ActionResult {
    tray_niri::toggle_xdg_autostart(enable)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            tray_niri::init_tray_on_startup(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if tray_niri::should_minimize_to_tray() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_processes,
            kill_process,
            kill_process_tree,
            suspend_resume_process,
            set_process_priority,
            kill_all_hung,
            kill_processes_batch,
            get_performance,
            get_disks_detail,
            open_mount_point,
            sync_filesystems,
            get_cpuz,
            get_gpuz,
            get_aida64,
            run_cpu_benchmark,
            run_memory_benchmark,
            start_stress_test,
            stop_stress_test,
            get_stress_status,
            get_network,
            ping_host,
            check_port,
            get_ai_radar,
            get_rgb_devices,
            apply_rgb,
            start_openrgb_server,
            get_services,
            control_service,
            get_service_logs,
            get_users,
            terminate_session,
            launch_application,
            get_installed_apps,
            get_startup_apps,
            toggle_startup_app,
            add_startup_app,
            remove_startup_app,
            get_scheduler,
            add_cron_job,
            toggle_cron_job,
            remove_cron_job,
            check_for_updates,
            download_and_apply_update,
            open_url_in_browser,
            restart_application,
            get_system_diagnostics,
            run_ai_fix,
            get_tray_niri_status,
            set_tray_enabled,
            hide_to_tray,
            set_minimize_to_tray,
            toggle_niri_autostart,
            toggle_xdg_autostart
        ])
        .run(tauri::generate_context!())
        .expect("Erro ao executar EasyTask");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_telemetry_collectors() {
        let state = AppState::new();
        let procs = {
            let mut sys = state.sys.lock().unwrap();
            processes::collect_processes(&mut sys)
        };
        assert!(!procs.is_empty(), "processes should not be empty");
        for p in &procs {
            assert!(!p.display_name.is_empty(), "display_name must not be empty");
            assert!(!p.app_group.is_empty(), "app_group must not be empty");
            assert!(!p.category.is_empty(), "category must not be empty");
            assert!(!p.category_label.is_empty(), "category_label must not be empty");
        }
        let mut by_cat: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
        for p in &procs {
            *by_cat.entry(p.category_label.as_str()).or_insert(0) += 1;
        }
        println!("Categories breakdown: {:?}", by_cat);
        for p in procs.iter().take(25) {
            println!(
                "  [{}] {} | group={} | role={:?} | raw={} | desc={}",
                p.category_label, p.display_name, p.app_group, p.process_role, p.name, p.description
            );
        }

        let perf = {
            let mut sys = state.sys.lock().unwrap();
            let mut disks = state.disks.lock().unwrap();
            let mut nets = state.perf_networks.lock().unwrap();
            let mut rates = state.telemetry_rates.lock().unwrap();
            performance::collect_performance(&mut sys, &mut disks, &mut nets, &mut rates)
        };
        assert!(perf.logical_cores >= 1);
        assert!(perf.mem_total_bytes > 0);

        let disks_detail = {
            let mut d = state.detail_disks.lock().unwrap();
            let mut st = state.disk_detail_state.lock().unwrap();
            disks::collect_disks_snapshot(&mut d, &mut st, &procs)
        };
        assert!(!disks_detail.devices.is_empty(), "at least one block disk should be detected");

        let cpuz_info = {
            let mut sys = state.sys.lock().unwrap();
            cpuz::collect_cpuz(&mut sys)
        };
        assert!(!cpuz_info.brand.is_empty());
        assert!(!cpuz_info.codename_hint.is_empty());
        println!(
            "CPU-Z: {} | Codename={} | Temp={:?} | Caches={} | Vulns={}",
            cpuz_info.brand,
            cpuz_info.codename_hint,
            cpuz_info.temperature_c,
            cpuz_info.caches.len(),
            cpuz_info.vulnerabilities.len()
        );

        let gpus = gpuz::collect_gpuz();
        assert!(!gpus.is_empty());
        println!(
            "GPU-Z: {} ({}) | OpenGL={} | Vulkan={} | Codecs={} | Outputs={}",
            gpus[0].name,
            gpus[0].gpu_type,
            gpus[0].opengl_version,
            gpus[0].vulkan_version,
            gpus[0].video_codecs.len(),
            gpus[0].outputs.len()
        );

        let aida = aida64::collect_aida64();
        assert!(!aida.system.kernel.is_empty());
        println!(
            "AIDA64: Sensors={} | Audio={} | PCI={} | USB={} | KernelMods={}",
            aida.sensors.len(),
            aida.audio_devices.len(),
            aida.pci_devices.len(),
            aida.usb_devices.len(),
            aida.system.loaded_modules_count
        );

        let mem_bench = aida64::run_memory_benchmark();
        assert!(mem_bench.read_gb_s > 0.0 && mem_bench.write_gb_s > 0.0);
        println!(
            "MEM BENCH: Read={:.2} GB/s | Write={:.2} GB/s | Copy={:.2} GB/s | L1={:.2}ns | RAM={:.1}ns",
            mem_bench.read_gb_s,
            mem_bench.write_gb_s,
            mem_bench.copy_gb_s,
            mem_bench.l1_latency_ns,
            mem_bench.ram_latency_ns
        );

        let net = {
            let mut nets = state.net_networks.lock().unwrap();
            let mut rates = state.net_rates.lock().unwrap();
            network::collect_network_snapshot(&mut nets, &mut rates)
        };
        assert!(!net.interfaces.is_empty());

        let radar = ai_detector::build_ai_radar(&procs);
        assert!(!radar.accelerators.is_empty());

        let rgb_snap = rgb::collect_rgb_snapshot();
        assert!(!rgb_snap.status_message.is_empty());

        let svcs = services::list_services("system");
        assert!(!svcs.is_empty());
        for s in &svcs {
            assert!(!s.display_name.is_empty());
            assert!(!s.summary.is_empty());
            assert!(!s.category_label.is_empty());
        }
        for s in svcs.iter().filter(|x| x.is_installed).take(12) {
            println!(
                "  SVC [{}] {} ({}) | {} | raw={}",
                s.category_label, s.display_name, s.status_label, s.summary, s.name
            );
        }

        let users_list = users::collect_users_summary(&procs, perf.mem_total_bytes);
        assert!(!users_list.is_empty());

        let installed = startup_scheduler::list_installed_apps();
        let startup = startup_scheduler::list_startup_apps();
        let sched = startup_scheduler::get_scheduler_snapshot();
        let agents = ai_fixer::detect_ai_agents();
        let terminals = ai_fixer::detect_terminals();
        let shells = ai_fixer::detect_shells();
        let tray_st = tray_niri::get_tray_niri_status();
        println!(
            "AI AGENTS: {:?} | TERMINALS: {:?} | SHELLS: {:?} | TRAY/NIRI: is_niri={} de={} sni={:?}",
            agents
                .iter()
                .filter(|a| a.available)
                .map(|a| format!("{}={:?}", a.id, a.path))
                .collect::<Vec<_>>(),
            terminals.iter().map(|t| format!("{}({})", t.id, t.is_default)).collect::<Vec<_>>(),
            shells.iter().map(|s| format!("{}({})", s.id, s.is_default)).collect::<Vec<_>>(),
            tray_st.is_niri,
            tray_st.desktop_env,
            tray_st.sni_host_detected
        );

        println!(
            "OK! Procs={} | PerfDisks={} ({:?}) | DetailDisks={} | InstalledApps={} | StartupApps={} | CronJobs={} | Timers={}",
            procs.len(),
            perf.disks.len(),
            perf.disks.iter().map(|d| format!("{} -> {}", d.name, d.mount_point)).collect::<Vec<_>>(),
            disks_detail.devices.len(),
            installed.len(),
            startup.len(),
            sched.cron_jobs.len(),
            sched.systemd_timers.len()
        );
    }
}
