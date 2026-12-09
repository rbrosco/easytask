use crate::models::{CacheLevel, CpuZInfo};
#[cfg(unix)]
use crate::models::CpuVulnerability;
#[cfg(target_os = "windows")]
use crate::models::MemoryModuleInfo;
use sysinfo::System;

#[cfg(unix)]
use std::{collections::HashSet, fs, path::Path};

#[cfg(unix)]
fn read_trim(path: &str) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn infer_cpu_codename(vendor: &str, brand: &str, family: &str, model: &str) -> String {
    let v = vendor.to_lowercase();
    let b = brand.to_lowercase();
    let fam: u32 = family.parse().unwrap_or(0);
    let mdl: u32 = model.parse().unwrap_or(0);

    if v.contains("intel") || b.contains("intel") {
        if fam == 6 {
            return match mdl {
                60 | 63 | 69 | 70 => "Haswell (4ª Geração)".to_string(),
                61 | 71 | 79 | 86 => "Broadwell (5ª Geração)".to_string(),
                78 | 94 => "Skylake (6ª Geração)".to_string(),
                142 | 158 => {
                    if b.contains("-7") {
                        "Kaby Lake (7ª Geração)".to_string()
                    } else if b.contains("-8") {
                        "Coffee Lake / Whiskey Lake (8ª Geração)".to_string()
                    } else if b.contains("-9") {
                        "Coffee Lake Refresh (9ª Geração)".to_string()
                    } else {
                        "Kaby / Coffee Lake".to_string()
                    }
                }
                125 | 126 => "Ice Lake (10ª Geração)".to_string(),
                165 | 166 => "Comet Lake (10ª Geração)".to_string(),
                140 | 141 => "Tiger Lake (11ª Geração)".to_string(),
                167 => "Rocket Lake (11ª Geração)".to_string(),
                151 | 154 => "Alder Lake (12ª Geração)".to_string(),
                183 | 186 | 191 => "Raptor Lake (13ª/14ª Geração)".to_string(),
                170 | 172 => "Meteor Lake (Core Ultra 1ª Gen)".to_string(),
                189 => "Lunar Lake (Core Ultra 2ª Gen)".to_string(),
                197 | 198 => "Arrow Lake (Core Ultra 2ª Gen)".to_string(),
                _ => "Intel Core x86-64".to_string(),
            };
        }
        return "Intel x86-64".to_string();
    }

    if v.contains("amd") || b.contains("amd") || b.contains("ryzen") {
        return match fam {
            23 => {
                if mdl == 1 || mdl == 17 {
                    "Zen (Ryzen 1000)".to_string()
                } else if mdl == 8 || mdl == 24 {
                    "Zen+ (Ryzen 2000)".to_string()
                } else {
                    "Zen 2 (Ryzen 3000/4000)".to_string()
                }
            }
            25 => {
                if mdl >= 96 {
                    "Zen 4 (Ryzen 7000/8000)".to_string()
                } else {
                    "Zen 3 (Ryzen 5000/6000)".to_string()
                }
            }
            26 => "Zen 5 (Ryzen 9000 / AI 300)".to_string(),
            _ => "AMD x86-64".to_string(),
        };
    }

    if b.contains("apple") {
        return "Apple Silicon ARM64".to_string();
    }
    std::env::consts::ARCH.to_uppercase()
}

#[cfg(unix)]
fn translate_chassis_type(code: &str) -> String {
    match code.trim() {
        "1" => "Outro".to_string(),
        "3" => "Desktop".to_string(),
        "4" => "Desktop Low-Profile".to_string(),
        "5" => "Pizza Box".to_string(),
        "6" => "Mini Torre".to_string(),
        "7" => "Torre".to_string(),
        "8" => "Portátil".to_string(),
        "9" => "Laptop".to_string(),
        "10" => "Notebook".to_string(),
        "13" => "All-in-One".to_string(),
        "14" => "Sub-Notebook".to_string(),
        "17" | "23" => "Servidor / Rack".to_string(),
        "30" => "Tablet".to_string(),
        "31" => "Conversível (2 em 1)".to_string(),
        "32" => "Destacável".to_string(),
        "35" => "Mini PC".to_string(),
        "" => "N/D".to_string(),
        other => format!("Tipo #{}", other),
    }
}

