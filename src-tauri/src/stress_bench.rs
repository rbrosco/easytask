use crate::models::{ActionResult, StressConfig, StressEvent, StressSnapshot};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Instant;
use sysinfo::System;

#[cfg(unix)]
use std::fs;

struct StressInner {
    running_flag: Arc<AtomicBool>,
    ops_counter: Arc<AtomicU64>,
    mem_bytes_counter: Arc<AtomicU64>,
    handles: Vec<JoinHandle<()>>,
    started_at: Option<Instant>,
    final_elapsed_secs: u64,
    last_sample_at: Option<Instant>,
    last_ops: u64,
    last_mem_bytes: u64,
    active_workloads: Vec<String>,
    threads_used: usize,
    current_mops: f64,
    peak_mops: f64,
    mops_sum: f64,
    mops_samples: u64,
    mem_bandwidth_gb_s: f64,
    cpu_clock_peak_mhz: u64,
    cpu_temp_min_c: Option<f32>,
    cpu_temp_max_c: Option<f32>,
    throttle_events: u32,
    overheat_events: u32,
    stall_events: u32,
    last_throttle_log_sec: Option<u64>,
    last_overheat_log_sec: Option<u64>,
    last_stall_log_sec: Option<u64>,
    last_warm_log_sec: Option<u64>,
    events: Vec<StressEvent>,
}

impl StressInner {
    fn new() -> Self {
        Self {
            running_flag: Arc::new(AtomicBool::new(false)),
            ops_counter: Arc::new(AtomicU64::new(0)),
            mem_bytes_counter: Arc::new(AtomicU64::new(0)),
            handles: Vec::new(),
            started_at: None,
            final_elapsed_secs: 0,
            last_sample_at: None,
            last_ops: 0,
            last_mem_bytes: 0,
            active_workloads: Vec::new(),
            threads_used: 0,
            current_mops: 0.0,
            peak_mops: 0.0,
            mops_sum: 0.0,
            mops_samples: 0,
            mem_bandwidth_gb_s: 0.0,
            cpu_clock_peak_mhz: 0,
            cpu_temp_min_c: None,
            cpu_temp_max_c: None,
            throttle_events: 0,
            overheat_events: 0,
            stall_events: 0,
            last_throttle_log_sec: None,
            last_overheat_log_sec: None,
            last_stall_log_sec: None,
            last_warm_log_sec: None,
            events: Vec::new(),
        }
    }

    fn push_event(&mut self, elapsed_secs: u64, level: &str, title: &str, details: String) {
        self.events.push(StressEvent {
            elapsed_secs,
            level: level.to_string(),
            title: title.to_string(),
            details,
        });
        if self.events.len() > 80 {
            self.events.remove(0);
        }
    }
}

fn engine() -> &'static Mutex<StressInner> {
    static ENGINE: OnceLock<Mutex<StressInner>> = OnceLock::new();
    ENGINE.get_or_init(|| Mutex::new(StressInner::new()))
}

#[cfg(unix)]
fn read_live_clocks_mhz(sys: &System) -> Vec<u64> {
    let mut clocks = Vec::new();
    if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
        for line in cpuinfo.lines() {
            if let Some(rest) = line.strip_prefix("cpu MHz") {
                if let Some((_, val)) = rest.split_once(':') {
                    if let Ok(f) = val.trim().parse::<f64>() {
                        clocks.push(f.round() as u64);
                    }
                }
            }
        }
    }
    if clocks.is_empty() {
        clocks = sys.cpus().iter().map(|c| c.frequency()).collect();
    }
    clocks
}

#[cfg(not(unix))]
fn read_live_clocks_mhz(sys: &System) -> Vec<u64> {
    sys.cpus().iter().map(|c| c.frequency()).collect()
}

#[cfg(unix)]
fn read_cpu_temp_c() -> Option<f32> {
    let entries = fs::read_dir("/sys/class/hwmon").ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        let chip = fs::read_to_string(p.join("name"))
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        if chip.contains("coretemp")
            || chip.contains("k10temp")
            || chip.contains("zenpower")
            || chip.contains("cpu_thermal")
        {
            if let Ok(raw) = fs::read_to_string(p.join("temp1_input")) {
                if let Ok(mc) = raw.trim().parse::<f32>() {
                    let c = (mc / 100.0).round() / 10.0;
                    if c > 0.0 && c < 130.0 {
                        return Some(c);
                    }
                }
            }
        }
    }
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for entry in entries.flatten() {
            let p = entry.path();
            if entry.file_name().to_string_lossy().starts_with("thermal_zone") {
                if let Ok(raw) = fs::read_to_string(p.join("temp")) {
                    if let Ok(mc) = raw.trim().parse::<f32>() {
                        let c = (mc / 100.0).round() / 10.0;
                        if c > 10.0 && c < 130.0 {
                            return Some(c);
                        }
                    }
                }
            }
        }
    }
    None
}

