use crate::models::{CacheLevel, CpuZInfo};
use sysinfo::System;

#[cfg(unix)]
use std::{fs, path::Path};

#[cfg(unix)]
fn read_trim(path: &str) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

#[cfg(unix)]
fn read_caches() -> Vec<CacheLevel> {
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
            if !level.is_empty() && !size.is_empty() {
                caches.push(CacheLevel {
                    level: format!("L{}", level),
                    cache_type: match ctype.as_str() {
                        "Data" => "Dados".to_string(),
                        "Instruction" => "Instruções".to_string(),
                        "Unified" => "Unificado".to_string(),
                        _ => ctype,
                    },
                    size,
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

pub fn collect_cpuz(sys: &mut System) -> CpuZInfo {
    sys.refresh_cpu_all();
    sys.refresh_memory();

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
        let driver = {
            let d = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/scaling_driver");
            if d.is_empty() { "N/D".to_string() } else { d }
        };

        let virtualization = if all_flags.iter().any(|f| f == "vmx") {
            "Intel VT-x".to_string()
        } else if all_flags.iter().any(|f| f == "svm") {
            "AMD-V".to_string()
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
            ("fma", "FMA3"),
            ("sha_ni", "SHA"),
            ("bmi1", "BMI1"),
            ("bmi2", "BMI2"),
            ("vmx", "VT-x"),
            ("svm", "AMD-V"),
            ("rdrand", "RDRAND"),
            ("f16c", "F16C"),
        ];
        let mut instruction_sets = Vec::new();
        for (flag, label) in notable {
            if all_flags.iter().any(|f| f == flag) {
                instruction_sets.push(label.to_string());
            }
        }

        let dmi = |file: &str| {
            let v = read_trim(&format!("/sys/devices/virtual/dmi/id/{}", file));
            if v.is_empty() || v == "To Be Filled By O.E.M." || v == "Default string" {
                "N/D".to_string()
            } else {
                v
            }
        };

        let mem_total_gb = (sys.total_memory() as f64 / 1_073_741_824.0 * 100.0).round() / 100.0;
        let mut mem_slots_info = Vec::new();
        if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
            for key in [
                "MemTotal:",
                "SwapTotal:",
                "DirectMap2M:",
                "DirectMap1G:",
                "HugePages_Total:",
            ] {
                if let Some(line) = meminfo.lines().find(|l| l.starts_with(key)) {
                    mem_slots_info.push(line.to_string());
                }
            }
        }

        return CpuZInfo {
            brand: if brand.is_empty() {
                sys.cpus()
                    .first()
                    .map(|c| c.brand().to_string())
                    .unwrap_or_else(|| "CPU Desconhecida".to_string())
            } else {
                brand
            },
            vendor_id: if vendor_id.is_empty() { "N/D".to_string() } else { vendor_id },
            architecture: std::env::consts::ARCH.to_string(),
            family: if family.is_empty() { "-".to_string() } else { family },
            model: if model.is_empty() { "-".to_string() } else { model },
            stepping: if stepping.is_empty() { "-".to_string() } else { stepping },
            microcode: if microcode.is_empty() { "-".to_string() } else { microcode },
            physical_cores: sys.physical_core_count().unwrap_or(sys.cpus().len()),
            logical_cores: sys.cpus().len(),
            base_clock_mhz,
            min_clock_mhz,
            max_clock_mhz,
            current_clocks_mhz,
            governor,
            driver,
            virtualization,
            address_sizes: if address_sizes.is_empty() { "N/D".to_string() } else { address_sizes },
            bogomips: if bogomips.is_empty() { "N/D".to_string() } else { bogomips },
            caches: read_caches(),
            instruction_sets,
            all_flags,
            board_vendor: dmi("board_vendor"),
            board_name: dmi("board_name"),
            board_version: dmi("board_version"),
            bios_vendor: dmi("bios_vendor"),
            bios_version: dmi("bios_version"),
            bios_date: dmi("bios_date"),
            system_product: dmi("product_name"),
            system_vendor: dmi("sys_vendor"),
            mem_total_gb,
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
        let mem_total_gb = (sys.total_memory() as f64 / 1_073_741_824.0 * 100.0).round() / 100.0;

        let script = r#"
            $cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
            $board = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
            $bios = Get-CimInstance Win32_BIOS | Select-Object -First 1
            $cs = Get-CimInstance Win32_ComputerSystem | Select-Object -First 1
            @{
                MaxClock = $cpu.MaxClockSpeed
                L2 = $cpu.L2CacheSize
                L3 = $cpu.L3CacheSize
                Virt = $cpu.VirtualizationFirmwareEnabled
                BoardVendor = $board.Manufacturer
                BoardName = $board.Product
                BoardVer = $board.Version
                BiosVendor = $bios.Manufacturer
                BiosVer = $bios.SMBIOSBIOSVersion
                BiosDate = if ($bios.ReleaseDate) { $bios.ReleaseDate.ToString('yyyy-MM-dd') } else { 'N/D' }
                SysVendor = $cs.Manufacturer
                SysProduct = $cs.Model
            } | ConvertTo-Json -Compress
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
        let mut caches = Vec::new();
        if let Some(l2) = json.get("L2").and_then(|v| v.as_u64()).filter(|&v| v > 0) {
            caches.push(CacheLevel {
                level: "L2".to_string(),
                cache_type: "Unificado".to_string(),
                size: format!("{} KB", l2),
                ways: "-".to_string(),
                line_size: "64 B".to_string(),
            });
        }
        if let Some(l3) = json.get("L3").and_then(|v| v.as_u64()).filter(|&v| v > 0) {
            caches.push(CacheLevel {
                level: "L3".to_string(),
                cache_type: "Unificado".to_string(),
                size: format!("{} KB", l3),
                ways: "-".to_string(),
                line_size: "64 B".to_string(),
            });
        }

        let virt = match json.get("Virt").and_then(|v| v.as_bool()) {
            Some(true) => "Habilitada (VT-x / AMD-V)".to_string(),
            Some(false) => "Desabilitada no BIOS".to_string(),
            None => "N/D".to_string(),
        };

        CpuZInfo {
            brand,
            vendor_id,
            architecture: std::env::consts::ARCH.to_string(),
            family: "-".to_string(),
            model: "-".to_string(),
            stepping: "-".to_string(),
            microcode: "Windows WMI".to_string(),
            physical_cores: sys.physical_core_count().unwrap_or(sys.cpus().len()),
            logical_cores: sys.cpus().len(),
            base_clock_mhz: base_clock,
            min_clock_mhz: 0,
            max_clock_mhz,
            current_clocks_mhz,
            governor: "Windows Power Plan".to_string(),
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
            board_vendor: get_str("BoardVendor"),
            board_name: get_str("BoardName"),
            board_version: get_str("BoardVer"),
            bios_vendor: get_str("BiosVendor"),
            bios_version: get_str("BiosVer"),
            bios_date: get_str("BiosDate"),
            system_product: get_str("SysProduct"),
            system_vendor: get_str("SysVendor"),
            mem_total_gb,
            mem_slots_info: Vec::new(),
        }
    }
}
