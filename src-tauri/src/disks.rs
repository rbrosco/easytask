use crate::cmd_util::hidden_cmd;
use crate::models::{ActionResult, DiskDeviceDetail, DisksSnapshot, PartitionInfo, ProcessInfo};
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;
use sysinfo::Disks;

#[cfg(unix)]
use std::fs;

#[derive(Clone, Copy, Default)]
pub struct DiskStatSample {
    pub read_ios: u64,
    pub read_sectors: u64,
    pub write_ios: u64,
    pub write_sectors: u64,
    pub in_flight: u64,
    pub io_ticks_ms: u64,
}

pub struct DiskDetailState {
    pub last_tick: Instant,
    pub prev_stats: HashMap<String, DiskStatSample>,
}

impl DiskDetailState {
    pub fn new() -> Self {
        Self {
            last_tick: Instant::now(),
            prev_stats: read_full_diskstats(),
        }
    }
}

pub fn read_full_diskstats() -> HashMap<String, DiskStatSample> {
    let mut map = HashMap::new();
    #[cfg(unix)]
    if let Ok(content) = fs::read_to_string("/proc/diskstats") {
        for line in content.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 13 {
                let name = cols[2].to_string();
                let sample = DiskStatSample {
                    read_ios: cols[3].parse().unwrap_or(0),
                    read_sectors: cols[5].parse().unwrap_or(0),
                    write_ios: cols[7].parse().unwrap_or(0),
                    write_sectors: cols[9].parse().unwrap_or(0),
                    in_flight: cols[11].parse().unwrap_or(0),
                    io_ticks_ms: cols[12].parse().unwrap_or(0),
                };
                map.insert(name, sample);
            }
        }
    }
    map
}

#[cfg(unix)]
fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(unix)]
fn base_block_name(dev_path: &str) -> String {
    let trimmed = dev_path.trim_start_matches("/dev/");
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

#[cfg(unix)]
fn read_disk_temp(block_path: &Path) -> Option<f32> {
    let dev_dir = block_path.join("device");
    if let Ok(entries) = fs::read_dir(&dev_dir) {
        for e in entries.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("hwmon") {
                if let Some(raw) = read_trim(&e.path().join("temp1_input")) {
                    if let Ok(mc) = raw.parse::<f32>() {
                        return Some((mc / 100.0).round() / 10.0);
                    }
                }
            }
        }
    }
    if let Ok(entries) = fs::read_dir(dev_dir.join("hwmon")) {
        for e in entries.flatten() {
            if let Some(raw) = read_trim(&e.path().join("temp1_input")) {
                if let Ok(mc) = raw.parse::<f32>() {
                    return Some((mc / 100.0).round() / 10.0);
                }
            }
        }
    }
    None
}

