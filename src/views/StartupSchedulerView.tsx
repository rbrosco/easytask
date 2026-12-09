import React, { useMemo, useState } from "react";
import {
  CalendarClock,
  Clock,
  Pause,
  Play,
  Plus,
  Power,
  RefreshCw,
  Rocket,
  Shield,
  Terminal,
  Trash2,
} from "lucide-react";
import type {
  ActionResult,
  InstalledAppInfo,
  SchedulerSnapshot,
  StartupAppInfo,
} from "../types";
import { api } from "../api";

interface Props {
  installedApps: InstalledAppInfo[];
  startupApps: StartupAppInfo[];
  scheduler: SchedulerSnapshot | null;
  globalSearch: string;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

type SubTab = "launcher" | "startup" | "scheduler";

const CRON_PRESETS = [
  { label: "A cada 5 min", expr: "*/5 * * * *" },
  { label: "A cada 30 min", expr: "*/30 * * * *" },
  { label: "A cada hora", expr: "@hourly" },
  { label: "Todo dia 09:00", expr: "0 9 * * *" },
  { label: "Todo dia 00:00", expr: "@daily" },
  { label: "Segunda 08:00", expr: "0 8 * * 1" },
  { label: "Ao iniciar o PC", expr: "@reboot" },
];

export const StartupSchedulerView: React.FC<Props> = ({
  installedApps,
  startupApps,
  scheduler,
  globalSearch,
  onRefresh,
  onToast,
}) => {
  const [subTab, setSubTab] = useState<SubTab>("launcher");

  // Launcher form
  const [runCmd, setRunCmd] = useState("");
  const [runWorkdir, setRunWorkdir] = useState("");
  const [runRoot, setRunRoot] = useState(false);

  // Add startup form
  const [stName, setStName] = useState("");
  const [stExec, setStExec] = useState("");
  const [stComment, setStComment] = useState("");

  // Add cron form
  const [cronSchedule, setCronSchedule] = useState("0 9 * * *");
  const [cronCmd, setCronCmd] = useState("");
  const [cronComment, setCronComment] = useState("");

  const q = globalSearch.trim().toLowerCase();

  const filteredApps = useMemo(() => {
    if (!q) return installedApps;
    return installedApps.filter(
      (a) =>
        a.name.toLowerCase().includes(q) ||
        a.exec.toLowerCase().includes(q) ||
        a.comment.toLowerCase().includes(q) ||
        a.categories.toLowerCase().includes(q)
    );
  }, [installedApps, q]);

  const filteredStartup = useMemo(() => {
    if (!q) return startupApps;
    return startupApps.filter(
      (a) =>
        a.name.toLowerCase().includes(q) ||
        a.exec.toLowerCase().includes(q) ||
        a.comment.toLowerCase().includes(q)
    );
  }, [startupApps, q]);

  const handleLaunch = async (command?: string, asRootOverride?: boolean) => {
    const cmd = command ?? runCmd;
    const res = await api.launchApplication(
      cmd,
      runWorkdir.trim() ? runWorkdir : null,
      asRootOverride ?? runRoot
    );
    onToast(res);
  };

  const handleAddStartup = async (e: React.FormEvent) => {
    e.preventDefault();
    const res = await api.addStartupApp(stName, stExec, stComment);
    onToast(res);
    if (res.ok) {
      setStName("");
      setStExec("");
      setStComment("");
      onRefresh();
    }
  };

  const handleAddCron = async (e: React.FormEvent) => {
    e.preventDefault();
    const res = await api.addCronJob(cronSchedule, cronCmd, cronComment);
    onToast(res);
    if (res.ok) {
      setCronCmd("");
      setCronComment("");
      onRefresh();
    }
  };

  const enabledStartupCount = startupApps.filter((a) => a.enabled).length;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Rocket size={20} color="#4cc2ff" /> Aplicativos, Inicialização &amp;
            Agendamentos
          </div>
          <div className="view-subtitle">
            Execute aplicativos rapidamente, gerencie programas na inicialização
            do sistema (Autostart) e agende tarefas (Cron &amp; Systemd Timers)
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Atualizar
        </button>
      </div>

      <div className="chip-group">
        <button
          className={`chip ${subTab === "launcher" ? "active" : ""}`}
          onClick={() => setSubTab("launcher")}
        >
          <Rocket size={12} /> Executar Aplicativos ({installedApps.length})
        </button>
        <button
          className={`chip ${subTab === "startup" ? "active" : ""}`}
          onClick={() => setSubTab("startup")}
        >
          <Power size={12} /> Inicialização ({enabledStartupCount}/
          {startupApps.length})
        </button>
        <button
          className={`chip ${subTab === "scheduler" ? "active" : ""}`}
          onClick={() => setSubTab("scheduler")}
        >
          <CalendarClock size={12} /> Agendamentos (
          {(scheduler?.cron_jobs.length ?? 0) +
            (scheduler?.systemd_timers.length ?? 0)}
          )
        </button>
      </div>

      <div className="view-scroll">
        {/* SUB-TAB 1: LAUNCHER */}
        {subTab === "launcher" && (
          <>
            <div className="card">
              <div className="card-title">
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <Terminal size={14} color="#4cc2ff" /> Executar Nova Tarefa /
                  Comando
                </span>
              </div>
              <div
                style={{
                  display: "flex",
                  gap: 8,
                  flexWrap: "wrap",
                  alignItems: "center",
                }}
              >
                <input
                  className="input mono"
                  style={{ flex: "2 1 260px" }}
                  value={runCmd}
                  onChange={(e) => setRunCmd(e.target.value)}
                  onKeyDown={(e) => e.key === "Enter" && handleLaunch()}
                  placeholder="Comando ou aplicativo (ex: firefox, code, htop, /caminho/script.sh)"
                />
                <input
                  className="input mono"
                  style={{ flex: "1 1 160px" }}
                  value={runWorkdir}
                  onChange={(e) => setRunWorkdir(e.target.value)}
                  placeholder="Diretório opcional (ex: /home)"
                />
                <label
                  style={{
                    display: "inline-flex",
                    alignItems: "center",
                    gap: 5,
                    fontSize: 12,
                    color: "var(--text-secondary)",
                    cursor: "pointer",
                  }}
                >
                  <input
                    type="checkbox"
                    checked={runRoot}
                    onChange={(e) => setRunRoot(e.target.checked)}
                  />
                  <Shield size={12} color="#f59e0b" /> Como Root
                </label>
                <button
                  className="btn btn-primary"
                  onClick={() => handleLaunch()}
                  disabled={!runCmd.trim()}
                >
                  <Play size={13} /> Executar
                </button>
              </div>
            </div>

            <div className="card">
              <div className="card-title">
                <span>
                  Aplicativos Instalados no Sistema ({filteredApps.length})
                </span>
                <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                  Use a busca no topo para filtrar
                </span>
              </div>
              <div
                style={{
                  display: "grid",
                  gridTemplateColumns:
                    "repeat(auto-fill, minmax(min(280px, 100%), 1fr))",
                  gap: 8,
                }}
              >
                {filteredApps.slice(0, 120).map((app) => (
                  <div
                    key={app.desktop_file}
                    className="core-card"
                    style={{ justifyContent: "space-between", gap: 8 }}
                  >
                    <div>
                      <div style={{ fontWeight: 700, fontSize: 13 }}>
                        {app.name}
                      </div>
                      <div
                        style={{
                          fontSize: 11.5,
                          color: "var(--text-secondary)",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                        title={app.comment || app.exec}
                      >
                        {app.comment || app.exec}
                      </div>
                      <div
                        className="mono"
                        style={{
                          fontSize: 10.5,
                          color: "var(--text-muted)",
                          overflow: "hidden",
                          textOverflow: "ellipsis",
                          whiteSpace: "nowrap",
                        }}
                      >
                        {app.exec}
                      </div>
                    </div>
                    <div className="btn-row">
                      <button
                        className="btn btn-sm btn-primary"
                        onClick={() => handleLaunch(app.exec, false)}
                      >
                        <Play size={11} /> Abrir
                      </button>
                      <button
                        className="btn btn-sm"
                        title="Adicionar à inicialização do sistema"
                        onClick={async () => {
                          const res = await api.addStartupApp(
                            app.name,
                            app.exec,
                            app.comment
                          );
                          onToast(res);
                          onRefresh();
                        }}
                      >
                        <Power size={11} /> Autostart
                      </button>
                      <button
                        className="btn btn-sm"
                        title="Preencher no agendador Cron"
                        onClick={() => {
                          setCronCmd(app.exec);
                          setCronComment(app.name);
                          setSubTab("scheduler");
                        }}
                      >
                        <Clock size={11} /> Agendar
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </>
        )}

        {/* SUB-TAB 2: STARTUP APPS */}
        {subTab === "startup" && (
          <>
            <form className="card" onSubmit={handleAddStartup}>
              <div className="card-title">
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <Plus size={14} color="#3bd16f" /> Adicionar Aplicativo na
                  Inicialização (XDG Autostart)
                </span>
              </div>
              <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                <input
                  className="input"
                  style={{ flex: "1 1 180px" }}
                  value={stName}
                  onChange={(e) => setStName(e.target.value)}
                  placeholder="Nome (ex: Meu Script Backup)"
                  required
                />
                <input
                  className="input mono"
                  style={{ flex: "2 1 260px" }}
                  value={stExec}
                  onChange={(e) => setStExec(e.target.value)}
                  placeholder="Comando (ex: /usr/bin/openrgb --startminimized)"
                  required
                />
                <input
                  className="input"
                  style={{ flex: "1 1 180px" }}
                  value={stComment}
                  onChange={(e) => setStComment(e.target.value)}
                  placeholder="Descrição opcional"
                />
                <button className="btn btn-success" type="submit">
                  <Plus size={13} /> Adicionar
                </button>
              </div>
            </form>

            <div className="card">
              <div className="card-title">
                Aplicativos de Inicialização ({filteredStartup.length})
              </div>
              <div className="table-scroll">
                <table className="tm-table">
                  <thead>
                    <tr>
                      <th>Aplicativo</th>
                      <th>Status</th>
                      <th>Escopo</th>
                      <th>Comando</th>
                      <th className="num">Ações</th>
                    </tr>
                  </thead>
                  <tbody>
                    {filteredStartup.map((s) => (
                      <tr key={s.id}>
                        <td>
                          <div style={{ fontWeight: 600 }}>{s.name}</div>
                          {s.comment && (
                            <div style={{ fontSize: 11, color: "var(--text-muted)" }}>
                              {s.comment}
                            </div>
                          )}
                        </td>
                        <td>
                          <span
                            className={`badge ${
                              s.enabled ? "badge-ok" : "badge-muted"
                            }`}
                          >
                            {s.enabled ? "Habilitado" : "Desabilitado"}
                          </span>
                        </td>
                        <td>
                          <span className="badge badge-info">
                            {s.scope === "user" ? "Usuário" : "Sistema"}
                          </span>
                        </td>
                        <td
                          className="mono"
                          style={{
                            color: "var(--text-secondary)",
                            maxWidth: 320,
                          }}
                          title={s.exec}
                        >
                          {s.exec}
                        </td>
                        <td className="num">
                          <div
                            className="btn-row"
                            style={{ justifyContent: "flex-end" }}
                          >
                            <button
                              className={`btn btn-sm ${
                                s.enabled ? "btn-warn" : "btn-success"
                              }`}
                              onClick={async () => {
                                const res = await api.toggleStartupApp(
                                  s.id,
                                  !s.enabled
                                );
                                onToast(res);
                                onRefresh();
                              }}
                            >
                              {s.enabled ? "Desabilitar" : "Habilitar"}
                            </button>
                            <button
                              className="btn btn-sm"
                              onClick={() => handleLaunch(s.exec, false)}
                              title="Executar agora"
                            >
                              <Play size={11} />
                            </button>
                            {s.scope === "user" && (
                              <button
                                className="btn btn-sm btn-danger"
                                onClick={async () => {
                                  const res = await api.removeStartupApp(s.id);
                                  onToast(res);
                                  onRefresh();
                                }}
                                title="Remover entrada"
                              >
                                <Trash2 size={11} />
                              </button>
                            )}
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </>
        )}

        {/* SUB-TAB 3: TASK SCHEDULER (CRON + SYSTEMD TIMERS) */}
        {subTab === "scheduler" && (
          <>
            <form className="card" onSubmit={handleAddCron}>
              <div className="card-title">
                <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                  <CalendarClock size={14} color="#b57bff" /> Criar Novo
                  Agendamento (Crontab do Usuário)
                </span>
                <span
                  className={`badge ${
                    scheduler?.crontab_available ? "badge-ok" : "badge-danger"
                  }`}
                >
                  {scheduler?.crontab_available
                    ? "crontab disponível"
                    : "crontab ausente"}
                </span>
              </div>

              <div className="chip-group" style={{ marginBottom: 10 }}>
                {CRON_PRESETS.map((p) => (
                  <button
                    key={p.expr}
                    type="button"
                    className={`chip ${cronSchedule === p.expr ? "active" : ""}`}
                    onClick={() => setCronSchedule(p.expr)}
                  >
                    {p.label}
                  </button>
                ))}
              </div>

              <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                <input
                  className="input mono"
                  style={{ width: 170 }}
                  value={cronSchedule}
                  onChange={(e) => setCronSchedule(e.target.value)}
                  placeholder="*/15 * * * *"
                  title="min hora dia mês dia-semana (ou @reboot, @hourly, @daily)"
                  required
                />
                <input
                  className="input mono"
                  style={{ flex: "2 1 280px" }}
                  value={cronCmd}
                  onChange={(e) => setCronCmd(e.target.value)}
                  placeholder="Comando a executar (ex: /home/user/backup.sh)"
                  required
                />
                <input
                  className="input"
                  style={{ flex: "1 1 160px" }}
                  value={cronComment}
                  onChange={(e) => setCronComment(e.target.value)}
                  placeholder="Rótulo / Descrição"
                />
                <button
                  className="btn btn-primary"
                  type="submit"
                  disabled={!scheduler?.crontab_available}
                >
                  <Plus size={13} /> Agendar Tarefa
                </button>
              </div>
            </form>

            <div className="card">
              <div className="card-title">
                Tarefas Agendadas no Crontab ({scheduler?.cron_jobs.length ?? 0})
              </div>
              {!scheduler || scheduler.cron_jobs.length === 0 ? (
                <div style={{ color: "var(--text-muted)", fontSize: 12.5 }}>
                  Nenhuma tarefa cron configurada para o usuário atual. Crie uma
                  acima usando os presets rápidos.
                </div>
              ) : (
                <div className="table-scroll">
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Status</th>
                        <th>Frequência</th>
                        <th>Expressão</th>
                        <th>Comando</th>
                        <th>Descrição</th>
                        <th className="num">Ações</th>
                      </tr>
                    </thead>
                    <tbody>
                      {scheduler.cron_jobs.map((job) => (
                        <tr key={job.index}>
                          <td>
                            <span
                              className={`badge ${
                                job.enabled ? "badge-ok" : "badge-warn"
                              }`}
                            >
                              {job.enabled ? "Ativo" : "Pausado"}
                            </span>
                          </td>
                          <td style={{ fontWeight: 600 }}>
                            {job.human_schedule}
                          </td>
                          <td className="mono" style={{ color: "#4cc2ff" }}>
                            {job.schedule}
                          </td>
                          <td className="mono" title={job.command}>
                            {job.command}
                          </td>
                          <td style={{ color: "var(--text-secondary)" }}>
                            {job.comment || "—"}
                          </td>
                          <td className="num">
                            <div
                              className="btn-row"
                              style={{ justifyContent: "flex-end" }}
                            >
                              <button
                                className="btn btn-sm btn-primary"
                                title="Executar agora"
                                onClick={() => handleLaunch(job.command, false)}
                              >
                                <Play size={11} />
                              </button>
                              <button
                                className="btn btn-sm"
                                title={job.enabled ? "Pausar" : "Reativar"}
                                onClick={async () => {
                                  const res = await api.toggleCronJob(job.index);
                                  onToast(res);
                                  onRefresh();
                                }}
                              >
                                {job.enabled ? (
                                  <Pause size={11} />
                                ) : (
                                  <Play size={11} />
                                )}
                              </button>
                              <button
                                className="btn btn-sm btn-danger"
                                title="Remover agendamento"
                                onClick={async () => {
                                  const res = await api.removeCronJob(job.index);
                                  onToast(res);
                                  onRefresh();
                                }}
                              >
                                <Trash2 size={11} />
                              </button>
                            </div>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>

            <div className="card">
              <div className="card-title">
                Systemd Timers Ativos no Sistema (
                {scheduler?.systemd_timers.length ?? 0})
              </div>
              <div style={{ maxHeight: 300, overflow: "auto" }}>
                <table className="tm-table">
                  <thead>
                    <tr>
                      <th>Timer</th>
                      <th>Ativa Serviço</th>
                      <th>Escopo</th>
                      <th>Próxima Execução</th>
                      <th>Restante</th>
                      <th>Última Execução</th>
                    </tr>
                  </thead>
                  <tbody>
                    {(scheduler?.systemd_timers ?? []).map((t, idx) => (
                      <tr key={`${t.scope}-${t.unit}-${idx}`}>
                        <td className="mono" style={{ fontWeight: 600 }}>
                          {t.unit}
                        </td>
                        <td className="mono" style={{ color: "#4cc2ff" }}>
                          {t.activates}
                        </td>
                        <td>
                          <span
                            className={`badge ${
                              t.scope === "user" ? "badge-info" : "badge-muted"
                            }`}
                          >
                            {t.scope}
                          </span>
                        </td>
                        <td className="mono">{t.next_run}</td>
                        <td>
                          <span className="badge badge-ok mono">{t.left}</span>
                        </td>
                        <td
                          className="mono"
                          style={{ color: "var(--text-secondary)" }}
                        >
                          {t.last_run}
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
  );
};
