use crate::models::{AiAccelerator, AiEndpoint, AiModelInfo, AiRadarSnapshot, AiWorkloadInfo, ProcessInfo};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

struct AiSignature {
    pattern: &'static str,
    engine: &'static str,
    category: &'static str,
}

const AI_SIGNATURES: &[AiSignature] = &[
    // Local LLM engines & servers
    AiSignature { pattern: "ollama", engine: "Ollama", category: "LLM Local" },
    AiSignature { pattern: "llama-server", engine: "llama.cpp Server", category: "LLM Local" },
    AiSignature { pattern: "llama-cli", engine: "llama.cpp", category: "LLM Local" },
    AiSignature { pattern: "llamafile", engine: "Llamafile", category: "LLM Local" },
    AiSignature { pattern: "vllm", engine: "vLLM", category: "LLM Serving" },
    AiSignature { pattern: "lm-studio", engine: "LM Studio", category: "LLM Local" },
    AiSignature { pattern: "lmstudio", engine: "LM Studio", category: "LLM Local" },
    AiSignature { pattern: "local-ai", engine: "LocalAI", category: "LLM Serving" },
    AiSignature { pattern: "koboldcpp", engine: "KoboldCpp", category: "LLM Local" },
    AiSignature { pattern: "gpt4all", engine: "GPT4All", category: "LLM Local" },
    AiSignature { pattern: "tabby", engine: "TabbyML", category: "Code AI" },
    AiSignature { pattern: "text-generation", engine: "TGI / WebUI", category: "LLM Serving" },
    AiSignature { pattern: "open-webui", engine: "Open WebUI", category: "Interface IA" },
    AiSignature { pattern: "anythingllm", engine: "AnythingLLM", category: "RAG / LLM" },
    AiSignature { pattern: "jan-app", engine: "Jan AI", category: "LLM Local" },
    AiSignature { pattern: "exllamav2", engine: "ExLlamaV2", category: "LLM Local" },
    AiSignature { pattern: "sglang", engine: "SGLang", category: "LLM Serving" },
    // Image / Audio / Video AI
    AiSignature { pattern: "comfyui", engine: "ComfyUI", category: "IA Generativa (Imagem)" },
    AiSignature { pattern: "stable-diffusion", engine: "Stable Diffusion", category: "IA Generativa (Imagem)" },
    AiSignature { pattern: "automatic1111", engine: "Automatic1111", category: "IA Generativa (Imagem)" },
    AiSignature { pattern: "fooocus", engine: "Fooocus", category: "IA Generativa (Imagem)" },
    AiSignature { pattern: "whisper", engine: "Whisper", category: "IA Áudio / STT" },
    AiSignature { pattern: "voxtype", engine: "Voxtype (STT IA)", category: "IA Áudio / STT" },
    AiSignature { pattern: "piper", engine: "Piper TTS", category: "IA Áudio / TTS" },
    AiSignature { pattern: "diffusers", engine: "Diffusers", category: "IA Generativa" },
    // ML / DL Frameworks
    AiSignature { pattern: "pytorch", engine: "PyTorch", category: "Framework ML" },
    AiSignature { pattern: "torchrun", engine: "PyTorch Distributed", category: "Treinamento ML" },
    AiSignature { pattern: "tensorflow", engine: "TensorFlow", category: "Framework ML" },
    AiSignature { pattern: "onnxruntime", engine: "ONNX Runtime", category: "Inferência ML" },
    AiSignature { pattern: "openvino", engine: "Intel OpenVINO", category: "Inferência ML" },
    AiSignature { pattern: "tensorrt", engine: "NVIDIA TensorRT", category: "Inferência ML" },
    AiSignature { pattern: "transformers", engine: "HuggingFace", category: "Framework ML" },
    AiSignature { pattern: "deepspeed", engine: "DeepSpeed", category: "Treinamento ML" },
    AiSignature { pattern: "ray::", engine: "Ray AI", category: "Compute ML" },
    AiSignature { pattern: "tritonserver", engine: "NVIDIA Triton", category: "Inferência ML" },
    // AI Coding Assistants & Agents
    AiSignature { pattern: "antigravity", engine: "Antigravity AI", category: "Agente de IA" },
    AiSignature { pattern: "claude", engine: "Claude AI / Code", category: "Agente de IA" },
    AiSignature { pattern: "copilot", engine: "GitHub Copilot", category: "Assistente de IA" },
    AiSignature { pattern: "cursor", engine: "Cursor AI", category: "IDE com IA" },
    AiSignature { pattern: "windsurf", engine: "Windsurf AI", category: "IDE com IA" },
    AiSignature { pattern: "codex", engine: "OpenAI Codex", category: "Agente de IA" },
    AiSignature { pattern: "gemini", engine: "Gemini AI", category: "Agente de IA" },
    AiSignature { pattern: "aider", engine: "Aider AI", category: "Agente de IA" },
    AiSignature { pattern: "mcp-server", engine: "MCP AI Server", category: "Agente / MCP" },
    AiSignature { pattern: "langchain", engine: "LangChain", category: "Orquestração IA" },
    AiSignature { pattern: "crewai", engine: "CrewAI", category: "Agente de IA" },
];

