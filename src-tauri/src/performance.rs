use crate::gpuz::collect_quick_gpus;
use crate::models::{CoreUsage, DiskMetric, PerformanceSnapshot};
use crate::processes::collect_processes;
use std::collections::HashMap;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, Networks, System};

#[cfg(unix)]
use std::{fs, path::Path};

pub struct TelemetryRates {
    pub last_tick: Instant,
    pub prev_disk_sectors: HashMap<String, (u64, u64)>,
    pub prev_net_bytes: HashMap<String, (u64, u64)>,
}

impl TelemetryRates {
    pub fn new() -> Self {
        Self {
            last_tick: Instant::now(),
            prev_disk_sectors: read_diskstats(),
            prev_net_bytes: HashMap::new(),
        }
    }
}

pub fn read_diskstats() -> HashMap<String, (u64, u64)> {
    let mut map = HashMap::new();
    #[cfg(unix)]
    if let Ok(content) = fs::read_to_string("/proc/diskstats") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 10 {
                let dev = parts[2].to_string();
                let read_sec = parts[5].parse::<u64>().unwrap_or(0);
                let write_sec = parts[9].parse::<u64>().unwrap_or(0);
                map.insert(dev, (read_sec, write_sec));
            }
        }
    }
    map
}

fn read_proc_stat_counters() -> (u64, u64) {
    #[cfg(unix)]
    {
        let mut ctxt = 0u64;
        let mut intr = 0u64;
        if let Ok(content) = fs::read_to_string("/proc/stat") {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("ctxt ") {
                    ctxt = rest.trim().parse().unwrap_or(0);
                } else if let Some(rest) = line.strip_prefix("intr ") {
                    intr = rest
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(0);
                }
            }
        }
        return (ctxt, intr);
    }
    #[cfg(not(unix))]
    (0, 0)
}

fn read_meminfo_extra() -> (u64, u64, u64) {
    #[cfg(unix)]
    {
        let mut cached = 0u64;
        let mut buffers = 0u64;
        let mut available = 0u64;
        if let Ok(content) = fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("Cached:") {
                    cached = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0)
                        * 1024;
                } else if let Some(rest) = line.strip_prefix("Buffers:") {
                    buffers = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0)
                        * 1024;
                } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                    available = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0)
                        * 1024;
                }
            }
        }
        return (available, cached, buffers);
    }
    #[cfg(not(unix))]
    (0, 0, 0)
}

pub fn read_cpu_temperature() -> Option<f32> {
    #[cfg(unix)]
    {
        if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
            let mut fallback_temp: Option<f32> = None;
            for entry in entries.flatten() {
                let path = entry.path();
                let chip = fs::read_to_string(path.join("name"))
                    .unwrap_or_default()
                    .trim()
                    .to_lowercase();
                let temp_path = path.join("temp1_input");
                if let Ok(raw) = fs::read_to_string(&temp_path) {
                    if let Ok(millic) = raw.trim().parse::<f32>() {
                        let c = millic / 1000.0;
                        if c > 0.0 && c < 130.0 {
                            if chip.contains("coretemp")
                                || chip.contains("k10temp")
                                || chip.contains("zenpower")
                                || chip.contains("cpu")
                            {
                                return Some((c * 10.0).round() / 10.0);
                            }
                            if fallback_temp.is_none() {
                                fallback_temp = Some((c * 10.0).round() / 10.0);
                            }
                        }
                    }
                }
            }
            if fallback_temp.is_some() {
                return fallback_temp;
            }
        }

        if let Ok(raw) = fs::read_to_string("/sys/class/thermal/thermal_zone0/temp") {
            if let Ok(millic) = raw.trim().parse::<f32>() {
                let c = millic / 1000.0;
                if c > 0.0 && c < 130.0 {
                    return Some((c * 10.0).round() / 10.0);
                }
            }
        }
    }
    None
}

#[cfg(unix)]
fn is_ignored_mount(dev: &str, mount: &str, fs: &str) -> bool {
    if !dev.starts_with("/dev/") {
        return true;
    }
    let fs_l = fs.to_lowercase();
    if fs_l.contains("fuse")
        || fs_l == "tmpfs"
        || fs_l == "devtmpfs"
        || fs_l == "overlay"
        || fs_l == "squashfs"
        || fs_l == "autofs"
    {
        return true;
    }
    mount.starts_with("/tmp/")
        || mount.starts_with("/snap")
        || mount.starts_with("/var/lib/docker")
        || mount.starts_with("/run/")
}

#[cfg(unix)]
fn is_physical_block_device(name: &str) -> bool {
    !(name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("sr")
        || name.starts_with("dm-")
        || name.starts_with("fd"))
}

#[cfg(unix)]
fn base_block_device(dev_name: &str) -> String {
    let trimmed = dev_name.trim_start_matches("/dev/");
    if trimmed.starts_with("nvme") || trimmed.starts_with("mmcblk") {
        if let Some(pos) = trimmed.rfind('p') {
            if trimmed[pos + 1..].chars().all(|c| c.is_ascii_digit()) {
                return trimmed[..pos].to_string();
            }
        }
        return trimmed.to_string();
    }
    trimmed.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()
}

