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
    pub ways: String,
    pub line_size: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuZInfo {
    pub brand: String,
    pub vendor_id: String,
    pub architecture: String,
    pub family: String,
    pub model: String,
    pub stepping: String,
    pub microcode: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub base_clock_mhz: u64,
    pub min_clock_mhz: u64,
    pub max_clock_mhz: u64,
    pub current_clocks_mhz: Vec<u64>,
    pub governor: String,
    pub driver: String,
    pub virtualization: String,
    pub address_sizes: String,
    pub bogomips: String,
    pub caches: Vec<CacheLevel>,
    pub instruction_sets: Vec<String>,
    pub all_flags: Vec<String>,
    pub board_vendor: String,
    pub board_name: String,
    pub board_version: String,
    pub bios_vendor: String,
    pub bios_version: String,
    pub bios_date: String,
    pub system_product: String,
    pub system_vendor: String,
    pub mem_total_gb: f64,
    pub mem_slots_info: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayOutput {
    pub connector: String,
    pub status: String,
    pub enabled: bool,
    pub current_mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuZInfo {
    pub index: usize,
    pub name: String,
    pub vendor: String,
    pub pci_slot: String,
    pub pci_id: String,
    pub kernel_driver: String,
    pub driver_version: String,
    pub vbios_version: String,
    pub pcie_link_speed: String,
    pub pcie_link_width: String,
    pub vram_total_mb: Option<u64>,
    pub vram_used_mb: Option<u64>,
    pub gpu_clock_mhz: Option<u64>,
    pub gpu_max_clock_mhz: Option<u64>,
    pub gpu_min_clock_mhz: Option<u64>,
    pub mem_clock_mhz: Option<u64>,
    pub utilization_percent: Option<f32>,
    pub temperature_c: Option<f32>,
    pub fan_speed_percent: Option<f32>,
    pub fan_rpm: Option<u64>,
    pub power_draw_watts: Option<f32>,
    pub power_limit_watts: Option<f32>,
    pub compute_apis: Vec<String>,
    pub outputs: Vec<DisplayOutput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorReading {
    pub chip: String,
    pub label: String,
    pub category: String, // "temperature", "fan", "voltage", "power", "current"
    pub value: f64,
    pub unit: String,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDevice {
    pub bus: String,
    pub device: String,
    pub id: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageDeviceInfo {
    pub name: String,
    pub model: String,
    pub serial: String,
    pub size_gb: f64,
    pub media_type: String,
    pub scheduler: String,
    pub smart_status: String,
    pub temperature_c: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSummary {
    pub hostname: String,
    pub distro: String,
    pub kernel: String,
    pub arch: String,
    pub desktop_env: String,
    pub display_server: String,
    pub uptime_secs: u64,
    pub boot_time_utc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aida64Snapshot {
    pub system: SystemSummary,
    pub sensors: Vec<SensorReading>,
    pub batteries: Vec<BatteryInfo>,
    pub storage_devices: Vec<StorageDeviceInfo>,
    pub pci_devices: Vec<PciDevice>,
    pub usb_devices: Vec<UsbDevice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuBenchmarkResult {
    pub single_core_score: u64,
    pub multi_core_score: u64,
    pub threads_used: usize,
    pub elapsed_ms: u64,
    pub sha_ops_per_sec: u64,
    pub fp64_mflops: f64,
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