pub fn classify_ai_process(name: &str, cmd: &str) -> Option<(String, String)> {
    let name_l = name.to_lowercase();
    let cmd_l = cmd.to_lowercase();
    // Avoid self-matching EasyTask itself
    if name_l.contains("easytask") || cmd_l.contains("easytask") {
        return None;
    }
    if name_l == "agy" || name_l == "agy.exe" {
        return Some(("Antigravity AI".to_string(), "Agente de IA".to_string()));
    }
    for sig in AI_SIGNATURES {
        if name_l.contains(sig.pattern) || cmd_l.contains(sig.pattern) {
            return Some((sig.engine.to_string(), sig.category.to_string()));
        }
    }
    // Check python scripts loading torch/transformers/vllm/comfy/gguf
    if (name_l.starts_with("python") || name_l.contains("uvicorn"))
        && (cmd_l.contains(".gguf")
            || cmd_l.contains(".safetensors")
            || cmd_l.contains("torch")
            || cmd_l.contains("gradio")
            || cmd_l.contains("streamlit")
            || cmd_l.contains("model_path"))
    {
        return Some(("Python ML/AI".to_string(), "Workload IA".to_string()));
    }
    None
}

fn check_tcp_port_open(port: u16) -> bool {
    let addr: SocketAddr = format!("127.0.0.1:{}", port).parse().unwrap();
    TcpStream::connect_timeout(&addr, Duration::from_millis(80)).is_ok()
}

fn http_get_local(port: u16, path: &str) -> Option<String> {
    let addr: SocketAddr = format!("127.0.0.1:{}", port).parse().ok()?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(180)).ok()?;
    stream.set_read_timeout(Some(Duration::from_millis(250))).ok();
    stream.set_write_timeout(Some(Duration::from_millis(180))).ok();

    let req = format!(
        "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
        path, port
    );
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf);
    let raw = String::from_utf8_lossy(&buf).to_string();
    raw.split("\r\n\r\n").nth(1).map(|s| s.to_string())
}

fn query_ollama_models() -> Vec<AiModelInfo> {
    let mut models = Vec::new();
    if let Some(body) = http_get_local(11434, "/api/ps") {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(arr) = json.get("models").and_then(|m| m.as_array()) {
                for m in arr {
                    let name = m.get("name").and_then(|v| v.as_str()).unwrap_or("Desconhecido").to_string();
                    let size = m.get("size").and_then(|v| v.as_u64()).map(|b| b as f64 / 1_073_741_824.0);
                    let vram = m.get("size_vram").and_then(|v| v.as_u64()).map(|b| b as f64 / 1_073_741_824.0);
                    models.push(AiModelInfo {
                        provider: "Ollama".to_string(),
                        name,
                        size_gb: size,
                        vram_gb: vram,
                        status: "Em memória (Ativo)".to_string(),
                    });
                }
            }
        }
    }
    if let Some(body) = http_get_local(11434, "/api/tags") {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(arr) = json.get("models").and_then(|m| m.as_array()) {
                for m in arr {
                    let name = m.get("name").and_then(|v| v.as_str()).unwrap_or("Desconhecido").to_string();
                    if models.iter().any(|existing| existing.name == name) {
                        continue;
                    }
                    let size = m.get("size").and_then(|v| v.as_u64()).map(|b| b as f64 / 1_073_741_824.0);
                    models.push(AiModelInfo {
                        provider: "Ollama".to_string(),
                        name,
                        size_gb: size,
                        vram_gb: None,
                        status: "Instalado em disco".to_string(),
                    });
                }
            }
        }
    }
    models
}