#[cfg(unix)]
fn parse_size_kb(s: &str) -> Option<u64> {
    let t = s.trim();
    if let Some(num) = t.strip_suffix('K').or_else(|| t.strip_suffix("KB")) {
        num.trim().parse::<u64>().ok()
    } else if let Some(num) = t.strip_suffix('M').or_else(|| t.strip_suffix("MB")) {
        num.trim().parse::<u64>().ok().map(|m| m * 1024)
    } else {
        t.parse::<u64>().ok()
    }
}

#[cfg(unix)]
fn format_cache_kb(kb: u64) -> String {
    if kb >= 1024 && kb % 1024 == 0 {
        format!("{} MB", kb / 1024)
    } else if kb >= 1024 {
        format!("{:.1} MB", kb as f64 / 1024.0)
    } else {
        format!("{} KB", kb)
    }
}

#[cfg(unix)]
fn count_cpu_list(list_str: &str) -> usize {
    let mut count = 0usize;
    for part in list_str.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some((a, b)) = p.split_once('-') {
            if let (Ok(s), Ok(e)) = (a.parse::<usize>(), b.parse::<usize>()) {
                count += e.saturating_sub(s) + 1;
            }
        } else if p.parse::<usize>().is_ok() {
            count += 1;
        }
    }
    count.max(1)
}

