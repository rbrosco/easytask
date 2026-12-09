import React, { useMemo, useState } from "react";
import {
  AlertTriangle,
  Bot,
  CheckCircle2,
  ClipboardCopy,
  FileWarning,
  RefreshCw,
  Send,
  Sparkles,
  Terminal,
  Wrench,
  XCircle,
} from "lucide-react";
import type {
  ActionResult,
  AiFixResult,
  DiagnosticsSnapshot,
  SystemIssueInfo,
} from "../types";
import { api } from "../api";

export interface AppErrorLog {
  id: string;
  timestamp: string;
  message: string;
}

interface Props {
  diagnostics: DiagnosticsSnapshot | null;
  appErrors: AppErrorLog[];
  initialDraft?: { title: string; details: string } | null;
  onClearInitialDraft: () => void;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

export const AiFixerView: React.FC<Props> = ({
  diagnostics,
  appErrors,
  initialDraft,
  onClearInitialDraft,
  onRefresh,
  onToast,
}) => {
  const [selectedAgent, setSelectedAgent] = useState<string>(() => {
    return localStorage.getItem("easytask-ai-agent") || "agy";
  });
  const [customBinary, setCustomBinary] = useState<string>(() => {
    return localStorage.getItem("easytask-ai-custom-bin") || "";
  });

  const [manualTitle, setManualTitle] = useState(initialDraft?.title ?? "");
  const [manualDetails, setManualDetails] = useState(
    initialDraft?.details ?? ""
  );
  const [attachSysLogs, setAttachSysLogs] = useState(true);

  const [running, setRunning] = useState(false);
  const [runningTarget, setRunningTarget] = useState<string | null>(null);
  const [lastResult, setLastResult] = useState<AiFixResult | null>(null);
  const [showRawJournal, setShowRawJournal] = useState(false);

  // Sync if user clicked "Corrigir com IA" from a failed toast
  React.useEffect(() => {
    if (initialDraft) {
      setManualTitle(initialDraft.title);
      setManualDetails(initialDraft.details);
      onClearInitialDraft();
    }
  }, [initialDraft, onClearInitialDraft]);

  const selectAgent = (id: string) => {
    setSelectedAgent(id);
    localStorage.setItem("easytask-ai-agent", id);
  };

  const updateCustomBinary = (val: string) => {
    setCustomBinary(val);
    localStorage.setItem("easytask-ai-custom-bin", val);
  };

  const allIssues = useMemo<SystemIssueInfo[]>(() => {
    const sysIssues = diagnostics?.issues ?? [];
    const internal: SystemIssueInfo[] = appErrors.map((e) => ({
      id: `app-${e.id}`,
      severity: "warn",
      source: "Erro no EasyTask",
      title: e.message,
      details: `Erro retornado em uma operação do EasyTask às ${e.timestamp}: ${e.message}`,
      timestamp: e.timestamp,
    }));
    return [...internal, ...sysIssues];
  }, [diagnostics, appErrors]);

  const invokeFix = async (
    mode: "inline" | "terminal",
    title: string,
    details: string,
    note = ""
  ) => {
    if (!title.trim()) {
      onToast({
        ok: false,
        message: "Descreva o erro ou selecione um problema detectado.",
      });
      return;
    }
    setRunning(true);
    setRunningTarget(`${mode}:${title}`);
    try {
      const res = await api.runAiFix({
        agentId: selectedAgent,
        customBinary: customBinary.trim() ? customBinary.trim() : null,
        mode,
        issueTitle: title.trim(),
        issueDetails: details,
        userNote: note,
      });
      setLastResult(res);
      onToast({
        ok: res.ok,
        message: res.ok
          ? mode === "terminal"
            ? res.output
            : `Diagnóstico concluído com ${res.agent_name}.`
          : `Falha ao executar ${res.agent_name}: ${res.output.slice(0, 140)}`,
      });
    } finally {
      setRunning(false);
      setRunningTarget(null);
    }
  };

  const handleManualFix = (mode: "inline" | "terminal") => {
    const combinedDetails = [
      manualDetails.trim(),
      attachSysLogs && diagnostics?.recent_errors_log
        ? `\n--- Últimos erros do sistema (journalctl) ---\n${diagnostics.recent_errors_log}`
        : "",
    ]
      .filter(Boolean)
      .join("\n");
    invokeFix(
      mode,
      manualTitle.trim() || "Diagnóstico geral de erros do sistema",
      combinedDetails
    );
  };

  const copyResponse = async () => {
    if (!lastResult?.output) return;
    try {
      await navigator.clipboard.writeText(lastResult.output);
      onToast({ ok: true, message: "Resposta do agente copiada!" });
    } catch {
      onToast({ ok: false, message: "Não foi possível copiar." });
    }
  };

  const agents = diagnostics?.agents ?? [];

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Wrench size={20} color="#ff4d8d" /> Corrigir Erros com IA (Agy /
            Claude)
          </div>
          <div className="view-subtitle">
            Vincule o Antigravity CLI (<span className="mono">agy</span>) ou
            Claude Code (<span className="mono">claude</span>) para diagnosticar
            e corrigir erros atuais ou passados do sistema
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Re-escanear Sistema
        </button>
      </div>

      <div className="view-scroll">
        {/* Agent Linking Cards */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Bot size={14} color="#ff4d8d" /> Agente de IA Vinculado
            </span>
            <span className="badge badge-ai mono">
              Ativo: {selectedAgent === "claude" ? "claude" : "agy"}
            </span>
          </div>

          <div className="grid-2" style={{ marginBottom: 10 }}>
            {agents.map((a) => {
              const isSelected = selectedAgent === a.id;
              return (
                <div
                  key={a.id}
                  className="core-card"
                  style={{
                    gap: 8,
                    cursor: "pointer",
                    borderColor: isSelected
                      ? "rgba(255, 77, 141, 0.65)"
                      : "var(--border)",
                    background: isSelected
                      ? "rgba(255, 77, 141, 0.08)"
                      : "var(--bg-elevated)",
                  }}
                  onClick={() => selectAgent(a.id)}
                >
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "space-between",
                      gap: 8,
                    }}
                  >
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 7,
                        fontWeight: 700,
                        fontSize: 13,
                      }}
                    >
                      {a.available ? (
                        <CheckCircle2 size={15} color="#3bd16f" />
                      ) : (
                        <XCircle size={15} color="#687489" />
                      )}
                      <span>{a.name}</span>
                    </div>
                    <div style={{ display: "inline-flex", gap: 6 }}>
                      {isSelected && (
                        <span className="badge badge-ai">Vinculado</span>
                      )}
                      <span
                        className={`badge ${
                          a.available ? "badge-ok" : "badge-muted"
                        }`}
                      >
                        {a.available ? "Instalado" : "Ausente"}
                      </span>
                    </div>
                  </div>
                  <div
                    className="mono"
                    style={{ fontSize: 11, color: "var(--text-secondary)" }}
                  >
                    {a.path ?? `Binário '${a.binary}' não localizado no PATH`}
                  </div>
                  <div
                    className="mono"
                    style={{ fontSize: 10.5, color: "var(--text-muted)" }}
                  >
                    Versão: {a.version}
                  </div>
                </div>
              );
            })}
          </div>

          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 8,
              flexWrap: "wrap",
            }}
          >
            <span style={{ fontSize: 11.5, color: "var(--text-secondary)" }}>
              Caminho personalizado (opcional):
            </span>
            <input
              className="input mono"
              style={{ flex: "1 1 240px", height: 28, fontSize: 11.5 }}
              value={customBinary}
              onChange={(e) => updateCustomBinary(e.target.value)}
              placeholder={`Deixe vazio para detectar '${selectedAgent}' automaticamente`}
            />
          </div>
        </div>

        {/* Detected Issues & Past Errors */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <AlertTriangle size={14} color="#f59e0b" /> Problemas &amp; Erros
              Detectados ({allIssues.length})
            </span>
          </div>

          {allIssues.length === 0 ? (
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                color: "#6ee79c",
                fontSize: 12.5,
              }}
            >
              <CheckCircle2 size={15} /> Nenhum erro crítico, serviço falho ou
              processo travado detectado no momento!
            </div>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
              {allIssues.map((issue) => (
                <div
                  key={issue.id}
                  className="core-card"
                  style={{
                    gap: 8,
                    borderColor:
                      issue.severity === "crit"
                        ? "rgba(255, 87, 87, 0.45)"
                        : issue.severity === "warn"
                        ? "rgba(245, 158, 11, 0.4)"
                        : "var(--border)",
                  }}
                >
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "space-between",
                      gap: 10,
                      flexWrap: "wrap",
                    }}
                  >
                    <div
                      style={{
                        display: "flex",
                        alignItems: "center",
                        gap: 7,
                        flexWrap: "wrap",
                        minWidth: 0,
                      }}
                    >
                      <span
                        className={`badge ${
                          issue.severity === "crit"
                            ? "badge-danger"
                            : issue.severity === "warn"
                            ? "badge-warn"
                            : "badge-info"
                        }`}
                      >
                        {issue.source}
                      </span>
                      <span style={{ fontWeight: 700, fontSize: 13 }}>
                        {issue.title}
                      </span>
                      <span
                        className="mono"
                        style={{ fontSize: 10.5, color: "var(--text-muted)" }}
                      >
                        · {issue.timestamp}
                      </span>
                    </div>

                    <div className="btn-row">
                      <button
                        className="btn btn-sm btn-primary"
                        disabled={running}
                        onClick={() =>
                          invokeFix("inline", issue.title, issue.details)
                        }
                        title={`Pede ao ${selectedAgent} uma análise direta aqui no EasyTask`}
                      >
                        <Sparkles size={12} />
                        {running && runningTarget === `inline:${issue.title}`
                          ? "Analisando..."
                          : `Diagnosticar (${selectedAgent})`}
                      </button>
                      <button
                        className="btn btn-sm btn-success"
                        disabled={running}
                        onClick={() =>
                          invokeFix("terminal", issue.title, issue.details)
                        }
                        title={`Abre o terminal interativo com ${selectedAgent} já carregado para corrigir o erro`}
                      >
                        <Terminal size={12} /> Corrigir no Terminal
                      </button>
                    </div>
                  </div>
                  <div
                    className="mono"
                    style={{
                      fontSize: 11,
                      color: "var(--text-secondary)",
                      whiteSpace: "pre-wrap",
                      maxHeight: 96,
                      overflowY: "auto",
                      background: "var(--bg-log)",
                      padding: "6px 8px",
                      borderRadius: 4,
                    }}
                  >
                    {issue.details}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Manual Issue / Past Error Troubleshooter */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Send size={14} color="#4cc2ff" /> Reportar ou Corrigir Qualquer
              Erro (Atual ou Anterior)
            </span>
          </div>
          <div style={{ display: "flex", flexDirection: "column", gap: 9 }}>
            <input
              className="input"
              value={manualTitle}
              onChange={(e) => setManualTitle(e.target.value)}
              placeholder="Ex: Áudio parou de funcionar após suspender / Serviço docker falhou / Erro ao abrir app..."
            />
            <textarea
              className="textarea"
              value={manualDetails}
              onChange={(e) => setManualDetails(e.target.value)}
              placeholder="Cole aqui a mensagem de erro, log ou explique o que aconteceu (opcional)..."
            />
            <div
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                gap: 10,
                flexWrap: "wrap",
              }}
            >
              <label
                style={{
                  display: "inline-flex",
                  alignItems: "center",
                  gap: 6,
                  fontSize: 12,
                  color: "var(--text-secondary)",
                  cursor: "pointer",
                }}
              >
                <input
                  type="checkbox"
                  checked={attachSysLogs}
                  onChange={(e) => setAttachSysLogs(e.target.checked)}
                />
                Anexar últimos logs de erro do sistema (journalctl)
              </label>

              <div className="btn-row">
                <button
                  className="btn btn-primary"
                  disabled={running}
                  onClick={() => handleManualFix("inline")}
                >
                  <Sparkles size={13} />{" "}
                  {running
                    ? `Consultando ${selectedAgent}...`
                    : `Diagnosticar aqui (${selectedAgent})`}
                </button>
                <button
                  className="btn btn-success"
                  disabled={running}
                  onClick={() => handleManualFix("terminal")}
                >
                  <Terminal size={13} /> Abrir Sessão Interativa ({selectedAgent}
                  )
                </button>
              </div>
            </div>
          </div>
        </div>

        {/* AI Agent Output */}
        {lastResult && (
          <div
            className="card"
            style={{
              borderColor: lastResult.ok
                ? "rgba(59, 209, 111, 0.45)"
                : "rgba(255, 87, 87, 0.45)",
            }}
          >
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Sparkles size={14} color="#ff4d8d" /> Resposta de{" "}
                {lastResult.agent_name} (
                {lastResult.mode === "terminal"
                  ? "Terminal Interativo"
                  : "Diagnóstico Integrado"}
                )
              </span>
              <button className="btn btn-sm" onClick={copyResponse}>
                <ClipboardCopy size={12} /> Copiar Resposta
              </button>
            </div>
            <div className="ai-response-box">{lastResult.output}</div>
          </div>
        )}

        {/* Recent System Error Logs Drawer */}
        {diagnostics?.recent_errors_log && (
          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <FileWarning size={14} color="#f59e0b" /> Histórico Recente de
                Erros do Sistema (journalctl / EventLog)
              </span>
              <button
                className="btn btn-sm"
                onClick={() => setShowRawJournal((v) => !v)}
              >
                {showRawJournal ? "Ocultar Logs" : "Ver Logs Completos"}
              </button>
            </div>
            {showRawJournal && (
              <div className="ai-response-box" style={{ maxHeight: 240 }}>
                {diagnostics.recent_errors_log}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
