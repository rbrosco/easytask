import React, { useState } from "react";
import {
  Activity,
  BatteryCharging,
  Cpu,
  Fan,
  Gauge,
  HardDrive,
  Play,
  RefreshCw,
  Thermometer,
  Usb,
  Zap,
} from "lucide-react";
import type { Aida64Snapshot, CpuBenchmarkResult } from "../types";
import { api } from "../api";
import { formatUptime } from "../utils/format";

interface Props {
  data: Aida64Snapshot | null;
  onRefresh: () => void;
}

type AidaTab = "sensors" | "storage" | "devices" | "system" | "benchmark";

export const Aida64View: React.FC<Props> = ({ data, onRefresh }) => {
  const [subTab, setSubTab] = useState<AidaTab>("sensors");
  const [benchLoading, setBenchLoading] = useState(false);
  const [benchResult, setBenchResult] = useState<CpuBenchmarkResult | null>(
    null
  );

  const runBench = async () => {
    setBenchLoading(true);
    try {
      const res = await api.runCpuBenchmark();
      setBenchResult(res);
    } finally {
      setBenchLoading(false);
    }
  };

  if (!data) {
    return (
      <div className="view-container">
        <div className="card">Lendo sensores AIDA64 e barramentos PCI/USB...</div>
      </div>
    );
  }

  const temps = data.sensors.filter((s) => s.category === "temperature");
  const fans = data.sensors.filter((s) => s.category === "fan");
  const volts = data.sensors.filter(
    (s) => s.category === "voltage" || s.category === "power" || s.category === "current"
  );

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Gauge size={20} color="#3bd16f" /> AIDA64 — Sensores, Diagnóstico &amp;
            Benchmark
          </div>
          <div className="view-subtitle">
            Sensores hwmon/ACPI, SMART de armazenamento, inventário PCI/USB e
            teste de desempenho Rust
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Atualizar Sensores
        </button>
      </div>

      <div className="chip-group">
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
          <Usb size={12} /> PCI &amp; USB ({data.pci_devices.length + data.usb_devices.length})
        </button>
        <button
          className={`chip ${subTab === "system" ? "active" : ""}`}
          onClick={() => setSubTab("system")}
        >
          <Activity size={12} /> Sistema &amp; Kernel
        </button>
        <button
          className={`chip ${subTab === "benchmark" ? "active" : ""}`}
          onClick={() => setSubTab("benchmark")}
        >
          <Cpu size={12} /> Benchmark CPU
        </button>
      </div>

      <div className="view-scroll">
        {subTab === "sensors" && (
          <>
            <div className="grid-2">
              <div className="card">
                <div className="card-title">
                  <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                    <Thermometer size={14} color="#f59e0b" /> Temperaturas ({temps.length})
                  </span>
                </div>
                {temps.length === 0 ? (
                  <div style={{ color: "var(--text-muted)" }}>
                    Nenhum sensor térmico encontrado em /sys/class/hwmon.
                  </div>
                ) : (
                  temps.map((t, i) => {
                    const hot = t.value >= 75;
                    const warm = t.value >= 55;
                    const color = hot ? "#ff5757" : warm ? "#f59e0b" : "#3bd16f";
                    return (
                      <div key={i} className="spec-row">
                        <span className="spec-key">
                          <span style={{ color: "var(--text-primary)" }}>
                            {t.label}
                          </span>{" "}
                          <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                            ({t.chip})
                          </span>
                        </span>
                        <span className="spec-val" style={{ color, fontWeight: 700 }}>
                          {t.value.toFixed(1)} {t.unit}
                          {t.critical ? (
                            <span style={{ color: "var(--text-muted)", fontWeight: 400 }}>
                              {" "}
                              / crit {t.critical}°C
                            </span>
                          ) : null}
                        </span>
                      </div>
                    );
                  })
                )}
              </div>

              <div className="card">
                <div className="card-title">
                  <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                    <Fan size={14} color="#4cc2ff" /> Ventoinhas, Tensões &amp; Energia
                  </span>
                </div>
                {fans.map((f, i) => (
                  <div key={`f-${i}`} className="spec-row">
                    <span className="spec-key">
                      {f.label} ({f.chip})
                    </span>
                    <span className="spec-val" style={{ color: "#4cc2ff" }}>
                      {Math.round(f.value)} RPM
                    </span>
                  </div>
                ))}
                {volts.map((v, i) => (
                  <div key={`v-${i}`} className="spec-row">
                    <span className="spec-key">
                      {v.label} ({v.chip})
                    </span>
                    <span className="spec-val" style={{ color: "#b57bff" }}>
                      {v.value.toFixed(2)} {v.unit}
                    </span>
                  </div>
                ))}
                {fans.length === 0 && volts.length === 0 && (
                  <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                    Nenhum sensor de RPM/tensão exposto pelo controlador Super I/O atual.
                  </div>
                )}
              </div>
            </div>

            {data.batteries.length > 0 && (
              <div className="card">
                <div className="card-title">
                  <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                    <BatteryCharging size={14} color="#3bd16f" /> Baterias &amp; Energia
                  </span>
                </div>
                <div className="grid-2">
                  {data.batteries.map((b) => (
                    <div key={b.name} className="core-card">
                      <div style={{ display: "flex", justifyContent: "space-between", fontWeight: 600 }}>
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
                        <span className="spec-key">Potência / Tensão / Ciclos</span>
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

        {subTab === "storage" && (
          <div className="card">
            <div className="card-title">Unidades de Armazenamento &amp; Saúde</div>
            <table className="tm-table">
              <thead>
                <tr>
                  <th>Dispositivo</th>
                  <th>Modelo</th>
                  <th>Tipo</th>
                  <th className="num">Capacidade</th>
                  <th>Scheduler</th>
                  <th className="num">Temp</th>
                  <th>Status</th>
                </tr>
              </thead>
              <tbody>
                {data.storage_devices.map((s) => (
                  <tr key={s.name}>
                    <td className="mono">{s.name}</td>
                    <td style={{ fontWeight: 600 }}>{s.model}</td>
                    <td>
                      <span className="badge badge-info">{s.media_type}</span>
                    </td>
                    <td className="num">{s.size_gb} GB</td>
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
        )}

        {subTab === "devices" && (
          <div className="grid-2">
            <div className="card">
              <div className="card-title">
                Barramento PCIe ({data.pci_devices.length})
              </div>
              <div style={{ maxHeight: 460, overflowY: "auto" }}>
                <table className="tm-table">
                  <thead>
                    <tr>
                      <th>Slot</th>
                      <th>Classe</th>
                      <th>Dispositivo</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.pci_devices.map((d, i) => (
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
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>

            <div className="card">
              <div className="card-title">
                Controladores &amp; Periféricos USB ({data.usb_devices.length})
              </div>
              <div style={{ maxHeight: 460, overflowY: "auto" }}>
                <table className="tm-table">
                  <thead>
                    <tr>
                      <th>Bus/Dev</th>
                      <th>ID</th>
                      <th>Descrição</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.usb_devices.map((u, i) => (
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
        )}

        {subTab === "system" && (
          <div className="card">
            <div className="card-title">Resumo do Sistema Operacional</div>
            <div className="spec-grid">
              <div className="spec-row">
                <span className="spec-key">Hostname</span>
                <span className="spec-val">{data.system.hostname}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Distribuição</span>
                <span className="spec-val">{data.system.distro}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Kernel Linux</span>
                <span className="spec-val">{data.system.kernel}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Arquitetura</span>
                <span className="spec-val">{data.system.arch}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Ambiente Gráfico</span>
                <span className="spec-val">{data.system.desktop_env}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Servidor de Display</span>
                <span className="spec-val">{data.system.display_server}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Uptime</span>
                <span className="spec-val">
                  {formatUptime(data.system.uptime_secs)}
                </span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Horário de Boot</span>
                <span className="spec-val">{data.system.boot_time_utc}</span>
              </div>
            </div>
          </div>
        )}

        {subTab === "benchmark" && (
          <div className="card">
            <div className="card-title">
              <span>Benchmark Nativo Rust (Single-Core &amp; Multi-Core)</span>
              <button
                className="btn btn-primary"
                disabled={benchLoading}
                onClick={runBench}
              >
                <Play size={13} />{" "}
                {benchLoading ? "Executando Teste..." : "Iniciar Benchmark CPU"}
              </button>
            </div>
            <p style={{ color: "var(--text-secondary)", marginBottom: 14 }}>
              Executa carga mista de hashing criptográfico (64-bit) e ponto
              flutuante FP64 em 1 thread e em todos os núcleos simultaneamente
              usando Rayon em Rust nativo.
            </p>
            {benchResult && (
              <div className="grid-4">
                <div className="kpi-card">
                  <div className="kpi-label">Single-Core</div>
                  <div className="kpi-value" style={{ color: "#4cc2ff" }}>
                    {benchResult.single_core_score.toLocaleString()} pts
                  </div>
                  <div className="kpi-sub">1 thread</div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Multi-Core</div>
                  <div className="kpi-value" style={{ color: "#3bd16f" }}>
                    {benchResult.multi_core_score.toLocaleString()} pts
                  </div>
                  <div className="kpi-sub">
                    {benchResult.threads_used} threads (
                    {(
                      benchResult.multi_core_score /
                      Math.max(1, benchResult.single_core_score)
                    ).toFixed(2)}
                    x escala)
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">
                    <Zap size={11} /> Desempenho FP64
                  </div>
                  <div className="kpi-value" style={{ color: "#b57bff" }}>
                    {benchResult.fp64_mflops} MFLOPS
                  </div>
                  <div className="kpi-sub">
                    {(benchResult.sha_ops_per_sec / 1_000_000).toFixed(1)}M
                    ops/s
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Tempo Total</div>
                  <div className="kpi-value">{benchResult.elapsed_ms} ms</div>
                  <div className="kpi-sub">Execução nativa compilada</div>
                </div>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
