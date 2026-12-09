import React from "react";
import { Brain, Radar, RefreshCw, Wrench } from "lucide-react";
import type {
  ActionResult,
  AiRadarSnapshot,
  DiagnosticsSnapshot,
} from "../types";
import { AiRadarView } from "./AiRadarView";
import { AiFixerView, type AppErrorLog } from "./AiFixerView";

export type AiSubTab = "radar" | "fixer";

interface Props {
  subTab: AiSubTab;
  onSubTabChange: (t: AiSubTab) => void;
  radar: AiRadarSnapshot | null;
  diagnostics: DiagnosticsSnapshot | null;
  appErrors: AppErrorLog[];
  initialDraft?: { title: string; details: string } | null;
  onClearInitialDraft: () => void;
  onRefreshRadar: () => void;
  onRefreshDiagnostics: () => void;
  onToast: (res: ActionResult) => void;
}

export const AiHubView: React.FC<Props> = ({
  subTab,
  onSubTabChange,
  radar,
  diagnostics,
  appErrors,
  initialDraft,
  onClearInitialDraft,
  onRefreshRadar,
  onRefreshDiagnostics,
  onToast,
}) => {
  const aiCount = radar?.total_ai_processes ?? 0;
  const issueCount = appErrors.length + (diagnostics?.issues.length ?? 0);

  const handleRefresh = () => {
    onRefreshRadar();
    onRefreshDiagnostics();
  };

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Brain size={20} color="#ff4d8d" /> Central de IA — Radar &amp;
            Correção de Erros
          </div>
          <div className="view-subtitle">
            Monitora motores, modelos e agentes de IA ativos e vincula CLIs
            locais (agy, claude, ollama) + Bash para diagnosticar e corrigir
            erros do sistema
          </div>
        </div>
        <button className="btn" onClick={handleRefresh}>
          <RefreshCw size={13} /> Re-escanear IA &amp; Sistema
        </button>
      </div>

      {/* Unified AI Sub-Tabs */}
      <div className="chip-group">
        <button
          className={`chip ai ${subTab === "radar" ? "active" : ""}`}
          onClick={() => onSubTabChange("radar")}
        >
          <Radar size={12} /> Radar de IA ({aiCount})
        </button>
        <button
          className={`chip ai ${subTab === "fixer" ? "active" : ""}`}
          onClick={() => onSubTabChange("fixer")}
        >
          <Wrench size={12} /> Corrigir com IA &amp; Terminal ({issueCount})
        </button>
      </div>

      <div className="view-scroll">
        {subTab === "radar" ? (
          <AiRadarView
            radar={radar}
            embedded
            onRefresh={onRefreshRadar}
            onToast={onToast}
          />
        ) : (
          <AiFixerView
            diagnostics={diagnostics}
            appErrors={appErrors}
            initialDraft={initialDraft}
            embedded
            onClearInitialDraft={onClearInitialDraft}
            onRefresh={onRefreshDiagnostics}
            onToast={onToast}
          />
        )}
      </div>
    </div>
  );
};
