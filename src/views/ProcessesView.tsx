import React, { useMemo, useState } from "react";
import {
  AlertTriangle,
  Brain,
  Pause,
  Play,
  Skull,
  Sliders,
  Trash2,
  XOctagon,
} from "lucide-react";
import type { ActionResult, ProcessInfo } from "../types";
import { api } from "../api";
import { formatBytes, heatCellClass } from "../utils/format";

interface Props {
  processes: ProcessInfo[];
  globalSearch: string;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

type SortKey =
  | "name"
  | "pid"
  | "user"
  | "status"
  | "cpu_percent"
  | "memory_bytes"
  | "disk"
  | "threads"
  | "nice";

export const ProcessesView: React.FC<Props> = ({
  processes,
  globalSearch,
  onRefresh,
  onToast,
}) => {
  const [filter, setFilter] = useState<"all" | "hung" | "ai" | "heavy">("all");
  const [sortKey, setSortKey] = useState<SortKey>("cpu_percent");
  const [sortDesc, setSortDesc] = useState(true);
  const [selectedPid, setSelectedPid] = useState<number | null>(null);
  const [niceValue, setNiceValue] = useState<number>(0);

  const hungCount = useMemo(
    () => processes.filter((p) => p.is_hung).length,
    [processes]
  );
  const aiCount = useMemo(
    () => processes.filter((p) => p.is_ai).length,
    [processes]
  );

  const filtered = useMemo(() => {
    const q = globalSearch.trim().toLowerCase();
    let list = processes.filter((p) => {
      if (filter === "hung" && !p.is_hung) return false;
      if (filter === "ai" && !p.is_ai) return false;
      if (filter === "heavy" && p.cpu_percent < 5 && p.memory_percent < 3)
        return false;
      if (!q) return true;
      return (
        p.name.toLowerCase().includes(q) ||
        p.cmd.toLowerCase().includes(q) ||
        p.user.toLowerCase().includes(q) ||
        String(p.pid).includes(q) ||
        (p.ai_engine?.toLowerCase().includes(q) ?? false)
      );
    });

    list = [...list].sort((a, b) => {
      let cmp = 0;
      switch (sortKey) {
        case "name":
          cmp = a.name.localeCompare(b.name);
          break;
        case "pid":
          cmp = a.pid - b.pid;
          break;
        case "user":
          cmp = a.user.localeCompare(b.user);
          break;
        case "status":
          cmp = a.status.localeCompare(b.status);
          break;
        case "cpu_percent":
          cmp = a.cpu_percent - b.cpu_percent;
          break;
        case "memory_bytes":
          cmp = a.memory_bytes - b.memory_bytes;
          break;
        case "disk":
          cmp =
            a.disk_read_bytes +
            a.disk_write_bytes -
            (b.disk_read_bytes + b.disk_write_bytes);
          break;
        case "threads":
          cmp = a.threads - b.threads;
          break;
        case "nice":
          cmp = a.nice - b.nice;
          break;
      }
      return sortDesc ? -cmp : cmp;
    });

    return list;
  }, [processes, filter, globalSearch, sortKey, sortDesc]);

  const selected = useMemo(
    () => processes.find((p) => p.pid === selectedPid) ?? null,
    [processes, selectedPid]
  );

  const toggleSort = (key: SortKey) => {
    if (sortKey === key) setSortDesc(!sortDesc);
    else {
      setSortKey(key);
      setSortDesc(key !== "name" && key !== "user");
    }
  };

  const runAction = async (fn: () => Promise<ActionResult>) => {
    const res = await fn();
    onToast(res);
    onRefresh();
  };

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">Processos</div>
          <div className="view-subtitle">
            {filtered.length} exibidos de {processes.length} processos ativos —
            clique em uma linha para controlar
          </div>
        </div>
        <div className="btn-row">
          <button
            className="btn btn-danger"
            disabled={hungCount === 0}
            onClick={() => runAction(() => api.killAllHung())}
            title="Encerra todos os processos congelados ou travados em I/O com SIGKILL"
          >
            <Trash2 size={14} />
            Fechar Travados ({hungCount})
          </button>
          <button
            className="btn btn-warn"
            disabled={!selected}
            onClick={() =>
              selected && runAction(() => api.killProcess(selected.pid, false))
            }
          >
            <XOctagon size={14} />
            Finalizar tarefa
          </button>
          <button
            className="btn btn-danger"
            disabled={!selected}
            onClick={() =>
              selected && runAction(() => api.killProcess(selected.pid, true))
            }
          >
            <Skull size={14} />
            Forçar Kill (-9)
          </button>
          <button
            className="btn"
            disabled={!selected}
            onClick={() =>
              selected &&
              runAction(() => api.killProcessTree(selected.pid, true))
            }
          >
            Matar Árvore
          </button>
        </div>
      </div>

      <div className="filter-bar">
        <div className="chip-group">
          <button
            className={`chip ${filter === "all" ? "active" : ""}`}
            onClick={() => setFilter("all")}
          >
            Todos ({processes.length})
          </button>
          <button
            className={`chip danger ${filter === "hung" ? "active" : ""}`}
            onClick={() => setFilter("hung")}
          >
            <AlertTriangle size={12} />
            Travados / Zumbis ({hungCount})
          </button>
          <button
            className={`chip ai ${filter === "ai" ? "active" : ""}`}
            onClick={() => setFilter("ai")}
          >
            <Brain size={12} />
            Processos de IA ({aiCount})
          </button>
          <button
            className={`chip ${filter === "heavy" ? "active" : ""}`}
            onClick={() => setFilter("heavy")}
          >
            Alto Consumo
          </button>
        </div>

        {selected && (
          <div className="btn-row">
            <button
              className="btn btn-sm"
              onClick={() =>
                runAction(() =>
                  api.suspendResumeProcess(
                    selected.pid,
                    selected.state_code !== "T"
                  )
                )
              }
            >
              {selected.state_code === "T" ? (
                <>
                  <Play size={12} /> Retomar
                </>
              ) : (
                <>
                  <Pause size={12} /> Congelar
                </>
              )}
            </button>
            <div style={{ display: "inline-flex", alignItems: "center", gap: 4 }}>
              <Sliders size={12} style={{ color: "var(--text-muted)" }} />
              <select
                className="select"
                style={{ height: 25 }}
                value={niceValue}
                onChange={(e) => setNiceValue(Number(e.target.value))}
              >
                <option value={-10}>Alta (-10)</option>
                <option value={-5}>Acima normal (-5)</option>
                <option value={0}>Normal (0)</option>
                <option value={10}>Baixa (10)</option>
                <option value={19}>Mínima (19)</option>
              </select>
              <button
                className="btn btn-sm"
                onClick={() =>
                  runAction(() =>
                    api.setProcessPriority(selected.pid, niceValue)
                  )
                }
              >
                Aplicar Nice
              </button>
            </div>
          </div>
        )}
      </div>

      <div className="table-wrap">
        <table className="tm-table">
          <thead>
            <tr>
              <th onClick={() => toggleSort("name")}>
                Nome {sortKey === "name" ? (sortDesc ? "▼" : "▲") : ""}
              </th>
              <th className="num" onClick={() => toggleSort("pid")}>
                PID {sortKey === "pid" ? (sortDesc ? "▼" : "▲") : ""}
              </th>
              <th onClick={() => toggleSort("user")}>
                Usuário {sortKey === "user" ? (sortDesc ? "▼" : "▲") : ""}
              </th>
              <th onClick={() => toggleSort("status")}>Status</th>
              <th className="num" onClick={() => toggleSort("cpu_percent")}>
                CPU {sortKey === "cpu_percent" ? (sortDesc ? "▼" : "▲") : ""}
              </th>
              <th className="num" onClick={() => toggleSort("memory_bytes")}>
                Memória{" "}
                {sortKey === "memory_bytes" ? (sortDesc ? "▼" : "▲") : ""}
              </th>
              <th className="num" onClick={() => toggleSort("disk")}>
                Disco I/O {sortKey === "disk" ? (sortDesc ? "▼" : "▲") : ""}
              </th>
              <th className="num" onClick={() => toggleSort("threads")}>
                Threads
              </th>
              <th className="num" onClick={() => toggleSort("nice")}>
                Nice
              </th>
            </tr>
          </thead>
          <tbody>
            {filtered.map((p) => {
              const isSel = p.pid === selectedPid;
              return (
                <tr
                  key={p.pid}
                  className={`${isSel ? "selected" : ""} ${
                    p.is_hung ? "hung-row" : ""
                  }`}
                  onClick={() => {
                    setSelectedPid(p.pid);
                    setNiceValue(p.nice);
                  }}
                >
                  <td title={p.cmd}>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 6,
                      }}
                    >
                      <span style={{ fontWeight: 500 }}>{p.name}</span>
                      {p.is_ai && (
                        <span className="badge badge-ai">
                          IA: {p.ai_engine}
                        </span>
                      )}
                      {p.is_hung && (
                        <span
                          className="badge badge-danger"
                          title={p.hang_reason ?? "Travado"}
                        >
                          Travado
                        </span>
                      )}
                    </div>
                  </td>
                  <td className="num">{p.pid}</td>
                  <td style={{ color: "var(--text-secondary)" }}>{p.user}</td>
                  <td>
                    <span
                      className={`badge ${
                        p.is_hung
                          ? "badge-danger"
                          : p.state_code === "R"
                          ? "badge-ok"
                          : "badge-muted"
                      }`}
                    >
                      {p.status}
                    </span>
                  </td>
                  <td className={`num ${heatCellClass(p.cpu_percent)}`}>
                    {p.cpu_percent.toFixed(1)}%
                  </td>
                  <td className={`num ${heatCellClass(p.memory_percent * 2)}`}>
                    {formatBytes(p.memory_bytes)}
                  </td>
                  <td className="num" style={{ color: "var(--text-secondary)" }}>
                    {formatBytes(p.disk_read_bytes + p.disk_write_bytes)}
                  </td>
                  <td className="num">{p.threads}</td>
                  <td className="num">{p.nice}</td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>

      {selected && (
        <div
          className="card"
          style={{
            padding: "8px 12px",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
          }}
        >
          <div style={{ minWidth: 0, flex: 1 }}>
            <span style={{ color: "var(--text-muted)", fontSize: 11 }}>
              LINHA DE COMANDO (PID {selected.pid} / PPID {selected.ppid}):{" "}
            </span>
            <span
              className="mono"
              style={{ fontSize: 11.5, color: "var(--text-primary)" }}
            >
              {selected.cmd}
            </span>
            {selected.hang_reason && (
              <div style={{ color: "#ff9494", fontSize: 11.5, marginTop: 2 }}>
                Alerta: {selected.hang_reason}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