pub fn collect_disks_snapshot(
    sys_disks: &mut Disks,
    state: &mut DiskDetailState,
    processes: &[ProcessInfo],
) -> DisksSnapshot {
    let elapsed_secs = state.last_tick.elapsed().as_secs_f64().max(0.2);
    let elapsed_ms = (elapsed_secs * 1000.0).max(200.0);
    state.last_tick = Instant::now();

    sys_disks.refresh(true);

    let mut devices = Vec::new();
    let mut total_read_per_sec = 0u64;
    let mut total_write_per_sec = 0u64;
    let mut total_capacity_bytes = 0u64;
    let mut total_used_bytes = 0u64;

    #[cfg(unix)]
    {
        let curr_stats = read_full_diskstats();
        let mut parts_by_base: HashMap<String, HashMap<String, (PartitionInfo, Vec<String>)>> =
            HashMap::new();

        for d in sys_disks.list() {
            let dev_str = d.name().to_string_lossy().to_string();
            let mount = d.mount_point().to_string_lossy().to_string();
            let fs_type = d.file_system().to_string_lossy().to_string();
            let fs_l = fs_type.to_lowercase();
            if !dev_str.starts_with("/dev/")
                || fs_l.contains("fuse")
                || fs_l == "tmpfs"
                || fs_l == "devtmpfs"
                || fs_l == "overlay"
                || fs_l == "squashfs"
                || mount.starts_with("/tmp/")
                || mount.starts_with("/snap")
                || mount.starts_with("/run/")
                || mount.starts_with("/var/lib/docker")
            {
                continue;
            }
            let base = base_block_name(&dev_str);
            let total = d.total_space();
            let avail = d.available_space();
            let used = total.saturating_sub(avail);
            let pct = if total > 0 {
                ((used as f64 / total as f64) * 1000.0).round() as f32 / 10.0
            } else {
                0.0
            };

            let by_dev = parts_by_base.entry(base).or_default();
            by_dev
                .entry(dev_str.clone())
                .and_modify(|(part, mounts)| {
                    if !mounts.contains(&mount) {
                        mounts.push(mount.clone());
                    }
                    if mount == "/"
                        || (part.mount_point != "/" && mount.len() < part.mount_point.len())
                    {
                        part.mount_point = mount.clone();
                    }
                })
                .or_insert((
                    PartitionInfo {
                        device: dev_str,
                        mount_point: mount.clone(),
                        fs_type,
                        total_bytes: total,
                        used_bytes: used,
                        available_bytes: avail,
                        usage_percent: pct,
                    },
                    vec![mount],
                ));
        }

        if let Ok(entries) = fs::read_dir("/sys/block") {
            let mut names: Vec<String> = entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| {
                    !(n.starts_with("loop")
                        || n.starts_with("ram")
                        || n.starts_with("zram")
                        || n.starts_with("sr")
                        || n.starts_with("dm-")
                        || n.starts_with("fd"))
                })
                .collect();
            names.sort();

            for name in names {
                let block_path = Path::new("/sys/block").join(&name);
                let sectors = read_trim(&block_path.join("size"))
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0);
                if sectors == 0 {
                    continue;
                }
                let raw_capacity = sectors * 512;
                let removable = read_trim(&block_path.join("removable")).as_deref() == Some("1");
                let rotational = read_trim(&block_path.join("queue/rotational"))
                    .unwrap_or_else(|| "0".to_string());
                let media_type = if removable {
                    "USB / Removível".to_string()
                } else if name.starts_with("nvme") {
                    "NVMe SSD".to_string()
                } else if name.starts_with("mmcblk") {
                    "eMMC / SD".to_string()
                } else if rotational == "0" {
                    "SATA / Flash SSD".to_string()
                } else {
                    "HDD Mecânico".to_string()
                };

                let model = read_trim(&block_path.join("device/model"))
                    .unwrap_or_else(|| name.clone());
                let serial = read_trim(&block_path.join("device/serial"))
                    .unwrap_or_else(|| "N/D".to_string());
                let scheduler = read_trim(&block_path.join("queue/scheduler"))
                    .and_then(|s| {
                        s.split_whitespace()
                            .find(|t| t.starts_with('[') && t.ends_with(']'))
                            .map(|t| t.trim_matches(&['[', ']'][..]).to_string())
                    })
                    .unwrap_or_else(|| "none".to_string());

                let curr = curr_stats.get(&name).copied().unwrap_or_default();
                let prev = state.prev_stats.get(&name).copied().unwrap_or(curr);

                let d_read_bytes = curr.read_sectors.saturating_sub(prev.read_sectors) * 512;
                let d_write_bytes = curr.write_sectors.saturating_sub(prev.write_sectors) * 512;
                let read_bps = (d_read_bytes as f64 / elapsed_secs) as u64;
                let write_bps = (d_write_bytes as f64 / elapsed_secs) as u64;
                let read_iops =
                    (curr.read_ios.saturating_sub(prev.read_ios) as f64 / elapsed_secs) as u64;
                let write_iops =
                    (curr.write_ios.saturating_sub(prev.write_ios) as f64 / elapsed_secs) as u64;
                let d_io_ticks = curr.io_ticks_ms.saturating_sub(prev.io_ticks_ms);
                let active_pct =
                    (((d_io_ticks as f64 / elapsed_ms) * 100.0).clamp(0.0, 100.0) * 10.0).round()
                        as f32
                        / 10.0;

                let mut partitions: Vec<PartitionInfo> = parts_by_base
                    .remove(&name)
                    .map(|m| m.into_values().map(|(p, _)| p).collect())
                    .unwrap_or_default();
                partitions.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));

                let mut dev_used = 0u64;
                let mut mounted_tot = 0u64;
                for p in &partitions {
                    dev_used += p.used_bytes;
                    mounted_tot += p.total_bytes;
                }
                let denom = if mounted_tot > 0 {
                    mounted_tot
                } else {
                    raw_capacity
                };
                let usage_pct = if denom > 0 && dev_used > 0 {
                    (((dev_used as f64 / denom as f64) * 1000.0).min(1000.0).round() as f32) / 10.0
                } else {
                    0.0
                };

                total_read_per_sec += read_bps;
                total_write_per_sec += write_bps;
                total_capacity_bytes += raw_capacity;
                total_used_bytes += dev_used;

                let temp_c = read_disk_temp(&block_path);
                let smart_status = read_trim(&block_path.join("device/state"))
                    .map(|s| format!("Online ({})", s))
                    .unwrap_or_else(|| "Saudável".to_string());

                devices.push(DiskDeviceDetail {
                    name: name.clone(),
                    device_path: format!("/dev/{}", name),
                    model,
                    serial,
                    media_type,
                    total_bytes: raw_capacity,
                    used_bytes: dev_used,
                    usage_percent: usage_pct,
                    read_bytes_per_sec: read_bps,
                    write_bytes_per_sec: write_bps,
                    read_iops,
                    write_iops,
                    active_percent: active_pct,
                    in_flight_io: curr.in_flight,
                    total_read_bytes: curr.read_sectors * 512,
                    total_write_bytes: curr.write_sectors * 512,
                    scheduler,
                    temperature_c: temp_c,
                    smart_status,
                    partitions,
                });
            }
        }
        state.prev_stats = curr_stats;
    }

    #[cfg(not(unix))]
    {
        let _ = (elapsed_secs, elapsed_ms);
        for d in sys_disks.list() {
            let total = d.total_space();
            if total == 0 {
                continue;
            }
            let avail = d.available_space();
            let used = total.saturating_sub(avail);
            let pct = ((used as f64 / total as f64) * 1000.0).round() as f32 / 10.0;
            let mount = d.mount_point().to_string_lossy().to_string();
            let vol = d.name().to_string_lossy().to_string();
            let fs_type = d.file_system().to_string_lossy().to_string();
            let media_type = if d.is_removable() {
                "USB / Removível"
            } else if matches!(d.kind(), sysinfo::DiskKind::SSD) {
                "SSD"
            } else {
                "HDD"
            };
            total_capacity_bytes += total;
            total_used_bytes += used;

            devices.push(DiskDeviceDetail {
                name: mount.trim_end_matches('\\').to_string(),
                device_path: mount.clone(),
                model: if vol.is_empty() {
                    format!("Unidade {}", mount)
                } else {
                    vol
                },
                serial: "N/D".to_string(),
                media_type: media_type.to_string(),
                total_bytes: total,
                used_bytes: used,
                usage_percent: pct,
                read_bytes_per_sec: 0,
                write_bytes_per_sec: 0,
                read_iops: 0,
                write_iops: 0,
                active_percent: 0.0,
                in_flight_io: 0,
                total_read_bytes: 0,
                total_write_bytes: 0,
                scheduler: "NTFS/Windows".to_string(),
                temperature_c: None,
                smart_status: "Online".to_string(),
                partitions: vec![PartitionInfo {
                    device: mount.clone(),
                    mount_point: mount,
                    fs_type,
                    total_bytes: total,
                    used_bytes: used,
                    available_bytes: avail,
                    usage_percent: pct,
                }],
            });
        }
    }

    let mut top_io: Vec<ProcessInfo> = processes
        .iter()
        .filter(|p| p.disk_read_bytes + p.disk_write_bytes > 0)
        .cloned()
        .collect();
    top_io.sort_by(|a, b| {
        (b.disk_read_bytes + b.disk_write_bytes).cmp(&(a.disk_read_bytes + a.disk_write_bytes))
    });
    top_io.truncate(15);

    DisksSnapshot {
        devices,
        total_read_per_sec,
        total_write_per_sec,
        total_capacity_bytes,
        total_used_bytes,
        top_io_processes: top_io,
    }
}

