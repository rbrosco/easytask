export type ProcessCategoryId =
  | "apps"
  | "browsers"
  | "dev"
  | "ai"
  | "media"
  | "infra"
  | "background"
  | "system";

export interface ProcessInfo {
  pid: number;
  ppid: number;
  name: string;
  display_name: string;
  app_group: string;
  process_role: string | null;
  description: string;
  category: ProcessCategoryId | string;
  category_label: string;
  cmd: string;
  user: string;
  uid: number;
  status: string;
  state_code: string;
  cpu_percent: number;
  memory_bytes: number;
  memory_percent: number;
  disk_read_bytes: number;
  disk_write_bytes: number;
  threads: number;
  nice: number;
  run_time_secs: number;
  is_hung: boolean;
  hang_reason: string | null;
  is_ai: boolean;
  ai_category: string | null;
  ai_engine: string | null;
}

export interface CoreUsage {
  id: number;
  usage_percent: number;
  frequency_mhz: number;
}

export interface DiskMetric {
  name: string;
  mount_point: string;
  fs_type: string;
  total_bytes: number;
  used_bytes: number;
  available_bytes: number;
  usage_percent: number;
  read_bytes_per_sec: number;
  write_bytes_per_sec: number;
  is_ssd: boolean;
  is_nvme: boolean;
}

export interface GpuQuickMetric {
  index: number;
  name: string;
  vendor: string;
  utilization_percent: number | null;
  vram_used_mb: number | null;
  vram_total_mb: number | null;
  temperature_c: number | null;
  clock_mhz: number | null;
  power_watts: number | null;
}

export interface PerformanceSnapshot {
  timestamp_ms: number;
  cpu_total_percent: number;
  cpu_avg_freq_mhz: number;
  cpu_brand: string;
  physical_cores: number;
  logical_cores: number;
  cores: CoreUsage[];
  load_avg_1: number;
  load_avg_5: number;
  load_avg_15: number;
  process_count: number;
  thread_count: number;
  uptime_secs: number;
  context_switches: number;
  interrupts: number;
  mem_total_bytes: number;
  mem_used_bytes: number;
  mem_available_bytes: number;
  mem_cached_bytes: number;
  mem_buffers_bytes: number;
  mem_percent: number;
  swap_total_bytes: number;
  swap_used_bytes: number;
  disks: DiskMetric[];
  gpus: GpuQuickMetric[];
  net_rx_bytes_per_sec: number;
  net_tx_bytes_per_sec: number;
  cpu_temp_c: number | null;
  hung_process_count: number;
  ai_process_count: number;
}

export interface CacheLevel {
  level: string;
  cache_type: string;
  size: string;
  total_size: string;
  instances: number;
  ways: string;
  line_size: string;
}

export interface CpuVulnerability {
  name: string;
  status: string;
  details: string;
}

export interface MemoryModuleInfo {
  slot: string;
  capacity_gb: number;
  speed_mhz: number;
  mem_type: string;
  manufacturer: string;
  part_number: string;
}

export interface CpuZInfo {
  brand: string;
  vendor_id: string;
  codename_hint: string;
  architecture: string;
  byte_order: string;
  family: string;
  model: string;
  stepping: string;
  microcode: string;
  sockets: number;
  physical_cores: number;
  logical_cores: number;
  threads_per_core: number;
  smt_active: boolean;
  turbo_boost_enabled: boolean | null;
  base_clock_mhz: number;
  min_clock_mhz: number;
  max_clock_mhz: number;
  current_clocks_mhz: number[];
  per_core_usage: number[];
  temperature_c: number | null;
  governor: string;
  available_governors: string[];
  energy_preference: string;
  driver: string;
  virtualization: string;
  address_sizes: string;
  bogomips: string;
  caches: CacheLevel[];
  instruction_sets: string[];
  all_flags: string[];
  vulnerabilities: CpuVulnerability[];
  board_vendor: string;
  board_name: string;
  board_version: string;
  bios_vendor: string;
  bios_version: string;
  bios_date: string;
  bios_release: string;
  uefi_boot: boolean;
  chassis_type: string;
  chassis_vendor: string;
  system_product: string;
  system_vendor: string;
  product_family: string;
  product_sku: string;
  mem_total_gb: number;
  mem_used_gb: number;
  mem_available_gb: number;
  mem_cached_gb: number;
  mem_swap_total_gb: number;
  mem_swap_used_gb: number;
  mem_modules: MemoryModuleInfo[];
  mem_slots_info: string[];
}