fn detect_accelerators() -> Vec<AiAccelerator> {
    let mut acc = Vec::new();

    #[cfg(unix)]
    {
        let has_nvidia = Path::new("/dev/nvidia0").exists() || Path::new("/dev/nvidiactl").exists();
        acc.push(AiAccelerator {
            name: "NVIDIA CUDA / Tensor Cores".to_string(),
            kind: "CUDA".to_string(),
            available: has_nvidia,
            details: if has_nvidia {
                "Dispositivo /dev/nvidia0 detectado — pronto para inferência CUDA".to_string()
            } else {
                "Nenhuma GPU NVIDIA CUDA detectada".to_string()
            },
        });

        let has_rocm = Path::new("/dev/kfd").exists();
        acc.push(AiAccelerator {
            name: "AMD ROCm / HIP Compute".to_string(),
            kind: "ROCm".to_string(),
            available: has_rocm,
            details: if has_rocm {
                "Kernel Fusion Driver (/dev/kfd) ativo para aceleração ROCm".to_string()
            } else {
                "Driver AMD ROCm (/dev/kfd) não detectado".to_string()
            },
        });

        let has_npu = Path::new("/dev/accel/accel0").exists();
        acc.push(AiAccelerator {
            name: "NPU Dedicada (Intel AI Boost / AMD XDNA)".to_string(),
            kind: "NPU".to_string(),
            available: has_npu,
            details: if has_npu {
                "Acelerador neural /dev/accel/accel0 encontrado".to_string()
            } else {
                "Nenhuma NPU dedicada (/dev/accel) presente neste hardware".to_string()
            },
        });

        let has_render = Path::new("/dev/dri/renderD128").exists();
        acc.push(AiAccelerator {
            name: "GPU Compute (Vulkan / OpenCL / VA-API)".to_string(),
            kind: "GPU Compute".to_string(),
            available: has_render,
            details: if has_render {
                "Render node /dev/dri/renderD128 disponível para OpenVINO / Vulkan / llama.cpp"
                    .to_string()
            } else {
                "Nenhum DRM render node disponível".to_string()
            },
        });

        let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let mut isa = Vec::new();
        for flag in ["avx512_vnni", "avx512f", "amx_tile", "avx_vnni", "avx2", "fma", "f16c"] {
            if cpuinfo.contains(flag) {
                isa.push(flag.to_uppercase());
            }
        }
        acc.push(AiAccelerator {
            name: "Instruções Vetoriais de IA na CPU".to_string(),
            kind: "CPU AI ISA".to_string(),
            available: !isa.is_empty(),
            details: if isa.is_empty() {
                "Sem extensões vetoriais AVX/FMA detectadas".to_string()
            } else {
                format!("Extensões suportadas: {}", isa.join(", "))
            },
        });
    }

    #[cfg(target_os = "windows")]
    {
        let _ = (Path::new(""), fs::read_to_string(""));
        let has_nvidia = crate::cmd_util::hidden_cmd("nvidia-smi")
            .arg("-L")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        acc.push(AiAccelerator {
            name: "NVIDIA CUDA / Tensor Cores".to_string(),
            kind: "CUDA".to_string(),
            available: has_nvidia,
            details: if has_nvidia {
                "NVIDIA CUDA disponível (nvidia-smi ativo)".to_string()
            } else {
                "Nenhuma GPU NVIDIA CUDA detectada".to_string()
            },
        });
        acc.push(AiAccelerator {
            name: "DirectML / Vulkan GPU Compute".to_string(),
            kind: "DirectML".to_string(),
            available: true,
            details: "DirectML / DirectX 12 disponível para aceleração de IA no Windows".to_string(),
        });
    }

    acc
}

pub fn build_ai_radar(processes: &[ProcessInfo]) -> AiRadarSnapshot {
    let mut workloads: Vec<AiWorkloadInfo> = processes
        .iter()
        .filter(|p| p.is_ai)
        .map(|p| AiWorkloadInfo {
            pid: p.pid,
            name: if p.display_name.is_empty() {
                p.name.clone()
            } else {
                p.display_name.clone()
            },
            engine: p.ai_engine.clone().unwrap_or_else(|| "IA".to_string()),
            category: p.ai_category.clone().unwrap_or_else(|| "Workload IA".to_string()),
            user: p.user.clone(),
            cpu_percent: p.cpu_percent,
            memory_mb: p.memory_bytes as f64 / 1_048_576.0,
            cmd: p.cmd.clone(),
        })
        .collect();

    workloads.sort_by(|a, b| {
        b.memory_mb
            .partial_cmp(&a.memory_mb)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let total_ai_cpu_percent: f32 = workloads.iter().map(|w| w.cpu_percent).sum();
    let total_ai_ram_mb: f64 = workloads.iter().map(|w| w.memory_mb).sum();

    let known_ports: &[(&str, u16)] = &[
        ("Ollama API", 11434),
        ("LM Studio API", 1234),
        ("vLLM / OpenAI Local", 8000),
        ("llama.cpp / LocalAI", 8080),
        ("ComfyUI", 8188),
        ("Stable Diffusion WebUI", 7860),
        ("Open WebUI", 3000),
        ("KoboldCpp", 5001),
    ];

    let mut endpoints = Vec::new();
    let mut ollama_up = false;
    for (label, port) in known_ports {
        let active = check_tcp_port_open(*port);
        if *port == 11434 && active {
            ollama_up = true;
        }
        let matching_proc = workloads.iter().find(|w| {
            w.cmd.contains(&port.to_string())
                || label.to_lowercase().contains(&w.engine.to_lowercase())
        });
        endpoints.push(AiEndpoint {
            name: label.to_string(),
            port: *port,
            active,
            pid: matching_proc.map(|p| p.pid),
            process: matching_proc
                .map(|p| p.name.clone())
                .unwrap_or_else(|| if active { "Porta ativa".to_string() } else { "Inativo".to_string() }),
        });
    }

    let loaded_models = if ollama_up {
        query_ollama_models()
    } else {
        Vec::new()
    };

    let accelerators = detect_accelerators();
    let any_endpoint_active = endpoints.iter().any(|e| e.active);

    AiRadarSnapshot {
        has_active_ai: !workloads.is_empty() || any_endpoint_active || !loaded_models.is_empty(),
        total_ai_processes: workloads.len(),
        total_ai_cpu_percent,
        total_ai_ram_mb,
        workloads,
        loaded_models,
        endpoints,
        accelerators,
    }
}
