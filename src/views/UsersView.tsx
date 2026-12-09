import React, { useState } from "react";
import {
  AlertTriangle,
  Brain,
  ChevronDown,
  ChevronRight,
  LogOut,
  Monitor,
  RefreshCw,
  Users,
  XOctagon,
} from "lucide-react";
import type { ActionResult, UserResourceSummary } from "../types";
import { api } from "../api";
import { formatBytes } from "../utils/format";

interface Props {
  users: UserResourceSummary[];
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

export const UsersView: React.FC<Props> = ({ users, onRefresh, onToast }) => {
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});

  const toggle = (u: string) =>
    setExpanded((prev) => ({ ...prev, [u]: !prev[u] }));

  const loggedInCount = users.filter((u) => u.is_logged_in).length;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Users size={20} color="#4cc2ff" /> Usuários &amp; Sessões Ativas
          </div>
          <div className="view-subtitle">
            {loggedInCount} usuário(s) logado(s) atualmente · {users.length}{" "}
            usuários/contas com processos em execução
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Atualizar Usuários
        </button>
      </div>

      <div className="view-scroll">
        {users.map((u) => {
          const isOpen = !!expanded[u.user];
          return (
            <div
              key={u.user}
              className="card"
              style={{
                borderColor: u.is_logged_in
                  ? "rgba(76, 194, 255, 0.35)"
                  : "var(--border)",
              }}
            >
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 12,
                  cursor: "pointer",
                  flexWrap: "wrap",
                }}
                onClick={() => toggle(u.user)}
              >
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  {isOpen ? (
                    <ChevronDown size={16} color="var(--text-secondary)" />
                  ) : (
                    <ChevronRight size={16} color="var(--text-secondary)" />
                  )}
                  <div
                    style={{
                      width: 34,
                      height: 34,
                      borderRadius: "50%",
                      background: u.is_logged_in
                        ? "rgba(76, 194, 255, 0.2)"
                        : "rgba(255, 255, 255, 0.06)",
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "center",
                      fontWeight: 700,
                      color: u.is_logged_in ? "#4cc2ff" : "var(--text-secondary)",
                    }}
                  >
                    {u.user.slice(0, 2).toUpperCase()}
                  </div>
                  <div>
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 7,
                        fontWeight: 700,
                        fontSize: 14,
                      }}
                    >
                      <span>{u.user}</span>
                      <span className="mono" style={{ fontSize: 11, color: "var(--text-muted)" }}>
                        UID {u.uid}
                      </span>
                      {u.is_logged_in ? (
                        <span className="badge badge-ok">Logado Agora</span>
                      ) : (
                        <span className="badge badge-muted">Serviço / Sistema</span>
                      )}
                      {u.ai_process_count > 0 && (
                        <span className="badge badge-ai">
                          <Brain size={10} /> {u.ai_process_count} IA
                        </span>
                      )}
                      {u.hung_process_count > 0 && (
                        <span className="badge badge-danger">
                          <AlertTriangle size={10} /> {u.hung_process_count}{" "}
                          travado(s)
                        </span>
                      )}
                    </div>
                    {u.sessions.length > 0 && (
                      <div
                        className="mono"
                        style={{ fontSize: 11.5, color: "var(--text-secondary)" }}
                      >
                        {u.sessions
                          .map(
                            (s) =>
                              `Sessão ${s.session_id}: ${s.session_type.toUpperCase()} (${s.desktop !== "-" ? s.desktop : s.tty}) · ${s.remote_host}`
                          )
                          .join("  |  ")}
                      </div>
                    )}
                  </div>
                </div>

                <div
                  className="mono"
                  style={{ display: "flex", alignItems: "center", gap: 18 }}
                >
                  <div style={{ textAlign: "right" }}>
                    <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                      CPU
                    </div>
                    <div style={{ fontWeight: 700, color: "#4cc2ff" }}>
                      {u.total_cpu_percent.toFixed(1)}%
                    </div>
                  </div>
                  <div style={{ textAlign: "right" }}>
                    <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                      Memória
                    </div>
                    <div style={{ fontWeight: 700, color: "#b57bff" }}>
                      {formatBytes(u.total_memory_bytes)} ({u.memory_percent}%)
                    </div>
                  </div>
                  <div style={{ textAlign: "right" }}>
                    <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                      Processos
                    </div>
                    <div style={{ fontWeight: 700 }}>{u.process_count}</div>
                  </div>
                </div>
              </div>

              {u.sessions.length > 0 && (
                <div
                  style={{
                    marginTop: 10,
                    paddingTop: 10,
                    borderTop: "1px solid var(--border)",
                    display: "flex",
                    flexWrap: "wrap",
                    gap: 8,
                  }}
                >
                  {u.sessions.map((s) => (
                    <div
                      key={s.session_id}
                      className="core-card"
                      style={{
                        flexDirection: "row",
                        alignItems: "center",
                        justifyContent: "space-between",
                        gap: 12,
                        flex: "1 1 320px",
                      }}
                    >
                      <div style={{ fontSize: 11.5 }}>
                        <div style={{ fontWeight: 600, display: "flex", alignItems: "center", gap: 5 }}>
                          <Monitor size={12} color="#4cc2ff" /> Sessão #
                          {s.session_id} ({s.state})
                        </div>
                        <div className="mono" style={{ color: "var(--text-secondary)", fontSize: 11 }}>
                          Tipo: {s.session_type} · Seat: {s.seat} · TTY: {s.tty} ·
                          Host: {s.remote_host}
                        </div>
                        <div style={{ color: "var(--text-muted)", fontSize: 10.5 }}>
                          Desde: {s.since}
                        </div>
                      </div>
                      <button
                        className="btn btn-sm btn-danger"
                        onClick={async (e) => {
                          e.stopPropagation();
                          const res = await api.terminateSession(s.session_id);
                          onToast(res);
                          onRefresh();
                        }}
                      >
                        <LogOut size={12} /> Desconectar
                      </button>
                    </div>
                  ))}
                </div>
              )}

              {isOpen && u.top_processes.length > 0 && (
                <div style={{ marginTop: 10, maxHeight: 260, overflow: "auto" }}>
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Processo</th>
                        <th className="num">PID</th>
                        <th>Status</th>
                        <th className="num">CPU</th>
                        <th className="num">Memória</th>
                        <th className="num">Ação</th>
                      </tr>
                    </thead>
                    <tbody>
                      {u.top_processes.map((p) => (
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
                            {p.is_ai && (
                              <span
                                className="badge badge-ai"
                                style={{ marginLeft: 6 }}
                              >
                                IA: {p.ai_engine}
                              </span>
                            )}
                          </td>
                          <td className="num">{p.pid}</td>
                          <td>{p.status}</td>
                          <td className="num">{p.cpu_percent.toFixed(1)}%</td>
                          <td className="num">{formatBytes(p.memory_bytes)}</td>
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
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
};
