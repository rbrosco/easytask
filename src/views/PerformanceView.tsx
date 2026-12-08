import React, { useState } from "react";
import { Cpu, HardDrive, MemoryStick, Monitor, Network } from "lucide-react";
import type { PerformanceSnapshot } from "../types";
import { LiveChart } from "../components/LiveChart";
import {
  formatBytes,
  formatGhz,
  formatMbps,
  formatRate,
  formatUptime,
} from "../utils/format";

export interface PerfHistory {
  cpu: number[];
  mem: number[];
  netRx: number[];
  netTx: number[];
  diskRead: number[];
  diskWrite: number[];
  diskByMount: Record<string, { readMb: number[]; writeMb: number[] }>;
  gpu: number[];
}

interface Props {
  perf: PerformanceSnapshot | null;
  history: PerfHistory;
  onOpenDisksTab?: () => void;
}

type PerfPane = "cpu" | "mem" | "net" | "gpu" | `disk:${string}`;

export const PerformanceView: React.FC<Props> = ({
  perf,
  history,
  onOpenDisksTab,
}) => {
  const [pane, setPane] = useState<PerfPane>("cpu");
  const [showLogicalCores, setShowLogicalCores] = useState(false);

  if (!perf) {
    return (
      <div className="view-container">
        <div className="card">Coletando telemetria em tempo real...</div>
      </div>
    );
  }

  const primaryGpu = perf.gpus[0];
  const selectedDiskMount = pane.startsWith("disk:") ? pane.slice(5) : null;
  const selectedDisk = selectedDiskMount
    ? perf.disks.find((d) => d.mount_point === selectedDiskMount) ??
      perf.disks[0]
    : null;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">Desempenho</div>
          <div className="view-subtitle">
            Monitoramento em tempo real estilo Windows 11 Task Manager (cada disco
            separado · janela de 60s)
          </div>
        </div>
      </div>

      <div className="perf-layout">
        {/* Left Sidebar Sparkline Cards */}
        <div className="perf-list">
          <button
            className={`perf-item ${pane === "cpu" ? "active" : ""}`}
            onClick={() => setPane("cpu")}
          >
            <LiveChart data={history.cpu} color="#4cc2ff" mini />
            <div className="perf-item-meta">
              <div className="perf-item-title">CPU</div>
              <div className="perf-item-sub">
                {perf.cpu_total_percent.toFixed(1)}% ·{" "}
                {formatGhz(perf.cpu_avg_freq_mhz)}
              </div>
              {perf.cpu_temp_c !== null && (
                <div className="perf-item-sub" style={{ color: "#fbbf24" }}>
                  {perf.cpu_temp_c.toFixed(1)} °C
                </div>
              )}
            </div>
          </button>

          <button
            className={`perf-item ${pane === "mem" ? "active" : ""}`}
            onClick={() => setPane("mem")}
          >
            <LiveChart data={history.mem} color="#b57bff" mini />
            <div className="perf-item-meta">
              <div className="perf-item-title">Memória</div>
              <div className="perf-item-sub">
                {formatBytes(perf.mem_used_bytes)} /{" "}
                {formatBytes(perf.mem_total_bytes)}
              </div>
              <div className="perf-item-sub">
                ({perf.mem_percent.toFixed(1)}%)
              </div>
            </div>
          </button>

          {/* Each REAL physical disk listed once, just like Windows Task Manager */}
          {perf.disks.map((d, idx) => {
            const dPane: PerfPane = `disk:${d.mount_point}`;
            const dHist = history.diskByMount[d.mount_point];
            const combined = dHist
              ? dHist.readMb.map((r, i) => r + (dHist.writeMb[i] ?? 0))
              : [0];
            const kindLabel = d.fs_type.startsWith("USB")
              ? "USB"
              : d.is_nvme
              ? "NVMe"
              : d.is_ssd
              ? "SSD"
              : "HDD";
            const devShort = d.mount_point.split(" ")[0];
            return (
              <button
                key={d.mount_point}
                className={`perf-item ${pane === dPane ? "active" : ""}`}
                onClick={() => setPane(dPane)}
                title={`${d.name} — ${d.mount_point}`}
              >
                <LiveChart
                  data={combined}
                  color="#3bd16f"
                  maxValue={20}
                  mini
                />
                <div className="perf-item-meta">
                  <div className="perf-item-title">
                    Disco {idx} ({devShort})
                  </div>
                  <div className="perf-item-sub">
                    {d.name} · {kindLabel}
                  </div>
                  <div className="perf-item-sub">
                    {formatBytes(d.total_bytes, 0)} ·{" "}
                    {d.used_bytes > 0
                      ? `${d.usage_percent.toFixed(0)}% usado`
                      : "Livre/Desmontado"}
                  </div>
                </div>
              </button>
            );
          })}

          <button
            className={`perf-item ${pane === "net" ? "active" : ""}`}
            onClick={() => setPane("net")}
          >
            <LiveChart
              data={history.netRx}
              color="#2dd4bf"
              maxValue={10}
              mini
            />
            <div className="perf-item-meta">
              <div className="perf-item-title">Rede</div>
              <div className="perf-item-sub">
                ↓ {formatMbps(perf.net_rx_bytes_per_sec)}
              </div>
              <div className="perf-item-sub">
                ↑ {formatMbps(perf.net_tx_bytes_per_sec)}
              </div>
            </div>
          </button>

          <button
            className={`perf-item ${pane === "gpu" ? "active" : ""}`}
            onClick={() => setPane("gpu")}
          >
            <LiveChart data={history.gpu} color="#f59e0b" mini />
            <div className="perf-item-meta">
              <div className="perf-item-title">
                GPU {perf.gpus.length > 1 ? `(${perf.gpus.length})` : ""}
              </div>
              <div className="perf-item-sub">
                {primaryGpu ? primaryGpu.vendor : "N/D"} ·{" "}
                {primaryGpu?.utilization_percent != null
                  ? `${primaryGpu.utilization_percent.toFixed(0)}%`
                  : primaryGpu?.clock_mhz
                  ? `${primaryGpu.clock_mhz} MHz`
                  : "Ativa"}
              </div>
              {primaryGpu?.temperature_c != null && (
                <div className="perf-item-sub" style={{ color: "#f59e0b" }}>
                  {primaryGpu.temperature_c.toFixed(0)} °C
                </div>
              )}
            </div>
          </button>
        </div>

        {/* Right Detail Pane */}
        <div className="perf-detail">
          {pane === "cpu" && (
            <>
              <div className="card">
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                    marginBottom: 10,
                    gap: 10,
                    flexWrap: "wrap",
                  }}
                >
                  <div>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 8,
                        fontSize: 17,
                        fontWeight: 700,
                      }}
                    >
                      <Cpu size={18} color="#4cc2ff" /> CPU
                    </div>
                    <div style={{ color: "var(--text-secondary)", fontSize: 12 }}>
                      {perf.cpu_brand}
                    </div>
                  </div>
                  <div className="btn-row">
                    <button
                      className={`btn btn-sm ${
                        !showLogicalCores ? "btn-primary" : ""
                      }`}
                      onClick={() => setShowLogicalCores(false)}
                    >
                      Utilização Geral
                    </button>
                    <button
                      className={`btn btn-sm ${
                        showLogicalCores ? "btn-primary" : ""
                      }`}
                      onClick={() => setShowLogicalCores(true)}
                    >
                      Processadores Lógicos ({perf.logical_cores})
                    </button>
                  </div>
                </div>

                {!showLogicalCores ? (
                  <LiveChart
                    data={history.cpu}
                    color="#4cc2ff"
                    height={220}
                    topRightLabel={`100% · Atual ${perf.cpu_total_percent.toFixed(
                      1
                    )}%`}
                  />
                ) : (
                  <div className="core-grid">
                    {perf.cores.map((c) => (
                      <div key={c.id} className="core-card">
                        <div
                          style={{
                            display: "flex",
                            justifyContent: "space-between",
                            fontSize: 11.5,
                          }}
                        >
                          <span style={{ color: "var(--text-secondary)" }}>
                            Core #{c.id}
                          </span>
                          <span className="mono" style={{ color: "#4cc2ff" }}>
                            {c.usage_percent.toFixed(1)}%
                          </span>
                        </div>
                        <div className="bar-track">
                          <div
                            className="bar-fill"
                            style={{
                              width: `${Math.min(100, c.usage_percent)}%`,
                              background: "#4cc2ff",
                            }}
                          />
                        </div>
                        <div
                          className="mono"
                          style={{ fontSize: 10.5, color: "var(--text-muted)" }}
                        >
                          {c.frequency_mhz} MHz
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              <div className="grid-4">
                <div className="kpi-card">
                  <div className="kpi-label">Utilização</div>
                  <div className="kpi-value" style={{ color: "#4cc2ff" }}>
                    {perf.cpu_total_percent.toFixed(1)}%
                  </div>
                  <div className="kpi-sub">
                    Load: {perf.load_avg_1} / {perf.load_avg_5} /{" "}
                    {perf.load_avg_15}
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Velocidade</div>
                  <div className="kpi-value">
                    {formatGhz(perf.cpu_avg_freq_mhz)}
                  </div>
                  <div className="kpi-sub">
                    {perf.physical_cores} físicos / {perf.logical_cores} threads
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Processos / Threads</div>
                  <div className="kpi-value">{perf.process_count}</div>
                  <div className="kpi-sub">
                    {perf.thread_count.toLocaleString()} threads ativos
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Tempo de Atividade</div>
                  <div className="kpi-value" style={{ fontSize: 17 }}>
                    {formatUptime(perf.uptime_secs)}
                  </div>
                  <div className="kpi-sub">
                    Temp:{" "}
                    {perf.cpu_temp_c !== null
                      ? `${perf.cpu_temp_c.toFixed(1)} °C`
                      : "N/D"}
                  </div>
                </div>
              </div>

              <div className="card">
                <div className="spec-grid">
                  <div className="spec-row">
                    <span className="spec-key">Trocas de Contexto (ctxt)</span>
                    <span className="spec-val">
                      {perf.context_switches.toLocaleString()}
                    </span>
                  </div>
                  <div className="spec-row">
                    <span className="spec-key">Interrupções (IRQ)</span>
                    <span className="spec-val">
                      {perf.interrupts.toLocaleString()}
                    </span>
                  </div>
                </div>
              </div>
            </>
          )}

          {pane === "mem" && (
            <>
              <div className="card">
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                    marginBottom: 10,
                  }}
                >
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      gap: 8,
                      fontSize: 17,
                      fontWeight: 700,
                    }}
                  >
                    <MemoryStick size={18} color="#b57bff" /> Memória RAM
                  </div>
                  <span className="mono" style={{ color: "#b57bff" }}>
                    {formatBytes(perf.mem_total_bytes)}
                  </span>
                </div>
                <LiveChart
                  data={history.mem}
                  color="#b57bff"
                  height={220}
                  topRightLabel={`${perf.mem_percent.toFixed(1)}% em uso`}
                />
              </div>

              <div className="grid-4">
                <div className="kpi-card">
                  <div className="kpi-label">Em Uso</div>
                  <div className="kpi-value" style={{ color: "#b57bff" }}>
                    {formatBytes(perf.mem_used_bytes)}
                  </div>
                  <div className="kpi-sub">{perf.mem_percent.toFixed(1)}%</div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Disponível</div>
                  <div className="kpi-value">
                    {formatBytes(perf.mem_available_bytes)}
                  </div>
                  <div className="kpi-sub">Livre + recuperável</div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Em Cache / Buffers</div>
                  <div className="kpi-value">
                    {formatBytes(perf.mem_cached_bytes)}
                  </div>
                  <div className="kpi-sub">
                    Buffers: {formatBytes(perf.mem_buffers_bytes)}
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Swap</div>
                  <div className="kpi-value">
                    {formatBytes(perf.swap_used_bytes)}
                  </div>
                  <div className="kpi-sub">
                    Total: {formatBytes(perf.swap_total_bytes)}
                  </div>
                </div>
              </div>
            </>
          )}

          {selectedDisk && (
            <>
              <div className="card">
                <div
                  style={{
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                    marginBottom: 10,
                    gap: 10,
                    flexWrap: "wrap",
                  }}
                >
                  <div>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 8,
                        fontSize: 17,
                        fontWeight: 700,
                      }}
                    >
                      <HardDrive size={18} color="#3bd16f" />
                      {selectedDisk.name}
                      <span className="badge badge-ok">
                        {selectedDisk.fs_type.startsWith("USB")
                          ? "USB"
                          : selectedDisk.is_nvme
                          ? "NVMe"
                          : selectedDisk.is_ssd
                          ? "SSD"
                          : "HDD"}{" "}
                        · {selectedDisk.fs_type}
                      </span>
                    </div>
                    <div
                      className="mono"
                      style={{ fontSize: 12, color: "var(--text-secondary)" }}
                    >
                      /dev/{selectedDisk.mount_point} · Capacidade{" "}
                      {formatBytes(selectedDisk.total_bytes)}
                    </div>
                  </div>
                  {onOpenDisksTab && (
                    <button
                      className="btn btn-sm btn-primary"
                      onClick={onOpenDisksTab}
                    >
                      Abrir Visão Completa de Discos (IOPS &amp; Partições)
                    </button>
                  )}
                </div>

                <LiveChart
                  data={
                    history.diskByMount[selectedDisk.mount_point]?.readMb ?? [0]
                  }
                  secondaryData={
                    history.diskByMount[selectedDisk.mount_point]?.writeMb ?? [0]
                  }
                  color="#3bd16f"
                  secondaryColor="#f59e0b"
                  maxValue={20}
                  height={210}
                  topRightLabel={`Leitura: ${formatRate(
                    selectedDisk.read_bytes_per_sec
                  )} | Escrita: ${formatRate(selectedDisk.write_bytes_per_sec)}`}
                />
              </div>

              <div className="grid-4">
                <div className="kpi-card">
                  <div className="kpi-label">Velocidade de Leitura</div>
                  <div className="kpi-value" style={{ color: "#3bd16f" }}>
                    {formatRate(selectedDisk.read_bytes_per_sec)}
                  </div>
                  <div className="kpi-sub">Taxa atual (RX)</div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Velocidade de Escrita</div>
                  <div className="kpi-value" style={{ color: "#f59e0b" }}>
                    {formatRate(selectedDisk.write_bytes_per_sec)}
                  </div>
                  <div className="kpi-sub">Taxa atual (TX)</div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Espaço Usado</div>
                  <div className="kpi-value">
                    {formatBytes(selectedDisk.used_bytes)}
                  </div>
                  <div className="kpi-sub">
                    {selectedDisk.usage_percent.toFixed(1)}% de{" "}
                    {formatBytes(selectedDisk.total_bytes)}
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Espaço Livre</div>
                  <div className="kpi-value">
                    {formatBytes(selectedDisk.available_bytes)}
                  </div>
                  <div className="kpi-sub">FS: {selectedDisk.fs_type}</div>
                </div>
              </div>
            </>
          )}

          {pane === "net" && (
            <div className="card">
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  gap: 8,
                  fontSize: 17,
                  fontWeight: 700,
                  marginBottom: 10,
                }}
              >
                <Network size={18} color="#2dd4bf" /> Tráfego de Rede (Mbps)
              </div>
              <LiveChart
                data={history.netRx}
                secondaryData={history.netTx}
                color="#2dd4bf"
                secondaryColor="#b57bff"
                maxValue={5}
                height={230}
                topRightLabel={`↓ ${formatMbps(
                  perf.net_rx_bytes_per_sec
                )}  ↑ ${formatMbps(perf.net_tx_bytes_per_sec)}`}
              />
              <div className="grid-2" style={{ marginTop: 12 }}>
                <div className="kpi-card">
                  <div className="kpi-label">Download (RX)</div>
                  <div className="kpi-value" style={{ color: "#2dd4bf" }}>
                    {formatMbps(perf.net_rx_bytes_per_sec)}
                  </div>
                  <div className="kpi-sub">
                    {formatRate(perf.net_rx_bytes_per_sec)}
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Upload (TX)</div>
                  <div className="kpi-value" style={{ color: "#b57bff" }}>
                    {formatMbps(perf.net_tx_bytes_per_sec)}
                  </div>
                  <div className="kpi-sub">
                    {formatRate(perf.net_tx_bytes_per_sec)}
                  </div>
                </div>
              </div>
            </div>
          )}

          {pane === "gpu" && (
            <>
              <div className="card">
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    gap: 8,
                    fontSize: 17,
                    fontWeight: 700,
                    marginBottom: 10,
                  }}
                >
                  <Monitor size={18} color="#f59e0b" /> GPU{" "}
                  {primaryGpu ? `— ${primaryGpu.name}` : ""}
                </div>
                <LiveChart
                  data={history.gpu}
                  color="#f59e0b"
                  height={210}
                  topRightLabel={
                    primaryGpu?.utilization_percent != null
                      ? `${primaryGpu.utilization_percent.toFixed(1)}%`
                      : "Atividade GPU"
                  }
                />
              </div>
              <div className="grid-2">
                {perf.gpus.map((g) => (
                  <div key={g.index} className="card">
                    <div className="card-title">
                      <span>
                        GPU #{g.index} · {g.vendor}
                      </span>
                      <span className="badge badge-warn">
                        {g.clock_mhz ? `${g.clock_mhz} MHz` : "Online"}
                      </span>
                    </div>
                    <div style={{ fontWeight: 600, marginBottom: 8 }}>
                      {g.name}
                    </div>
                    <div className="spec-row">
                      <span className="spec-key">Utilização</span>
                      <span className="spec-val">
                        {g.utilization_percent != null
                          ? `${g.utilization_percent.toFixed(1)}%`
                          : "N/D"}
                      </span>
                    </div>
                    <div className="spec-row">
                      <span className="spec-key">VRAM</span>
                      <span className="spec-val">
                        {g.vram_total_mb
                          ? `${g.vram_used_mb ?? 0} / ${g.vram_total_mb} MB`
                          : "Memória Compartilhada"}
                      </span>
                    </div>
                    <div className="spec-row">
                      <span className="spec-key">Temperatura / Consumo</span>
                      <span className="spec-val">
                        {g.temperature_c != null ? `${g.temperature_c}°C` : "—"}{" "}
                        / {g.power_watts != null ? `${g.power_watts}W` : "—"}
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
};