pub fn open_mount_point(path: &str) -> ActionResult {
    let p = Path::new(path);
    if !p.exists() {
        return ActionResult {
            ok: false,
            message: format!("Caminho '{}' não encontrado.", path),
        };
    }

    #[cfg(target_os = "windows")]
    let res = hidden_cmd("explorer")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(not(target_os = "windows"))]
    let res = crate::cmd_util::clean_host_cmd("xdg-open")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    match res {
        Ok(_) => ActionResult {
            ok: true,
            message: format!("Abrindo '{}' no gerenciador de arquivos.", path),
        },
        Err(e) => ActionResult {
            ok: false,
            message: format!("Falha ao abrir '{}': {}", path, e),
        },
    }
}

pub fn sync_filesystems() -> ActionResult {
    #[cfg(unix)]
    {
        match hidden_cmd("sync").status() {
            Ok(st) if st.success() => ActionResult {
                ok: true,
                message: "Buffers de disco sincronizados com sucesso (sync).".to_string(),
            },
            Ok(_) => ActionResult {
                ok: false,
                message: "Comando sync retornou erro.".to_string(),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Falha ao executar sync: {}", e),
            },
        }
    }

    #[cfg(not(unix))]
    ActionResult {
        ok: true,
        message: "No Windows o cache de gravação é gerenciado automaticamente pelo kernel NTFS.".to_string(),
    }
}