export interface DisplayOutput {
  connector: string;
  status: string;
  enabled: boolean;
  dpms: string;
  current_mode: string;
  monitor_name: string | null;
  available_modes: string[];
}

export interface VideoCodecSupport {
  codec: string;
  decode: boolean;
  encode: boolean;
  details: string;
}

export interface GpuZInfo {
  index: number;
  name: string;
  vendor: string;
  gpu_type: string;
  subsystem_vendor: string;
  subsystem_device: string;
  pci_slot: string;
  pci_id: string;
  pci_revision: string;
  drm_card: string;
  render_node: string;
  kernel_driver: string;
  driver_version: string;
  vbios_version: string;
  pcie_link_speed: string;
  pcie_link_width: string;
  pcie_max_link_speed: string;
  pcie_max_link_width: string;
  resizable_bar: boolean | null;
  vram_total_mb: number | null;
  vram_used_mb: number | null;
  shared_vram_mb: number | null;
  unified_memory: boolean;
  gpu_clock_mhz: number | null;
  gpu_max_clock_mhz: number | null;
  gpu_min_clock_mhz: number | null;
  mem_clock_mhz: number | null;
  mem_max_clock_mhz: number | null;
  utilization_percent: number | null;
  mem_utilization_percent: number | null;
  temperature_c: number | null;
  temp_hotspot_c: number | null;
  temp_mem_c: number | null;
  voltage_mv: number | null;
  fan_speed_percent: number | null;
  fan_rpm: number | null;
  power_draw_watts: number | null;
  power_limit_watts: number | null;
  pstate: string | null;
  direct_rendering: boolean;
  opengl_version: string;
  opengl_renderer: string;
  glsl_version: string;
  gles_version: string;
  vulkan_version: string;
  vulkan_driver: string;
  vulkan_conformance: string;
  vaapi_driver: string;
  compute_apis: string[];
  video_codecs: VideoCodecSupport[];
  outputs: DisplayOutput[];
}

export interface SensorReading {
  chip: string;
  friendly_chip: string;
  label: string;
  category: string;
  value: number;
  unit: string;
  min: number | null;
  max: number | null;
  critical: number | null;
}

export interface BatteryInfo {
  name: string;
  status: string;
  capacity_percent: number | null;
  power_watts: number | null;
  voltage_v: number | null;
  health_percent: number | null;
  cycle_count: number | null;
  technology: string;
  manufacturer: string;
}

export interface PciDevice {
  slot: string;
  class: string;
  vendor: string;
  device: string;
  driver: string;
}

export interface UsbDevice {
  bus: string;
  device: string;
  id: string;
  description: string;
}

export interface AudioDeviceInfo {
  card: string;
  name: string;
  driver: string;
  devices: string[];
}

export interface KernelModuleInfo {
  name: string;
  size_kb: number;
  used_by_count: number;
  category: string;
}

export interface StorageDeviceInfo {
  name: string;
  vendor: string;
  model: string;
  serial: string;
  firmware_rev: string;
  size_gb: number;
  media_type: string;
  transport: string;
  logical_block_size: number;
  scheduler: string;
  smart_status: string;
  temperature_c: number | null;
}

export interface SystemSummary {
  hostname: string;
  distro: string;
  kernel: string;
  kernel_full: string;
  arch: string;
  boot_mode: string;
  init_system: string;
  desktop_env: string;
  display_server: string;
  username: string;
  shell: string;
  locale: string;
  uptime_secs: number;
  boot_time_utc: string;
  kernel_cmdline: string;
  loaded_modules_count: number;
  cpu_summary: string;
  gpu_summary: string;
  ram_summary: string;
  board_summary: string;
}

export interface Aida64Snapshot {
  system: SystemSummary;
  sensors: SensorReading[];
  batteries: BatteryInfo[];
  storage_devices: StorageDeviceInfo[];
  audio_devices: AudioDeviceInfo[];
  pci_devices: PciDevice[];
  usb_devices: UsbDevice[];
  kernel_modules: KernelModuleInfo[];
}

export interface CpuBenchmarkResult {
  single_core_score: number;
  multi_core_score: number;
  threads_used: number;
  elapsed_ms: number;
  sha_ops_per_sec: number;
  fp64_mflops: number;
  integer_mops: number;
  scaling_efficiency_pct: number;
}

