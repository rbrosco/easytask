use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub display_name: String,
    pub app_group: String,
    pub process_role: Option<String>,
    pub description: String,
    pub category: String,
    pub category_label: String,
    pub cmd: String,
    pub user: String,
    pub uid: u32,
    pub status: String,
    pub state_code: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub memory_percent: f32,
    pub disk_read_bytes: u64,
    pub disk_write_bytes: u64,
    pub threads: u32,
    pub nice: i32,
    pub run_time_secs: u64,
    pub is_hung: bool,
    pub hang_reason: Option<String>,
    pub is_ai: bool,
    pub ai_category: Option<String>,
    pub ai_engine: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreUsage {
    pub id: usize,
    pub usage_percent: f32,
    pub frequency_mhz: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskMetric {
    pub name: String,
    pub mount_point: String,
    pub fs_type: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub usage_percent: f32,
    pub read_bytes_per_sec: u64,
    pub write_bytes_per_sec: u64,
    pub is_ssd: bool,
    pub is_nvme: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuQuickMetric {
    pub index: usize,
    pub name: String,
    pub vendor: String,
    pub utilization_percent: Option<f32>,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub temperature_c: Option<f32>,
    pub clock_mhz: Option<u64>,
    pub power_watts: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceSnapshot {
    pub timestamp_ms: u64,
    pub cpu_total_percent: f32,
    pub cpu_avg_freq_mhz: u64,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub cores: Vec<CoreUsage>,
    pub load_avg_1: f64,
    pub load_avg_5: f64,
    pub load_avg_15: f64,
    pub process_count: usize,
    pub thread_count: u64,
    pub uptime_secs: u64,
    pub context_switches: u64,
    pub interrupts: u64,
    pub mem_total_bytes: u64,
    pub mem_used_bytes: u64,
    pub mem_available_bytes: u64,
    pub mem_cached_bytes: u64,
    pub mem_buffers_bytes: u64,
    pub mem_percent: f32,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub disks: Vec<DiskMetric>,
    pub gpus: Vec<GpuQuickMetric>,
    pub net_rx_bytes_per_sec: u64,
    pub net_tx_bytes_per_sec: u64,
    pub cpu_temp_c: Option<f32>,
    pub hung_process_count: usize,
    pub ai_process_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheLevel {
    pub level: String,
    pub cache_type: String,
    pub size: String,
    pub total_size: String,
    pub instances: usize,
    pub ways: String,
    pub line_size: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuVulnerability {
    pub name: String,
    pub status: String, // "Not affected" | "Mitigated" | "Vulnerable"
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryModuleInfo {
    pub slot: String,
    pub capacity_gb: f64,
    pub speed_mhz: u32,
    pub mem_type: String,
    pub manufacturer: String,
    pub part_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuZInfo {
    pub brand: String,
    pub vendor_id: String,
    pub codename_hint: String,
    pub architecture: String,
    pub byte_order: String,
    pub family: String,
    pub model: String,
    pub stepping: String,
    pub microcode: String,
    pub sockets: usize,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub threads_per_core: usize,
    pub smt_active: bool,
    pub turbo_boost_enabled: Option<bool>,
    pub base_clock_mhz: u64,
    pub min_clock_mhz: u64,
    pub max_clock_mhz: u64,
    pub current_clocks_mhz: Vec<u64>,
    pub per_core_usage: Vec<f32>,
    pub temperature_c: Option<f32>,
    pub governor: String,
    pub available_governors: Vec<String>,
    pub energy_preference: String,
    pub driver: String,
    pub virtualization: String,
    pub address_sizes: String,
    pub bogomips: String,
    pub caches: Vec<CacheLevel>,
    pub instruction_sets: Vec<String>,
    pub all_flags: Vec<String>,
    pub vulnerabilities: Vec<CpuVulnerability>,
    pub board_vendor: String,
    pub board_name: String,
    pub board_version: String,
    pub bios_vendor: String,
    pub bios_version: String,
    pub bios_date: String,
    pub bios_release: String,
    pub uefi_boot: bool,
    pub chassis_type: String,
    pub chassis_vendor: String,
    pub system_product: String,
    pub system_vendor: String,
    pub product_family: String,
    pub product_sku: String,
    pub mem_total_gb: f64,
    pub mem_used_gb: f64,
    pub mem_available_gb: f64,
    pub mem_cached_gb: f64,
    pub mem_swap_total_gb: f64,
    pub mem_swap_used_gb: f64,
    pub mem_modules: Vec<MemoryModuleInfo>,
    pub mem_slots_info: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayOutput {
    pub connector: String,
    pub status: String,
    pub enabled: bool,
    pub dpms: String,
    pub current_mode: String,
    pub monitor_name: Option<String>,
    pub available_modes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoCodecSupport {
    pub codec: String,
    pub decode: bool,
    pub encode: bool,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuZInfo {
    pub index: usize,
    pub name: String,
    pub vendor: String,
    pub gpu_type: String,
    pub subsystem_vendor: String,
    pub subsystem_device: String,
    pub pci_slot: String,
    pub pci_id: String,
    pub pci_revision: String,
    pub drm_card: String,
    pub render_node: String,
    pub kernel_driver: String,
    pub driver_version: String,
    pub vbios_version: String,
    pub pcie_link_speed: String,
    pub pcie_link_width: String,
    pub pcie_max_link_speed: String,
    pub pcie_max_link_width: String,
    pub resizable_bar: Option<bool>,
    pub vram_total_mb: Option<u64>,
    pub vram_used_mb: Option<u64>,
    pub shared_vram_mb: Option<u64>,
    pub unified_memory: bool,
    pub gpu_clock_mhz: Option<u64>,
    pub gpu_max_clock_mhz: Option<u64>,
    pub gpu_min_clock_mhz: Option<u64>,
    pub mem_clock_mhz: Option<u64>,
    pub mem_max_clock_mhz: Option<u64>,
    pub utilization_percent: Option<f32>,
    pub mem_utilization_percent: Option<f32>,
    pub temperature_c: Option<f32>,
    pub temp_hotspot_c: Option<f32>,
    pub temp_mem_c: Option<f32>,
    pub voltage_mv: Option<f32>,
    pub fan_speed_percent: Option<f32>,
    pub fan_rpm: Option<u64>,
    pub power_draw_watts: Option<f32>,
    pub power_limit_watts: Option<f32>,
    pub pstate: Option<String>,
    pub direct_rendering: bool,
    pub opengl_version: String,
    pub opengl_renderer: String,
    pub glsl_version: String,
    pub gles_version: String,
    pub vulkan_version: String,
    pub vulkan_driver: String,
    pub vulkan_conformance: String,
    pub vaapi_driver: String,
    pub compute_apis: Vec<String>,
    pub video_codecs: Vec<VideoCodecSupport>,
    pub outputs: Vec<DisplayOutput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorReading {
    pub chip: String,
    pub friendly_chip: String,
    pub label: String,
    pub category: String, // "temperature", "fan", "voltage", "power", "current"
    pub value: f64,
    pub unit: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub critical: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub name: String,
    pub status: String,
    pub capacity_percent: Option<f32>,
    pub power_watts: Option<f32>,
    pub voltage_v: Option<f32>,
    pub health_percent: Option<f32>,
    pub cycle_count: Option<u64>,
    pub technology: String,
    pub manufacturer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PciDevice {
    pub slot: String,
    pub class: String,
    pub vendor: String,
    pub device: String,
    pub driver: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDevice {
    pub bus: String,
    pub device: String,
    pub id: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub card: String,
    pub name: String,
    pub driver: String,
    pub devices: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelModuleInfo {
    pub name: String,
    pub size_kb: u64,
    pub used_by_count: u32,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDeviceInfo {
    pub name: String,
    pub vendor: String,
    pub model: String,
    pub serial: String,
    pub firmware_rev: String,
    pub size_gb: f64,
    pub media_type: String,
    pub transport: String,
    pub logical_block_size: u64,
    pub scheduler: String,
    pub smart_status: String,
    pub temperature_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSummary {
    pub hostname: String,
    pub distro: String,
    pub kernel: String,
    pub kernel_full: String,
    pub arch: String,
    pub boot_mode: String,
    pub init_system: String,
    pub desktop_env: String,
    pub display_server: String,
    pub username: String,
    pub shell: String,
    pub locale: String,
    pub uptime_secs: u64,
    pub boot_time_utc: String,
    pub kernel_cmdline: String,
    pub loaded_modules_count: usize,
    pub cpu_summary: String,
    pub gpu_summary: String,
    pub ram_summary: String,
    pub board_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aida64Snapshot {
    pub system: SystemSummary,
    pub sensors: Vec<SensorReading>,
    pub batteries: Vec<BatteryInfo>,
    pub storage_devices: Vec<StorageDeviceInfo>,
    pub audio_devices: Vec<AudioDeviceInfo>,
    pub pci_devices: Vec<PciDevice>,
    pub usb_devices: Vec<UsbDevice>,
    pub kernel_modules: Vec<KernelModuleInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuBenchmarkResult {
    pub single_core_score: u64,
    pub multi_core_score: u64,
    pub threads_used: usize,
    pub elapsed_ms: u64,
    pub sha_ops_per_sec: u64,
    pub fp64_mflops: f64,
    pub integer_mops: f64,
    pub scaling_efficiency_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryBenchmarkResult {
    pub read_gb_s: f64,
    pub write_gb_s: f64,
    pub copy_gb_s: f64,
    pub l1_latency_ns: f64,
    pub ram_latency_ns: f64,
    pub buffer_mb: usize,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressConfig {
    pub stress_cpu: bool,
    pub stress_fpu: bool,
    pub stress_memory: bool,
    pub threads: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressEvent {
    pub elapsed_secs: u64,
    pub level: String, // "info" | "ok" | "warn" | "crit"
    pub title: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressSnapshot {
    pub running: bool,
    pub elapsed_secs: u64,
    pub active_workloads: Vec<String>,
    pub threads_used: usize,
    pub current_mops: f64,
    pub peak_mops: f64,
    pub avg_mops: f64,
    pub mem_bandwidth_gb_s: f64,
    pub live_score: u64,
    pub cpu_usage_percent: f32,
    pub cpu_clock_avg_mhz: u64,
    pub cpu_clock_min_mhz: u64,
    pub cpu_clock_max_mhz: u64,
    pub cpu_clock_peak_mhz: u64,
    pub cpu_temp_c: Option<f32>,
    pub cpu_temp_min_c: Option<f32>,
    pub cpu_temp_max_c: Option<f32>,
    pub gpu_temp_c: Option<f32>,
    pub mem_usage_percent: f32,
    pub mem_used_gb: f64,
    pub health_status: String, // "idle" | "healthy" | "warning" | "critical"
    pub health_label: String,
    pub thermal_throttling: bool,
    pub overheating: bool,
    pub stall_detected: bool,
    pub throttle_events: u32,
    pub overheat_events: u32,
    pub stall_events: u32,
    pub stability_score: u8,
    pub events: Vec<StressEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub kind: String, // "Ethernet", "Wi-Fi", "Loopback", "VPN", "Virtual"
    pub state: String,
    pub mac: String,
    pub ipv4: Vec<String>,
    pub ipv6: Vec<String>,
    pub mtu: u32,
    pub speed_mbps: Option<i64>,
    pub duplex: String,
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
    pub total_rx_bytes: u64,
    pub total_tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
    pub wifi_ssid: Option<String>,
    pub wifi_signal_dbm: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConnection {
    pub protocol: String,
    pub state: String,
    pub local_addr: String,
    pub local_port: String,
    pub remote_addr: String,
    pub remote_port: String,
    pub pid: Option<u32>,
    pub process_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteEntry {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
    pub metric: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub interfaces: Vec<NetworkInterfaceInfo>,
    pub connections: Vec<NetworkConnection>,
    pub dns_servers: Vec<String>,
    pub default_gateway: String,
    pub routes: Vec<RouteEntry>,
    pub total_rx_per_sec: u64,
    pub total_tx_per_sec: u64,
    pub established_count: usize,
    pub listening_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    pub host: String,
    pub reachable: bool,
    pub packets_sent: u32,
    pub packets_received: u32,
    pub packet_loss_percent: f32,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub raw_output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortCheckResult {
    pub host: String,
    pub port: u16,
    pub open: bool,
    pub latency_ms: u64,
    pub resolved_ips: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiModelInfo {
    pub provider: String,
    pub name: String,
    pub size_gb: Option<f64>,
    pub vram_gb: Option<f64>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAccelerator {
    pub name: String,
    pub kind: String, // "CUDA", "ROCm", "Intel NPU", "Intel GPU / OpenVINO", "CPU AI ISA"
    pub available: bool,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiEndpoint {
    pub name: String,
    pub port: u16,
    pub active: bool,
    pub pid: Option<u32>,
    pub process: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiWorkloadInfo {
    pub pid: u32,
    pub name: String,
    pub engine: String,
    pub category: String,
    pub user: String,
    pub cpu_percent: f32,
    pub memory_mb: f64,
    pub cmd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRadarSnapshot {
    pub has_active_ai: bool,
    pub total_ai_processes: usize,
    pub total_ai_cpu_percent: f32,
    pub total_ai_ram_mb: f64,
    pub workloads: Vec<AiWorkloadInfo>,
    pub loaded_models: Vec<AiModelInfo>,
    pub endpoints: Vec<AiEndpoint>,
    pub accelerators: Vec<AiAccelerator>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RgbDevice {
    pub id: String,
    pub backend: String, // "openrgb" | "sysfs"
    pub index: usize,
    pub name: String,
    pub device_type: String,
    pub description: String,
    pub led_count: usize,
    pub modes: Vec<String>,
    pub active_mode: String,
    pub current_color: String, // "#RRGGBB"
    pub brightness: u8,        // 0-100
    pub max_brightness: u32,
    pub supports_color: bool,
    pub sysfs_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RgbSnapshot {
    pub openrgb_installed: bool,
    pub openrgb_server_running: bool,
    pub devices: Vec<RgbDevice>,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInfo {
    pub name: String,
    pub display_name: String,
    pub summary: String,
    pub category: String,
    pub category_label: String,
    pub is_installed: bool,
    pub load_state: String,
    pub active_state: String,
    pub status_label: String,
    pub sub_state: String,
    pub enabled_state: String,
    pub boot_label: String,
    pub description: String,
    pub scope: String, // "system" | "user"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSessionInfo {
    pub session_id: String,
    pub user: String,
    pub uid: u32,
    pub seat: String,
    pub tty: String,
    pub session_type: String,
    pub state: String,
    pub remote_host: String,
    pub desktop: String,
    pub since: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResourceSummary {
    pub user: String,
    pub uid: u32,
    pub is_logged_in: bool,
    pub sessions: Vec<UserSessionInfo>,
    pub process_count: usize,
    pub ai_process_count: usize,
    pub hung_process_count: usize,
    pub total_cpu_percent: f32,
    pub total_memory_bytes: u64,
    pub memory_percent: f32,
    pub top_processes: Vec<ProcessInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartitionInfo {
    pub device: String,
    pub mount_point: String,
    pub fs_type: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskDeviceDetail {
    pub name: String,        // e.g. "nvme0n1", "sda"
    pub device_path: String, // "/dev/nvme0n1"
    pub model: String,
    pub serial: String,
    pub media_type: String,  // "NVMe SSD", "SATA/Flash SSD", "HDD Mecânico"
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f32,
    pub read_bytes_per_sec: u64,
    pub write_bytes_per_sec: u64,
    pub read_iops: u64,
    pub write_iops: u64,
    pub active_percent: f32,
    pub in_flight_io: u64,
    pub total_read_bytes: u64,
    pub total_write_bytes: u64,
    pub scheduler: String,
    pub temperature_c: Option<f32>,
    pub smart_status: String,
    pub partitions: Vec<PartitionInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisksSnapshot {
    pub devices: Vec<DiskDeviceDetail>,
    pub total_read_per_sec: u64,
    pub total_write_per_sec: u64,
    pub total_capacity_bytes: u64,
    pub total_used_bytes: u64,
    pub top_io_processes: Vec<ProcessInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledAppInfo {
    pub name: String,
    pub exec: String,
    pub comment: String,
    pub categories: String,
    pub desktop_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupAppInfo {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub comment: String,
    pub enabled: bool,
    pub scope: String, // "user" | "system"
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJobInfo {
    pub index: usize,
    pub schedule: String,
    pub command: String,
    pub comment: String,
    pub enabled: bool,
    pub human_schedule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemdTimerInfo {
    pub unit: String,
    pub activates: String,
    pub next_run: String,
    pub left: String,
    pub last_run: String,
    pub scope: String, // "system" | "user"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulerSnapshot {
    pub cron_jobs: Vec<CronJobInfo>,
    pub systemd_timers: Vec<SystemdTimerInfo>,
    pub crontab_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_title: String,
    pub release_notes: String,
    pub release_url: String,
    pub published_at: String,
    pub asset_name: Option<String>,
    pub asset_download_url: Option<String>,
    pub asset_size_bytes: Option<u64>,
    pub running_as_appimage: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiCliAgentInfo {
    pub id: String,       // "agy" | "claude"
    pub name: String,     // "Antigravity CLI (agy)" | "Claude Code (claude)"
    pub binary: String,
    pub path: Option<String>,
    pub available: bool,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemIssueInfo {
    pub id: String,
    pub severity: String, // "crit" | "warn" | "info"
    pub source: String,
    pub title: String,
    pub details: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedToolInfo {
    pub id: String,
    pub name: String,
    pub binary: String,
    pub path: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsSnapshot {
    pub issues: Vec<SystemIssueInfo>,
    pub recent_errors_log: String,
    pub agents: Vec<AiCliAgentInfo>,
    pub terminals: Vec<DetectedToolInfo>,
    pub shells: Vec<DetectedToolInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiFixResult {
    pub ok: bool,
    pub agent_name: String,
    pub mode: String, // "inline" | "terminal"
    pub output: String,
    pub command_preview: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrayNiriStatus {
    pub tray_enabled: bool,
    pub minimize_to_tray: bool,
    pub desktop_env: String,
    pub display_server: String,
    pub is_niri: bool,
    pub niri_config_path: Option<String>,
    pub niri_autostart_enabled: bool,
    pub xdg_autostart_enabled: bool,
    pub sni_host_detected: Option<String>,
    pub app_exec_path: String,
}
