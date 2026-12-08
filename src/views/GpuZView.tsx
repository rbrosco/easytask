import React, { useState } from "react";
import { Monitor, RefreshCw, Thermometer, Zap } from "lucide-react";
import type { GpuZInfo } from "../types";

interface Props {
  gpus: GpuZInfo[];
  onRefresh: () => void;
}

export const GpuZView: React.FC<Props> = ({ gpus, onRefresh }) => {
  const [selectedIdx, setSelectedIdx] = useState(0);

  if (gpus.length === 0) {
    return (
      <div className="view-container">
        <div className="view-header">
          <div className="view-title">GPU-Z — Diagnóstico Gráfico</div>
          <button className="btn" onClick={onRefresh}>
            <RefreshCw size={13} /> Atualizar
          </button>
        </div>
        <div className="card">
          Nenhuma GPU DRM/PCI detectada em /sys/class/drm.
        </div>
      </div>
    );
  }

  const gpu = gpus[Math.min(selectedIdx, gpus.length - 1)];
  const vendorColor =
    gpu.vendor === "NVIDIA"
      ? "#3bd16f"
      : gpu.vendor === "AMD"
      ? "#ff5757"
      : "#4cc2ff";

  const vramPct =
    gpu.vram_total_mb && gpu.vram_used_mb != null
      ? Math.min(100, (gpu.vram_used_mb / gpu.vram_total_mb) * 100)
      : null;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Monitor size={20} color={vendorColor} /> GPU-Z — Especificações e
            Sensores da GPU
          </div>
          <div className="view-subtitle">
            Detecção automática NVIDIA (nvidia-smi), AMD (AMDGPU/ROCm) e Intel
            (i915/Xe DRM)
          </div>
        </div>
        <div className="btn-row">
          {gpus.map((g, i) => (
            <button
              key={g.pci_slot}
              className={`btn btn-sm ${i === selectedIdx ? "btn-primary" : ""}`}
              onClick={() => setSelectedIdx(i)}
            >
              GPU #{i}: {g.vendor}
            </button>
          ))}
          <button className="btn" onClick={onRefresh}>
            <RefreshCw size={13} /> Atualizar
          </button>
        </div>
      </div>

      <div className="view-scroll">
        {/* Hero Banner */}
        <div
          className="card"
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 16,
            borderColor: `${vendorColor}44`,
            background: `linear-gradient(120deg, ${vendorColor}14, var(--bg-surface) 58%)`,
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
            <div
              style={{
                width: 60,
                height: 60,
                borderRadius: 10,
                background: `${vendorColor}1d`,
                border: `1px solid ${vendorColor}55`,
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                fontWeight: 800,
                color: vendorColor,
                fontSize: 13,
              }}
            >
              {gpu.vendor.toUpperCase().slice(0, 6)}
            </div>
            <div>
              <div style={{ fontSize: 17, fontWeight: 700 }}>{gpu.name}</div>
              <div
                className="mono"
                style={{ fontSize: 12, color: "var(--text-secondary)" }}
              >
                PCI {gpu.pci_slot} · ID {gpu.pci_id} · Driver {gpu.kernel_driver}{" "}
                · {gpu.pcie_link_speed} {gpu.pcie_link_width}
              </div>
            </div>
          </div>

          <div style={{ textAlign: "right" }}>
            <div className="kpi-label">Clock GPU</div>
            <div className="kpi-value" style={{ color: vendorColor }}>
              {gpu.gpu_clock_mhz != null ? `${gpu.gpu_clock_mhz} MHz` : "Ativa"}
            </div>
            {gpu.gpu_max_clock_mhz != null && (
              <div className="kpi-sub mono">
                Boost Máx: {gpu.gpu_max_clock_mhz} MHz
              </div>
            )}
          </div>
        </div>

        {/* Live Telemetry Cards */}
        <div className="grid-4">
          <div className="kpi-card">
            <div className="kpi-label">Carga GPU</div>
            <div className="kpi-value" style={{ color: vendorColor }}>
              {gpu.utilization_percent != null
                ? `${gpu.utilization_percent.toFixed(1)}%`
                : "N/D"}
            </div>
            <div className="kpi-sub">Atividade do núcleo gráfico</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">VRAM</div>
            <div className="kpi-value">
              {gpu.vram_total_mb ? `${gpu.vram_total_mb} MB` : "Compartilhada"}
            </div>
            <div className="kpi-sub">
              {gpu.vram_used_mb != null
                ? `Usada: ${gpu.vram_used_mb} MB`
                : "iGPU usa RAM do sistema"}
            </div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">
              <Thermometer size={11} style={{ marginRight: 4 }} />
              Temperatura
            </div>
            <div className="kpi-value" style={{ color: "#f59e0b" }}>
              {gpu.temperature_c != null ? `${gpu.temperature_c.toFixed(1)} °C` : "—"}
            </div>
            <div className="kpi-sub">
              Fan:{" "}
              {gpu.fan_rpm != null
                ? `${gpu.fan_rpm} RPM`
                : gpu.fan_speed_percent != null
                ? `${gpu.fan_speed_percent}%`
                : "Passivo / Integrado"}
            </div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">
              <Zap size={11} style={{ marginRight: 4 }} />
              Consumo (TDP)
            </div>
            <div className="kpi-value">
              {gpu.power_draw_watts != null ? `${gpu.power_draw_watts} W` : "—"}
            </div>
            <div className="kpi-sub">
              Limite:{" "}
              {gpu.power_limit_watts != null ? `${gpu.power_limit_watts} W` : "N/D"}
            </div>
          </div>
        </div>

        {vramPct !== null && (
          <div className="card">
            <div className="card-title">
              <span>Uso de Memória de Vídeo (VRAM)</span>
              <span className="mono">
                {gpu.vram_used_mb} MB / {gpu.vram_total_mb} MB (
                {vramPct.toFixed(1)}%)
              </span>
            </div>
            <div className="bar-track" style={{ height: 10 }}>
              <div
                className="bar-fill"
                style={{ width: `${vramPct}%`, background: vendorColor }}
              />
            </div>
          </div>
        )}

        {/* Specs + Compute APIs */}
        <div className="grid-2">
          <div className="card">
            <div className="card-title">Especificações Técnicas</div>
            <div className="spec-row">
              <span className="spec-key">Fabricante</span>
              <span className="spec-val">{gpu.vendor}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Barramento PCIe</span>
              <span className="spec-val">
                {gpu.pcie_link_speed} ({gpu.pcie_link_width})
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Versão do Driver</span>
              <span className="spec-val">{gpu.driver_version}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">vBIOS</span>
              <span className="spec-val">{gpu.vbios_version}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Clock Memória</span>
              <span className="spec-val">
                {gpu.mem_clock_mhz != null ? `${gpu.mem_clock_mhz} MHz` : "N/D"}
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Faixa de Clock GPU</span>
              <span className="spec-val">
                {gpu.gpu_min_clock_mhz ?? "—"} — {gpu.gpu_max_clock_mhz ?? "—"}{" "}
                MHz
              </span>
            </div>
          </div>

          <div className="card">
            <div className="card-title">APIs Gráficas &amp; Compute</div>
            <div style={{ display: "flex", flexWrap: "wrap", gap: 6, marginBottom: 14 }}>
              {gpu.compute_apis.map((apiName) => (
                <span key={apiName} className="badge badge-ok mono">
                  {apiName}
                </span>
              ))}
            </div>

            <div className="card-title">
              Saídas de Vídeo ({gpu.outputs.length})
            </div>
            {gpu.outputs.length === 0 ? (
              <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                Nenhum conector DRM listado.
              </div>
            ) : (
              gpu.outputs.map((o) => (
                <div key={o.connector} className="spec-row">
                  <span className="spec-key">{o.connector}</span>
                  <span className="spec-val">
                    <span
                      className={`badge ${
                        o.status === "connected" ? "badge-ok" : "badge-muted"
                      }`}
                      style={{ marginRight: 8 }}
                    >
                      {o.status === "connected" ? "Conectado" : "Desconectado"}
                    </span>
                    {o.status === "connected" ? o.current_mode : ""}
                  </span>
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
