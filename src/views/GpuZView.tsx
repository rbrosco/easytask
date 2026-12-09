import React, { useEffect, useState } from "react";
import {
  Activity,
  CheckCircle2,
  Cpu,
  Film,
  Monitor,
  RefreshCw,
  Thermometer,
  Tv,
  XCircle,
  Zap,
} from "lucide-react";
import type { GpuZInfo } from "../types";
import { LiveChart } from "../components/LiveChart";

interface Props {
  gpus: GpuZInfo[];
  onRefresh: () => void;
}

type GpuZTab = "card" | "sensors" | "apis" | "outputs";

interface GpuSensorHistory {
  util: number[];
  clock: number[];
  temp: number[];
  power: number[];
}

const pushLimited = (arr: number[], v: number): number[] => {
  const next = [...arr, v];
  return next.length > 60 ? next.slice(-60) : next;
};

const statsOf = (arr: number[]) => {
  if (arr.length === 0) return { min: 0, max: 0, avg: 0 };
  let min = arr[0];
  let max = arr[0];
  let sum = 0;
  for (const v of arr) {
    if (v < min) min = v;
    if (v > max) max = v;
    sum += v;
  }
  return { min, max, avg: sum / arr.length };
};

export const GpuZView: React.FC<Props> = ({ gpus, onRefresh }) => {
  const [selectedIdx, setSelectedIdx] = useState(0);
  const [subTab, setSubTab] = useState<GpuZTab>("card");
  const [historyByGpu, setHistoryByGpu] = useState<
    Record<string, GpuSensorHistory>
  >({});

  useEffect(() => {
    if (gpus.length === 0) return;
    setHistoryByGpu((prev) => {
      const next = { ...prev };
      for (const g of gpus) {
        const key = `${g.pci_slot}-${g.index}`;
        const cur = next[key] ?? { util: [], clock: [], temp: [], power: [] };
        next[key] = {
          util:
            g.utilization_percent != null
              ? pushLimited(cur.util, g.utilization_percent)
              : cur.util,
          clock:
            g.gpu_clock_mhz != null
              ? pushLimited(cur.clock, g.gpu_clock_mhz)
              : cur.clock,
          temp:
            g.temperature_c != null
              ? pushLimited(cur.temp, g.temperature_c)
              : cur.temp,
          power:
            g.power_draw_watts != null
              ? pushLimited(cur.power, g.power_draw_watts)
              : cur.power,
        };
      }
      return next;
    });
  }, [gpus]);

  if (gpus.length === 0) {
    return (
      <div className="view-container">
        <div className="view-header">
          <div className="view-title">GPU — Diagnóstico Gráfico</div>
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
  const histKey = `${gpu.pci_slot}-${gpu.index}`;
  const hist = historyByGpu[histKey] ?? {
    util: [],
    clock: [],
    temp: [],
    power: [],
  };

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

  const connectedOutputs = gpu.outputs.filter((o) => o.status === "connected");
  const utilStats = statsOf(hist.util);
  const clockStats = statsOf(hist.clock);
  const tempStats = statsOf(hist.temp);
  const powerStats = statsOf(hist.power);

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Monitor size={20} color={vendorColor} /> GPU — Especificações,
            Sensores, APIs &amp; Codecs
          </div>
          <div className="view-subtitle">
            Detecção completa NVIDIA (nvidia-smi), AMD (AMDGPU/ROCm), Intel
            (i915/Xe), OpenGL, Vulkan, VA-API e monitores EDID
          </div>
        </div>
        <div className="btn-row">
          {gpus.map((g, i) => (
            <button
              key={`${g.pci_slot}-${i}`}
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

      {/* Hero Banner */}
      <div
        className="card"
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 16,
          flexWrap: "wrap",
          borderColor: `${vendorColor}44`,
          background: `linear-gradient(120deg, ${vendorColor}14, var(--bg-surface) 58%)`,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 14, minWidth: 0 }}>
          <div
            style={{
              width: 60,
              height: 60,
              borderRadius: 10,
              background: `${vendorColor}1d`,
              border: `1px solid ${vendorColor}55`,
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              fontWeight: 800,
              color: vendorColor,
              fontSize: 13,
              flexShrink: 0,
            }}
          >
            <span>{gpu.vendor.toUpperCase().slice(0, 6)}</span>
            <span style={{ fontSize: 9.5, opacity: 0.85 }}>{gpu.drm_card}</span>
          </div>
          <div style={{ minWidth: 0 }}>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                flexWrap: "wrap",
              }}
            >
              <span style={{ fontSize: 16.5, fontWeight: 700 }}>{gpu.name}</span>
              <span className="badge badge-info">{gpu.gpu_type}</span>
              {gpu.pstate && (
                <span className="badge badge-muted mono">{gpu.pstate}</span>
              )}
            </div>
            <div
              className="mono"
              style={{ fontSize: 11.5, color: "var(--text-secondary)", marginTop: 2 }}
            >
              PCI {gpu.pci_slot} · ID {gpu.pci_id} (Rev {gpu.pci_revision}) ·
              Driver {gpu.kernel_driver} · {gpu.pcie_link_speed}{" "}
              {gpu.pcie_link_width !== "-" ? gpu.pcie_link_width : ""}
            </div>
          </div>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 20 }}>
          {gpu.temperature_c != null && (
            <div style={{ textAlign: "right" }}>
              <div className="kpi-label">Temperatura</div>
              <div
                className="kpi-value"
                style={{
                  color:
                    gpu.temperature_c >= 80
                      ? "#ff5757"
                      : gpu.temperature_c >= 65
                      ? "#f59e0b"
                      : "#3bd16f",
                }}
              >
                {gpu.temperature_c.toFixed(1)} °C
              </div>
              <div className="kpi-sub">
                {gpu.temp_hotspot_c != null
                  ? `Hotspot ${gpu.temp_hotspot_c.toFixed(1)}°C`
                  : "Núcleo GPU"}
              </div>
            </div>
          )}
          <div style={{ textAlign: "right" }}>
            <div className="kpi-label">Clock GPU</div>
            <div className="kpi-value" style={{ color: vendorColor }}>
              {gpu.gpu_clock_mhz != null ? `${gpu.gpu_clock_mhz} MHz` : "Ativa"}
            </div>
            {gpu.gpu_max_clock_mhz != null && (
              <div className="kpi-sub mono">
                Faixa {gpu.gpu_min_clock_mhz ?? "—"}–{gpu.gpu_max_clock_mhz} MHz
              </div>
            )}
          </div>
        </div>
      </div>

      {/* GPU-Z Sub-Tabs */}
      <div className="chip-group">
        <button
          className={`chip ${subTab === "card" ? "active" : ""}`}
          onClick={() => setSubTab("card")}
        >
          <Cpu size={12} /> Placa de Vídeo
        </button>
        <button
          className={`chip ${subTab === "sensors" ? "active" : ""}`}
          onClick={() => setSubTab("sensors")}
        >
          <Activity size={12} /> Sensores ao Vivo
        </button>
        <button
          className={`chip ${subTab === "apis" ? "active" : ""}`}
          onClick={() => setSubTab("apis")}
        >
          <Film size={12} /> APIs &amp; Codecs ({gpu.video_codecs.length})
        </button>
        <button
          className={`chip ${subTab === "outputs" ? "active" : ""}`}
          onClick={() => setSubTab("outputs")}
        >
          <Tv size={12} /> Monitores &amp; Saídas ({connectedOutputs.length}/
          {gpu.outputs.length})
        </button>
      </div>

      <div className="view-scroll">
        {/* TAB 1: GRAPHICS CARD SPECS */}
        {subTab === "card" && (
          <>
            <div className="grid-4">
              <div className="kpi-card">
                <div className="kpi-label">Carga GPU</div>
                <div className="kpi-value" style={{ color: vendorColor }}>
                  {gpu.utilization_percent != null
                    ? `${gpu.utilization_percent.toFixed(1)}%`
                    : "N/D"}
                </div>
                <div className="kpi-sub">
                  {gpu.mem_utilization_percent != null
                    ? `Controlador Mem: ${gpu.mem_utilization_percent.toFixed(0)}%`
                    : "Atividade do motor gráfico"}
                </div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Memória de Vídeo</div>
                <div className="kpi-value">
                  {gpu.vram_total_mb
                    ? `${(gpu.vram_total_mb / 1024).toFixed(1)} GB`
                    : gpu.shared_vram_mb
                    ? `${(gpu.shared_vram_mb / 1024).toFixed(1)} GB`
                    : "Compartilhada"}
                </div>
                <div className="kpi-sub">
                  {gpu.vram_used_mb != null
                    ? `Dedicada: ${gpu.vram_used_mb} / ${gpu.vram_total_mb} MB`
                    : gpu.unified_memory
                    ? "Memória Unificada (RAM)"
                    : "iGPU usa RAM do sistema"}
                </div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">
                  <Thermometer size={11} style={{ marginRight: 4 }} />
                  Temperatura / Fan
                </div>
                <div className="kpi-value" style={{ color: "#f59e0b" }}>
                  {gpu.temperature_c != null
                    ? `${gpu.temperature_c.toFixed(1)} °C`
                    : "Integrada"}
                </div>
                <div className="kpi-sub">
                  Fan:{" "}
                  {gpu.fan_rpm != null
                    ? `${gpu.fan_rpm} RPM`
                    : gpu.fan_speed_percent != null
                    ? `${gpu.fan_speed_percent}%`
                    : "Passivo / Cooler CPU"}
                </div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">
                  <Zap size={11} style={{ marginRight: 4 }} />
                  Potência / Tensão
                </div>
                <div className="kpi-value">
                  {gpu.power_draw_watts != null
                    ? `${gpu.power_draw_watts} W`
                    : gpu.voltage_mv != null
                    ? `${gpu.voltage_mv} mV`
                    : "—"}
                </div>
                <div className="kpi-sub">
                  {gpu.power_limit_watts != null
                    ? `Limite TDP: ${gpu.power_limit_watts} W`
                    : gpu.voltage_mv != null
                    ? `Tensão núcleo: ${gpu.voltage_mv} mV`
                    : "Gerenciada pelo SoC"}
                </div>
              </div>
            </div>

            {vramPct !== null && (
              <div className="card">
                <div className="card-title">
                  <span>Uso de VRAM Dedicada</span>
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

            <div className="grid-2">
              <div className="card">
                <div className="card-title">Identificação &amp; Barramento</div>
                <div className="spec-row">
                  <span className="spec-key">Fabricante / Subfabricante</span>
                  <span className="spec-val">
                    {gpu.vendor} / {gpu.subsystem_vendor}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Subsistema (Placa)</span>
                  <span className="spec-val">{gpu.subsystem_device}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Tipo de GPU</span>
                  <span className="spec-val">{gpu.gpu_type}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">PCI Slot / ID / Revisão</span>
                  <span className="spec-val">
                    {gpu.pci_slot} · {gpu.pci_id} ({gpu.pci_revision})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Interface PCIe (Atual)</span>
                  <span className="spec-val">
                    {gpu.pcie_link_speed} ({gpu.pcie_link_width})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Interface PCIe (Máxima)</span>
                  <span className="spec-val">
                    {gpu.pcie_max_link_speed} ({gpu.pcie_max_link_width})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Resizable BAR (SAM)</span>
                  <span className="spec-val">
                    {gpu.resizable_bar === true
                      ? "Habilitado"
                      : gpu.resizable_bar === false
                      ? "Desabilitado"
                      : "N/D"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Dispositivo DRM / Render</span>
                  <span className="spec-val">
                    {gpu.drm_card} · {gpu.render_node}
                  </span>
                </div>
              </div>

              <div className="card">
                <div className="card-title">Drivers, Clocks &amp; Memória</div>
                <div className="spec-row">
                  <span className="spec-key">Driver do Kernel</span>
                  <span className="spec-val">{gpu.kernel_driver}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Versão do Driver Gráfico</span>
                  <span className="spec-val">{gpu.driver_version}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Versão vBIOS</span>
                  <span className="spec-val">{gpu.vbios_version}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Clock GPU (Atual / Faixa)</span>
                  <span className="spec-val">
                    {gpu.gpu_clock_mhz != null ? `${gpu.gpu_clock_mhz} MHz` : "—"} (
                    {gpu.gpu_min_clock_mhz ?? "—"}–{gpu.gpu_max_clock_mhz ?? "—"} MHz)
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Clock Memória (Atual / Máx)</span>
                  <span className="spec-val">
                    {gpu.mem_clock_mhz != null ? `${gpu.mem_clock_mhz} MHz` : "N/D"}
                    {gpu.mem_max_clock_mhz != null
                      ? ` / ${gpu.mem_max_clock_mhz} MHz`
                      : ""}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">VRAM Dedicada</span>
                  <span className="spec-val">
                    {gpu.vram_total_mb != null
                      ? `${gpu.vram_total_mb} MB`
                      : "Nenhuma (iGPU)"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Memória Compartilhada / Unificada</span>
                  <span className="spec-val">
                    {gpu.shared_vram_mb != null
                      ? `${gpu.shared_vram_mb} MB (${
                          gpu.unified_memory ? "Unificada" : "Compartilhada"
                        })`
                      : gpu.unified_memory
                      ? "Sim (RAM do sistema)"
                      : "Não"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Renderização Direta (DRI)</span>
                  <span className="spec-val">
                    <span
                      className={`badge ${
                        gpu.direct_rendering ? "badge-ok" : "badge-warn"
                      }`}
                    >
                      {gpu.direct_rendering ? "Ativa (Acelerada HW)" : "Software"}
                    </span>
                  </span>
                </div>
              </div>
            </div>
          </>
        )}

        {/* TAB 2: LIVE SENSORS */}
        {subTab === "sensors" && (
          <>
            <div className="grid-2">
              <div className="card">
                <div className="card-title">
                  <span>Carga da GPU (%)</span>
                  <span className="mono" style={{ color: vendorColor }}>
                    {gpu.utilization_percent != null
                      ? `${gpu.utilization_percent.toFixed(1)}%`
                      : "N/D"}
                  </span>
                </div>
                <LiveChart
                  data={hist.util.length > 0 ? hist.util : [0]}
                  color={vendorColor}
                  maxValue={100}
                  height={145}
                  topRightLabel={
                    hist.util.length > 0
                      ? `Min ${utilStats.min.toFixed(0)}% · Max ${utilStats.max.toFixed(0)}%`
                      : "Aguardando amostras..."
                  }
                />
              </div>

              <div className="card">
                <div className="card-title">
                  <span>Clock do Núcleo Gráfico (MHz)</span>
                  <span className="mono" style={{ color: "#4cc2ff" }}>
                    {gpu.gpu_clock_mhz != null ? `${gpu.gpu_clock_mhz} MHz` : "N/D"}
                  </span>
                </div>
                <LiveChart
                  data={hist.clock.length > 0 ? hist.clock : [0]}
                  color="#4cc2ff"
                  maxValue={gpu.gpu_max_clock_mhz ?? 2000}
                  height={145}
                  topRightLabel={
                    hist.clock.length > 0
                      ? `Min ${Math.round(clockStats.min)} · Max ${Math.round(clockStats.max)} MHz`
                      : "Sem leitura de clock"
                  }
                />
              </div>

              <div className="card">
                <div className="card-title">
                  <span>Temperatura GPU (°C)</span>
                  <span className="mono" style={{ color: "#f59e0b" }}>
                    {gpu.temperature_c != null
                      ? `${gpu.temperature_c.toFixed(1)} °C`
                      : "N/D"}
                  </span>
                </div>
                <LiveChart
                  data={hist.temp.length > 0 ? hist.temp : [0]}
                  color="#f59e0b"
                  maxValue={100}
                  height={145}
                  topRightLabel={
                    hist.temp.length > 0
                      ? `Min ${tempStats.min.toFixed(1)}°C · Max ${tempStats.max.toFixed(1)}°C`
                      : "Sensor dedicado ausente"
                  }
                />
              </div>

              <div className="card">
                <div className="card-title">
                  <span>Consumo Elétrico (Watts)</span>
                  <span className="mono" style={{ color: "#b57bff" }}>
                    {gpu.power_draw_watts != null
                      ? `${gpu.power_draw_watts.toFixed(1)} W`
                      : "N/D"}
                  </span>
                </div>
                <LiveChart
                  data={hist.power.length > 0 ? hist.power : [0]}
                  color="#b57bff"
                  maxValue={gpu.power_limit_watts ?? 150}
                  height={145}
                  topRightLabel={
                    hist.power.length > 0
                      ? `Min ${powerStats.min.toFixed(1)}W · Max ${powerStats.max.toFixed(1)}W`
                      : "Medição direta não exposta"
                  }
                />
              </div>
            </div>

            <div className="card">
              <div className="card-title">
                Leituras Adicionais de Sensores da GPU
              </div>
              <div className="spec-grid">
                <div className="spec-row">
                  <span className="spec-key">Temperatura Hotspot / Junção</span>
                  <span className="spec-val">
                    {gpu.temp_hotspot_c != null ? `${gpu.temp_hotspot_c} °C` : "N/D"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Temperatura Memória VRAM</span>
                  <span className="spec-val">
                    {gpu.temp_mem_c != null ? `${gpu.temp_mem_c} °C` : "N/D"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Tensão do Núcleo (VDDC)</span>
                  <span className="spec-val">
                    {gpu.voltage_mv != null ? `${gpu.voltage_mv} mV` : "N/D"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Rotação da Ventoinha</span>
                  <span className="spec-val">
                    {gpu.fan_rpm != null
                      ? `${gpu.fan_rpm} RPM`
                      : gpu.fan_speed_percent != null
                      ? `${gpu.fan_speed_percent}%`
                      : "N/D"}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Estado de Desempenho (P-State)</span>
                  <span className="spec-val">{gpu.pstate ?? "Auto"}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Uso do Controlador de Memória</span>
                  <span className="spec-val">
                    {gpu.mem_utilization_percent != null
                      ? `${gpu.mem_utilization_percent.toFixed(1)}%`
                      : "N/D"}
                  </span>
                </div>
              </div>
            </div>
          </>
        )}

        {/* TAB 3: APIS & HARDWARE VIDEO CODECS */}
        {subTab === "apis" && (
          <>
            <div className="grid-2">
              <div className="card">
                <div className="card-title">OpenGL &amp; Vulkan</div>
                <div className="spec-row">
                  <span className="spec-key">Renderizador OpenGL</span>
                  <span className="spec-val">{gpu.opengl_renderer}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">OpenGL Core Profile</span>
                  <span className="spec-val">{gpu.opengl_version}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">GLSL (Shading Language)</span>
                  <span className="spec-val">{gpu.glsl_version}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">OpenGL ES</span>
                  <span className="spec-val">{gpu.gles_version}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Vulkan API</span>
                  <span className="spec-val">{gpu.vulkan_version}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Driver Vulkan</span>
                  <span className="spec-val">{gpu.vulkan_driver}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Conformidade Vulkan</span>
                  <span className="spec-val">{gpu.vulkan_conformance}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Driver Aceleração de Vídeo</span>
                  <span className="spec-val">{gpu.vaapi_driver}</span>
                </div>
              </div>

              <div className="card">
                <div className="card-title">
                  APIs Gráficas &amp; Compute Detectadas ({gpu.compute_apis.length})
                </div>
                <div
                  style={{
                    display: "flex",
                    flexWrap: "wrap",
                    gap: 6,
                    marginBottom: 14,
                  }}
                >
                  {gpu.compute_apis.map((apiName) => (
                    <span key={apiName} className="badge badge-ok mono">
                      {apiName}
                    </span>
                  ))}
                </div>
                <div style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                  As versões de OpenGL, Vulkan e aceleração de vídeo por
                  hardware (VA-API / NVENC) são consultadas diretamente no
                  driver gráfico ativo do sistema.
                </div>
              </div>
            </div>

            <div className="card">
              <div className="card-title">
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <Film size={14} color={vendorColor} /> Aceleração de Codecs de
                  Vídeo por Hardware ({gpu.video_codecs.length})
                </span>
              </div>
              {gpu.video_codecs.length === 0 ? (
                <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                  Nenhum perfil VA-API / NVDEC reportado (instale{" "}
                  <span className="mono">libva-utils</span> para listar codecs
                  no Linux).
                </div>
              ) : (
                <div className="table-scroll">
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Codec</th>
                        <th>Decodificação (Decode)</th>
                        <th>Codificação (Encode)</th>
                        <th>Perfis Suportados</th>
                      </tr>
                    </thead>
                    <tbody>
                      {gpu.video_codecs.map((c) => (
                        <tr key={c.codec}>
                          <td style={{ fontWeight: 700 }}>{c.codec}</td>
                          <td>
                            {c.decode ? (
                              <span className="badge badge-ok">
                                <CheckCircle2 size={11} /> Hardware
                              </span>
                            ) : (
                              <span className="badge badge-muted">
                                <XCircle size={11} /> Não
                              </span>
                            )}
                          </td>
                          <td>
                            {c.encode ? (
                              <span className="badge badge-info">
                                <CheckCircle2 size={11} /> Hardware
                              </span>
                            ) : (
                              <span className="badge badge-muted">
                                <XCircle size={11} /> Não
                              </span>
                            )}
                          </td>
                          <td
                            className="mono"
                            style={{ color: "var(--text-secondary)", fontSize: 11 }}
                          >
                            {c.details}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </>
        )}

        {/* TAB 4: MONITORS & OUTPUTS */}
        {subTab === "outputs" && (
          <div className="card">
            <div className="card-title">
              Saídas de Vídeo &amp; Monitores EDID ({connectedOutputs.length}{" "}
              conectado(s) de {gpu.outputs.length})
            </div>
            {gpu.outputs.length === 0 ? (
              <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                Nenhum conector de vídeo listado para esta GPU.
              </div>
            ) : (
              <div className="grid-2">
                {gpu.outputs.map((o) => {
                  const isConn = o.status === "connected";
                  return (
                    <div
                      key={o.connector}
                      className="core-card"
                      style={{
                        gap: 8,
                        borderColor: isConn
                          ? `${vendorColor}55`
                          : "var(--border)",
                      }}
                    >
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          alignItems: "center",
                          gap: 8,
                        }}
                      >
                        <div>
                          <div style={{ fontWeight: 700, fontSize: 13 }}>
                            {o.monitor_name ?? o.connector}
                          </div>
                          <div
                            className="mono"
                            style={{ fontSize: 11, color: "var(--text-muted)" }}
                          >
                            Conector: {o.connector} · DPMS: {o.dpms}
                          </div>
                        </div>
                        <span
                          className={`badge ${
                            isConn ? "badge-ok" : "badge-muted"
                          }`}
                        >
                          {isConn ? "Conectado" : "Desconectado"}
                        </span>
                      </div>

                      {isConn && (
                        <>
                          <div className="spec-row">
                            <span className="spec-key">Resolução Principal</span>
                            <span className="spec-val" style={{ color: vendorColor }}>
                              {o.current_mode}
                            </span>
                          </div>
                          {o.available_modes.length > 0 && (
                            <div>
                              <div
                                style={{
                                  fontSize: 10.5,
                                  color: "var(--text-muted)",
                                  marginBottom: 4,
                                }}
                              >
                                Modos Suportados ({o.available_modes.length}):
                              </div>
                              <div
                                style={{
                                  display: "flex",
                                  flexWrap: "wrap",
                                  gap: 4,
                                }}
                              >
                                {o.available_modes.map((m) => (
                                  <span
                                    key={m}
                                    className="badge badge-muted mono"
                                    style={{ fontSize: 10 }}
                                  >
                                    {m}
                                  </span>
                                ))}
                              </div>
                            </div>
                          )}
                        </>
                      )}
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
