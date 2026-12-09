import React from "react";
import {
  Brain,
  CheckCircle2,
  Cpu,
  Radio,
  RefreshCw,
  Skull,
  Sparkles,
  XCircle,
} from "lucide-react";
import type { ActionResult, AiRadarSnapshot } from "../types";
import { api } from "../api";

interface Props {
  radar: AiRadarSnapshot | null;
  embedded?: boolean;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

export const AiRadarView: React.FC<Props> = ({
  radar,
  embedded = false,
  onRefresh,
  onToast,
}) => {
  if (!radar) {
    return embedded ? (
      <div className="card">
        Escaneando processos, portas e aceleradores de IA...
      </div>
    ) : (
      <div className="view-container">
        <div className="card">
          Escaneando processos, portas e aceleradores de IA...
        </div>
      </div>
    );
  }

  const content = (
    <>
        {/* Hero Verdict Card */}
        <div
          className="card"
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            flexWrap: "wrap",
            gap: 14,
            borderColor: radar.has_active_ai
              ? "rgba(255, 77, 141, 0.5)"
              : "rgba(59, 209, 111, 0.35)",
            background: radar.has_active_ai
              ? "linear-gradient(120deg, rgba(255,77,141,0.16), var(--bg-surface) 60%)"
              : "linear-gradient(120deg, rgba(59,209,111,0.1), var(--bg-surface) 60%)",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 14, minWidth: 0, flex: "1 1 260px" }}>
            <div
              style={{
                width: 48,
                height: 48,
                borderRadius: 12,
                flexShrink: 0,
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                background: radar.has_active_ai
                  ? "rgba(255, 77, 141, 0.2)"
                  : "rgba(59, 209, 111, 0.16)",
                color: radar.has_active_ai ? "#ff8ab5" : "#6ee79c",
              }}
            >
              <Sparkles size={24} />
            </div>
            <div style={{ minWidth: 0 }}>
              <div style={{ fontSize: 16.5, fontWeight: 700, lineHeight: 1.25 }}>
                {radar.has_active_ai
                  ? "SIM — Inteligência Artificial Detectada em Execução"
                  : "NÃO — Nenhum Motor ou Agente de IA Ativo no Momento"}
              </div>
              <div style={{ color: "var(--text-secondary)", fontSize: 12.5 }}>
                {radar.has_active_ai
                  ? `${radar.total_ai_processes} processo(s) de IA consumindo ${radar.total_ai_cpu_percent.toFixed(
                      1
                    )}% de CPU e ${(radar.total_ai_ram_mb / 1024).toFixed(2)} GB de RAM.`
                  : "Nenhuma engine local de LLM, framework de inferência ou API de IA respondendo nesta máquina."}
              </div>
            </div>
          </div>
          <span
            className={`badge ${radar.has_active_ai ? "badge-ai" : "badge-ok"}`}
            style={{ fontSize: 12, padding: "5px 12px" }}
          >
            {radar.has_active_ai ? "IA ATIVA" : "SEM IA ATIVA"}
          </span>
        </div>

        {/* KPIs */}
        <div className="grid-4">
          <div className="kpi-card">
            <div className="kpi-label">Processos de IA</div>
            <div className="kpi-value" style={{ color: "#ff4d8d" }}>
              {radar.total_ai_processes}
            </div>
            <div className="kpi-sub">Engines, agentes e inferência</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">CPU Usada por IA</div>
            <div className="kpi-value">
              {radar.total_ai_cpu_percent.toFixed(1)}%
            </div>
            <div className="kpi-sub">Soma de todos processos IA</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">RAM Usada por IA</div>
            <div className="kpi-value" style={{ color: "#b57bff" }}>
              {radar.total_ai_ram_mb >= 1024
                ? `${(radar.total_ai_ram_mb / 1024).toFixed(2)} GB`
                : `${radar.total_ai_ram_mb.toFixed(0)} MB`}
            </div>
            <div className="kpi-sub">Memória residente (RSS)</div>
          </div>
          <div className="kpi-card">
            <div className="kpi-label">Modelos Locais</div>
            <div className="kpi-value" style={{ color: "#4cc2ff" }}>
              {radar.loaded_models.length}
            </div>
            <div className="kpi-sub">Ollama / APIs detectadas</div>
          </div>
        </div>

