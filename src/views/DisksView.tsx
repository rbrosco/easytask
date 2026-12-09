import React, { useMemo, useState } from "react";
import {
  Activity,
  FolderOpen,
  HardDrive,
  RefreshCw,
  Save,
  Thermometer,
  XOctagon,
} from "lucide-react";
import type { ActionResult, DisksSnapshot } from "../types";
import { api } from "../api";
import { LiveChart } from "../components/LiveChart";
import { formatBytes, formatRate } from "../utils/format";

export interface PerDiskHistory {
  readMb: number[];
  writeMb: number[];
  activePct: number[];
}

interface Props {
  snapshot: DisksSnapshot | null;
  perDiskHistory: Record<string, PerDiskHistory>;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

export const DisksView: React.FC<Props> = ({
  snapshot,
  perDiskHistory,
  onRefresh,
  onToast,
}) => {
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [syncing, setSyncing] = useState(false);

  const selectedDisk = useMemo(() => {
    if (!snapshot || snapshot.devices.length === 0) return null;
    return (
      snapshot.devices.find((d) => d.name === selectedName) ??
      snapshot.devices[0]
    );
  }, [snapshot, selectedName]);

  const handleSync = async () => {
    setSyncing(true);
    try {
      const res = await api.syncFilesystems();
      onToast(res);
    } finally {
      setSyncing(false);
    }
  };

  if (!snapshot) {
    return (
      <div className="view-container">
        <div className="card">Coletando telemetria detalhada dos discos...</div>
      </div>
    );
  }

  const selHist = selectedDisk
    ? perDiskHistory[selectedDisk.name] ?? {
        readMb: [],
        writeMb: [],
        activePct: [],
      }
    : { readMb: [], writeMb: [], activePct: [] };

  const totalPct =
    snapshot.total_capacity_bytes > 0
      ? (snapshot.total_used_bytes / snapshot.total_capacity_bytes) * 100
      : 0;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <HardDrive size={20} color="#3bd16f" /> Discos &amp; Armazenamento
          </div>
          <div className="view-subtitle">
            Visão individual por disco físico: IOPS, taxa de leitura/escrita em
            tempo real, tempo ativo, temperatura e partições montadas
          </div>
        </div>
        <div className="btn-row">
          <span className="badge badge-ok mono">
            Total: {formatBytes(snapshot.total_used_bytes)} /{" "}
            {formatBytes(snapshot.total_capacity_bytes)} ({totalPct.toFixed(1)}%)
          </span>
          <button
            className="btn"
            disabled={syncing}
            onClick={handleSync}
            title="Descarrega buffers de escrita pendentes para os discos (sync)"
          >
            <Save size={13} /> {syncing ? "Sincronizando..." : "Sync Discos"}
          </button>
          <button className="btn" onClick={onRefresh}>
            <RefreshCw size={13} /> Atualizar
          </button>
        </div>
      </div>

      <div className="perf-layout" style={{ gridTemplateColumns: "232px minmax(0, 1fr)" }}>
        {/* Left column: Individual Disk Cards */}
        <div className="perf-list">
          {snapshot.devices.map((disk, idx) => {
            const hist = perDiskHistory[disk.name];
            const isSel = selectedDisk?.name === disk.name;
            return (
              <button
                key={disk.name}
                className={`perf-item ${isSel ? "active" : ""}`}
                style={
                  isSel
                    ? {
                        borderColor: "#3bd16f",
                        boxShadow: "inset 3px 0 0 #3bd16f",
                      }
                    : undefined
                }
                onClick={() => setSelectedName(disk.name)}
              >
                <LiveChart
                  data={hist?.activePct ?? [disk.active_percent]}
                  color="#3bd16f"
                  maxValue={100}
                  mini
                />
                <div className="perf-item-meta">
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                      gap: 4,
                    }}
                  >
                    <span className="perf-item-title">
                      Disco {idx} ({disk.name})
                    </span>
                    <span className="badge badge-muted" style={{ fontSize: 9.5 }}>
                      {disk.media_type.split(" ")[0]}
                    </span>
                  </div>
                  <div className="perf-item-sub" title={disk.model}>
                    {disk.model}
                  </div>
                  <div className="perf-item-sub">
                    {disk.active_percent.toFixed(0)}% ativo ·{" "}
                    {formatBytes(disk.total_bytes, 0)}
                    {disk.temperature_c != null ? ` · ${disk.temperature_c}°C` : ""}
                  </div>
                </div>
              </button>
            );
          })}
        </div>

        {/* Right column: Selected Disk Telemetry + Partitions + Top I/O */}
        <div className="perf-detail">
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
                        fontSize: 16,
                        fontWeight: 700,
                      }}
                    >
                      <HardDrive size={17} color="#3bd16f" />
                      {selectedDisk.model}
                      <span className="badge badge-ok">
                        {selectedDisk.media_type}
                      </span>
                    </div>
                    <div
                      className="mono"
                      style={{ fontSize: 11.5, color: "var(--text-secondary)" }}
                    >
                      {selectedDisk.device_path} · Serial: {selectedDisk.serial} ·
                      Scheduler: {selectedDisk.scheduler} ·{" "}
                      {selectedDisk.smart_status}
                    </div>
                  </div>
                  <div className="mono" style={{ fontSize: 11.5 }}>
                    <span style={{ color: "#3bd16f" }}>━ Leitura</span>{" "}
                    <span style={{ color: "#f59e0b" }}>┅ Escrita</span>
                  </div>
                </div>

                <LiveChart
                  data={selHist.readMb}
                  secondaryData={selHist.writeMb}
                  color="#3bd16f"
                  secondaryColor="#f59e0b"
                  maxValue={20}
                  height={195}
                  topRightLabel={`L: ${formatRate(
                    selectedDisk.read_bytes_per_sec
                  )} | E: ${formatRate(selectedDisk.write_bytes_per_sec)}`}
                />
              </div>

              <div className="grid-4">
                <div className="kpi-card">
                  <div className="kpi-label">Leitura (Read)</div>
                  <div className="kpi-value" style={{ color: "#3bd16f" }}>
                    {formatRate(selectedDisk.read_bytes_per_sec)}
                  </div>
                  <div className="kpi-sub mono">
                    {selectedDisk.read_iops} IOPS · Total{" "}
                    {formatBytes(selectedDisk.total_read_bytes)}
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">Escrita (Write)</div>
                  <div className="kpi-value" style={{ color: "#f59e0b" }}>
                    {formatRate(selectedDisk.write_bytes_per_sec)}
                  </div>
                  <div className="kpi-sub mono">
                    {selectedDisk.write_iops} IOPS · Total{" "}
                    {formatBytes(selectedDisk.total_write_bytes)}
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">
                    <Activity size={11} /> Tempo Ativo
                  </div>
                  <div className="kpi-value">
                    {selectedDisk.active_percent.toFixed(1)}%
                  </div>
                  <div className="kpi-sub mono">
                    Fila I/O: {selectedDisk.in_flight_io} ops
                  </div>
                </div>
                <div className="kpi-card">
                  <div className="kpi-label">
                    <Thermometer size={11} /> Capacidade / Temp
                  </div>
                  <div className="kpi-value">
                    {formatBytes(selectedDisk.total_bytes, 0)}
                  </div>
                  <div className="kpi-sub mono">
                    {selectedDisk.temperature_c != null
                      ? `${selectedDisk.temperature_c} °C`
                      : "Temp N/D"}{" "}
                    · {selectedDisk.usage_percent.toFixed(1)}% ocupado
                  </div>
                </div>
              </div>

              {/* Partitions mounted on this disk */}
              <div className="card">
                <div className="card-title">
                  Partições &amp; Pontos de Montagem (
                  {selectedDisk.partitions.length})
                </div>
                {selectedDisk.partitions.length === 0 ? (
                  <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                    Nenhuma partição montada diretamente neste dispositivo (pode
                    ser volume LVM/RAID ou não montado).
                  </div>
                ) : (
                  <div className="grid-2">
                    {selectedDisk.partitions.map((p) => (
                      <div key={p.mount_point} className="core-card" style={{ gap: 7 }}>
                        <div
                          style={{
                            display: "flex",
                            justifyContent: "space-between",
                            alignItems: "center",
                          }}
                        >
                          <div>
                            <span style={{ fontWeight: 700 }} className="mono">
                              {p.mount_point}
                            </span>{" "}
                            <span className="badge badge-info">{p.fs_type}</span>
                          </div>
                          <button
                            className="btn btn-sm"
                            onClick={async () => {
                              const res = await api.openMountPoint(p.mount_point);
                              onToast(res);
                            }}
                          >
                            <FolderOpen size={12} /> Abrir
                          </button>
                        </div>
                        <div className="bar-track" style={{ height: 8 }}>
                          <div
                            className="bar-fill"
                            style={{
                              width: `${p.usage_percent}%`,
                              background:
                                p.usage_percent > 88
                                  ? "#ff5757"
                                  : p.usage_percent > 72
                                  ? "#f59e0b"
                                  : "#3bd16f",
                            }}
                          />
                        </div>
                        <div
                          className="mono"
                          style={{
                            display: "flex",
                            justifyContent: "space-between",
                            fontSize: 11,
                            color: "var(--text-secondary)",
                          }}
                        >
                          <span>
                            Usado: {formatBytes(p.used_bytes)} ({p.usage_percent}%)
                          </span>
                          <span>Livre: {formatBytes(p.available_bytes)}</span>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {/* Top Disk I/O Processes */}
              <div className="card">
                <div className="card-title">
                  Processos com Maior Uso de Disco ({snapshot.top_io_processes.length})
                </div>
                <div style={{ maxHeight: 230, overflow: "auto" }}>
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Processo</th>
                        <th className="num">PID</th>
                        <th>Usuário</th>
                        <th className="num">Lido</th>
                        <th className="num">Escrito</th>
                        <th className="num">Ação</th>
                      </tr>
                    </thead>
                    <tbody>
                      {snapshot.top_io_processes.map((p) => (
                        <tr key={p.pid}>
                          <td
                            style={{ fontWeight: 500 }}
                            title={`${p.display_name} (${p.name}) — ${p.description}\n${p.cmd}`}
                          >
                            <span>{p.display_name}</span>
                            {p.process_role && (
                              <span
                                className="proc-role-badge"
                                style={{ marginLeft: 6 }}
                              >
                                {p.process_role}
                              </span>
                            )}
                            <span
                              className="badge badge-muted"
                              style={{ marginLeft: 6, fontSize: 9.5 }}
                            >
                              {p.category_label}
                            </span>
                          </td>
                          <td className="num">{p.pid}</td>
                          <td style={{ color: "var(--text-secondary)" }}>
                            {p.user}
                          </td>
                          <td className="num" style={{ color: "#3bd16f" }}>
                            {formatBytes(p.disk_read_bytes)}
                          </td>
                          <td className="num" style={{ color: "#f59e0b" }}>
                            {formatBytes(p.disk_write_bytes)}
                          </td>
                          <td className="num">
                            <button
                              className="btn btn-sm btn-danger"
                              onClick={async () => {
                                const res = await api.killProcess(p.pid, false);
                                onToast(res);
                                onRefresh();
                              }}
                            >
                              <XOctagon size={11} /> Encerrar
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
};