export interface MemoryBenchmarkResult {
  read_gb_s: number;
  write_gb_s: number;
  copy_gb_s: number;
  l1_latency_ns: number;
  ram_latency_ns: number;
  buffer_mb: number;
  elapsed_ms: number;
}

export interface StressConfig {
  stress_cpu: boolean;
  stress_fpu: boolean;
  stress_memory: boolean;
  threads: number | null;
}

export interface StressEvent {
  elapsed_secs: number;
  level: "info" | "ok" | "warn" | "crit" | string;
  title: string;
  details: string;
}

export interface StressSnapshot {
  running: boolean;
  elapsed_secs: number;
  active_workloads: string[];
  threads_used: number;
  current_mops: number;
  peak_mops: number;
  avg_mops: number;
  mem_bandwidth_gb_s: number;
  live_score: number;
  cpu_usage_percent: number;
  cpu_clock_avg_mhz: number;
  cpu_clock_min_mhz: number;
  cpu_clock_max_mhz: number;
  cpu_clock_peak_mhz: number;
  cpu_temp_c: number | null;
  cpu_temp_min_c: number | null;
  cpu_temp_max_c: number | null;
  gpu_temp_c: number | null;
  mem_usage_percent: number;
  mem_used_gb: number;
  health_status: "idle" | "healthy" | "warning" | "critical" | string;
  health_label: string;
  thermal_throttling: boolean;
  overheating: boolean;
  stall_detected: boolean;
  throttle_events: number;
  overheat_events: number;
  stall_events: number;
  stability_score: number;
  events: StressEvent[];
}

export interface NetworkInterfaceInfo {
  name: string;
  kind: string;
  state: string;
  mac: string;
  ipv4: string[];
  ipv6: string[];
  mtu: number;
  speed_mbps: number | null;
  duplex: string;
  rx_bytes_per_sec: number;
  tx_bytes_per_sec: number;
  total_rx_bytes: number;
  total_tx_bytes: number;
  rx_packets: number;
  tx_packets: number;
  rx_errors: number;
  tx_errors: number;
  wifi_ssid: string | null;
  wifi_signal_dbm: number | null;
}

export interface NetworkConnection {
  protocol: string;
  state: string;
  local_addr: string;
  local_port: string;
  remote_addr: string;
  remote_port: string;
  pid: number | null;
  process_name: string;
}

export interface RouteEntry {
  destination: string;
  gateway: string;
  interface: string;
  metric: string;
}

export interface NetworkSnapshot {
  interfaces: NetworkInterfaceInfo[];
  connections: NetworkConnection[];
  dns_servers: string[];
  default_gateway: string;
  routes: RouteEntry[];
  total_rx_per_sec: number;
  total_tx_per_sec: number;
  established_count: number;
  listening_count: number;
}

export interface PingResult {
  host: string;
  reachable: boolean;
  packets_sent: number;
  packets_received: number;
  packet_loss_percent: number;
  min_ms: number | null;
  avg_ms: number | null;
  max_ms: number | null;
  raw_output: string;
}

export interface PortCheckResult {
  host: string;
  port: number;
  open: boolean;
  latency_ms: number;
  resolved_ips: string[];
  message: string;
}

export interface AiModelInfo {
  provider: string;
  name: string;
  size_gb: number | null;
  vram_gb: number | null;
  status: string;
}

export interface AiAccelerator {
  name: string;
  kind: string;
  available: boolean;
  details: string;
}

export interface AiEndpoint {
  name: string;
  port: number;
  active: boolean;
  pid: number | null;
  process: string;
}

export interface AiWorkloadInfo {
  pid: number;
  name: string;
  engine: string;
  category: string;
  user: string;
  cpu_percent: number;
  memory_mb: number;
  cmd: string;
}

export interface AiRadarSnapshot {
  has_active_ai: boolean;
  total_ai_processes: number;
  total_ai_cpu_percent: number;
  total_ai_ram_mb: number;
  workloads: AiWorkloadInfo[];
  loaded_models: AiModelInfo[];
  endpoints: AiEndpoint[];
  accelerators: AiAccelerator[];
}

export interface RgbDevice {
  id: string;
  backend: string;
  index: number;
  name: string;
  device_type: string;
  description: string;
  led_count: number;
  modes: string[];
  active_mode: string;
  current_color: string;
  brightness: number;
  max_brightness: number;
  supports_color: boolean;
  sysfs_path: string | null;
}

export interface RgbSnapshot {
  openrgb_installed: boolean;
  openrgb_server_running: boolean;
  devices: RgbDevice[];
  status_message: string;
}