pub fn collect_performance(
    sys: &mut System,
    disks: &mut Disks,
    networks: &mut Networks,
    rates: &mut TelemetryRates,
) -> PerformanceSnapshot {
    let elapsed = rates.last_tick.elapsed().as_secs_f64().max(0.2);
    rates.last_tick = Instant::now();

    sys.refresh_cpu_all();
    sys.refresh_memory();
    disks.refresh(true);
    networks.refresh(true);

    let procs = collect_processes(sys);
    let thread_count: u64 = procs.iter().map(|p| p.threads as u64).sum();
    let hung_process_count = procs.iter().filter(|p| p.is_hung).count();
    let ai_process_count = procs.iter().filter(|p| p.is_ai).count();

    let cpus = sys.cpus();
    let mut cores = Vec::with_capacity(cpus.len());
    let mut freq_sum = 0u64;
    for (idx, cpu) in cpus.iter().enumerate() {
        let freq = cpu.frequency();
        freq_sum += freq;
        cores.push(CoreUsage {
            id: idx,
            usage_percent: (cpu.cpu_usage() * 10.0).round() / 10.0,
            frequency_mhz: freq,
        });
    }

    let cpu_avg_freq_mhz = if !cpus.is_empty() {
        freq_sum / cpus.len() as u64
    } else {
        0
    };
    let cpu_brand = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| "CPU".to_string());

    let load = System::load_average();
    let (ctxt, intr) = read_proc_stat_counters();
    let (mem_avail_proc, mem_cached, mem_buffers) = read_meminfo_extra();

    let mem_total = sys.total_memory();
    let mem_available = if mem_avail_proc > 0 {
        mem_avail_proc
    } else {
        sys.available_memory()
    };
    let mem_used = mem_total.saturating_sub(mem_available);
    let mem_percent = if mem_total > 0 {
        ((mem_used as f64 / mem_total as f64) * 100.0) as f32
    } else {
        0.0
    };

    let mut disk_metrics = Vec::new();

    #[cfg(unix)]
    {
        let mut parts_by_phys: HashMap<String, HashMap<String, (String, String, u64, u64, u64)>> =
            HashMap::new();
        for d in disks.list() {
            let dev_name = d.name().to_string_lossy().to_string();
            let mount = d.mount_point().to_string_lossy().to_string();
            let fs_type = d.file_system().to_string_lossy().to_string();
            if is_ignored_mount(&dev_name, &mount, &fs_type) {
                continue;
            }
            let base = base_block_device(&dev_name);
            let total = d.total_space();
            let avail = d.available_space();
            let used = total.saturating_sub(avail);

            let dev_map = parts_by_phys.entry(base).or_default();
            dev_map
                .entry(dev_name)
                .and_modify(|existing| {
                    if mount == "/" || (existing.0 != "/" && mount.len() < existing.0.len()) {
                        existing.0 = mount.clone();
                    }
                })
                .or_insert((mount, fs_type, total, used, avail));
        }

        let curr_diskstats = read_diskstats();
        if let Ok(entries) = fs::read_dir("/sys/block") {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| is_physical_block_device(n))
                .collect();
            names.sort();

            for base_dev in names {
                let block_path = Path::new("/sys/block").join(&base_dev);
                let sectors = fs::read_to_string(block_path.join("size"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .unwrap_or(0);
                if sectors == 0 {
                    continue;
                }
                let phys_total_bytes = sectors * 512;
                let model = fs::read_to_string(block_path.join("device/model"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("/dev/{}", base_dev));
                let removable = fs::read_to_string(block_path.join("removable"))
                    .map(|s| s.trim() == "1")
                    .unwrap_or(false);
                let is_ssd = fs::read_to_string(block_path.join("queue/rotational"))
                    .map(|s| s.trim() == "0")
                    .unwrap_or(true);
                let is_nvme =
                    base_dev.starts_with("nvme") || block_path.join("device/nvme").exists();

                let (r_bps, w_bps) = match (
                    curr_diskstats.get(&base_dev),
                    rates.prev_disk_sectors.get(&base_dev),
                ) {
                    (Some(&(cr, cw)), Some(&(pr, pw))) => {
                        let dr = cr.saturating_sub(pr) * 512;
                        let dw = cw.saturating_sub(pw) * 512;
                        ((dr as f64 / elapsed) as u64, (dw as f64 / elapsed) as u64)
                    }
                    _ => (0, 0),
                };

                let mut used_sum = 0u64;
                let mut avail_sum = 0u64;
                let mut mounted_total_sum = 0u64;
                let mut mounts = Vec::new();
                let mut fs_types = Vec::new();

                if let Some(dev_map) = parts_by_phys.get(&base_dev) {
                    let mut sorted_parts: Vec<_> = dev_map.values().collect();
                    sorted_parts.sort_by(|a, b| a.0.cmp(&b.0));
                    for (mnt, fst, tot, usd, avl) in sorted_parts {
                        mounts.push(mnt.clone());
                        if !fs_types.contains(fst) {
                            fs_types.push(fst.clone());
                        }
                        mounted_total_sum += *tot;
                        used_sum += *usd;
                        avail_sum += *avl;
                    }
                }

                let effective_total = if mounted_total_sum > 0 {
                    mounted_total_sum
                } else {
                    phys_total_bytes
                };
                let usage_pct = if effective_total > 0 && used_sum > 0 {
                    ((used_sum as f64 / effective_total as f64) * 100.0).min(100.0) as f32
                } else {
                    0.0
                };

                let fs_label = if !fs_types.is_empty() {
                    fs_types.join("/")
                } else if removable {
                    "USB".to_string()
                } else {
                    "Não montado".to_string()
                };

                let mount_label = if mounts.is_empty() {
                    format!("{} (Não montado)", base_dev)
                } else {
                    format!("{} ({})", base_dev, mounts.join(", "))
                };

                disk_metrics.push(DiskMetric {
                    name: model,
                    mount_point: mount_label,
                    fs_type: if removable {
                        format!("USB · {}", fs_label)
                    } else {
                        fs_label
                    },
                    total_bytes: phys_total_bytes,
                    used_bytes: used_sum,
                    available_bytes: if avail_sum > 0 {
                        avail_sum
                    } else {
                        phys_total_bytes.saturating_sub(used_sum)
                    },
                    usage_percent: (usage_pct * 10.0).round() / 10.0,
                    read_bytes_per_sec: r_bps,
                    write_bytes_per_sec: w_bps,
                    is_ssd: is_ssd && !removable,
                    is_nvme,
                });
            }
        }
        rates.prev_disk_sectors = curr_diskstats;
    }

    #[cfg(not(unix))]
    {
        for d in disks.list() {
            let total = d.total_space();
            if total == 0 {
                continue;
            }
            let avail = d.available_space();
            let used = total.saturating_sub(avail);
            let usage_pct = ((used as f64 / total as f64) * 100.0) as f32;
            let mount = d.mount_point().to_string_lossy().to_string();
            let vol_name = d.name().to_string_lossy().to_string();
            let is_ssd = matches!(d.kind(), sysinfo::DiskKind::SSD);
            let removable = d.is_removable();
            let fs = d.file_system().to_string_lossy().to_string();
            disk_metrics.push(DiskMetric {
                name: if vol_name.is_empty() {
                    format!("Disco {}", mount)
                } else {
                    vol_name
                },
                mount_point: mount,
                fs_type: if removable {
                    format!("USB · {}", fs)
                } else {
                    fs
                },
                total_bytes: total,
                used_bytes: used,
                available_bytes: avail,
                usage_percent: (usage_pct * 10.0).round() / 10.0,
                read_bytes_per_sec: 0,
                write_bytes_per_sec: 0,
                is_ssd: is_ssd && !removable,
                is_nvme: false,
            });
        }
    }

    let mut total_rx_bps = 0u64;
    let mut total_tx_bps = 0u64;
    for (iface, data) in networks.iter() {
        let rx_total = data.total_received();
        let tx_total = data.total_transmitted();
        if let Some(&(prev_rx, prev_tx)) = rates.prev_net_bytes.get(iface) {
            if iface != "lo" && !iface.to_lowercase().contains("loopback") {
                let drx = rx_total.saturating_sub(prev_rx);
                let dtx = tx_total.saturating_sub(prev_tx);
                total_rx_bps += (drx as f64 / elapsed) as u64;
                total_tx_bps += (dtx as f64 / elapsed) as u64;
            }
        }
        rates.prev_net_bytes.insert(iface.clone(), (rx_total, tx_total));
    }

    let gpus = collect_quick_gpus();
    let cpu_temp_c = read_cpu_temperature();

    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    PerformanceSnapshot {
        timestamp_ms,
        cpu_total_percent: (sys.global_cpu_usage() * 10.0).round() / 10.0,
        cpu_avg_freq_mhz,
        cpu_brand,
        physical_cores: sys.physical_core_count().unwrap_or(cpus.len()),
        logical_cores: cpus.len(),
        cores,
        load_avg_1: (load.one * 100.0).round() / 100.0,
        load_avg_5: (load.five * 100.0).round() / 100.0,
        load_avg_15: (load.fifteen * 100.0).round() / 100.0,
        process_count: procs.len(),
        thread_count,
        uptime_secs: System::uptime(),
        context_switches: ctxt,
        interrupts: intr,
        mem_total_bytes: mem_total,
        mem_used_bytes: mem_used,
        mem_available_bytes: mem_available,
        mem_cached_bytes: mem_cached,
        mem_buffers_bytes: mem_buffers,
        mem_percent: (mem_percent * 10.0).round() / 10.0,
        swap_total_bytes: sys.total_swap(),
        swap_used_bytes: sys.used_swap(),
        disks: disk_metrics,
        gpus,
        net_rx_bytes_per_sec: total_rx_bps,
        net_tx_bytes_per_sec: total_tx_bps,
        cpu_temp_c,
        hung_process_count,
        ai_process_count,
    }
}
