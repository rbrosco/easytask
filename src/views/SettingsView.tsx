import React, { useState } from "react";
import {
  Bell,
  CheckCircle2,
  ClipboardCopy,
  Download,
  ExternalLink,
  EyeOff,
  Monitor,
  RefreshCw,
  RotateCw,
  Settings,
  Sparkles,
} from "lucide-react";
import type {
  ActionResult,
  TrayNiriStatus,
  UpdateCheckResult,
} from "../types";
import { api } from "../api";
import { formatBytes } from "../utils/format";

interface Props {
  updateInfo: UpdateCheckResult | null;
  checkingUpdate: boolean;
  trayStatus: TrayNiriStatus | null;
  onCheckUpdates: () => void;
  onRefreshTray: () => void;
  onToast: (res: ActionResult) => void;
}

const NIRI_WINDOW_RULE_SNIPPET = `// Regra opcional para abrir o EasyTask flutuante e centralizado no Niri (~/.config/niri/config.kdl)
window-rule {
    match app-id="easytask"
    match title="^EasyTask"
    open-floating true
    default-column-width { fixed 1180; }
    default-window-height { fixed 760; }
}`;

export const SettingsView: React.FC<Props> = ({
  updateInfo,
  checkingUpdate,
  trayStatus,
  onCheckUpdates,
  onRefreshTray,
  onToast,
}) => {
  const [downloading, setDownloading] = useState(false);
  const [updateApplied, setUpdateApplied] = useState(false);
  const [busyTray, setBusyTray] = useState(false);

  const handleDownloadUpdate = async () => {
    if (!updateInfo?.asset_download_url || !updateInfo.asset_name) return;
    setDownloading(true);
    try {
      const res = await api.downloadAndApplyUpdate(
        updateInfo.asset_download_url,
        updateInfo.asset_name
      );
      onToast(res);
      if (res.ok && updateInfo.running_as_appimage) {
        setUpdateApplied(true);
      }
    } finally {
      setDownloading(false);
    }
  };

  const handleToggleTray = async () => {
    if (!trayStatus) return;
    setBusyTray(true);
    try {
      const res = await api.setTrayEnabled(!trayStatus.tray_enabled);
      onToast(res);
      onRefreshTray();
    } finally {
      setBusyTray(false);
    }
  };

  const handleToggleMinimize = async () => {
    if (!trayStatus) return;
    setBusyTray(true);
    try {
      const res = await api.setMinimizeToTray(!trayStatus.minimize_to_tray);
      onToast(res);
      onRefreshTray();
    } finally {
      setBusyTray(false);
    }
  };

  const handleToggleNiriAutostart = async () => {
    if (!trayStatus) return;
    setBusyTray(true);
    try {
      const res = await api.toggleNiriAutostart(
        !trayStatus.niri_autostart_enabled
      );
      onToast(res);
      onRefreshTray();
    } finally {
      setBusyTray(false);
    }
  };

  const handleToggleXdgAutostart = async () => {
    if (!trayStatus) return;
    setBusyTray(true);
    try {
      const res = await api.toggleXdgAutostart(
        !trayStatus.xdg_autostart_enabled
      );
      onToast(res);
      onRefreshTray();
    } finally {
      setBusyTray(false);
    }
  };

  const copyNiriRule = async () => {
    try {
      await navigator.clipboard.writeText(NIRI_WINDOW_RULE_SNIPPET);
      onToast({
        ok: true,
        message: "Regra KDL do Niri copiada para a área de transferência!",
      });
    } catch {
      onToast({ ok: false, message: "Não foi possível copiar." });
    }
  };

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Settings size={20} color="#4cc2ff" /> Bandeja, Integração Niri &amp;
            Atualizações
          </div>
          <div className="view-subtitle">
            Controle o ícone na barra de notificação, autostart no compositor
            Niri e mantenha o EasyTask sempre atualizado
          </div>
        </div>
        <button className="btn" onClick={onRefreshTray}>
          <RefreshCw size={13} /> Atualizar Status
        </button>
      </div>

      <div className="view-scroll">
        {/* Updates Section */}
        <div
          className="card"
          style={{
            borderColor: updateInfo?.update_available
              ? "rgba(59, 209, 111, 0.55)"
              : "var(--border)",
            background: updateInfo?.update_available
              ? "linear-gradient(125deg, rgba(59,209,111,0.12), var(--bg-surface) 60%)"
              : "var(--bg-surface)",
          }}
        >
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Sparkles size={14} color="#3bd16f" /> Atualizações do EasyTask
              (GitHub Releases)
            </span>
            <div className="btn-row">
              <button
                className="btn btn-sm"
                disabled={checkingUpdate}
                onClick={onCheckUpdates}
              >
                <RefreshCw size={12} />{" "}
                {checkingUpdate ? "Verificando..." : "Verificar Agora"}
              </button>
              {updateInfo?.release_url && (
                <button
                  className="btn btn-sm"
                  onClick={async () =>
                    onToast(await api.openUrlInBrowser(updateInfo.release_url))
                  }
                >
                  <ExternalLink size={12} /> Ver no GitHub
                </button>
              )}
            </div>
          </div>

          <div className="grid-3" style={{ marginBottom: 12 }}>
            <div className="kpi-card">
              <div className="kpi-label">Versão Instalada</div>
              <div className="kpi-value" style={{ color: "#4cc2ff" }}>
                {updateInfo?.current_version
                  ? `v${updateInfo.current_version}`
                  : "v1.2.3"}
              </div>
              <div className="kpi-sub">
                {updateInfo?.running_as_appimage
                  ? "Executando como AppImage (auto-update suportado)"
                  : "Instalação padrão / binário local"}
              </div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Última Release GitHub</div>
              <div
                className="kpi-value"
                style={{
                  color: updateInfo?.update_available ? "#3bd16f" : "var(--text-primary)",
                }}
              >
                {updateInfo ? `v${updateInfo.latest_version}` : "—"}
              </div>
              <div className="kpi-sub">
                {updateInfo?.published_at
                  ? `Publicada em ${updateInfo.published_at.slice(0, 10)}`
                  : "Clique em Verificar Agora"}
              </div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Status</div>
              <div className="kpi-value" style={{ fontSize: 15 }}>
                {updateInfo?.error ? (
                  <span style={{ color: "#f59e0b" }}>Erro de Rede</span>
                ) : updateInfo?.update_available ? (
                  <span style={{ color: "#3bd16f" }}>Atualização Pronta!</span>
                ) : updateInfo ? (
                  <span style={{ color: "#3bd16f" }}>Atualizado ✓</span>
                ) : (
                  "Aguardando"
                )}
              </div>
              <div className="kpi-sub">
                {updateInfo?.asset_name
                  ? `${updateInfo.asset_name}${
                      updateInfo.asset_size_bytes
                        ? ` (${formatBytes(updateInfo.asset_size_bytes)})`
                        : ""
                    }`
                  : "rbrosco/easytask"}
              </div>
            </div>
          </div>

          {updateInfo?.error && (
            <div style={{ color: "#fcd34d", fontSize: 12, marginBottom: 8 }}>
              Aviso: {updateInfo.error}
            </div>
          )}

          {updateInfo?.release_notes && (
            <div
              className="ai-response-box"
              style={{ maxHeight: 110, marginBottom: 10, fontSize: 11.5 }}
            >
              {updateInfo.release_title}: {updateInfo.release_notes}
            </div>
          )}

          <div className="btn-row">
            {updateInfo?.update_available &&
              updateInfo.asset_download_url &&
              updateInfo.asset_name && (
                <button
                  className="btn btn-success"
                  disabled={downloading}
                  onClick={handleDownloadUpdate}
                >
                  <Download size={13} />{" "}
                  {downloading
                    ? "Baixando e Aplicando..."
                    : updateInfo.running_as_appimage
                    ? `Atualizar AppImage para v${updateInfo.latest_version}`
                    : `Baixar v${updateInfo.latest_version} em Downloads`}
                </button>
              )}

            {updateApplied && (
              <button
                className="btn btn-primary"
                onClick={() => api.restartApplication()}
              >
                <RotateCw size={13} /> Reiniciar EasyTask Atualizado
              </button>
            )}
          </div>
        </div>

        {/* System Tray & Notification Bar Section */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Bell size={14} color="#4cc2ff" /> Ícone na Barra de Notificação
              (System Tray)
            </span>
            <div className="btn-row">
              {trayStatus?.sni_host_detected && (
                <span className="badge badge-ok">
                  <CheckCircle2 size={11} /> {trayStatus.sni_host_detected}
                </span>
              )}
              {trayStatus?.tray_enabled && (
                <button
                  className="btn btn-sm"
                  disabled={busyTray}
                  onClick={async () => {
                    onToast(await api.hideToTray());
                  }}
                  title="Oculta a janela agora para testar o ícone na barra de notificação"
                >
                  <EyeOff size={12} /> Ocultar para Bandeja Agora
                </button>
              )}
            </div>
          </div>

          <div className="setting-row">
            <div className="setting-info">
              <div className="setting-title">
                Ativar Ícone na Barra de Notificação (System Tray / SNI)
              </div>
              <div className="setting-desc">
                Exibe o ícone transparente de pulso do EasyTask na barra de
                notificação (Noctalia, Waybar, KDE Plasma, GNOME, Windows) com
                menu rápido de abas e ações &quot;Abrir / Mostrar EasyTask&quot;
                e &quot;Ocultar para Bandeja&quot;. Ao desativar, o ícone é
                removido completamente da barra.
              </div>
            </div>
            <button
              className={`switch-btn ${trayStatus?.tray_enabled ? "on" : ""}`}
              disabled={busyTray || !trayStatus}
              onClick={handleToggleTray}
              title="Ativar ou desativar ícone na barra de notificação"
            >
              <span className="switch-knob" />
            </button>
          </div>

          <div className="setting-row">
            <div className="setting-info">
              <div className="setting-title">
                Minimizar para a Bandeja ao Fechar a Janela (X)
              </div>
              <div className="setting-desc">
                Ao clicar no botão fechar, o EasyTask continua monitorando em
                segundo plano na barra de notificação. Use &quot;Sair do
                EasyTask&quot; no menu do ícone para encerrar completamente.
              </div>
            </div>
            <button
              className={`switch-btn ${
                trayStatus?.minimize_to_tray ? "on" : ""
              }`}
              disabled={busyTray || !trayStatus}
              onClick={handleToggleMinimize}
              title="Alternar comportamento ao fechar janela"
            >
              <span className="switch-knob" />
            </button>
          </div>
        </div>

        {/* Niri & Desktop Session Integration */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Monitor size={14} color="#b57bff" /> Integração com Compositor /
              Niri Wayland
            </span>
            <span
              className={`badge ${
                trayStatus?.is_niri ? "badge-ok" : "badge-info"
              }`}
            >
              {trayStatus
                ? `${trayStatus.desktop_env} (${trayStatus.display_server})`
                : "Detectando..."}
            </span>
          </div>

          <div className="spec-row">
            <span className="spec-key">Executável / AppImage Atual</span>
            <span className="spec-val">{trayStatus?.app_exec_path ?? "—"}</span>
          </div>
          {trayStatus?.niri_config_path && (
            <div className="spec-row">
              <span className="spec-key">Configuração Niri Detectada</span>
              <span className="spec-val">{trayStatus.niri_config_path}</span>
            </div>
          )}

          {trayStatus?.niri_config_path && (
            <div className="setting-row">
              <div className="setting-info">
                <div className="setting-title">
                  Ativar EasyTask no Niri (spawn-at-startup em config.kdl)
                </div>
                <div className="setting-desc">
                  Adiciona automaticamente o EasyTask na inicialização do Niri
                  para já abrir vinculado à barra de notificação (salva backup
                  em <span className="mono">config.kdl.easytask.bak</span>).
                </div>
              </div>
              <button
                className={`switch-btn ${
                  trayStatus.niri_autostart_enabled ? "on" : ""
                }`}
                disabled={busyTray}
                onClick={handleToggleNiriAutostart}
              >
                <span className="switch-knob" />
              </button>
            </div>
          )}

          <div className="setting-row">
            <div className="setting-info">
              <div className="setting-title">
                Iniciar com a Sessão Desktop (Autostart XDG / Windows)
              </div>
              <div className="setting-desc">
                Cria entrada padrão de inicialização automática compatível com
                KDE, GNOME, XFCE, Wayland e Windows.
              </div>
            </div>
            <button
              className={`switch-btn ${
                trayStatus?.xdg_autostart_enabled ? "on" : ""
              }`}
              disabled={busyTray || !trayStatus}
              onClick={handleToggleXdgAutostart}
            >
              <span className="switch-knob" />
            </button>
          </div>

          {(trayStatus?.is_niri || trayStatus?.niri_config_path) && (
            <div style={{ marginTop: 12 }}>
              <div
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  marginBottom: 6,
                }}
              >
                <span style={{ fontSize: 11.5, color: "var(--text-secondary)" }}>
                  Dica Niri: regra opcional para abrir o EasyTask flutuante e
                  centralizado:
                </span>
                <button className="btn btn-sm" onClick={copyNiriRule}>
                  <ClipboardCopy size={11} /> Copiar Regra KDL
                </button>
              </div>
              <div className="ai-response-box" style={{ maxHeight: 135 }}>
                {NIRI_WINDOW_RULE_SNIPPET}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