#[cfg(unix)]
fn read_caches(logical_cores: usize) -> Vec<CacheLevel> {
    let mut caches = Vec::new();
    let base = Path::new("/sys/devices/system/cpu/cpu0/cache");
    if let Ok(entries) = fs::read_dir(base) {
        let mut indices: Vec<String> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("index") {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        indices.sort();
        for idx in indices {
            let p = base.join(&idx);
            let level = read_trim(&p.join("level").to_string_lossy());
            let ctype = read_trim(&p.join("type").to_string_lossy());
            let size = read_trim(&p.join("size").to_string_lossy());
            let ways = read_trim(&p.join("ways_of_associativity").to_string_lossy());
            let line = read_trim(&p.join("coherency_line_size").to_string_lossy());
            let shared_list = read_trim(&p.join("shared_cpu_list").to_string_lossy());

            if !level.is_empty() && !size.is_empty() {
                let shared_by = count_cpu_list(&shared_list);
                let instances = (logical_cores / shared_by).max(1);
                let per_kb = parse_size_kb(&size).unwrap_or(0);
                let total_size = if per_kb > 0 {
                    format_cache_kb(per_kb * instances as u64)
                } else {
                    size.clone()
                };
                let pretty_size = if per_kb > 0 {
                    format_cache_kb(per_kb)
                } else {
                    size
                };

                caches.push(CacheLevel {
                    level: format!("L{}", level),
                    cache_type: match ctype.as_str() {
                        "Data" => "Dados".to_string(),
                        "Instruction" => "Instruções".to_string(),
                        "Unified" => "Unificado".to_string(),
                        _ => ctype,
                    },
                    size: pretty_size,
                    total_size,
                    instances,
                    ways: if ways.is_empty() {
                        "-".to_string()
                    } else {
                        format!("{}-way", ways)
                    },
                    line_size: if line.is_empty() {
                        "-".to_string()
                    } else {
                        format!("{} B", line)
                    },
                });
            }
        }
    }
    caches
}

#[cfg(unix)]
fn read_vulnerabilities() -> Vec<CpuVulnerability> {
    let mut list = Vec::new();
    let dir = Path::new("/sys/devices/system/cpu/vulnerabilities");
    let Ok(entries) = fs::read_dir(dir) else {
        return list;
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();

    for raw_name in names {
        let details = read_trim(&dir.join(&raw_name).to_string_lossy());
        if details.is_empty() {
            continue;
        }
        let low = details.to_lowercase();
        let status = if low.starts_with("not affected") {
            "Not affected"
        } else if low.starts_with("mitigation") {
            "Mitigated"
        } else if low.starts_with("vulnerable") {
            "Vulnerable"
        } else {
            "Mitigated"
        };

        let pretty_name = match raw_name.as_str() {
            "spectre_v1" => "Spectre v1".to_string(),
            "spectre_v2" => "Spectre v2".to_string(),
            "meltdown" => "Meltdown".to_string(),
            "l1tf" => "L1TF (Foreshadow)".to_string(),
            "mds" => "MDS (ZombieLoad)".to_string(),
            "retbleed" => "Retbleed".to_string(),
            "srbds" => "SRBDS".to_string(),
            "spec_store_bypass" => "Spec Store Bypass (v4)".to_string(),
            "tsx_async_abort" => "TSX Async Abort".to_string(),
            "itlb_multihit" => "iTLB Multihit".to_string(),
            "mmio_stale_data" => "MMIO Stale Data".to_string(),
            "gather_data_sampling" => "Downfall (GDS)".to_string(),
            "reg_file_data_sampling" => "RFDS".to_string(),
            "spec_rstack_overflow" => "SRSO (Inception)".to_string(),
            other => other.replace('_', " "),
        };

        list.push(CpuVulnerability {
            name: pretty_name,
            status: status.to_string(),
            details,
        });
    }
    list
}

#[cfg(unix)]
fn read_cpu_package_temp() -> Option<f32> {
    let entries = fs::read_dir("/sys/class/hwmon").ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        let chip = read_trim(&p.join("name").to_string_lossy()).to_lowercase();
        if chip.contains("coretemp")
            || chip.contains("k10temp")
            || chip.contains("zenpower")
            || chip.contains("cpu_thermal")
        {
            if let Ok(v) = read_trim(&p.join("temp1_input").to_string_lossy()).parse::<f32>() {
                let c = (v / 100.0).round() / 10.0;
                if c > 0.0 && c < 130.0 {
                    return Some(c);
                }
            }
        }
    }
    None
}

pub fn collect_cpuz(sys: &mut System) -> CpuZInfo {
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let per_core_usage: Vec<f32> = sys
        .cpus()
        .iter()
        .map(|c| (c.cpu_usage() * 10.0).round() / 10.0)
        .collect();
    let round2 = |b: u64| ((b as f64 / 1_073_741_824.0) * 100.0).round() / 100.0;

    #[cfg(unix)]
    {
        let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let mut vendor_id = String::new();
        let mut brand = String::new();
        let mut family = String::new();
        let mut model = String::new();
        let mut stepping = String::new();
        let mut microcode = String::new();
        let mut address_sizes = String::new();
        let mut bogomips = String::new();
        let mut all_flags: Vec<String> = Vec::new();
        let mut current_clocks_mhz: Vec<u64> = Vec::new();
        let mut physical_ids: HashSet<String> = HashSet::new();

        for line in cpuinfo.lines() {
            let mut parts = line.splitn(2, ':');
            let key = parts.next().unwrap_or("").trim();
            let val = parts.next().unwrap_or("").trim();
            match key {
                "vendor_id" if vendor_id.is_empty() => vendor_id = val.to_string(),
                "model name" if brand.is_empty() => brand = val.to_string(),
                "cpu family" if family.is_empty() => family = val.to_string(),
                "model" if model.is_empty() => model = val.to_string(),
                "stepping" if stepping.is_empty() => stepping = val.to_string(),
                "microcode" if microcode.is_empty() => microcode = val.to_string(),
                "address sizes" if address_sizes.is_empty() => address_sizes = val.to_string(),
                "bogomips" if bogomips.is_empty() => bogomips = val.to_string(),
                "physical id" => {
                    physical_ids.insert(val.to_string());
                }
                "flags" | "Features" if all_flags.is_empty() => {
                    all_flags = val.split_whitespace().map(|s| s.to_string()).collect();
                }
                "cpu MHz" => {
                    if let Ok(f) = val.parse::<f64>() {
                        current_clocks_mhz.push(f.round() as u64);
                    }
                }
                _ => {}
            }
        }

        if current_clocks_mhz.is_empty() {
            current_clocks_mhz = sys.cpus().iter().map(|c| c.frequency()).collect();
        }

        let min_clock_mhz = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_min_freq")
            .parse::<u64>()
            .map(|khz| khz / 1000)
            .unwrap_or(0);
        let max_clock_mhz = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
            .parse::<u64>()
            .map(|khz| khz / 1000)
            .unwrap_or(0);
        let base_clock_mhz = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/base_frequency")
            .parse::<u64>()
            .map(|khz| khz / 1000)
            .unwrap_or_else(|_| current_clocks_mhz.first().copied().unwrap_or(max_clock_mhz));

        let governor = {
            let g = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor");
            if g.is_empty() { "N/D".to_string() } else { g }
        };
        let available_governors: Vec<String> =
            read_trim("/sys/devices/system/cpu/cpu0/cpufreq/scaling_available_governors")
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();
        let energy_preference = {
            let e = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/energy_performance_preference");
            if e.is_empty() { "N/D".to_string() } else { e }
        };
        let driver = {
            let d = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver");
            if d.is_empty() { "N/D".to_string() } else { d }
        };

        let turbo_boost_enabled = {
            let intel_no_turbo = read_trim("/sys/devices/system/cpu/intel_pstate/no_turbo");
            if !intel_no_turbo.is_empty() {
                Some(intel_no_turbo == "0")
            } else {
                let amd_boost = read_trim("/sys/devices/system/cpu/cpufreq/boost");
                if !amd_boost.is_empty() {
                    Some(amd_boost == "1")
                } else {
                    None
                }
            }
        };

        let physical_cores = sys.physical_core_count().unwrap_or(sys.cpus().len()).max(1);
        let logical_cores = sys.cpus().len().max(1);
        let threads_per_core = (logical_cores / physical_cores).max(1);
        let smt_active = {
            let s = read_trim("/sys/devices/system/cpu/smt/active");
            if !s.is_empty() {
                s == "1"
            } else {
                logical_cores > physical_cores
            }
        };

        let virtualization = if all_flags.iter().any(|f| f == "vmx") {
            "Intel VT-x (Habilitada)".to_string()
        } else if all_flags.iter().any(|f| f == "svm") {
            "AMD-V (Habilitada)".to_string()
        } else {
            "Não detectada".to_string()
        };

        let notable = [
            ("mmx", "MMX"),
            ("sse", "SSE"),
            ("sse2", "SSE2"),
            ("pni", "SSE3"),
            ("ssse3", "SSSE3"),
            ("sse4_1", "SSE4.1"),
            ("sse4_2", "SSE4.2"),
            ("lm", "x86-64"),
            ("aes", "AES-NI"),
            ("avx", "AVX"),
            ("avx2", "AVX2"),
            ("avx512f", "AVX-512"),
            ("avx_vnni", "AVX-VNNI"),
            ("fma", "FMA3"),
            ("sha_ni", "SHA"),
            ("bmi1", "BMI1"),
            ("bmi2", "BMI2"),
            ("vmx", "VT-x"),
            ("svm", "AMD-V"),
            ("rdrand", "RDRAND"),
            ("rdseed", "RDSEED"),
            ("f16c", "F16C"),
            ("popcnt", "POPCNT"),
            ("abm", "ABM"),
            ("adx", "ADX"),
            ("tsx", "TSX"),
            ("hle", "HLE"),
            ("rtm", "RTM"),
        ];
        let mut instruction_sets = Vec::new();
        for (flag, label) in notable {
            if all_flags.iter().any(|f| f == flag) {
                instruction_sets.push(label.to_string());
            }
        }

        let dmi = |file: &str| {
            let v = read_trim(&format!("/sys/devices/virtual/dmi/id/{}", file));
            if v.is_empty() || v == "To Be Filled By O.E.M." || v == "Default string" || v == "None" {
                "N/D".to_string()
            } else {
                v
            }
        };

        let mut mem_slots_info = Vec::new();
        let mut mem_cached_bytes = 0u64;
        if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
            for line in meminfo.lines() {
                if let Some(rest) = line.strip_prefix("Cached:") {
                    if let Some(kb) = rest.split_whitespace().next().and_then(|s| s.parse::<u64>().ok()) {
                        mem_cached_bytes = kb * 1024;
                    }
                }
                for key in [
                    "MemTotal:",
                    "MemAvailable:",
                    "Cached:",
                    "Buffers:",
                    "SwapTotal:",
                    "DirectMap2M:",
                    "DirectMap1G:",
                    "HugePages_Total:",
                    "Hugepagesize:",
                ] {
                    if line.starts_with(key) {
                        mem_slots_info.push(line.to_string());
                    }
                }
            }
        }

        let brand_final = if brand.is_empty() {
            sys.cpus()
                .first()
                .map(|c| c.brand().to_string())
                .unwrap_or_else(|| "CPU Desconhecida".to_string())
        } else {
            brand
        };
        let codename_hint = infer_cpu_codename(&vendor_id, &brand_final, &family, &model);

        return CpuZInfo {
            brand: brand_final,
            vendor_id: if vendor_id.is_empty() { "N/D".to_string() } else { vendor_id },
            codename_hint,
            architecture: std::env::consts::ARCH.to_string(),
            byte_order: if cfg!(target_endian = "little") {
                "Little Endian".to_string()
            } else {
                "Big Endian".to_string()
            },
            family: if family.is_empty() { "-".to_string() } else { family },
            model: if model.is_empty() { "-".to_string() } else { model },
            stepping: if stepping.is_empty() { "-".to_string() } else { stepping },
            microcode: if microcode.is_empty() { "-".to_string() } else { microcode },
            sockets: physical_ids.len().max(1),
            physical_cores,
            logical_cores,
            threads_per_core,
            smt_active,
            turbo_boost_enabled,
            base_clock_mhz,
            min_clock_mhz,
            max_clock_mhz,
            current_clocks_mhz,
            per_core_usage,
            temperature_c: read_cpu_package_temp(),
            governor,
            available_governors,
            energy_preference,
            driver,
            virtualization,
            address_sizes: if address_sizes.is_empty() { "N/D".to_string() } else { address_sizes },
            bogomips: if bogomips.is_empty() { "N/D".to_string() } else { bogomips },
            caches: read_caches(logical_cores),
            instruction_sets,
            all_flags,
            vulnerabilities: read_vulnerabilities(),
            board_vendor: dmi("board_vendor"),
            board_name: dmi("board_name"),
            board_version: dmi("board_version"),
            bios_vendor: dmi("bios_vendor"),
            bios_version: dmi("bios_version"),
            bios_date: dmi("bios_date"),
            bios_release: dmi("bios_release"),
            uefi_boot: Path::new("/sys/firmware/efi").exists(),
            chassis_type: translate_chassis_type(&read_trim("/sys/devices/virtual/dmi/id/chassis_type")),
            chassis_vendor: dmi("chassis_vendor"),
            system_product: dmi("product_name"),
            system_vendor: dmi("sys_vendor"),
            product_family: dmi("product_family"),
            product_sku: dmi("product_sku"),
            mem_total_gb: round2(sys.total_memory()),
            mem_used_gb: round2(sys.used_memory()),
            mem_available_gb: round2(sys.available_memory()),
            mem_cached_gb: round2(mem_cached_bytes),
            mem_swap_total_gb: round2(sys.total_swap()),
            mem_swap_used_gb: round2(sys.used_swap()),
            mem_modules: Vec::new(),
            mem_slots_info,
        };
    }

    #[cfg(target_os = "windows")]
    {
        let current_clocks_mhz: Vec<u64> = sys.cpus().iter().map(|c| c.frequency()).collect();
        let first_cpu = sys.cpus().first();
        let brand = first_cpu
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_else(|| "Windows CPU".to_string());
        let vendor_id = first_cpu
            .map(|c| c.vendor_id().to_string())
            .unwrap_or_else(|| "N/D".to_string());
        let base_clock = current_clocks_mhz.first().copied().unwrap_or(0);

        let script = r#"
            $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
            $board = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
            $bios = Get-CimInstance Win32_BIOS | Select-Object -First 1
            $cs = Get-CimInstance Win32_ComputerSystem | Select-Object -First 1
            $ram = @(Get-CimInstance Win32_PhysicalMemory | Select-Object DeviceLocator, Capacity, ConfiguredClockSpeed, Speed, Manufacturer, PartNumber, SMBIOSMemoryType)
            @{
                MaxClock = $cpu.MaxClockSpeed
                L2 = $cpu.L2CacheSize
                L3 = $cpu.L3CacheSize
                Virt = $cpu.VirtualizationFirmwareEnabled
                Socket = $cpu.SocketDesignation
                BoardVendor = $board.Manufacturer
                BoardName = $board.Product
                BoardVer = $board.Version
                BiosVendor = $bios.Manufacturer
                BiosVer = $bios.SMBIOSBIOSVersion
                BiosDate = if ($bios.ReleaseDate) { $bios.ReleaseDate.ToString('yyyy-MM-dd') } else { 'N/D' }
                SysVendor = $cs.Manufacturer
                SysProduct = $cs.Model
                Modules = $ram
            } | ConvertTo-Json -Depth 4 -Compress
        "#;

        let json: serde_json::Value = crate::cmd_util::run_powershell(script)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(serde_json::Value::Null);

        let get_str = |k: &str| {
            json.get(k)
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "N/D".to_string())
        };

        let max_clock_mhz = json
            .get("MaxClock")
            .and_then(|v| v.as_u64())
            .unwrap_or(base_clock);
        let physical_cores = sys.physical_core_count().unwrap_or(sys.cpus().len()).max(1);
        let logical_cores = sys.cpus().len().max(1);

        let mut caches = Vec::new();
        if let Some(l2) = json.get("L2").and_then(|v| v.as_u64()).filter(|&v| v > 0) {
            caches.push(CacheLevel {
                level: "L2".to_string(),
                cache_type: "Unificado".to_string(),
                size: format!("{} KB", l2),
                total_size: format!("{} KB", l2),
                instances: 1,
                ways: "-".to_string(),
                line_size: "64 B".to_string(),
            });
        }
        if let Some(l3) = json.get("L3").and_then(|v| v.as_u64()).filter(|&v| v > 0) {
            caches.push(CacheLevel {
                level: "L3".to_string(),
                cache_type: "Unificado".to_string(),
                size: format!("{} KB", l3),
                total_size: format!("{} KB", l3),
                instances: 1,
                ways: "-".to_string(),
                line_size: "64 B".to_string(),
            });
        }

        let mut mem_modules = Vec::new();
        if let Some(arr) = json.get("Modules").and_then(|v| v.as_array()) {
            for m in arr {
                let cap_b = m.get("Capacity").and_then(|v| v.as_u64()).unwrap_or(0);
                let speed = m
                    .get("ConfiguredClockSpeed")
                    .or_else(|| m.get("Speed"))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32;
                let mem_type = match m.get("SMBIOSMemoryType").and_then(|v| v.as_u64()).unwrap_or(0) {
                    24 => "DDR3",
                    26 => "DDR4",
                    30 => "LPDDR4",
                    34 => "DDR5",
                    35 => "LPDDR5",
                    _ => "RAM",
                }
                .to_string();
                mem_modules.push(MemoryModuleInfo {
                    slot: m.get("DeviceLocator").and_then(|v| v.as_str()).unwrap_or("DIMM").trim().to_string(),
                    capacity_gb: round2(cap_b),
                    speed_mhz: speed,
                    mem_type,
                    manufacturer: m.get("Manufacturer").and_then(|v| v.as_str()).unwrap_or("N/D").trim().to_string(),
                    part_number: m.get("PartNumber").and_then(|v| v.as_str()).unwrap_or("-").trim().to_string(),
                });
            }
        }

        let virt = match json.get("Virt").and_then(|v| v.as_bool()) {
            Some(true) => "Habilitada (VT-x / AMD-V)".to_string(),
            Some(false) => "Desabilitada no BIOS".to_string(),
            None => "N/D".to_string(),
        };
        let codename_hint = infer_cpu_codename(&vendor_id, &brand, "-", "-");

        CpuZInfo {
            brand,
            vendor_id,
            codename_hint,
            architecture: std::env::consts::ARCH.to_string(),
            byte_order: "Little Endian".to_string(),
            family: "-".to_string(),
            model: "-".to_string(),
            stepping: "-".to_string(),
            microcode: "Windows WMI".to_string(),
            sockets: 1,
            physical_cores,
            logical_cores,
            threads_per_core: (logical_cores / physical_cores).max(1),
            smt_active: logical_cores > physical_cores,
            turbo_boost_enabled: None,
            base_clock_mhz: base_clock,
            min_clock_mhz: 0,
            max_clock_mhz,
            current_clocks_mhz,
            per_core_usage,
            temperature_c: None,
            governor: "Windows Power Plan".to_string(),
            available_governors: Vec::new(),
            energy_preference: "N/D".to_string(),
            driver: "ACPI Processor".to_string(),
            virtualization: virt,
            address_sizes: "64-bit".to_string(),
            bogomips: "-".to_string(),
            caches,
            instruction_sets: vec![
                "x86-64".to_string(),
                "SSE2".to_string(),
                "SSE4.2".to_string(),
                "AVX".to_string(),
                "AVX2".to_string(),
            ],
            all_flags: Vec::new(),
            vulnerabilities: Vec::new(),
            board_vendor: get_str("BoardVendor"),
            board_name: get_str("BoardName"),
            board_version: get_str("BoardVer"),
            bios_vendor: get_str("BiosVendor"),
            bios_version: get_str("BiosVer"),
            bios_date: get_str("BiosDate"),
            bios_release: "N/D".to_string(),
            uefi_boot: true,
            chassis_type: "PC Windows".to_string(),
            chassis_vendor: get_str("SysVendor"),
            system_product: get_str("SysProduct"),
            system_vendor: get_str("SysVendor"),
            product_family: "N/D".to_string(),
            product_sku: "N/D".to_string(),
            mem_total_gb: round2(sys.total_memory()),
            mem_used_gb: round2(sys.used_memory()),
            mem_available_gb: round2(sys.available_memory()),
            mem_cached_gb: 0.0,
            mem_swap_total_gb: round2(sys.total_swap()),
            mem_swap_used_gb: round2(sys.used_swap()),
            mem_modules,
            mem_slots_info: Vec::new(),
        }
    }
}