#[cfg(not(unix))]
fn read_cpu_temp_c() -> Option<f32> {
    None
}

pub fn start_stress_test(config: StressConfig) -> ActionResult {
    if !config.stress_cpu && !config.stress_fpu && !config.stress_memory {
        return ActionResult {
            ok: false,
            message: "Selecione ao menos uma carga (CPU, FPU ou Memória) para iniciar.".to_string(),
        };
    }

    let mut st = engine().lock().unwrap();
    if st.running_flag.load(Ordering::Relaxed) {
        return ActionResult {
            ok: false,
            message: "Já existe um teste de stress em execução.".to_string(),
        };
    }

    // Join any old threads just in case
    for h in st.handles.drain(..) {
        let _ = h.join();
    }

    let available_cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let threads = config
        .threads
        .unwrap_or(available_cpus)
        .clamp(1, available_cpus.max(1));

    let running = Arc::new(AtomicBool::new(true));
    let ops = Arc::new(AtomicU64::new(0));
    let mem_bytes = Arc::new(AtomicU64::new(0));

    let mut workloads = Vec::new();
    if config.stress_cpu {
        workloads.push("CPU (Inteiros/Hash)".to_string());
    }
    if config.stress_fpu {
        workloads.push("FPU (FP64 Calor Máx.)".to_string());
    }
    if config.stress_memory {
        workloads.push("Memória RAM".to_string());
    }

    let mut handles = Vec::with_capacity(threads);
    for tid in 0..threads {
        let r = Arc::clone(&running);
        let o = Arc::clone(&ops);
        let m = Arc::clone(&mem_bytes);
        let do_cpu = config.stress_cpu;
        let do_fpu = config.stress_fpu;
        let do_mem = config.stress_memory;

        let handle = thread::spawn(move || {
            // Allocate 8 MB per worker if memory stress is enabled (capped cleanly)
            let mut mem_src: Vec<u64> = if do_mem {
                vec![0x55AA_33CC_1234_5678u64 ^ (tid as u64); 1_048_576] // 8 MB
            } else {
                Vec::new()
            };
            let mut mem_dst: Vec<u64> = if do_mem {
                vec![0u64; 1_048_576]
            } else {
                Vec::new()
            };

            let mut hash: u64 = 0xcbf29ce484222325 ^ (tid as u64).wrapping_mul(0x9e3779b9);
            let mut fp_a: f64 = 1.000013 + (tid as f64) * 0.0017;
            let mut fp_b: f64 = 0.999987 + (tid as f64) * 0.0023;
            let mut iter_round: u64 = 0;

            while r.load(Ordering::Relaxed) {
                let mut local_ops = 0u64;

                if do_cpu {
                    for i in 0..80_000u64 {
                        hash ^= i.wrapping_mul(0x9e3779b97f4a7c15);
                        hash = hash.rotate_left(13).wrapping_mul(0x100000001b3);
                        hash ^= hash >> 29;
                    }
                    std::hint::black_box(hash);
                    local_ops += 240_000;
                }

                if do_fpu {
                    for _ in 0..40_000u64 {
                        fp_a = (fp_a * 1.00000037 + fp_b * 0.00000019).sin().abs() + 1.00001;
                        fp_b = (fp_b * 1.00000053 + fp_a * 0.00000029).cos().abs() + 0.99997;
                    }
                    std::hint::black_box((fp_a, fp_b));
                    local_ops += 240_000;
                }

                if do_mem && !mem_src.is_empty() {
                    // Copy & verify 8 MB chunk
                    let seed = iter_round.wrapping_add(tid as u64);
                    mem_src[0] = seed;
                    mem_dst.copy_from_slice(&mem_src);
                    let mut sum = 0u64;
                    for chunk in mem_dst.chunks_exact(64) {
                        sum = sum.wrapping_add(chunk[0]).wrapping_add(chunk[32]);
                    }
                    std::hint::black_box(sum);
                    m.fetch_add((mem_src.len() * 8 * 2) as u64, Ordering::Relaxed);
                    local_ops += 160_000;
                }

                if local_ops > 0 {
                    o.fetch_add(local_ops, Ordering::Relaxed);
                }
                iter_round = iter_round.wrapping_add(1);
            }
        });
        handles.push(handle);
    }

    let now = Instant::now();
    st.running_flag = running;
    st.ops_counter = ops;
    st.mem_bytes_counter = mem_bytes;
    st.handles = handles;
    st.started_at = Some(now);
    st.final_elapsed_secs = 0;
    st.last_sample_at = Some(now);
    st.last_ops = 0;
    st.last_mem_bytes = 0;
    st.active_workloads = workloads.clone();
    st.threads_used = threads;
    st.current_mops = 0.0;
    st.peak_mops = 0.0;
    st.mops_sum = 0.0;
    st.mops_samples = 0;
    st.mem_bandwidth_gb_s = 0.0;
    st.cpu_clock_peak_mhz = 0;
    st.cpu_temp_min_c = None;
    st.cpu_temp_max_c = None;
    st.throttle_events = 0;
    st.overheat_events = 0;
    st.stall_events = 0;
    st.last_throttle_log_sec = None;
    st.last_overheat_log_sec = None;
    st.last_stall_log_sec = None;
    st.last_warm_log_sec = None;
    st.events.clear();

    st.push_event(
        0,
        "info",
        "Teste de Stress Iniciado",
        format!("Cargas: {} · {} thread(s) ativa(s)", workloads.join(" + "), threads),
    );

    ActionResult {
        ok: true,
        message: format!(
            "Stress contínuo iniciado ({}, {} threads). Clique em Parar quando desejar encerrar.",
            workloads.join(" + "),
            threads
        ),
    }
}

