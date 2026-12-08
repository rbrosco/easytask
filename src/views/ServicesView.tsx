import React, { useMemo, useState } from "react";
import {
  Cog,
  FileText,
  Play,
  RefreshCw,
  RotateCcw,
  Square,
  X,
} from "lucide-react";
import type { ActionResult, ServiceInfo } from "../types";
import { api } from "../api";

interface Props {
  services: ServiceInfo[];
  scope: "system" | "user";
  onScopeChange: (scope: "system" | "user") => void;
  globalSearch: string;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

export const ServicesView: React.FC<Props> = ({
  services,
  scope,
  onScopeChange,
  globalSearch,
  onRefresh,
  onToast,
}) => {
  const [statusFilter, setStatusFilter] = useState<
    "all" | "active" | "failed" | "inactive"
  >("all");
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [logModal, setLogModal] = useState<{
    unit: string;
    content: string;
  } | null>(null);

  const filtered = useMemo(() => {
    const q = globalSearch.trim().toLowerCase();
    return services.filter((s) => {
      if (statusFilter === "active" && s.active_state !== "active") return false;
      if (statusFilter === "failed" && s.active_state !== "failed") return false;
      if (statusFilter === "inactive" && s.active_state === "active")
        return false;
      if (!q) return true;
      return (
        s.name.toLowerCase().includes(q) ||
        s.description.toLowerCase().includes(q) ||
        s.sub_state.toLowerCase().includes(q)
      );
    });
  }, [services, statusFilter, globalSearch]);

  const selected = useMemo(
    () => services.find((s) => s.name === selectedName) ?? null,
    [services, selectedName]
  );

  const runSvcAction = async (
    unit: string,
    action: "start" | "stop" | "restart" | "enable" | "disable"
  ) => {
    setBusy(true);
    try {
      const res = await api.controlService(unit, action, scope);
      onToast(res);
      onRefresh();
    } finally {
      setBusy(false);
    }
  };

  const openLogs = async (unit: string) => {
    setLogModal({ unit, content: "Carregando logs do journalctl..." });
    const logs = await api.getServiceLogs(unit, scope);
    setLogModal({ unit, content: logs });
  };

  const activeCount = services.filter((s) => s.active_state === "active").length;
  const failedCount = services.filter((s) => s.active_state === "failed").length;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Cog size={20} color="#4cc2ff" /> Serviços (systemd)
          </div>
          <div className="view-subtitle">
            {activeCount} ativos · {failedCount} com falha · {services.length}{" "}
            serviços totais ({scope === "system" ? "Sistema" : "Usuário"})
          </div>
        </div>
        <div className="btn-row">
          <button
            className="btn btn-success"
            disabled={!selected || busy}
            onClick={() => selected && runSvcAction(selected.name, "start")}
          >
            <Play size={13} /> Iniciar
          </button>
          <button
            className="btn btn-danger"
            disabled={!selected || busy}
            onClick={() => selected && runSvcAction(selected.name, "stop")}
          >
            <Square size={13} /> Parar
          </button>
          <button
            className="btn btn-warn"
            disabled={!selected || busy}
            onClick={() => selected && runSvcAction(selected.name, "restart")}
          >
            <RotateCcw size={13} /> Reiniciar
          </button>
          <button
            className="btn"
            disabled={!selected}
            onClick={() => selected && openLogs(selected.name)}
          >
            <FileText size={13} /> Ver Logs
          </button>
          <button className="btn" onClick={onRefresh}>
            <RefreshCw size={13} />
          </button>
        </div>
      </div>

      <div className="filter-bar">
        <div className="chip-group">
          <button
            className={`chip ${scope === "system" ? "active" : ""}`}
            onClick={() => onScopeChange("system")}
          >
            Serviços do Sistema
          </button>
          <button
            className={`chip ${scope === "user" ? "active" : ""}`}
            onClick={() => onScopeChange("user")}
          >
            Serviços do Usuário (--user)
          </button>
          <span style={{ width: 8 }} />
          <button
            className={`chip ${statusFilter === "all" ? "active" : ""}`}
            onClick={() => setStatusFilter("all")}
          >
            Todos ({services.length})
          </button>
          <button
            className={`chip ${statusFilter === "active" ? "active" : ""}`}
            onClick={() => setStatusFilter("active")}
          >
            Ativos ({activeCount})
          </button>
          <button
            className={`chip danger ${statusFilter === "failed" ? "active" : ""}`}
            onClick={() => setStatusFilter("failed")}
          >
            Com Falha ({failedCount})
          </button>
          <button
            className={`chip ${statusFilter === "inactive" ? "active" : ""}`}
            onClick={() => setStatusFilter("inactive")}
          >
            Parados
          </button>
        </div>

        {selected && (
          <div className="btn-row">
            <button
              className="btn btn-sm"
              disabled={busy}
              onClick={() =>
                runSvcAction(
                  selected.name,
                  selected.enabled_state === "enabled" ? "disable" : "enable"
                )
              }
            >
              {selected.enabled_state === "enabled"
                ? "Desabilitar no Boot"
                : "Habilitar no Boot"}
            </button>
          </div>
        )}
      </div>

      <div className="table-wrap">
        <table className="tm-table">
          <thead>
            <tr>
              <th>Unidade</th>
              <th>Status</th>
              <th>Sub-estado</th>
              <th>Inicialização</th>
              <th>Descrição</th>
            </tr>
          </thead>
          <tbody>
            {filtered.map((s) => (
              <tr
                key={s.name}
                className={selectedName === s.name ? "selected" : ""}
                onClick={() => setSelectedName(s.name)}
                onDoubleClick={() => openLogs(s.name)}
              >
                <td className="mono" style={{ fontWeight: 600 }}>
                  {s.name}
                </td>
                <td>
                  <span
                    className={`badge ${
                      s.active_state === "active"
                        ? "badge-ok"
                        : s.active_state === "failed"
                        ? "badge-danger"
                        : "badge-muted"
                    }`}
                  >
                    {s.active_state}
                  </span>
                </td>
                <td className="mono" style={{ color: "var(--text-secondary)" }}>
                  {s.sub_state}
                </td>
                <td>
                  <span
                    className={`badge ${
                      s.enabled_state === "enabled" ? "badge-info" : "badge-muted"
                    }`}
                  >
                    {s.enabled_state}
                  </span>
                </td>
                <td
                  style={{ color: "var(--text-secondary)", maxWidth: 420 }}
                  title={s.description}
                >
                  {s.description}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {logModal && (
        <div
          className="modal-backdrop"
          onClick={() => setLogModal(null)}
        >
          <div
            className="modal-box"
            onClick={(e) => e.stopPropagation()}
          >
            <div className="modal-header">
              <div style={{ fontWeight: 700 }} className="mono">
                journalctl -u {logModal.unit}
              </div>
              <button
                className="btn btn-sm"
                onClick={() => setLogModal(null)}
              >
                <X size={13} /> Fechar
              </button>
            </div>
            <pre className="log-pre">{logModal.content}</pre>
          </div>
        </div>
      )}
    </div>
  );
};