export interface ServiceInfo {
  name: string;
  display_name: string;
  summary: string;
  category: string;
  category_label: string;
  is_installed: boolean;
  load_state: string;
  active_state: string;
  status_label: string;
  sub_state: string;
  enabled_state: string;
  boot_label: string;
  description: string;
  scope: string;
}

export interface UserSessionInfo {
  session_id: string;
  user: string;
  uid: number;
  seat: string;
  tty: string;
  session_type: string;
  state: string;
  remote_host: string;
  desktop: string;
  since: string;
}

export interface UserResourceSummary {
  user: string;
  uid: number;
  is_logged_in: boolean;
  sessions: UserSessionInfo[];
  process_count: number;
  ai_process_count: number;
  hung_process_count: number;
  total_cpu_percent: number;
  total_memory_bytes: number;
  memory_percent: number;
  top_processes: ProcessInfo[];
}

export interface ActionResult {
  ok: boolean;
  message: string;
}

export interface PartitionInfo {
  device: string;
  mount_point: string;
  fs_type: string;
  total_bytes: number;
  used_bytes: number;
  available_bytes: number;
  usage_percent: number;
}

export interface DiskDeviceDetail {
  name: string;
  device_path: string;
  model: string;
  serial: string;
  media_type: string;
  total_bytes: number;
  used_bytes: number;
  usage_percent: number;
  read_bytes_per_sec: number;
  write_bytes_per_sec: number;
  read_iops: number;
  write_iops: number;
  active_percent: number;
  in_flight_io: number;
  total_read_bytes: number;
  total_write_bytes: number;
  scheduler: string;
  temperature_c: number | null;
  smart_status: string;
  partitions: PartitionInfo[];
}

export interface DisksSnapshot {
  devices: DiskDeviceDetail[];
  total_read_per_sec: number;
  total_write_per_sec: number;
  total_capacity_bytes: number;
  total_used_bytes: number;
  top_io_processes: ProcessInfo[];
}

export interface InstalledAppInfo {
  name: string;
  exec: string;
  comment: string;
  categories: string;
  desktop_file: string;
}

export interface StartupAppInfo {
  id: string;
  name: string;
  exec: string;
  comment: string;
  enabled: boolean;
  scope: string;
  path: string;
}

export interface CronJobInfo {
  index: number;
  schedule: string;
  command: string;
  comment: string;
  enabled: boolean;
  human_schedule: string;
}

export interface SystemdTimerInfo {
  unit: string;
  activates: string;
  next_run: string;
  left: string;
  last_run: string;
  scope: string;
}

export interface SchedulerSnapshot {
  cron_jobs: CronJobInfo[];
  systemd_timers: SystemdTimerInfo[];
  crontab_available: boolean;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_title: string;
  release_notes: string;
  release_url: string;
  published_at: string;
  asset_name: string | null;
  asset_download_url: string | null;
  asset_size_bytes: number | null;
  running_as_appimage: boolean;
  error: string | null;
}

export interface AiCliAgentInfo {
  id: string;
  name: string;
  binary: string;
  path: string | null;
  available: boolean;
  version: string;
}

export interface SystemIssueInfo {
  id: string;
  severity: "crit" | "warn" | "info" | string;
  source: string;
  title: string;
  details: string;
  timestamp: string;
}

export interface DetectedToolInfo {
  id: string;
  name: string;
  binary: string;
  path: string;
  is_default: boolean;
}

export interface DiagnosticsSnapshot {
  issues: SystemIssueInfo[];
  recent_errors_log: string;
  agents: AiCliAgentInfo[];
  terminals: DetectedToolInfo[];
  shells: DetectedToolInfo[];
}

export interface AiFixResult {
  ok: boolean;
  agent_name: string;
  mode: string;
  output: string;
  command_preview: string;
}

export interface TrayNiriStatus {
  tray_enabled: boolean;
  minimize_to_tray: boolean;
  desktop_env: string;
  display_server: string;
  is_niri: boolean;
  niri_config_path: string | null;
  niri_autostart_enabled: boolean;
  xdg_autostart_enabled: boolean;
  sni_host_detected: string | null;
  app_exec_path: string;
}

export type NavTab =
  | "processes"
  | "performance"
  | "disks"
  | "startup"
  | "cpuz"
  | "gpuz"
  | "aida64"
  | "network"
  | "ai"
  | "rgb"
  | "services"
  | "users"
  | "aifixer"
  | "settings";
