import { invoke } from "@tauri-apps/api/core";
import type {
  ActionResult,
  Aida64Snapshot,
  AiFixResult,
  AiRadarSnapshot,
  CpuBenchmarkResult,
  CpuZInfo,
  DiagnosticsSnapshot,
  DisksSnapshot,
  GpuZInfo,
  InstalledAppInfo,
  MemoryBenchmarkResult,
  NetworkSnapshot,
  PerformanceSnapshot,
  PingResult,
  PortCheckResult,
  ProcessInfo,
  RgbSnapshot,
  SchedulerSnapshot,
  ServiceInfo,
  StartupAppInfo,
  StressConfig,
  StressSnapshot,
  TrayNiriStatus,
  UpdateCheckResult,
  UserResourceSummary,
} from "./types";

export const api = {
  getProcesses: () => invoke<ProcessInfo[]>("get_processes"),
  killProcess: (pid: number, force: boolean) =>
    invoke<ActionResult>("kill_process", { pid, force }),
  killProcessTree: (pid: number, force: boolean) =>
    invoke<ActionResult>("kill_process_tree", { pid, force }),
  suspendResumeProcess: (pid: number, suspend: boolean) =>
    invoke<ActionResult>("suspend_resume_process", { pid, suspend }),
  setProcessPriority: (pid: number, nice: number) =>
    invoke<ActionResult>("set_process_priority", { pid, nice }),
  killAllHung: () => invoke<ActionResult>("kill_all_hung"),
  killProcessesBatch: (pids: number[], force: boolean) =>
    invoke<ActionResult>("kill_processes_batch", { pids, force }),

  getPerformance: () => invoke<PerformanceSnapshot>("get_performance"),
  getCpuZ: () => invoke<CpuZInfo>("get_cpuz"),
  getGpuZ: () => invoke<GpuZInfo[]>("get_gpuz"),
  getAida64: () => invoke<Aida64Snapshot>("get_aida64"),
  runCpuBenchmark: () => invoke<CpuBenchmarkResult>("run_cpu_benchmark"),
  runMemoryBenchmark: () => invoke<MemoryBenchmarkResult>("run_memory_benchmark"),
  startStressTest: (config: StressConfig) =>
    invoke<ActionResult>("start_stress_test", { config }),
  stopStressTest: () => invoke<StressSnapshot>("stop_stress_test"),
  getStressStatus: () => invoke<StressSnapshot>("get_stress_status"),

  getNetwork: () => invoke<NetworkSnapshot>("get_network"),
  pingHost: (host: string) => invoke<PingResult>("ping_host", { host }),
  checkPort: (host: string, port: number) =>
    invoke<PortCheckResult>("check_port", { host, port }),

  getAiRadar: () => invoke<AiRadarSnapshot>("get_ai_radar"),

  getRgbDevices: () => invoke<RgbSnapshot>("get_rgb_devices"),
  applyRgb: (
    deviceId: string,
    colorHex: string,
    mode: string,
    brightness: number
  ) =>
    invoke<ActionResult>("apply_rgb", {
      deviceId,
      colorHex,
      mode,
      brightness,
    }),
  startOpenRgbServer: () => invoke<ActionResult>("start_openrgb_server"),

  getServices: (scope: "system" | "user") =>
    invoke<ServiceInfo[]>("get_services", { scope }),
  controlService: (
    unit: string,
    action: "start" | "stop" | "restart" | "reload" | "enable" | "disable",
    scope: "system" | "user"
  ) => invoke<ActionResult>("control_service", { unit, action, scope }),
  getServiceLogs: (unit: string, scope: "system" | "user") =>
    invoke<string>("get_service_logs", { unit, scope }),

  getUsers: () => invoke<UserResourceSummary[]>("get_users"),
  terminateSession: (sessionId: string) =>
    invoke<ActionResult>("terminate_session", { sessionId }),

  getDisksDetail: () => invoke<DisksSnapshot>("get_disks_detail"),
  openMountPoint: (path: string) =>
    invoke<ActionResult>("open_mount_point", { path }),
  syncFilesystems: () => invoke<ActionResult>("sync_filesystems"),

  launchApplication: (command: string, workdir: string | null, asRoot: boolean) =>
    invoke<ActionResult>("launch_application", { command, workdir, asRoot }),
  getInstalledApps: () => invoke<InstalledAppInfo[]>("get_installed_apps"),
  getStartupApps: () => invoke<StartupAppInfo[]>("get_startup_apps"),
  toggleStartupApp: (id: string, enabled: boolean) =>
    invoke<ActionResult>("toggle_startup_app", { id, enabled }),
  addStartupApp: (name: string, exec: string, comment: string) =>
    invoke<ActionResult>("add_startup_app", { name, exec, comment }),
  removeStartupApp: (id: string) =>
    invoke<ActionResult>("remove_startup_app", { id }),

  getScheduler: () => invoke<SchedulerSnapshot>("get_scheduler"),
  addCronJob: (schedule: string, command: string, comment: string) =>
    invoke<ActionResult>("add_cron_job", { schedule, command, comment }),
  toggleCronJob: (index: number) =>
    invoke<ActionResult>("toggle_cron_job", { index }),
  removeCronJob: (index: number) =>
    invoke<ActionResult>("remove_cron_job", { index }),

  // Updates
  checkForUpdates: () => invoke<UpdateCheckResult>("check_for_updates"),
  downloadAndApplyUpdate: (downloadUrl: string, assetName: string) =>
    invoke<ActionResult>("download_and_apply_update", {
      downloadUrl,
      assetName,
    }),
  openUrlInBrowser: (url: string) =>
    invoke<ActionResult>("open_url_in_browser", { url }),
  restartApplication: () => invoke<ActionResult>("restart_application"),

  // AI Troubleshooter (agy / claude / ollama / bash)
  getSystemDiagnostics: () =>
    invoke<DiagnosticsSnapshot>("get_system_diagnostics"),
  runAiFix: (params: {
    agentId: string;
    customBinary: string | null;
    terminalId: string | null;
    shellId: string | null;
    mode: "inline" | "terminal" | "shell";
    issueTitle: string;
    issueDetails: string;
    userNote: string;
  }) => invoke<AiFixResult>("run_ai_fix", params),

  // System Tray & Niri
  getTrayNiriStatus: () => invoke<TrayNiriStatus>("get_tray_niri_status"),
  setTrayEnabled: (enabled: boolean) =>
    invoke<ActionResult>("set_tray_enabled", { enabled }),
  hideToTray: () => invoke<ActionResult>("hide_to_tray"),
  setMinimizeToTray: (enabled: boolean) =>
    invoke<ActionResult>("set_minimize_to_tray", { enabled }),
  toggleNiriAutostart: (enable: boolean) =>
    invoke<ActionResult>("toggle_niri_autostart", { enable }),
  toggleXdgAutostart: (enable: boolean) =>
    invoke<ActionResult>("toggle_xdg_autostart", { enable }),
};
