import React, { useEffect, useMemo, useState } from "react";
import {
  Activity,
  AlertTriangle,
  BatteryCharging,
  CheckCircle2,
  ClipboardCopy,
  Cpu,
  Fan,
  Flame,
  Gauge,
  HardDrive,
  Layers,
  MemoryStick,
  Play,
  RefreshCw,
  RotateCcw,
  ShieldAlert,
  ShieldCheck,
  Square,
  Terminal,
  Thermometer,
  Usb,
  Volume2,
  Zap,
} from "lucide-react";
import type {
  ActionResult,
  Aida64Snapshot,
  CpuBenchmarkResult,
  MemoryBenchmarkResult,
  StressSnapshot,
} from "../types";
import { api } from "../api";
import { LiveChart } from "../components/LiveChart";
import { formatUptime } from "../utils/format";

const formatClockTimer = (secs: number): string => {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(
    s
  ).padStart(2, "0")}`;
};

const push60 = (arr: number[], v: number): number[] => {
  const next = [...arr, v];
  return next.length > 90 ? next.slice(-90) : next;
};

interface Props {
  data: Aida64Snapshot | null;
  globalSearch: string;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

type AidaTab =
  | "summary"
  | "sensors"
  | "storage"
  | "devices"
  | "system"
  | "benchmark";

interface SensorMinMax {
  min: number;
  max: number;
}

export const Aida64View: React.FC<Props> = ({
  data,
  globalSearch,
  onRefresh,
  onToast,
}) => {
  const [subTab, setSubTab] = useState<AidaTab>("summary");
  const [cpuBenchLoading, setCpuBenchLoading] = useState(false);
  const [cpuBenchResult, setCpuBenchResult] =
    useState<CpuBenchmarkResult | null>(null);
  const [memBenchLoading, setMemBenchLoading] = useState(false);
  const [memBenchResult, setMemBenchResult] =
    useState<MemoryBenchmarkResult | null>(null);
  const [sensorBounds, setSensorBounds] = useState<
    Record<string, SensorMinMax>
  >({});

  // Continuous Stress & Stability Debugger State
  const [stressCpu, setStressCpu] = useState(true);
  const [stressFpu, setStressFpu] = useState(true);
  const [stressMem, setStressMem] = useState(true);
  const [stressThreadsMode, setStressThreadsMode] = useState<
    "all" | "half" | "single"
  >("all");
  const [stressSnap, setStressSnap] = useState<StressSnapshot | null>(null);
  const [stressBusy, setStressBusy] = useState(false);
  const [stressHistory, setStressHistory] = useState<{
    temp: number[];
    cpu: number[];
    clock: number[];
    mops: number[];
  }>({ temp: [], cpu: [], clock: [], mops: [] });

  useEffect(() => {
    const shouldPoll = subTab === "benchmark" || stressSnap?.running;
    if (!shouldPoll) return;
    let active = true;

    const poll = async () => {
      try {
        const snap = await api.getStressStatus();
        if (!active) return;
        setStressSnap(snap);
        if (snap.running) {
          setStressHistory((prev) => ({
            temp: push60(prev.temp, snap.cpu_temp_c ?? 0),
            cpu: push60(prev.cpu, snap.cpu_usage_percent),
            clock: push60(prev.clock, snap.cpu_clock_avg_mhz),
            mops: push60(prev.mops, snap.current_mops),
          }));
        }
      } catch {
        /* ignore */
      }
    };

    poll();
    const id = setInterval(poll, 1000);
    return () => {
      active = false;
      clearInterval(id);
    };
  }, [subTab, stressSnap?.running]);

  const handleStartStress = async () => {
    setStressBusy(true);
    try {
      const logicalGuess = navigator.hardwareConcurrency || 4;
      const threads =
        stressThreadsMode === "all"
          ? null
          : stressThreadsMode === "half"
          ? Math.max(1, Math.floor(logicalGuess / 2))
          : 1;
      setStressHistory({ temp: [], cpu: [], clock: [], mops: [] });
      const res = await api.startStressTest({
        stress_cpu: stressCpu,
        stress_fpu: stressFpu,
        stress_memory: stressMem,
        threads,
      });
      onToast(res);
      if (res.ok) {
        const snap = await api.getStressStatus();
        setStressSnap(snap);
      }
    } finally {
      setStressBusy(false);
    }
  };

  const handleStopStress = async () => {
    setStressBusy(true);
    try {
      const snap = await api.stopStressTest();
      setStressSnap(snap);
      onToast({
        ok: true,
        message: `Stress encerrado após ${formatClockTimer(
          snap.elapsed_secs
        )} · Estabilidade: ${snap.stability_score}/100`,
      });
    } finally {
      setStressBusy(false);
    }
  };

  const copyStressDebugLog = async () => {
    if (!stressSnap) return;
    const lines = [
      `# EasyTask Sensores — Diagnóstico de Stress & Estabilidade`,
      `Status: ${stressSnap.health_label} | Estabilidade: ${stressSnap.stability_score}/100`,
      `Duração: ${formatClockTimer(stressSnap.elapsed_secs)} | Threads: ${stressSnap.threads_used} | Cargas: ${stressSnap.active_workloads.join(" + ") || "N/D"}`,
      `Vazão: Média ${stressSnap.avg_mops} MOPS | Pico ${stressSnap.peak_mops} MOPS | RAM ${stressSnap.mem_bandwidth_gb_s} GB/s`,
      `Clock CPU: Atual ${stressSnap.cpu_clock_avg_mhz} MHz | Pico ${stressSnap.cpu_clock_peak_mhz} MHz`,
      `Temperatura CPU: Atual ${stressSnap.cpu_temp_c ?? "N/D"}°C | Mín ${stressSnap.cpu_temp_min_c ?? "N/D"}°C | Máx ${stressSnap.cpu_temp_max_c ?? "N/D"}°C`,
      `Eventos: Superaquecimento=${stressSnap.overheat_events} | Throttling=${stressSnap.throttle_events} | Paradas(Stalls)=${stressSnap.stall_events}`,
      "",
      "## Timeline de Depuração",
      ...stressSnap.events.map(
        (ev) =>
          `[${formatClockTimer(ev.elapsed_secs)}] [${ev.level.toUpperCase()}] ${ev.title} — ${ev.details}`
      ),
    ];
    try {
      await navigator.clipboard.writeText(lines.join("\n"));
      onToast({
        ok: true,
        message: "Log de depuração do stress copiado para a área de transferência!",
      });
    } catch {
      onToast({
        ok: false,
        message: "Não foi possível copiar o log de depuração.",
      });
    }
  };

  useEffect(() => {
    if (!data) return;
    setSensorBounds((prev) => {
      const next = { ...prev };
      for (const s of data.sensors) {
        const key = `${s.chip}::${s.label}::${s.category}`;
        const cur = next[key];
        if (!cur) {
          next[key] = { min: s.value, max: s.value };
        } else {
          next[key] = {
            min: Math.min(cur.min, s.value),
            max: Math.max(cur.max, s.value),
          };
        }
      }
      return next;
    });
  }, [data]);

  const runCpuBench = async () => {
    setCpuBenchLoading(true);
    try {
      const res = await api.runCpuBenchmark();
      setCpuBenchResult(res);
    } finally {
      setCpuBenchLoading(false);
    }
  };

  const runMemBench = async () => {
    setMemBenchLoading(true);
    try {
      const res = await api.runMemoryBenchmark();
      setMemBenchResult(res);
    } finally {
      setMemBenchLoading(false);
    }
  };

  const copyHardwareReport = async () => {
    if (!data) return;
    const lines: string[] = [
      `# EasyTask Sensores — Relatório de Hardware (${data.system.hostname})`,
      `Sistema: ${data.system.distro} | Kernel: ${data.system.kernel} (${data.system.arch})`,
      `Boot: ${data.system.boot_mode} | Init: ${data.system.init_system} | Display: ${data.system.desktop_env} (${data.system.display_server})`,
      `CPU: ${data.system.cpu_summary}`,
      `GPU: ${data.system.gpu_summary}`,
      `RAM: ${data.system.ram_summary}`,
      `Placa-Mãe: ${data.system.board_summary}`,
      "",
      `## Sensores (${data.sensors.length})`,
      ...data.sensors.map(
        (s) => `- ${s.friendly_chip} / ${s.label}: ${s.value} ${s.unit}`
      ),
      "",
      `## Armazenamento (${data.storage_devices.length})`,
      ...data.storage_devices.map(
        (d) =>
          `- ${d.name}: ${d.model} (${d.size_gb} GB · ${d.media_type} · ${d.transport} · ${d.smart_status})`
      ),
      "",
      `## Áudio (${data.audio_devices.length})`,
      ...data.audio_devices.map((a) => `- ${a.card}: ${a.name} (${a.driver})`),
    ];
    if (cpuBenchResult) {
      lines.push(
        "",
        `## Benchmark CPU`,
        `- Single-Core: ${cpuBenchResult.single_core_score} pts | Multi-Core: ${cpuBenchResult.multi_core_score} pts (${cpuBenchResult.threads_used} threads, ${cpuBenchResult.fp64_mflops} MFLOPS)`
      );
    }
    if (memBenchResult) {
      lines.push(
        "",
        `## Benchmark Memória (${memBenchResult.buffer_mb} MB)`,
        `- Leitura: ${memBenchResult.read_gb_s} GB/s | Escrita: ${memBenchResult.write_gb_s} GB/s | Cópia: ${memBenchResult.copy_gb_s} GB/s | Latência L1: ${memBenchResult.l1_latency_ns} ns | RAM: ${memBenchResult.ram_latency_ns} ns`
      );
    }
    try {
      await navigator.clipboard.writeText(lines.join("\n"));
      onToast({
        ok: true,
        message: "Relatório completo de Sensores & Hardware copiado para a área de transferência!",
      });
    } catch {
      onToast({
        ok: false,
        message: "Não foi possível acessar a área de transferência.",
      });
    }
  };

  const q = globalSearch.trim().toLowerCase();

  const filteredPci = useMemo(() => {
    if (!data) return [];
    if (!q) return data.pci_devices;
    return data.pci_devices.filter(
      (d) =>
        d.slot.toLowerCase().includes(q) ||
        d.class.toLowerCase().includes(q) ||
        d.vendor.toLowerCase().includes(q) ||
        d.device.toLowerCase().includes(q) ||
        d.driver.toLowerCase().includes(q)
    );
  }, [data, q]);

  const filteredUsb = useMemo(() => {
    if (!data) return [];
    if (!q) return data.usb_devices;
    return data.usb_devices.filter(
      (u) =>
        u.id.toLowerCase().includes(q) ||
        u.description.toLowerCase().includes(q)
    );
  }, [data, q]);

  const filteredModules = useMemo(() => {
    if (!data) return [];
    if (!q) return data.kernel_modules;
    return data.kernel_modules.filter(
      (m) =>
        m.name.toLowerCase().includes(q) ||
        m.category.toLowerCase().includes(q)
    );
  }, [data, q]);

  if (!data) {
    return (
      <div className="view-container">
        <div className="card">
          Lendo sensores de hardware, áudio, módulos do kernel e barramentos PCI/USB...
        </div>
      </div>
    );
  }

  const temps = data.sensors.filter((s) => s.category === "temperature");
  const fans = data.sensors.filter((s) => s.category === "fan");
  const volts = data.sensors.filter(
    (s) =>
      s.category === "voltage" ||
      s.category === "power" ||
      s.category === "current"
  );
  const maxTemp = temps.length
    ? Math.max(...temps.map((t) => t.value))
    : null;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Gauge size={20} color="#3bd16f" /> Sensores — Diagnóstico Completo,
            Hardware &amp; Benchmarks
          </div>
          <div className="view-subtitle">
            Inventário de hardware, sensores hwmon/ACPI com Mín/Máx ao vivo,
            áudio, drivers do kernel, PCI/USB e benchmarks CPU &amp; Memória
          </div>
        </div>
        <div className="btn-row">
          <button
            className="btn"
            onClick={copyHardwareReport}
            title="Copia o relatório completo de hardware e sensores"
          >
            <ClipboardCopy size={13} /> Copiar Relatório
          </button>
          <button className="btn" onClick={onRefresh}>
            <RefreshCw size={13} /> Atualizar
          </button>
        </div>
      </div>

      {/* AIDA64 Navigation Tabs */}
      <div className="chip-group">
        <button
          className={`chip ${subTab === "summary" ? "active" : ""}`}
          onClick={() => setSubTab("summary")}
        >
          <Layers size={12} /> Resumo Geral
        </button>
        <button
          className={`chip ${subTab === "sensors" ? "active" : ""}`}
          onClick={() => setSubTab("sensors")}
        >
          <Thermometer size={12} /> Sensores ({data.sensors.length})
        </button>
        <button
          className={`chip ${subTab === "storage" ? "active" : ""}`}
          onClick={() => setSubTab("storage")}
        >
          <HardDrive size={12} /> Armazenamento ({data.storage_devices.length})
        </button>
        <button
          className={`chip ${subTab === "devices" ? "active" : ""}`}
          onClick={() => setSubTab("devices")}
        >
          <Usb size={12} /> PCI, USB &amp; Áudio (
          {data.pci_devices.length +
            data.usb_devices.length +
            data.audio_devices.length}
          )
        </button>
        <button
          className={`chip ${subTab === "system" ? "active" : ""}`}
          onClick={() => setSubTab("system")}
        >
          <Activity size={12} /> Sistema &amp; Drivers (
          {data.system.loaded_modules_count})
        </button>
        <button
          className={`chip ${stressSnap?.running ? "danger" : ""} ${
            subTab === "benchmark" ? "active" : ""
          }`}
          onClick={() => setSubTab("benchmark")}
        >
          {stressSnap?.running ? (
            <>
              <span className="pulse-dot" /> Stress Ativo (
              {formatClockTimer(stressSnap.elapsed_secs)})
            </>
          ) : (
            <>
              <Flame size={12} /> Stress &amp; Benchmark
            </>
          )}
        </button>
      </div>

      <div className="view-scroll">
        {/* TAB 1: COMPUTER SUMMARY */}
        {subTab === "summary" && (
          <>
            <div className="grid-4">
              <div className="kpi-card">
                <div className="kpi-label">Temperatura Máx.</div>
                <div
                  className="kpi-value"
                  style={{
                    color:
                      maxTemp != null && maxTemp >= 78
                        ? "#ff5757"
                        : maxTemp != null && maxTemp >= 60
                        ? "#f59e0b"
                        : "#3bd16f",
                  }}
                >
                  {maxTemp != null ? `${maxTemp.toFixed(1)} °C` : "—"}
                </div>
                <div className="kpi-sub">{temps.length} sensor(es) térmicos</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Dispositivos PCIe / USB</div>
                <div className="kpi-value" style={{ color: "#4cc2ff" }}>
                  {data.pci_devices.length} / {data.usb_devices.length}
                </div>
                <div className="kpi-sub">
                  {data.audio_devices.length} placa(s) de áudio
                </div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Armazenamento</div>
                <div className="kpi-value" style={{ color: "#3bd16f" }}>
                  {data.storage_devices.length} unidade(s)
                </div>
                <div className="kpi-sub">
                  {data.storage_devices
                    .reduce((acc, d) => acc + d.size_gb, 0)
                    .toFixed(0)}{" "}
                  GB totais
                </div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Tempo Ligado (Uptime)</div>
                <div className="kpi-value">
                  {formatUptime(data.system.uptime_secs)}
                </div>
                <div className="kpi-sub">{data.system.boot_mode}</div>
              </div>
            </div>

            <div className="grid-2">
              <div className="card">
                <div className="card-title">Resumo do Hardware</div>
                <div className="spec-row">
                  <span className="spec-key">Processador (CPU)</span>
                  <span className="spec-val">{data.system.cpu_summary}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Placa de Vídeo (GPU)</span>
                  <span className="spec-val">{data.system.gpu_summary}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Memória RAM</span>
                  <span className="spec-val">{data.system.ram_summary}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Placa-Mãe</span>
                  <span className="spec-val">{data.system.board_summary}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Discos Detectados</span>
                  <span className="spec-val">
                    {data.storage_devices
                      .map((d) => `${d.model} (${d.size_gb} GB)`)
                      .join(", ") || "N/D"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Controlador de Áudio</span>
                  <span className="spec-val">
                    {data.audio_devices.map((a) => a.name).join(", ") || "N/D"}
                  </span>
                </div>
              </div>

              <div className="card">
                <div className="card-title">Sistema Operacional &amp; Sessão</div>
                <div className="spec-row">
                  <span className="spec-key">Hostname</span>
                  <span className="spec-val">{data.system.hostname}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Sistema / Distribuição</span>
                  <span className="spec-val">{data.system.distro}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Kernel &amp; Arquitetura</span>
                  <span className="spec-val">
                    {data.system.kernel} ({data.system.arch})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Modo de Boot / Init</span>
                  <span className="spec-val">
                    {data.system.boot_mode} · {data.system.init_system}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Ambiente Gráfico / Display</span>
                  <span className="spec-val">
                    {data.system.desktop_env} ({data.system.display_server})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Usuário / Shell / Idioma</span>
                  <span className="spec-val">
                    {data.system.username} · {data.system.shell} ·{" "}
                    {data.system.locale}
                  </span>
                </div>
              </div>
            </div>
          </>
        )}

        {/* TAB 2: LIVE SENSORS WITH SESSION MIN/MAX */}
        {subTab === "sensors" && (
          <>
            <div className="grid-2">
              <div className="card">
                <div className="card-title">
                  <span
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 6,
                    }}
                  >
                    <Thermometer size={14} color="#f59e0b" /> Temperaturas ao
                    Vivo ({temps.length})
                  </span>
                  <button
                    className="btn btn-sm"
                    onClick={() => setSensorBounds({})}
                    title="Zera os registros de Mínimo e Máximo desta sessão"
                  >
                    <RotateCcw size={11} /> Zerar Mín/Máx
                  </button>
                </div>
                {temps.length === 0 ? (
                  <div style={{ color: "var(--text-muted)" }}>
                    Nenhum sensor térmico encontrado em /sys/class/hwmon.
                  </div>
                ) : (
                  <div className="table-scroll">
                    <table className="tm-table">
                      <thead>
                        <tr>
                          <th>Sensor / Componente</th>
                          <th className="num">Atual</th>
                          <th className="num">Mín</th>
                          <th className="num">Máx</th>
                          <th className="num">Crít.</th>
                        </tr>
                      </thead>
                      <tbody>
                        {temps.map((t, i) => {
                          const key = `${t.chip}::${t.label}::${t.category}`;
                          const b = sensorBounds[key];
                          const hot = t.value >= 75;
                          const warm = t.value >= 55;
                          const color = hot
                            ? "#ff5757"
                            : warm
                            ? "#f59e0b"
                            : "#3bd16f";
                          return (
                            <tr key={i}>
                              <td>
                                <div style={{ fontWeight: 600 }}>{t.label}</div>
                                <div
                                  style={{
                                    fontSize: 10.5,
                                    color: "var(--text-muted)",
                                  }}
                                >
                                  {t.friendly_chip}
                                </div>
                              </td>
                              <td className="num" style={{ color, fontWeight: 700 }}>
                                {t.value.toFixed(1)} °C
                              </td>
                              <td
                                className="num"
                                style={{ color: "var(--text-secondary)" }}
                              >
                                {b ? `${b.min.toFixed(1)}°` : "—"}
                              </td>
                              <td
                                className="num"
                                style={{ color: "var(--text-secondary)" }}
                              >
                                {b ? `${b.max.toFixed(1)}°` : "—"}
                              </td>
                              <td
                                className="num"
                                style={{ color: "var(--text-muted)" }}
                              >
                                {t.critical != null ? `${t.critical}°` : "—"}
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>

              <div className="card">
                <div className="card-title">
                  <span
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 6,
                    }}
                  >
                    <Fan size={14} color="#4cc2ff" /> Ventoinhas, Tensões &amp;
                    Potência
                  </span>
                </div>
                {fans.map((f, i) => {
                  const key = `${f.chip}::${f.label}::${f.category}`;
                  const b = sensorBounds[key];
                  return (
                    <div key={`f-${i}`} className="spec-row">
                      <span className="spec-key">
                        {f.label}{" "}
                        <span style={{ color: "var(--text-muted)", fontSize: 11 }}>
                          ({f.friendly_chip})
                        </span>
                      </span>
                      <span className="spec-val" style={{ color: "#4cc2ff" }}>
                        {Math.round(f.value)} RPM
                        {b
                          ? ` (${Math.round(b.min)}–${Math.round(b.max)})`
                          : ""}
                      </span>
                    </div>
                  );
                })}
                {volts.map((v, i) => {
                  const key = `${v.chip}::${v.label}::${v.category}`;
                  const b = sensorBounds[key];
                  return (
                    <div key={`v-${i}`} className="spec-row">
                      <span className="spec-key">
                        {v.label}{" "}
                        <span style={{ color: "var(--text-muted)", fontSize: 11 }}>
                          ({v.friendly_chip})
                        </span>
                      </span>
                      <span className="spec-val" style={{ color: "#b57bff" }}>
                        {v.value.toFixed(2)} {v.unit}
                        {b
                          ? ` (${b.min.toFixed(2)}–${b.max.toFixed(2)})`
                          : ""}
                      </span>
                    </div>
                  );
                })}
                {fans.length === 0 && volts.length === 0 && (
                  <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                    Nenhum sensor de RPM/tensão exposto pelo controlador Super
                    I/O atual (em placas-mãe desktop Linux, o módulo{" "}
                    <span className="mono">nct6775</span> ou{" "}
                    <span className="mono">it87</span> via{" "}
                    <span className="mono">sensors-detect</span> habilita mais
                    leituras).
                  </div>
                )}
              </div>
            </div>

            {data.batteries.length > 0 && (
              <div className="card">
                <div className="card-title">
                  <span
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 6,
                    }}
                  >
                    <BatteryCharging size={14} color="#3bd16f" /> Baterias &amp;
                    Energia
                  </span>
                </div>
                <div className="grid-2">
                  {data.batteries.map((b) => (
                    <div key={b.name} className="core-card">
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          fontWeight: 600,
                        }}
                      >
                        <span>
                          {b.name} ({b.manufacturer})
                        </span>
                        <span className="badge badge-ok">{b.status}</span>
                      </div>
                      <div className="spec-row">
                        <span className="spec-key">Carga / Saúde</span>
                        <span className="spec-val">
                          {b.capacity_percent ?? "—"}% / Saúde{" "}
                          {b.health_percent ?? "—"}%
                        </span>
                      </div>
                      <div className="spec-row">
                        <span className="spec-key">
                          Potência / Tensão / Ciclos
                        </span>
                        <span className="spec-val">
                          {b.power_watts ?? "—"} W · {b.voltage_v ?? "—"} V ·{" "}
                          {b.cycle_count ?? "—"} ciclos
                        </span>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </>
        )}

        {/* TAB 3: STORAGE */}
        {subTab === "storage" && (
          <div className="card">
            <div className="card-title">
              Unidades de Armazenamento, Firmware &amp; Interface
            </div>
            <div className="table-scroll">
              <table className="tm-table">
                <thead>
                  <tr>
                    <th>Dispositivo</th>
                    <th>Modelo / Fabricante</th>
                    <th>Tipo / Interface</th>
                    <th className="num">Capacidade</th>
                    <th>Firmware / Bloco</th>
                    <th>Scheduler</th>
                    <th className="num">Temp</th>
                    <th>Status</th>
                  </tr>
                </thead>
                <tbody>
                  {data.storage_devices.map((s) => (
                    <tr key={s.name}>
                      <td className="mono">{s.name}</td>
                      <td>
                        <div style={{ fontWeight: 600 }}>{s.model}</div>
                        <div
                          className="mono"
                          style={{ fontSize: 10.5, color: "var(--text-muted)" }}
                        >
                          {s.vendor !== "-" ? `${s.vendor} · ` : ""}Serial:{" "}
                          {s.serial}
                        </div>
                      </td>
                      <td>
                        <span className="badge badge-info">{s.media_type}</span>{" "}
                        <span className="badge badge-muted">{s.transport}</span>
                      </td>
                      <td className="num">{s.size_gb} GB</td>
                      <td className="mono" style={{ fontSize: 11 }}>
                        {s.firmware_rev} · {s.logical_block_size} B
                      </td>
                      <td className="mono">{s.scheduler}</td>
                      <td className="num">
                        {s.temperature_c != null ? `${s.temperature_c} °C` : "—"}
                      </td>
                      <td>
                        <span className="badge badge-ok">{s.smart_status}</span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}

        {/* TAB 4: PCI, USB & AUDIO */}
        {subTab === "devices" && (
          <>
            {/* Audio Hardware */}
            <div className="card">
              <div className="card-title">
                <span
                  style={{ display: "inline-flex", alignItems: "center", gap: 6 }}
                >
                  <Volume2 size={14} color="#f59e0b" /> Placas de Áudio &amp;
                  Codecs ({data.audio_devices.length})
                </span>
              </div>
              {data.audio_devices.length === 0 ? (
                <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                  Nenhum dispositivo de áudio listado.
                </div>
              ) : (
                <div className="grid-2">
                  {data.audio_devices.map((a, i) => (
                    <div key={i} className="core-card" style={{ gap: 6 }}>
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          alignItems: "center",
                        }}
                      >
                        <span style={{ fontWeight: 700 }}>{a.name}</span>
                        <span className="badge badge-info mono">{a.card}</span>
                      </div>
                      <div
                        className="mono"
                        style={{ fontSize: 11, color: "var(--text-secondary)" }}
                      >
                        Driver: {a.driver}
                      </div>
                      {a.devices.length > 0 && (
                        <div
                          style={{
                            display: "flex",
                            flexWrap: "wrap",
                            gap: 4,
                            marginTop: 2,
                          }}
                        >
                          {a.devices.map((dev, idx) => (
                            <span
                              key={idx}
                              className="badge badge-muted"
                              style={{ fontSize: 10 }}
                            >
                              {dev}
                            </span>
                          ))}
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}
            </div>

            <div className="grid-2">
              <div className="card">
                <div className="card-title">
                  Barramento PCIe ({filteredPci.length}/{data.pci_devices.length})
                </div>
                <div style={{ maxHeight: 420, overflow: "auto" }}>
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Slot</th>
                        <th>Classe</th>
                        <th>Dispositivo</th>
                        <th>Driver</th>
                      </tr>
                    </thead>
                    <tbody>
                      {filteredPci.map((d, i) => (
                        <tr key={i}>
                          <td className="mono" style={{ color: "#4cc2ff" }}>
                            {d.slot}
                          </td>
                          <td style={{ color: "var(--text-secondary)" }}>
                            {d.class}
                          </td>
                          <td title={`${d.vendor} — ${d.device}`}>
                            {d.vendor} {d.device}
                          </td>
                          <td>
                            {d.driver !== "-" ? (
                              <span className="badge badge-ok mono">
                                {d.driver}
                              </span>
                            ) : (
                              <span style={{ color: "var(--text-muted)" }}>
                                —
                              </span>
                            )}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>

              <div className="card">
                <div className="card-title">
                  Controladores &amp; Periféricos USB ({filteredUsb.length}/
                  {data.usb_devices.length})
                </div>
                <div style={{ maxHeight: 420, overflow: "auto" }}>
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Bus/Dev</th>
                        <th>ID</th>
                        <th>Descrição</th>
                      </tr>
                    </thead>
                    <tbody>
                      {filteredUsb.map((u, i) => (
                        <tr key={i}>
                          <td className="mono">
                            {u.bus}:{u.device}
                          </td>
                          <td className="mono" style={{ color: "#b57bff" }}>
                            {u.id}
                          </td>
                          <td title={u.description}>{u.description}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          </>
        )}

        {/* TAB 5: SYSTEM & KERNEL DRIVERS */}
        {subTab === "system" && (
          <>
            <div className="card">
              <div className="card-title">
                Detalhes do Sistema Operacional &amp; Boot
              </div>
              <div className="spec-grid">
                <div className="spec-row">
                  <span className="spec-key">Hostname</span>
                  <span className="spec-val">{data.system.hostname}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Distribuição / OS</span>
                  <span className="spec-val">{data.system.distro}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Kernel</span>
                  <span className="spec-val">{data.system.kernel}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Modo de Boot</span>
                  <span className="spec-val">{data.system.boot_mode}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Sistema Init</span>
                  <span className="spec-val">{data.system.init_system}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Horário de Boot</span>
                  <span className="spec-val">{data.system.boot_time_utc}</span>
                </div>
              </div>
              <div
                style={{
                  marginTop: 10,
                  paddingTop: 8,
                  borderTop: "1px solid var(--border)",
                  display: "flex",
                  flexDirection: "column",
                  gap: 4,
                }}
              >
                <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                  VERSÃO COMPLETA DO KERNEL:
                </div>
                <div
                  className="mono"
                  style={{ fontSize: 11, color: "var(--text-secondary)" }}
                >
                  {data.system.kernel_full}
                </div>
                <div
                  style={{
                    fontSize: 11,
                    color: "var(--text-muted)",
                    marginTop: 4,
                  }}
                >
                  PARÂMETROS DE BOOT (CMDLINE):
                </div>
                <div
                  className="mono"
                  style={{
                    fontSize: 11,
                    color: "var(--text-secondary)",
                    wordBreak: "break-all",
                  }}
                >
                  {data.system.kernel_cmdline}
                </div>
              </div>
            </div>

            {data.kernel_modules.length > 0 && (
              <div className="card">
                <div className="card-title">
                  Módulos &amp; Drivers Carregados no Kernel (exibindo{" "}
                  {filteredModules.length} maiores de{" "}
                  {data.system.loaded_modules_count} ativos)
                </div>
                <div style={{ maxHeight: 360, overflow: "auto" }}>
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Módulo / Driver</th>
                        <th>Categoria</th>
                        <th className="num">Memória</th>
                        <th className="num">Referências</th>
                      </tr>
                    </thead>
                    <tbody>
                      {filteredModules.map((m) => (
                        <tr key={m.name}>
                          <td className="mono" style={{ fontWeight: 600 }}>
                            {m.name}
                          </td>
                          <td>
                            <span className="badge badge-muted">
                              {m.category}
                            </span>
                          </td>
                          <td className="num">{m.size_kb} KB</td>
                          <td className="num">{m.used_by_count}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}
          </>
        )}

        {/* TAB 6: STRESS & STABILITY STUDIO + QUICK BENCHMARKS */}
        {subTab === "benchmark" && (
          <>
            {/* Continuous User-Controlled Stress Test & Thermal/Stall Debugger */}
            <div
              className={`stress-hero state-${
                stressSnap?.health_status ?? "idle"
              }`}
            >
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 16,
                  flexWrap: "wrap",
                }}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
                  <div
                    className="diag-icon"
                    style={{
                      width: 46,
                      height: 46,
                      borderRadius: 12,
                      background:
                        stressSnap?.health_status === "critical"
                          ? "rgba(255, 87, 87, 0.22)"
                          : stressSnap?.health_status === "warning"
                          ? "rgba(245, 158, 11, 0.22)"
                          : stressSnap?.running
                          ? "rgba(59, 209, 111, 0.22)"
                          : "rgba(76, 194, 255, 0.18)",
                      color:
                        stressSnap?.health_status === "critical"
                          ? "#ff7a7a"
                          : stressSnap?.health_status === "warning"
                          ? "#fcd34d"
                          : stressSnap?.running
                          ? "#6ee79c"
                          : "#4cc2ff",
                    }}
                  >
                    <Flame size={24} />
                  </div>
                  <div>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 8,
                        flexWrap: "wrap",
                      }}
                    >
                      <span style={{ fontSize: 16.5, fontWeight: 800 }}>
                        Teste de Estabilidade &amp; Stress Contínuo
                      </span>
                      <span
                        className={`badge ${
                          stressSnap?.health_status === "critical"
                            ? "badge-danger"
                            : stressSnap?.health_status === "warning"
                            ? "badge-warn"
                            : stressSnap?.running
                            ? "badge-ok"
                            : "badge-info"
                        }`}
                      >
                        {stressSnap?.running && (
                          <span className="pulse-dot" style={{ width: 6, height: 6 }} />
                        )}
                        {stressSnap?.health_label ?? "Pronto para Iniciar"}
                      </span>
                    </div>
                    <div
                      style={{
                        fontSize: 12,
                        color: "var(--text-secondary)",
                        marginTop: 2,
                      }}
                    >
                      Executa carga contínua até você clicar em{" "}
                      <strong>Parar</strong> — monitora aquecimento, quedas de
                      clock (thermal throttling) e paradas/engasgos em tempo real.
                    </div>
                  </div>
                </div>

                <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
                  <div style={{ textAlign: "right" }}>
                    <div className="kpi-label">Cronômetro</div>
                    <div
                      className="stress-timer"
                      style={{
                        color: stressSnap?.running
                          ? "#3bd16f"
                          : "var(--text-primary)",
                      }}
                    >
                      {formatClockTimer(stressSnap?.elapsed_secs ?? 0)}
                    </div>
                  </div>
                  {stressSnap?.running ? (
                    <button
                      className="stress-btn-stop"
                      disabled={stressBusy}
                      onClick={handleStopStress}
                    >
                      <Square size={14} fill="currentColor" /> Parar Stress
                    </button>
                  ) : (
                    <button
                      className="stress-btn-start"
                      disabled={
                        stressBusy || (!stressCpu && !stressFpu && !stressMem)
                      }
                      onClick={handleStartStress}
                    >
                      <Play size={14} fill="currentColor" /> Iniciar Stress
                    </button>
                  )}
                </div>
              </div>

              {/* Workload Selector Toggles */}
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 10,
                  flexWrap: "wrap",
                  paddingTop: 10,
                  borderTop: "1px solid var(--border)",
                }}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 8, flexWrap: "wrap" }}>
                  <span
                    style={{
                      fontSize: 11,
                      fontWeight: 700,
                      textTransform: "uppercase",
                      letterSpacing: "0.06em",
                      color: "var(--text-muted)",
                    }}
                  >
                    Cargas:
                  </span>
                  <button
                    className={`stress-toggle ${stressCpu ? "checked" : ""} ${
                      stressSnap?.running ? "disabled" : ""
                    }`}
                    disabled={stressSnap?.running}
                    onClick={() => setStressCpu((v) => !v)}
                  >
                    <Cpu size={13} color={stressCpu ? "#4cc2ff" : undefined} />
                    Stress CPU (Inteiros &amp; Hash)
                  </button>
                  <button
                    className={`stress-toggle fpu ${stressFpu ? "checked" : ""} ${
                      stressSnap?.running ? "disabled" : ""
                    }`}
                    disabled={stressSnap?.running}
                    onClick={() => setStressFpu((v) => !v)}
                  >
                    <Flame size={13} color={stressFpu ? "#f59e0b" : undefined} />
                    Stress FPU (Calor Máximo)
                  </button>
                  <button
                    className={`stress-toggle mem ${stressMem ? "checked" : ""} ${
                      stressSnap?.running ? "disabled" : ""
                    }`}
                    disabled={stressSnap?.running}
                    onClick={() => setStressMem((v) => !v)}
                  >
                    <MemoryStick
                      size={13}
                      color={stressMem ? "#b57bff" : undefined}
                    />
                    Stress Memória RAM
                  </button>
                </div>

                <div style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                    Threads:
                  </span>
                  <select
                    className="select"
                    style={{ height: 28 }}
                    disabled={stressSnap?.running}
                    value={stressThreadsMode}
                    onChange={(e) =>
                      setStressThreadsMode(
                        e.target.value as "all" | "half" | "single"
                      )
                    }
                  >
                    <option value="all">Todos os Núcleos (100%)</option>
                    <option value="half">Metade dos Núcleos (50%)</option>
                    <option value="single">1 Thread (Single-Core)</option>
                  </select>
                </div>
              </div>

              {/* 4-Pillar Diagnostic Debug Strip (Aquecimento / Throttling / Paradas / Estabilidade) */}
              <div className="diag-strip">
                <div
                  className={`diag-box ${
                    stressSnap?.overheating || (stressSnap?.overheat_events ?? 0) > 0
                      ? "crit"
                      : (stressSnap?.cpu_temp_c ?? 0) >= 78
                      ? "warn"
                      : "ok"
                  }`}
                >
                  <div
                    className="diag-icon"
                    style={{
                      background:
                        stressSnap?.overheating
                          ? "rgba(255,87,87,0.2)"
                          : "rgba(245,158,11,0.16)",
                      color: stressSnap?.overheating ? "#ff7a7a" : "#f59e0b",
                    }}
                  >
                    <Thermometer size={16} />
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div className="kpi-label">Aquecimento</div>
                    <div style={{ fontWeight: 700, fontSize: 12.5 }}>
                      {stressSnap?.cpu_temp_c != null
                        ? `${stressSnap.cpu_temp_c.toFixed(1)} °C`
                        : "Sensor N/D"}{" "}
                      <span
                        className="mono"
                        style={{
                          fontSize: 10.5,
                          color: "var(--text-muted)",
                          fontWeight: 400,
                        }}
                      >
                        {stressSnap?.cpu_temp_max_c != null
                          ? `(Máx ${stressSnap.cpu_temp_max_c.toFixed(1)}°)`
                          : ""}
                      </span>
                    </div>
                    <div style={{ fontSize: 10.5, color: "var(--text-secondary)" }}>
                      {(stressSnap?.overheat_events ?? 0) > 0
                        ? `${stressSnap?.overheat_events} pico(s) ≥ 85°C`
                        : "Temperatura sob controle"}
                    </div>
                  </div>
                </div>

                <div
                  className={`diag-box ${
                    stressSnap?.thermal_throttling ||
                    (stressSnap?.throttle_events ?? 0) > 0
                      ? "crit"
                      : "ok"
                  }`}
                >
                  <div
                    className="diag-icon"
                    style={{
                      background:
                        (stressSnap?.throttle_events ?? 0) > 0
                          ? "rgba(255,87,87,0.2)"
                          : "rgba(76,194,255,0.16)",
                      color:
                        (stressSnap?.throttle_events ?? 0) > 0
                          ? "#ff7a7a"
                          : "#4cc2ff",
                    }}
                  >
                    <Zap size={16} />
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div className="kpi-label">Thermal Throttling</div>
                    <div style={{ fontWeight: 700, fontSize: 12.5 }}>
                      {(stressSnap?.throttle_events ?? 0) > 0
                        ? `Detectado (${stressSnap?.throttle_events}×)`
                        : "Sem Throttling"}
                    </div>
                    <div className="mono" style={{ fontSize: 10.5, color: "var(--text-secondary)" }}>
                      Clock: {stressSnap?.cpu_clock_avg_mhz ?? 0} MHz{" "}
                      {(stressSnap?.cpu_clock_peak_mhz ?? 0) > 0
                        ? `(Pico ${stressSnap?.cpu_clock_peak_mhz})`
                        : ""}
                    </div>
                  </div>
                </div>

                <div
                  className={`diag-box ${
                    stressSnap?.stall_detected ||
                    (stressSnap?.stall_events ?? 0) > 0
                      ? "warn"
                      : "ok"
                  }`}
                >
                  <div
                    className="diag-icon"
                    style={{
                      background:
                        (stressSnap?.stall_events ?? 0) > 0
                          ? "rgba(245,158,11,0.2)"
                          : "rgba(181,123,255,0.16)",
                      color:
                        (stressSnap?.stall_events ?? 0) > 0
                          ? "#fcd34d"
                          : "#b57bff",
                    }}
                  >
                    <AlertTriangle size={16} />
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div className="kpi-label">Paradas / Engasgos</div>
                    <div style={{ fontWeight: 700, fontSize: 12.5 }}>
                      {(stressSnap?.stall_events ?? 0) > 0
                        ? `${stressSnap?.stall_events} queda(s) de vazão`
                        : "0 Paradas"}
                    </div>
                    <div className="mono" style={{ fontSize: 10.5, color: "var(--text-secondary)" }}>
                      Vazão: {(stressSnap?.current_mops ?? 0).toFixed(1)} MOPS
                      {(stressSnap?.peak_mops ?? 0) > 0
                        ? ` (Pico ${stressSnap?.peak_mops.toFixed(1)})`
                        : ""}
                    </div>
                  </div>
                </div>

                <div
                  className={`diag-box ${
                    (stressSnap?.stability_score ?? 100) < 70
                      ? "crit"
                      : (stressSnap?.stability_score ?? 100) < 92
                      ? "warn"
                      : "ok"
                  }`}
                >
                  <div
                    className="diag-icon"
                    style={{
                      background:
                        (stressSnap?.stability_score ?? 100) >= 92
                          ? "rgba(59,209,111,0.18)"
                          : "rgba(245,158,11,0.2)",
                      color:
                        (stressSnap?.stability_score ?? 100) >= 92
                          ? "#3bd16f"
                          : "#f59e0b",
                    }}
                  >
                    {(stressSnap?.stability_score ?? 100) >= 92 ? (
                      <ShieldCheck size={16} />
                    ) : (
                      <ShieldAlert size={16} />
                    )}
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div className="kpi-label">Índice Estabilidade</div>
                    <div
                      className="mono"
                      style={{
                        fontWeight: 800,
                        fontSize: 14,
                        color:
                          (stressSnap?.stability_score ?? 100) >= 92
                            ? "#3bd16f"
                            : (stressSnap?.stability_score ?? 100) >= 70
                            ? "#f59e0b"
                            : "#ff5757",
                      }}
                    >
                      {stressSnap?.stability_score ?? 100} / 100
                    </div>
                    <div className="mono" style={{ fontSize: 10.5, color: "var(--text-secondary)" }}>
                      CPU {(stressSnap?.cpu_usage_percent ?? 0).toFixed(0)}% · RAM{" "}
                      {(stressSnap?.mem_usage_percent ?? 0).toFixed(0)}%
                    </div>
                  </div>
                </div>
              </div>
            </div>

            {/* 3 Live Synchronized Stability Charts */}
            <div className="grid-3">
              <div className="card">
                <div className="card-title">
                  <span>Temperatura CPU (°C) &amp; Carga (%)</span>
                  <span className="mono" style={{ color: "#f59e0b" }}>
                    {stressSnap?.cpu_temp_c != null
                      ? `${stressSnap.cpu_temp_c.toFixed(1)}°C`
                      : "—"}{" "}
                    · {(stressSnap?.cpu_usage_percent ?? 0).toFixed(0)}%
                  </span>
                </div>
                <LiveChart
                  data={
                    stressHistory.temp.length > 0 ? stressHistory.temp : [0]
                  }
                  secondaryData={
                    stressHistory.cpu.length > 0 ? stressHistory.cpu : undefined
                  }
                  color="#f59e0b"
                  secondaryColor="#4cc2ff"
                  maxValue={100}
                  height={135}
                  topRightLabel="━ °C  ┅ CPU%"
                />
              </div>

              <div className="card">
                <div className="card-title">
                  <span>Clock CPU (MHz) — Detector de Throttling</span>
                  <span className="mono" style={{ color: "#4cc2ff" }}>
                    {stressSnap?.cpu_clock_avg_mhz ?? 0} MHz
                  </span>
                </div>
                <LiveChart
                  data={
                    stressHistory.clock.length > 0 ? stressHistory.clock : [0]
                  }
                  color="#4cc2ff"
                  maxValue={Math.max(stressSnap?.cpu_clock_peak_mhz ?? 4000, 1000)}
                  height={135}
                  topRightLabel={`Min ${stressSnap?.cpu_clock_min_mhz ?? 0} · Max ${
                    stressSnap?.cpu_clock_max_mhz ?? 0
                  }`}
                />
              </div>

              <div className="card">
                <div className="card-title">
                  <span>Vazão (MOPS) — Detector de Paradas</span>
                  <span className="mono" style={{ color: "#3bd16f" }}>
                    {(stressSnap?.current_mops ?? 0).toFixed(1)} MOPS
                  </span>
                </div>
                <LiveChart
                  data={
                    stressHistory.mops.length > 0 ? stressHistory.mops : [0]
                  }
                  color="#3bd16f"
                  maxValue={Math.max((stressSnap?.peak_mops ?? 10) * 1.1, 10)}
                  height={135}
                  topRightLabel={
                    (stressSnap?.mem_bandwidth_gb_s ?? 0) > 0
                      ? `RAM ${stressSnap?.mem_bandwidth_gb_s.toFixed(1)} GB/s`
                      : `Média ${(stressSnap?.avg_mops ?? 0).toFixed(1)}`
                  }
                />
              </div>
            </div>

            {/* Live Debug Event Timeline Console */}
            <div className="card">
              <div className="card-title">
                <span
                  style={{ display: "inline-flex", alignItems: "center", gap: 6 }}
                >
                  <Terminal size={14} color="#4cc2ff" /> Log de Depuração ao Vivo
                  — Paradas, Throttling &amp; Aquecimento (
                  {stressSnap?.events.length ?? 0} evento(s))
                </span>
                <button
                  className="btn btn-sm"
                  disabled={!stressSnap || stressSnap.events.length === 0}
                  onClick={copyStressDebugLog}
                >
                  <ClipboardCopy size={11} /> Copiar Log
                </button>
              </div>
              <div className="debug-log-box">
                {!stressSnap || stressSnap.events.length === 0 ? (
                  <div style={{ color: "var(--text-muted)", padding: 6 }}>
                    Inicie o teste de stress contínuo acima para gravar eventos
                    de temperatura, quedas de frequência (thermal throttling) e
                    paradas/engasgos de desempenho em tempo real.
                  </div>
                ) : (
                  [...stressSnap.events].reverse().map((ev, i) => (
                    <div key={i} className={`debug-log-row lvl-${ev.level}`}>
                      <span
                        style={{
                          color: "var(--text-muted)",
                          flexShrink: 0,
                        }}
                      >
                        [{formatClockTimer(ev.elapsed_secs)}]
                      </span>
                      <span
                        className={`badge ${
                          ev.level === "crit"
                            ? "badge-danger"
                            : ev.level === "warn"
                            ? "badge-warn"
                            : ev.level === "ok"
                            ? "badge-ok"
                            : "badge-info"
                        }`}
                        style={{ flexShrink: 0 }}
                      >
                        {ev.level === "crit"
                          ? "CRÍTICO"
                          : ev.level === "warn"
                          ? "ALERTA"
                          : ev.level === "ok"
                          ? "OK"
                          : "INFO"}
                      </span>
                      <span style={{ fontWeight: 700, flexShrink: 0 }}>
                        {ev.title}:
                      </span>
                      <span style={{ color: "var(--text-secondary)" }}>
                        {ev.details}
                      </span>
                    </div>
                  ))
                )}
              </div>
            </div>

            {/* Quick One-Shot Benchmarks (Side by Side) */}
            <div className="grid-2">
              <div className="card">
                <div className="card-title">
                  <span
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 6,
                    }}
                  >
                    <Cpu size={14} color="#4cc2ff" /> Benchmark Rápido CPU
                  </span>
                  <button
                    className="btn btn-sm btn-primary"
                    disabled={cpuBenchLoading || stressSnap?.running}
                    onClick={runCpuBench}
                  >
                    <Play size={12} />{" "}
                    {cpuBenchLoading ? "Medindo..." : "Medir Pontuação CPU"}
                  </button>
                </div>
                <p
                  style={{
                    color: "var(--text-secondary)",
                    marginBottom: 12,
                    fontSize: 12,
                  }}
                >
                  Pontuação rápida Single-Core vs Multi-Core (inteiros 64-bit,
                  hash e FP64 em Rust nativo).
                </p>
                {cpuBenchResult ? (
                  <div className="grid-2">
                    <div className="kpi-card">
                      <div className="kpi-label">Single-Core / Multi-Core</div>
                      <div className="kpi-value" style={{ color: "#3bd16f" }}>
                        {cpuBenchResult.single_core_score.toLocaleString()} /{" "}
                        {cpuBenchResult.multi_core_score.toLocaleString()}
                      </div>
                      <div className="kpi-sub">
                        {cpuBenchResult.threads_used}T ·{" "}
                        {(
                          cpuBenchResult.multi_core_score /
                          Math.max(1, cpuBenchResult.single_core_score)
                        ).toFixed(2)}
                        x ({cpuBenchResult.scaling_efficiency_pct}% efic.)
                      </div>
                    </div>
                    <div className="kpi-card">
                      <div className="kpi-label">FP64 &amp; Inteiros</div>
                      <div className="kpi-value" style={{ color: "#b57bff" }}>
                        {cpuBenchResult.fp64_mflops} MFLOPS
                      </div>
                      <div className="kpi-sub">
                        {cpuBenchResult.integer_mops} MOPS ·{" "}
                        {cpuBenchResult.elapsed_ms} ms
                      </div>
                    </div>
                  </div>
                ) : (
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      gap: 6,
                      color: "var(--text-muted)",
                      fontSize: 11.5,
                    }}
                  >
                    <CheckCircle2 size={13} /> Clique em Medir para gerar
                    pontuação comparativa.
                  </div>
                )}
              </div>

              <div className="card">
                <div className="card-title">
                  <span
                    style={{
                      display: "inline-flex",
                      alignItems: "center",
                      gap: 6,
                    }}
                  >
                    <MemoryStick size={14} color="#b57bff" /> Cache &amp; Memory
                    Benchmark
                  </span>
                  <button
                    className="btn btn-sm btn-primary"
                    disabled={memBenchLoading || stressSnap?.running}
                    onClick={runMemBench}
                  >
                    <Play size={12} />{" "}
                    {memBenchLoading ? "Medindo..." : "Medir RAM & Latência"}
                  </button>
                </div>
                <p
                  style={{
                    color: "var(--text-secondary)",
                    marginBottom: 12,
                    fontSize: 12,
                  }}
                >
                  Largura de banda real de Leitura, Escrita e Cópia (64 MB) +
                  latência de Cache L1 e RAM.
                </p>
                {memBenchResult ? (
                  <div className="grid-2">
                    <div className="kpi-card">
                      <div className="kpi-label">Leitura / Escrita / Cópia</div>
                      <div className="kpi-value" style={{ color: "#4cc2ff" }}>
                        {memBenchResult.read_gb_s.toFixed(1)} /{" "}
                        {memBenchResult.write_gb_s.toFixed(1)} /{" "}
                        {memBenchResult.copy_gb_s.toFixed(1)} GB/s
                      </div>
                      <div className="kpi-sub">
                        Bloco {memBenchResult.buffer_mb} MB ·{" "}
                        {memBenchResult.elapsed_ms} ms
                      </div>
                    </div>
                    <div className="kpi-card">
                      <div className="kpi-label">Latência RAM / Cache L1</div>
                      <div className="kpi-value" style={{ color: "#f59e0b" }}>
                        {memBenchResult.ram_latency_ns.toFixed(1)} ns
                      </div>
                      <div className="kpi-sub">
                        Cache L1: {memBenchResult.l1_latency_ns.toFixed(2)} ns
                      </div>
                    </div>
                  </div>
                ) : (
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      gap: 6,
                      color: "var(--text-muted)",
                      fontSize: 11.5,
                    }}
                  >
                    <CheckCircle2 size={13} /> Clique em Medir para testar
                    velocidade e latência da RAM.
                  </div>
                )}
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
