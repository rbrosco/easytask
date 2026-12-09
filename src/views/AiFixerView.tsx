import React, { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  Bot,
  CheckCircle2,
  ClipboardCopy,
  FileWarning,
  RefreshCw,
  Send,
  Sparkles,
  SquareTerminal,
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
  embedded?: boolean;
  onClearInitialDraft: () => void;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

export const AiFixerView: React.FC<Props> = ({
  diagnostics,
  appErrors,
  initialDraft,
  embedded = false,
  onClearInitialDraft,
  onRefresh,
  onToast,
}) => {
  const [selectedAgent, setSelectedAgent] = useState<string>(() => {
    return localStorage.getItem("easytask-ai-agent") || "agy";
  });
  const [selectedTerminal, setSelectedTerminal] = useState<string>(() => {
    return localStorage.getItem("easytask-ai-terminal") || "";
  });
  const [selectedShell, setSelectedShell] = useState<string>(() => {
    return localStorage.getItem("easytask-ai-shell") || "";
  });
  const [customBinary, setCustomBinary] = useState<string>(() => {
    return localStorage.getItem("easytask-ai-custom-bin") || "";
  });
  const [showUnavailableAgents, setShowUnavailableAgents] = useState(false);

  const [manualTitle, setManualTitle] = useState(initialDraft?.title ?? "");
  const [manualDetails, setManualDetails] = useState(
    initialDraft?.details ?? ""
  );
  const [attachSysLogs, setAttachSysLogs] = useState(true);

  const [running, setRunning] = useState(false);
  const [runningTarget, setRunningTarget] = useState<string | null>(null);
  const [lastResult, setLastResult] = useState<AiFixResult | null>(null);
  const [showRawJournal, setShowRawJournal] = useState(false);

  const agents = diagnostics?.agents ?? [];
  const terminals = diagnostics?.terminals ?? [];
  const shells = diagnostics?.shells ?? [];

  const installedAgents = useMemo(
    () => agents.filter((a) => a.available),
    [agents]
  );
  const missingAgents = useMemo(
    () => agents.filter((a) => !a.available),
    [agents]
  );

  // Auto-select valid installed agent, terminal & shell when diagnostics arrive
  useEffect(() => {
    if (!diagnostics) return;

    if (
      installedAgents.length > 0 &&
      !installedAgents.some((a) => a.id === selectedAgent) &&
      !customBinary.trim()
    ) {
      const firstId = installedAgents[0].id;
      setSelectedAgent(firstId);
      localStorage.setItem("easytask-ai-agent", firstId);
    }

    if (
      terminals.length > 0 &&
      (!selectedTerminal || !terminals.some((t) => t.id === selectedTerminal))
    ) {
      const def = terminals.find((t) => t.is_default) ?? terminals[0];
      setSelectedTerminal(def.id);
      localStorage.setItem("easytask-ai-terminal", def.id);
    }

    if (
      shells.length > 0 &&
      (!selectedShell || !shells.some((s) => s.id === selectedShell))
    ) {
      const def = shells.find((s) => s.is_default) ?? shells[0];
      setSelectedShell(def.id);
      localStorage.setItem("easytask-ai-shell", def.id);
    }
  }, [
    diagnostics,
    installedAgents,
    terminals,
    shells,
    selectedAgent,
    selectedTerminal,
    selectedShell,
    customBinary,
  ]);

  // Sync if user clicked "Corrigir com IA" from a failed toast
  useEffect(() => {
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

  const selectTerminal = (id: string) => {
    setSelectedTerminal(id);
    localStorage.setItem("easytask-ai-terminal", id);
  };

  const selectShell = (id: string) => {
    setSelectedShell(id);
    localStorage.setItem("easytask-ai-shell", id);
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

  const activeTermObj = terminals.find((t) => t.id === selectedTerminal);
  const activeShellObj = shells.find((s) => s.id === selectedShell);

  const invokeFix = async (
    mode: "inline" | "terminal" | "shell",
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
        agentId: mode === "shell" ? "bash" : selectedAgent,
        customBinary: customBinary.trim() ? customBinary.trim() : null,
        terminalId: selectedTerminal || null,
        shellId: selectedShell || null,
        mode,
        issueTitle: title.trim(),
        issueDetails: details,
        userNote: note,
      });
      setLastResult(res);
      onToast({
        ok: res.ok,
        message: res.ok
          ? mode === "inline"
            ? `Diagnóstico concluído com ${res.agent_name}.`
            : res.output
          : `Falha ao executar ${res.agent_name}: ${res.output.slice(0, 150)}`,
      });
    } finally {
      setRunning(false);
      setRunningTarget(null);
    }
  };

  const handleManualFix = (mode: "inline" | "terminal" | "shell") => {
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

  const visibleAgents = showUnavailableAgents
    ? agents
    : installedAgents.length > 0
    ? installedAgents
    : agents;

  const content = (
    <>
        {/* Detected AI Agents */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Bot size={14} color="#ff4d8d" /> Agentes de IA Detectados (
              {installedAgents.length} instalados)
            </span>
            <div style={{ display: "inline-flex", alignItems: "center", gap: 8 }}>
              <span className="badge badge-ai mono">
                Ativo: {selectedAgent}
              </span>
              {missingAgents.length > 0 && (
                <button
                  className="btn btn-sm"
                  onClick={() => setShowUnavailableAgents((v) => !v)}
                >
                  {showUnavailableAgents
                    ? "Ocultar ausentes"
                    : `Ver ausentes (${missingAgents.length})`}
                </button>
              )}
            </div>
          </div>

          <div className="grid-2" style={{ marginBottom: 10 }}>
            {visibleAgents.map((a) => {
              const isSelected = selectedAgent === a.id;
              return (
                <div
                  key={a.id}
                  className="core-card"
                  style={{
                    gap: 6,
                    cursor: "pointer",
                    opacity: a.available ? 1 : 0.68,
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
                        <span className="badge badge-ai">Selecionado</span>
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
                    style={{
                      fontSize: 11,
                      color: "var(--text-secondary)",
                      wordBreak: "break-all",
                    }}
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
              Caminho personalizado do agente (opcional):
            </span>
            <input
              className="input mono"
              style={{ flex: "1 1 240px", height: 28, fontSize: 11.5 }}
              value={customBinary}
              onChange={(e) => updateCustomBinary(e.target.value)}
              placeholder={`Deixe vazio para usar '${selectedAgent}' detectado automaticamente`}
            />
          </div>
        </div>

        {/* Detected Terminals & Shells (Bash / Zsh / Fish) */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Terminal size={14} color="#4cc2ff" /> Terminais &amp; Shells
              Detectados nesta Máquina
            </span>
            <div className="btn-row">
              <span className="badge badge-info mono">
                {activeTermObj?.name ?? "Auto"} · {activeShellObj?.name ?? "Bash"}
              </span>
              <button
                className="btn btn-sm btn-success"
                disabled={running}
                onClick={() =>
                  invokeFix(
                    "shell",
                    "Sessão interativa de diagnóstico do sistema",
                    diagnostics?.recent_errors_log ||
                      "Terminal aberto pelo EasyTask para depuração."
                  )
                }
                title="Abre seu terminal e shell (Bash/Zsh/Fish) com os últimos logs carregados"
              >
                <SquareTerminal size={12} /> Abrir{" "}
                {activeShellObj?.name ?? "Bash"} (
                {activeTermObj?.name ?? "Terminal"})
              </button>
            </div>
          </div>

          <div className="grid-2">
            {/* Terminals */}
            <div className="core-card" style={{ gap: 8 }}>
              <div
                style={{
                  fontSize: 11.5,
                  fontWeight: 700,
                  color: "var(--text-secondary)",
                  textTransform: "uppercase",
                  letterSpacing: 0.4,
                }}
              >
                Emulador de Terminal ({terminals.length} encontrados)
              </div>
              {terminals.length === 0 ? (
                <div style={{ fontSize: 12, color: "#f59e0b" }}>
                  Nenhum terminal suportado detectado (ex: kitty, ghostty,
                  alacritty, konsole, xterm).
                </div>
              ) : (
                <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                  {terminals.map((t) => {
                    const active = selectedTerminal === t.id;
                    return (
                      <button
                        key={t.id}
                        className={`btn btn-sm ${active ? "btn-primary" : ""}`}
                        onClick={() => selectTerminal(t.id)}
                        title={t.path}
                      >
                        <Terminal size={11} /> {t.name}
                        {t.is_default ? " (padrão)" : ""}
                      </button>
                    );
                  })}
                </div>
              )}
              {activeTermObj && (
                <div
                  className="mono"
                  style={{ fontSize: 10.5, color: "var(--text-muted)" }}
                >
                  Binário: {activeTermObj.path}
                </div>
              )}
            </div>

            {/* Shells */}
            <div className="core-card" style={{ gap: 8 }}>
              <div
                style={{
                  fontSize: 11.5,
                  fontWeight: 700,
                  color: "var(--text-secondary)",
                  textTransform: "uppercase",
                  letterSpacing: 0.4,
                }}
              >
                Shell / Bash ({shells.length} encontrados)
              </div>
              {shells.length === 0 ? (
                <div style={{ fontSize: 12, color: "#f59e0b" }}>
                  Nenhum shell detectado no PATH.
                </div>
              ) : (
                <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                  {shells.map((s) => {
                    const active = selectedShell === s.id;
                    return (
                      <button
                        key={s.id}
                        className={`btn btn-sm ${active ? "btn-success" : ""}`}
                        onClick={() => selectShell(s.id)}
                        title={s.path}
                      >
                        <SquareTerminal size={11} /> {s.name}
                        {s.is_default ? " ($SHELL)" : ""}
                      </button>
                    );
                  })}
                </div>
              )}
              {activeShellObj && (
                <div
                  className="mono"
                  style={{ fontSize: 10.5, color: "var(--text-muted)" }}
                >
                  Binário: {activeShellObj.path} — inicia com ambiente limpo
                  (compatível com AppImage)
                </div>
              )}
            </div>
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
                      <span
                        style={{
                          fontWeight: 700,
                          fontSize: 13,
                          minWidth: 0,
                          overflowWrap: "anywhere",
                        }}
                      >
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
                        title={`Abre ${activeTermObj?.name ?? "o terminal"} com ${selectedAgent} e ${activeShellObj?.name ?? "bash"}`}
                      >
                        <Terminal size={12} /> Corrigir no{" "}
                        {activeTermObj?.name ?? "Terminal"}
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
                  <Terminal size={13} /> Abrir no{" "}
                  {activeTermObj?.name ?? "Terminal"} ({selectedAgent})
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
    </>
  );

  if (embedded) return content;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Wrench size={20} color="#ff4d8d" /> Corrigir Erros com IA &amp;
            Terminal
          </div>
          <div className="view-subtitle">
            Detecta automaticamente os agentes de IA, terminais e shells (Bash /
            Zsh / Fish) instalados para diagnosticar e corrigir erros do sistema
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Re-escanear Sistema
        </button>
      </div>
      <div className="view-scroll">{content}</div>
    </div>
  );
};