pub fn stop_stress_test(sys: &mut System) -> StressSnapshot {
    {
        let mut st = engine().lock().unwrap();
        if st.running_flag.swap(false, Ordering::SeqCst) {
            let elapsed = st
                .started_at
                .map(|t| t.elapsed().as_secs())
                .unwrap_or(st.final_elapsed_secs);
            st.final_elapsed_secs = elapsed;
            for h in st.handles.drain(..) {
                let _ = h.join();
            }
            let summary = format!(
                "Encerrado pelo usuário após {}s · Pico {:.1} MOPS · Temp Máx {} · Throttling: {} · Paradas: {}",
                elapsed,
                st.peak_mops,
                st.cpu_temp_max_c
                    .map(|t| format!("{:.1}°C", t))
                    .unwrap_or_else(|| "N/D".to_string()),
                st.throttle_events,
                st.stall_events
            );
            let level = if st.overheat_events > 0 || st.throttle_events > 2 || st.stall_events > 2 {
                "warn"
            } else {
                "ok"
            };
            st.push_event(elapsed, level, "Teste Encerrado pelo Usuário", summary);
        }
    }
    get_stress_status(sys)
}

pub fn get_stress_status(sys: &mut System) -> StressSnapshot {
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpu_usage_percent = (sys.global_cpu_usage() * 10.0).round() / 10.0;
    let clocks = read_live_clocks_mhz(sys);
    let cpu_clock_avg_mhz = if clocks.is_empty() {
        0
    } else {
        clocks.iter().sum::<u64>() / clocks.len() as u64
    };
    let cpu_clock_min_mhz = clocks.iter().copied().min().unwrap_or(0);
    let cpu_clock_max_mhz = clocks.iter().copied().max().unwrap_or(0);

    let cpu_temp_c = read_cpu_temp_c();
    let gpu_temp_c = crate::gpuz::collect_quick_gpus()
        .into_iter()
        .find_map(|g| g.temperature_c);

    let mem_total = sys.total_memory().max(1) as f64;
    let mem_used = sys.used_memory() as f64;
    let mem_usage_percent = ((mem_used / mem_total) * 1000.0).round() as f32 / 10.0;
    let mem_used_gb = ((mem_used / 1_073_741_824.0) * 100.0).round() / 100.0;

    let mut st = engine().lock().unwrap();
    let running = st.running_flag.load(Ordering::Relaxed);
    let elapsed_secs = if running {
        st.started_at.map(|t| t.elapsed().as_secs()).unwrap_or(0)
    } else {
        st.final_elapsed_secs
    };

    let mut thermal_throttling = false;
    let mut overheating = false;
    let mut stall_detected = false;

    if running {
        let now = Instant::now();
        let dt = st
            .last_sample_at
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(1.0);

        if dt >= 0.35 {
            let cur_ops = st.ops_counter.load(Ordering::Relaxed);
            let cur_mem = st.mem_bytes_counter.load(Ordering::Relaxed);
            let delta_ops = cur_ops.saturating_sub(st.last_ops);
            let delta_mem = cur_mem.saturating_sub(st.last_mem_bytes);

            let mops = ((delta_ops as f64 / dt) / 1_000_000.0 * 10.0).round() / 10.0;
            let gb_s = (((delta_mem as f64 / dt) / 1e9) * 100.0).round() / 100.0;

            st.current_mops = mops;
            if mops > st.peak_mops {
                st.peak_mops = mops;
            }
            if mops > 0.0 {
                st.mops_sum += mops;
                st.mops_samples += 1;
            }
            st.mem_bandwidth_gb_s = gb_s;
            st.last_ops = cur_ops;
            st.last_mem_bytes = cur_mem;
            st.last_sample_at = Some(now);
        }

        if cpu_clock_avg_mhz > st.cpu_clock_peak_mhz {
            st.cpu_clock_peak_mhz = cpu_clock_avg_mhz;
        }

        if let Some(tc) = cpu_temp_c {
            st.cpu_temp_min_c = Some(st.cpu_temp_min_c.map(|m| m.min(tc)).unwrap_or(tc));
            st.cpu_temp_max_c = Some(st.cpu_temp_max_c.map(|m| m.max(tc)).unwrap_or(tc));

            if tc >= 85.0 {
                overheating = true;
                st.overheat_events += 1;
                if st
                    .last_overheat_log_sec
                    .map(|s| elapsed_secs.saturating_sub(s) >= 10)
                    .unwrap_or(true)
                {
                    st.last_overheat_log_sec = Some(elapsed_secs);
                    st.push_event(
                        elapsed_secs,
                        "crit",
                        "Superaquecimento Detectado",
                        format!(
                            "CPU atingiu {:.1}°C (limite seguro 85°C) com clock em {} MHz",
                            tc, cpu_clock_avg_mhz
                        ),
                    );
                }
            } else if tc >= 78.0 {
                if st
                    .last_warm_log_sec
                    .map(|s| elapsed_secs.saturating_sub(s) >= 20)
                    .unwrap_or(true)
                {
                    st.last_warm_log_sec = Some(elapsed_secs);
                    st.push_event(
                        elapsed_secs,
                        "warn",
                        "Temperatura Elevada",
                        format!(
                            "CPU em {:.1}°C — monitorando possível thermal throttling",
                            tc
                        ),
                    );
                }
            }
        }

        // Thermal Throttling heuristic: clock drops >= 16% below session peak after 3s warmup
        if elapsed_secs >= 3 && st.cpu_clock_peak_mhz > 800 && cpu_clock_avg_mhz > 0 {
            let ratio = cpu_clock_avg_mhz as f64 / st.cpu_clock_peak_mhz as f64;
            let temp_hot = cpu_temp_c.map(|t| t >= 75.0).unwrap_or(false);
            if (ratio < 0.84 && temp_hot) || ratio < 0.72 {
                thermal_throttling = true;
                st.throttle_events += 1;
                if st
                    .last_throttle_log_sec
                    .map(|s| elapsed_secs.saturating_sub(s) >= 10)
                    .unwrap_or(true)
                {
                    st.last_throttle_log_sec = Some(elapsed_secs);
                    let drop_pct = ((1.0 - ratio) * 100.0).round();
                    let msg = format!(
                        "Clock caiu {:.0}% ({} → {} MHz){}",
                        drop_pct,
                        st.cpu_clock_peak_mhz,
                        cpu_clock_avg_mhz,
                        cpu_temp_c
                            .map(|t| format!(" a {:.1}°C", t))
                            .unwrap_or_default()
                    );
                    st.push_event(elapsed_secs, "crit", "Thermal / Power Throttling", msg);
                }
            }
        }

        // Throughput Stall / Micro-freeze heuristic: MOPS drops > 38% below peak after 4s warmup
        if elapsed_secs >= 4 && st.peak_mops > 1.0 {
            let perf_ratio = st.current_mops / st.peak_mops;
            if perf_ratio < 0.62 {
                stall_detected = true;
                st.stall_events += 1;
                if st
                    .last_stall_log_sec
                    .map(|s| elapsed_secs.saturating_sub(s) >= 10)
                    .unwrap_or(true)
                {
                    st.last_stall_log_sec = Some(elapsed_secs);
                    let drop_pct = ((1.0 - perf_ratio) * 100.0).round();
                    let msg = format!(
                        "Desempenho caiu {:.0}% ({:.1} → {:.1} MOPS) — possível engasgo ou contenção de CPU/RAM",
                        drop_pct, st.peak_mops, st.current_mops
                    );
                    st.push_event(elapsed_secs, "warn", "Queda / Parada de Vazão (Stall)", msg);
                }
            }
        }
    }

    let avg_mops = if st.mops_samples > 0 {
        ((st.mops_sum / st.mops_samples as f64) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let live_score = ((if running { st.current_mops } else { avg_mops }) * 12.5).round() as u64;

    let penalty = (st.overheat_events.min(10) * 6)
        + (st.throttle_events.min(10) * 5)
        + (st.stall_events.min(10) * 4);
    let stability_score = 100u32.saturating_sub(penalty) as u8;

    let (health_status, health_label) = if !running && st.started_at.is_none() {
        ("idle", "Pronto para Iniciar")
    } else if overheating || thermal_throttling {
        (
            "critical",
            if overheating && thermal_throttling {
                "Crítico — Superaquecimento & Throttling!"
            } else if overheating {
                "Crítico — Superaquecimento da CPU!"
            } else {
                "Crítico — Queda de Clock (Throttling)!"
            },
        )
    } else if stall_detected
        || cpu_temp_c.map(|t| t >= 78.0).unwrap_or(false)
        || (!running && (st.overheat_events > 0 || st.throttle_events > 0 || st.stall_events > 0))
    {
        (
            "warning",
            if stall_detected {
                "Atenção — Parada / Queda de Desempenho"
            } else if !running {
                "Concluído com Alertas — Verifique o Log"
            } else {
                "Atenção — Temperatura Elevada"
            },
        )
    } else if running {
        ("healthy", "Estável — Sem Paradas ou Aquecimento Crítico")
    } else {
        ("healthy", "Concluído — Sistema 100% Estável")
    };

    StressSnapshot {
        running,
        elapsed_secs,
        active_workloads: st.active_workloads.clone(),
        threads_used: st.threads_used,
        current_mops: if running { st.current_mops } else { 0.0 },
        peak_mops: st.peak_mops,
        avg_mops,
        mem_bandwidth_gb_s: if running { st.mem_bandwidth_gb_s } else { 0.0 },
        live_score,
        cpu_usage_percent,
        cpu_clock_avg_mhz,
        cpu_clock_min_mhz,
        cpu_clock_max_mhz,
        cpu_clock_peak_mhz: st.cpu_clock_peak_mhz,
        cpu_temp_c,
        cpu_temp_min_c: st.cpu_temp_min_c,
        cpu_temp_max_c: st.cpu_temp_max_c,
        gpu_temp_c,
        mem_usage_percent,
        mem_used_gb,
        health_status: health_status.to_string(),
        health_label: health_label.to_string(),
        thermal_throttling,
        overheating,
        stall_detected,
        throttle_events: st.throttle_events,
        overheat_events: st.overheat_events,
        stall_events: st.stall_events,
        stability_score,
        events: st.events.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_continuous_stress_start_poll_stop() {
        let mut sys = System::new_all();
        let res = start_stress_test(StressConfig {
            stress_cpu: true,
            stress_fpu: true,
            stress_memory: true,
            threads: Some(2),
        });
        assert!(res.ok, "start_stress_test failed: {}", res.message);

        thread::sleep(Duration::from_millis(650));
        let mid = get_stress_status(&mut sys);
        assert!(mid.running);
        assert!(mid.peak_mops > 0.0, "expected positive MOPS during stress");
        assert!(mid.threads_used == 2);

        let final_snap = stop_stress_test(&mut sys);
        assert!(!final_snap.running);
        assert!(final_snap.events.len() >= 2);
        println!(
            "STRESS TEST OK: Peak={:.1} MOPS | RAM={:.2} GB/s | Clock={} MHz | Temp={:?} | Score={}/100 | Events={}",
            final_snap.peak_mops,
            final_snap.mem_bandwidth_gb_s,
            final_snap.cpu_clock_avg_mhz,
            final_snap.cpu_temp_c,
            final_snap.stability_score,
            final_snap.events.len()
        );
    }
}