        {/* Detected AI Workloads */}
        <div className="card">
          <div className="card-title">
            Processos &amp; Agentes de IA Detectados ({radar.workloads.length})
          </div>
          {radar.workloads.length === 0 ? (
            <div style={{ color: "var(--text-muted)", fontSize: 12.5 }}>
              Nenhum processo conhecido de IA encontrado na tabela de processos.
            </div>
          ) : (
            <div className="table-scroll">
              <table className="tm-table">
                <thead>
                  <tr>
                    <th>Engine / Tipo</th>
                    <th>Processo</th>
                    <th className="num">PID</th>
                    <th>Usuário</th>
                    <th className="num">CPU</th>
                    <th className="num">RAM</th>
                    <th className="num">Ação</th>
                  </tr>
                </thead>
                <tbody>
                  {radar.workloads.map((w) => (
                    <tr key={w.pid}>
                      <td>
                        <span className="badge badge-ai" style={{ marginRight: 6 }}>
                          {w.engine}
                        </span>
                        <span className="badge badge-muted">{w.category}</span>
                      </td>
                      <td title={w.cmd} style={{ fontWeight: 600 }}>
                        {w.name}
                      </td>
                      <td className="num">{w.pid}</td>
                      <td>{w.user}</td>
                      <td className="num">{w.cpu_percent.toFixed(1)}%</td>
                      <td className="num">{w.memory_mb.toFixed(1)} MB</td>
                      <td className="num">
                        <button
                          className="btn btn-sm btn-danger"
                          onClick={async () => {
                            const res = await api.killProcess(w.pid, true);
                            onToast(res);
                            onRefresh();
                          }}
                        >
                          <Skull size={11} /> Encerrar
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>

        {/* Models + Endpoints */}
        <div className="grid-2">
          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Radio size={14} color="#ff4d8d" /> Portas &amp; APIs de IA Locais
              </span>
            </div>
            {radar.endpoints.map((ep) => (
              <div key={ep.port} className="spec-row">
                <span className="spec-key">
                  {ep.name}{" "}
                  <span className="mono" style={{ color: "var(--text-muted)" }}>
                    (:{ep.port})
                  </span>
                </span>
                <span className="spec-val">
                  <span
                    className={`badge ${ep.active ? "badge-ai" : "badge-muted"}`}
                  >
                    {ep.active ? `ATIVA · ${ep.process}` : "Inativa"}
                  </span>
                </span>
              </div>
            ))}
          </div>

          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Cpu size={14} color="#4cc2ff" /> Aceleradores de Hardware para IA
              </span>
            </div>
            {radar.accelerators.map((acc, i) => (
              <div key={i} className="spec-row" style={{ alignItems: "center" }}>
                <div style={{ minWidth: 0 }}>
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      gap: 6,
                      fontWeight: 600,
                      fontSize: 12.5,
                    }}
                  >
                    {acc.available ? (
                      <CheckCircle2 size={14} color="#3bd16f" />
                    ) : (
                      <XCircle size={14} color="#687489" />
                    )}
                    {acc.name}
                  </div>
                  <div style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                    {acc.details}
                  </div>
                </div>
                <span
                  className={`badge ${acc.available ? "badge-ok" : "badge-muted"}`}
                >
                  {acc.available ? "Disponível" : "Ausente"}
                </span>
              </div>
            ))}
          </div>
        </div>

        {/* Ollama Loaded Models */}
        {radar.loaded_models.length > 0 && (
          <div className="card">
            <div className="card-title">
              Modelos Detectados no Servidor Local ({radar.loaded_models.length})
            </div>
            <div className="table-scroll">
              <table className="tm-table">
                <thead>
                  <tr>
                    <th>Provedor</th>
                    <th>Modelo</th>
                    <th className="num">Tamanho</th>
                    <th className="num">VRAM</th>
                    <th>Status</th>
                  </tr>
                </thead>
                <tbody>
                  {radar.loaded_models.map((m, i) => (
                    <tr key={i}>
                      <td>
                        <span className="badge badge-info">{m.provider}</span>
                      </td>
                      <td className="mono" style={{ fontWeight: 600 }}>
                        {m.name}
                      </td>
                      <td className="num">
                        {m.size_gb != null ? `${m.size_gb.toFixed(2)} GB` : "—"}
                      </td>
                      <td className="num">
                        {m.vram_gb != null ? `${m.vram_gb.toFixed(2)} GB` : "—"}
                      </td>
                      <td>
                        <span
                          className={`badge ${
                            m.status.includes("Ativo") ? "badge-ai" : "badge-muted"
                          }`}
                        >
                          {m.status}
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}
    </>
  );

  if (embedded) return content;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Brain size={20} color="#ff4d8d" /> Radar de IA — Detecção de
            Inteligência Artificial no Sistema
          </div>
          <div className="view-subtitle">
            Detecta LLMs locais (Ollama, llama.cpp, vLLM, LM Studio), IA
            generativa (ComfyUI, Stable Diffusion), frameworks ML e agentes de IA
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Escanear Agora
        </button>
      </div>
      <div className="view-scroll">{content}</div>
    </div>
  );
};
