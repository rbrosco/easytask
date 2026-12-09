import React, { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Activity,
  AlertTriangle,
  ArrowUpCircle,
  Brain,
  ChevronDown,
  Cog,
  Cpu,
  Gauge,
  HardDrive,
  LayoutList,
  Menu,
  Monitor,
  Moon,
  Network,
  Palette,
  Play,
  Plus,
  Rocket,
  Search,
  Settings,
  Shield,
  Sun,
  Timer,
  Users,
  Wrench,
  X,
} from "lucide-react";
import { api } from "./api";
import type {
  ActionResult,
  Aida64Snapshot,
  AiRadarSnapshot,
  CpuZInfo,
  DiagnosticsSnapshot,
  DisksSnapshot,
  GpuZInfo,
  InstalledAppInfo,
  NavTab,
  NetworkSnapshot,
  PerformanceSnapshot,
  ProcessInfo,
  RgbSnapshot,
  SchedulerSnapshot,
  ServiceInfo,
  StartupAppInfo,
  TrayNiriStatus,
  UpdateCheckResult,
  UserResourceSummary,
} from "./types";
import { ProcessesView } from "./views/ProcessesView";
import { PerformanceView, type PerfHistory } from "./views/PerformanceView";
import { DisksView, type PerDiskHistory } from "./views/DisksView";
import { StartupSchedulerView } from "./views/StartupSchedulerView";
import { CpuZView } from "./views/CpuZView";
import { GpuZView } from "./views/GpuZView";
import { Aida64View } from "./views/Aida64View";
import { NetworkView } from "./views/NetworkView";
import { AiHubView, type AiSubTab } from "./views/AiHubView";
import { RgbView } from "./views/RgbView";
import { ServicesView } from "./views/ServicesView";
import { UsersView } from "./views/UsersView";
import type { AppErrorLog } from "./views/AiFixerView";
import { SettingsView } from "./views/SettingsView";
import { formatBytes, formatMbps, formatUptime } from "./utils/format";

interface ToastItem {
  id: number;
  ok: boolean;
  message: string;
}

const pushSeries = (arr: number[], value: number): number[] => {
  const next = [...arr, value];
  return next.length > 60 ? next.slice(-60) : next;
};

const THEMES = [
  {
    id: "fluent-dark",
    label: "Fluent Escuro (Win11)",
    swatches: ["#13161c", "#4cc2ff", "#b57bff"],
  },
  {
    id: "fluent-light",
    label: "Fluent Claro (Win11)",
    swatches: ["#f7f9fc", "#0078d4", "#16a34a"],
  },
  {
    id: "oled-black",
    label: "OLED Preto Puro",
    swatches: ["#040507", "#38bdf8", "#f43f5e"],
  },
  {
    id: "rog-crimson",
    label: "ROG Crimson Gaming",
    swatches: ["#110c0f", "#ff2e54", "#fb923c"],
  },
  {
    id: "nord-frost",
    label: "Nordic Frost",
    swatches: ["#242933", "#88c0d0", "#a3be8c"],
  },
] as const;

type ThemeId = (typeof THEMES)[number]["id"];

const REFRESH_OPTIONS = [
  { ms: 1000, short: "1s", label: "Alta (1 segundo)" },
  { ms: 1500, short: "1.5s", label: "Normal (1,5 segundos)" },
  { ms: 3000, short: "3s", label: "Baixa (3 segundos)" },
  { ms: 0, short: "Pausa", label: "Pausado" },
] as const;

export const App: React.FC = () => {
  const [tab, setTab] = useState<NavTab>("processes");
  const [aiSubTab, setAiSubTab] = useState<AiSubTab>("radar");
  const [sidebarCollapsed, setSidebarCollapsed] = useState(
    () => window.innerWidth < 960
  );
  const userToggledSidebarRef = useRef(false);

  useEffect(() => {
    const onResize = () => {
      if (window.innerWidth < 920) {
        setSidebarCollapsed(true);
      } else if (window.innerWidth >= 1120 && !userToggledSidebarRef.current) {
        setSidebarCollapsed(false);
      }
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);
  const [globalSearch, setGlobalSearch] = useState("");
  const [refreshMs, setRefreshMs] = useState<number>(1500);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [theme, setTheme] = useState<ThemeId>(() => {
    const saved = localStorage.getItem("easytask-theme") as ThemeId | null;
    return THEMES.some((t) => t.id === saved) && saved ? saved : "fluent-dark";
  });
  const [themeMenuOpen, setThemeMenuOpen] = useState(false);
  const [rateMenuOpen, setRateMenuOpen] = useState(false);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("easytask-theme", theme);
  }, [theme]);

  useEffect(() => {
    const closeMenus = () => {
      setThemeMenuOpen(false);
      setRateMenuOpen(false);
    };
    if (themeMenuOpen || rateMenuOpen) {
      window.addEventListener("click", closeMenus);
      return () => window.removeEventListener("click", closeMenus);
    }
  }, [themeMenuOpen, rateMenuOpen]);

  // Quick "Run New Task" Modal (Windows Task Manager signature!)
  const [runModalOpen, setRunModalOpen] = useState(false);
  const [quickCmd, setQuickCmd] = useState("");
  const [quickDir, setQuickDir] = useState("");
  const [quickRoot, setQuickRoot] = useState(false);

  // Live States
  const [processes, setProcesses] = useState<ProcessInfo[]>([]);
  const [perf, setPerf] = useState<PerformanceSnapshot | null>(null);
  const [history, setHistory] = useState<PerfHistory>({
    cpu: [],
    mem: [],
    netRx: [],
    netTx: [],
    diskRead: [],
    diskWrite: [],
    diskByMount: {},
    gpu: [],
  });
  const [disksDetail, setDisksDetail] = useState<DisksSnapshot | null>(null);
  const [perDiskHistory, setPerDiskHistory] = useState<
    Record<string, PerDiskHistory>
  >({});

  const [installedApps, setInstalledApps] = useState<InstalledAppInfo[]>([]);
  const [startupApps, setStartupApps] = useState<StartupAppInfo[]>([]);
  const [scheduler, setScheduler] = useState<SchedulerSnapshot | null>(null);

  const [cpuz, setCpuz] = useState<CpuZInfo | null>(null);
  const [gpuz, setGpuz] = useState<GpuZInfo[]>([]);
  const [aida64, setAida64] = useState<Aida64Snapshot | null>(null);
  const [network, setNetwork] = useState<NetworkSnapshot | null>(null);
  const [aiRadar, setAiRadar] = useState<AiRadarSnapshot | null>(null);
  const [rgb, setRgb] = useState<RgbSnapshot | null>(null);
  const [services, setServices] = useState<ServiceInfo[]>([]);
  const [serviceScope, setServiceScope] = useState<"system" | "user">("system");
  const [users, setUsers] = useState<UserResourceSummary[]>([]);
  const [diagnostics, setDiagnostics] = useState<DiagnosticsSnapshot | null>(
    null
  );
  const [appErrors, setAppErrors] = useState<AppErrorLog[]>([]);
  const [aiDraft, setAiDraft] = useState<{
    title: string;
    details: string;
  } | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [trayStatus, setTrayStatus] = useState<TrayNiriStatus | null>(null);

  const pushToast = useCallback((res: ActionResult) => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [
      ...prev.slice(-3),
      { id, ok: res.ok, message: res.message },
    ]);
    if (!res.ok) {
      const time = new Date().toLocaleTimeString("pt-BR");
      setAppErrors((prev) => [
        { id: String(id), timestamp: time, message: res.message },
        ...prev.slice(0, 14),
      ]);
    }
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, res.ok ? 4500 : 7500);
  }, []);

  const refreshProcesses = useCallback(async () => {
    try {
      setProcesses(await api.getProcesses());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshPerformance = useCallback(async () => {
    try {
      const snap = await api.getPerformance();
      setPerf(snap);
      const rxMbps = (snap.net_rx_bytes_per_sec * 8) / 1_000_000;
      const txMbps = (snap.net_tx_bytes_per_sec * 8) / 1_000_000;
      const diskR =
        snap.disks.reduce((a, d) => a + d.read_bytes_per_sec, 0) / 1_048_576;
      const diskW =
        snap.disks.reduce((a, d) => a + d.write_bytes_per_sec, 0) / 1_048_576;
      const gpuUtil = snap.gpus[0]?.utilization_percent ?? 0;

      setHistory((prev) => {
        const nextDiskByMount = { ...prev.diskByMount };
        for (const d of snap.disks) {
          const cur = nextDiskByMount[d.mount_point] ?? {
            readMb: [],
            writeMb: [],
          };
          nextDiskByMount[d.mount_point] = {
            readMb: pushSeries(cur.readMb, d.read_bytes_per_sec / 1_048_576),
            writeMb: pushSeries(cur.writeMb, d.write_bytes_per_sec / 1_048_576),
          };
        }
        return {
          cpu: pushSeries(prev.cpu, snap.cpu_total_percent),
          mem: pushSeries(prev.mem, snap.mem_percent),
          netRx: pushSeries(prev.netRx, rxMbps),
          netTx: pushSeries(prev.netTx, txMbps),
          diskRead: pushSeries(prev.diskRead, diskR),
          diskWrite: pushSeries(prev.diskWrite, diskW),
          diskByMount: nextDiskByMount,
          gpu: pushSeries(prev.gpu, gpuUtil),
        };
      });
    } catch {
      /* ignore */
    }
  }, []);

  const refreshDisksDetail = useCallback(async () => {
    try {
      const snap = await api.getDisksDetail();
      setDisksDetail(snap);
      setPerDiskHistory((prev) => {
        const next = { ...prev };
        for (const dev of snap.devices) {
          const cur = next[dev.name] ?? {
            readMb: [],
            writeMb: [],
            activePct: [],
          };
          next[dev.name] = {
            readMb: pushSeries(cur.readMb, dev.read_bytes_per_sec / 1_048_576),
            writeMb: pushSeries(
              cur.writeMb,
              dev.write_bytes_per_sec / 1_048_576
            ),
            activePct: pushSeries(cur.activePct, dev.active_percent),
          };
        }
        return next;
      });
    } catch {
      /* ignore */
    }
  }, []);

  const refreshStartupAndScheduler = useCallback(async () => {
    try {
      const [apps, startups, sched] = await Promise.all([
        api.getInstalledApps(),
        api.getStartupApps(),
        api.getScheduler(),
      ]);
      setInstalledApps(apps);
      setStartupApps(startups);
      setScheduler(sched);
    } catch {
      /* ignore */
    }
  }, []);

  const refreshCpuZ = useCallback(async () => {
    try {
      setCpuz(await api.getCpuZ());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshGpuZ = useCallback(async () => {
    try {
      setGpuz(await api.getGpuZ());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshAida64 = useCallback(async () => {
    try {
      setAida64(await api.getAida64());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshNetwork = useCallback(async () => {
    try {
      setNetwork(await api.getNetwork());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshAiRadar = useCallback(async () => {
    try {
      setAiRadar(await api.getAiRadar());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshRgb = useCallback(async () => {
    try {
      setRgb(await api.getRgbDevices());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshServices = useCallback(async () => {
    try {
      setServices(await api.getServices(serviceScope));
    } catch {
      /* ignore */
    }
  }, [serviceScope]);

  const refreshUsers = useCallback(async () => {
    try {
      setUsers(await api.getUsers());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshDiagnostics = useCallback(async () => {
    try {
      setDiagnostics(await api.getSystemDiagnostics());
    } catch {
      /* ignore */
    }
  }, []);

  const refreshTrayStatus = useCallback(async () => {
    try {
      setTrayStatus(await api.getTrayNiriStatus());
    } catch {
      /* ignore */
    }
  }, []);

  const runCheckUpdates = useCallback(
    async (notifyIfCurrent = false) => {
      setCheckingUpdate(true);
      try {
        const res = await api.checkForUpdates();
        setUpdateInfo(res);
        if (res.update_available) {
          pushToast({
            ok: true,
            message: `Nova versão v${res.latest_version} disponível no GitHub! Abra "Bandeja & Updates" para atualizar.`,
          });
        } else if (notifyIfCurrent) {
          pushToast({
            ok: !res.error,
            message:
              res.error ??
              `EasyTask já está atualizado (v${res.current_version}).`,
          });
        }
      } catch {
        /* ignore */
      } finally {
        setCheckingUpdate(false);
      }
    },
    [pushToast]
  );

  // Startup: listen to tray navigation events + check updates silently + load tray status
  useEffect(() => {
    refreshTrayStatus();
    runCheckUpdates(false);
    let unlisten: (() => void) | null = null;
    listen<string>("tray-navigate", (ev) => {
      const target = ev.payload;
      if (target === "aifixer") {
        setAiSubTab("fixer");
        setTab("ai");
      } else if (target) {
        setTab(target as NavTab);
      }
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {
        /* ignore outside tauri */
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, [refreshTrayStatus, runCheckUpdates]);

  // Configurable Heartbeat
  useEffect(() => {
    refreshPerformance();
    refreshProcesses();
    if (refreshMs === 0) return;
    const timer = setInterval(() => {
      refreshPerformance();
      if (tab === "processes") refreshProcesses();
      if (tab === "disks") refreshDisksDetail();
      if (tab === "network") refreshNetwork();
      if (tab === "cpuz") refreshCpuZ();
      if (tab === "gpuz") refreshGpuZ();
      if (tab === "aida64") refreshAida64();
    }, refreshMs);
    return () => clearInterval(timer);
  }, [
    tab,
    refreshMs,
    refreshPerformance,
    refreshProcesses,
    refreshDisksDetail,
    refreshNetwork,
    refreshCpuZ,
    refreshGpuZ,
    refreshAida64,
  ]);

  // On-demand tab load
  useEffect(() => {
    if (tab === "processes") refreshProcesses();
    else if (tab === "disks") refreshDisksDetail();
    else if (tab === "startup") refreshStartupAndScheduler();
    else if (tab === "cpuz") refreshCpuZ();
    else if (tab === "gpuz") refreshGpuZ();
    else if (tab === "aida64") refreshAida64();
    else if (tab === "network") refreshNetwork();
    else if (tab === "ai") {
      refreshAiRadar();
      refreshDiagnostics();
    }
    else if (tab === "rgb") refreshRgb();
    else if (tab === "services") refreshServices();
    else if (tab === "users") refreshUsers();
    else if (tab === "settings") refreshTrayStatus();
  }, [
    tab,
    refreshProcesses,
    refreshDisksDetail,
    refreshStartupAndScheduler,
    refreshCpuZ,
    refreshGpuZ,
    refreshAida64,
    refreshNetwork,
    refreshAiRadar,
    refreshRgb,
    refreshServices,
    refreshUsers,
    refreshDiagnostics,
    refreshTrayStatus,
  ]);

  useEffect(() => {
    if (tab === "services") refreshServices();
  }, [serviceScope, tab, refreshServices]);

  const handleQuickRun = async (e: React.FormEvent) => {
    e.preventDefault();
    const res = await api.launchApplication(
      quickCmd,
      quickDir.trim() ? quickDir : null,
      quickRoot
    );
    pushToast(res);
    if (res.ok) {
      setQuickCmd("");
      setRunModalOpen(false);
    }
  };

  const hungCount = perf?.hung_process_count ?? 0;
  const aiCount = perf?.ai_process_count ?? 0;

  return (
    <div className="app-shell">
      {/* Top Bar */}
      <header className="topbar">
        <div className="brand-area">
          <button
            className="btn btn-sm"
            style={{
              padding: "0 7px",
              border: "none",
              background: "transparent",
            }}
            onClick={() => {
              userToggledSidebarRef.current = true;
              setSidebarCollapsed((c) => !c);
            }}
            title="Recolher / Expandir Menu"
          >
            <Menu size={16} />
          </button>
          <div className="brand-logo">
            <Activity size={16} />
          </div>
          <div>
            <div className="brand-title">EasyTask</div>
            <div className="brand-sub">Hardware &amp; Task Suite</div>
          </div>
        </div>

        <div className="global-search">
          <Search size={14} />
          <input
            value={globalSearch}
            onChange={(e) => setGlobalSearch(e.target.value)}
            placeholder="Filtrar processos, aplicativos, serviços, portas ou conexões..."
          />
        </div>

        <div className="topbar-pills">
          <button
            className="btn btn-sm btn-primary"
            onClick={() => setRunModalOpen(true)}
            title="Executar novo aplicativo ou comando"
          >
            <Plus size={13} /> Nova Tarefa
          </button>

          <div
            className="theme-menu-wrap"
            onClick={(e) => e.stopPropagation()}
          >
            <button
              className="btn btn-sm"
              onClick={() => {
                setThemeMenuOpen((o) => !o);
                setRateMenuOpen(false);
              }}
              title="Alterar tema visual da aplicação"
            >
              {theme === "fluent-light" ? (
                <Sun size={13} color="#d97706" />
              ) : (
                <Moon size={13} color="var(--accent-win)" />
              )}
              <span>Tema</span>
              <ChevronDown size={11} />
            </button>
            {themeMenuOpen && (
              <div className="theme-popover">
                <div
                  style={{
                    fontSize: 10.5,
                    fontWeight: 700,
                    textTransform: "uppercase",
                    letterSpacing: "0.06em",
                    color: "var(--text-muted)",
                    padding: "4px 8px 6px",
                  }}
                >
                  Aparência do EasyTask
                </div>
                {THEMES.map((t) => (
                  <button
                    key={t.id}
                    className={`theme-option ${theme === t.id ? "active" : ""}`}
                    onClick={() => {
                      setTheme(t.id);
                      setThemeMenuOpen(false);
                    }}
                  >
                    <span>{t.label}</span>
                    <span className="theme-swatches">
                      {t.swatches.map((hex, i) => (
                        <span
                          key={i}
                          className="theme-swatch"
                          style={{ background: hex }}
                        />
                      ))}
                    </span>
                  </button>
                ))}
              </div>
            )}
          </div>

          <div
            className="theme-menu-wrap"
            onClick={(e) => e.stopPropagation()}
          >
            <button
              className="btn btn-sm mono"
              onClick={() => {
                setRateMenuOpen((o) => !o);
                setThemeMenuOpen(false);
              }}
              title="Velocidade de atualização da telemetria"
            >
              <Timer size={12} color="var(--text-secondary)" />
              <span>
                {REFRESH_OPTIONS.find((r) => r.ms === refreshMs)?.short ?? "1.5s"}
              </span>
              <ChevronDown size={11} />
            </button>
            {rateMenuOpen && (
              <div className="theme-popover" style={{ width: 185 }}>
                <div
                  style={{
                    fontSize: 10.5,
                    fontWeight: 700,
                    textTransform: "uppercase",
                    letterSpacing: "0.06em",
                    color: "var(--text-muted)",
                    padding: "4px 8px 6px",
                  }}
                >
                  Atualização
                </div>
                {REFRESH_OPTIONS.map((opt) => (
                  <button
                    key={opt.ms}
                    className={`theme-option ${
                      refreshMs === opt.ms ? "active" : ""
                    }`}
                    onClick={() => {
                      setRefreshMs(opt.ms);
                      setRateMenuOpen(false);
                    }}
                  >
                    <span>{opt.label}</span>
                  </button>
                ))}
              </div>
            )}
          </div>

          {updateInfo?.update_available && (
            <button
              className="status-pill update-ready"
              onClick={() => setTab("settings")}
              title={`Nova versão v${updateInfo.latest_version} disponível — clique para atualizar`}
            >
              <ArrowUpCircle size={12} />
              <span>v{updateInfo.latest_version}</span>
            </button>
          )}

          {hungCount > 0 && (
            <button
              className="status-pill hung-alert"
              onClick={() => setTab("processes")}
              title={`${hungCount} processo(s) travado(s) ou zumbi(s)`}
            >
              <AlertTriangle size={12} />
              <span>{hungCount}</span>
            </button>
          )}

          <button
            className={`status-pill ${aiCount > 0 ? "ai-active" : ""}`}
            onClick={() => {
              setAiSubTab("radar");
              setTab("ai");
            }}
            title="Clique para abrir a Central de Inteligência Artificial"
          >
            <span className="pulse-dot" />
            <Brain size={12} />
            <span>{aiCount > 0 ? `IA (${aiCount})` : "IA: 0"}</span>
          </button>
        </div>
      </header>

      {/* Main Workspace */}
      <div className="app-body">
        <aside className={`sidebar ${sidebarCollapsed ? "collapsed" : ""}`}>
          <div className="nav-section-label">Task Manager</div>
          <button
            className={`nav-item ${tab === "processes" ? "active" : ""}`}
            onClick={() => setTab("processes")}
            title="Processos"
          >
            <LayoutList size={16} />
            <span className="nav-label">Processos</span>
            {hungCount > 0 ? (
              <span className="nav-badge danger">{hungCount}</span>
            ) : (
              <span className="nav-badge">{perf?.process_count ?? 0}</span>
            )}
          </button>

          <button
            className={`nav-item ${tab === "performance" ? "active" : ""}`}
            onClick={() => setTab("performance")}
            title="Desempenho"
          >
            <Activity size={16} />
            <span className="nav-label">Desempenho</span>
            <span className="nav-badge">
              {perf ? `${Math.round(perf.cpu_total_percent)}%` : "—"}
            </span>
          </button>

          <button
            className={`nav-item ${tab === "disks" ? "active" : ""}`}
            onClick={() => setTab("disks")}
            title="Discos Separados (IOPS, Leitura/Escrita, Partições)"
          >
            <HardDrive size={16} />
            <span className="nav-label">Discos</span>
            <span className="nav-badge">{perf?.disks.length ?? 0}</span>
          </button>

          <button
            className={`nav-item ${tab === "startup" ? "active" : ""}`}
            onClick={() => setTab("startup")}
            title="Lançar Aplicativos, Inicialização & Agendamentos"
          >
            <Rocket size={16} />
            <span className="nav-label">Apps &amp; Agenda</span>
          </button>

          <button
            className={`nav-item ${tab === "network" ? "active" : ""}`}
            onClick={() => setTab("network")}
            title="Monitor de Rede"
          >
            <Network size={16} />
            <span className="nav-label">Rede Completa</span>
          </button>

          <button
            className={`nav-item ${tab === "services" ? "active" : ""}`}
            onClick={() => setTab("services")}
            title="Serviços systemd"
          >
            <Cog size={16} />
            <span className="nav-label">Serviços</span>
          </button>

          <button
            className={`nav-item ${tab === "users" ? "active" : ""}`}
            onClick={() => setTab("users")}
            title="Usuários & Sessões"
          >
            <Users size={16} />
            <span className="nav-label">Usuários</span>
          </button>

          <div className="nav-section-label">Hardware Suite</div>
          <button
            className={`nav-item ${tab === "cpuz" ? "active" : ""}`}
            onClick={() => setTab("cpuz")}
            title="CPU — Processador, Caches & Placa-Mãe"
          >
            <Cpu size={16} />
            <span className="nav-label">CPU</span>
          </button>

          <button
            className={`nav-item ${tab === "gpuz" ? "active" : ""}`}
            onClick={() => setTab("gpuz")}
            title="GPU — Placa de Vídeo & Monitores"
          >
            <Monitor size={16} />
            <span className="nav-label">GPU</span>
          </button>

          <button
            className={`nav-item ${tab === "aida64" ? "active" : ""}`}
            onClick={() => setTab("aida64")}
            title="Sensores, Benchmark & Estabilidade"
          >
            <Gauge size={16} />
            <span className="nav-label">Sensores</span>
          </button>

          <div className="nav-section-label">Inteligência &amp; RGB</div>
          <button
            className={`nav-item ai-tab ${tab === "ai" ? "active" : ""}`}
            onClick={() => setTab("ai")}
            title="Central de IA — Radar de IA & Corrigir Erros com IA (agy/claude/bash)"
          >
            <Brain
              size={16}
              color={
                aiCount > 0 ||
                appErrors.length > 0 ||
                (diagnostics?.issues.filter((i) => i.severity === "crit")
                  .length ?? 0) > 0
                  ? "#ff4d8d"
                  : undefined
              }
            />
            <span className="nav-label">Central de IA</span>
            {appErrors.length +
              (diagnostics?.issues.filter((i) => i.severity === "crit")
                .length ?? 0) >
            0 ? (
              <span className="nav-badge danger">
                {appErrors.length +
                  (diagnostics?.issues.filter((i) => i.severity === "crit")
                    .length ?? 0)}
              </span>
            ) : (
              aiCount > 0 && <span className="nav-badge ai">{aiCount}</span>
            )}
          </button>

          <button
            className={`nav-item ${tab === "rgb" ? "active" : ""}`}
            onClick={() => setTab("rgb")}
            title="Controle RGB"
          >
            <Palette size={16} />
            <span className="nav-label">Controle RGB</span>
          </button>

          <div className="nav-section-label">Aplicativo</div>
          <button
            className={`nav-item ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
            title="Ícone na barra de notificação, Niri e atualizações"
          >
            <Settings size={16} />
            <span className="nav-label">Bandeja &amp; Updates</span>
            {updateInfo?.update_available && (
              <span className="nav-badge ai">Novo</span>
            )}
          </button>
        </aside>

        <main className="main-content">
          {tab === "processes" && (
            <ProcessesView
              processes={processes}
              globalSearch={globalSearch}
              onRefresh={refreshProcesses}
              onToast={pushToast}
            />
          )}
          {tab === "performance" && (
            <PerformanceView
              perf={perf}
              history={history}
              onOpenDisksTab={() => setTab("disks")}
            />
          )}
          {tab === "disks" && (
            <DisksView
              snapshot={disksDetail}
              perDiskHistory={perDiskHistory}
              onRefresh={refreshDisksDetail}
              onToast={pushToast}
            />
          )}
          {tab === "startup" && (
            <StartupSchedulerView
              installedApps={installedApps}
              startupApps={startupApps}
              scheduler={scheduler}
              globalSearch={globalSearch}
              onRefresh={refreshStartupAndScheduler}
              onToast={pushToast}
            />
          )}
          {tab === "cpuz" && <CpuZView data={cpuz} onRefresh={refreshCpuZ} />}
          {tab === "gpuz" && <GpuZView gpus={gpuz} onRefresh={refreshGpuZ} />}
          {tab === "aida64" && (
            <Aida64View
              data={aida64}
              globalSearch={globalSearch}
              onRefresh={refreshAida64}
              onToast={pushToast}
            />
          )}
          {tab === "network" && (
            <NetworkView
              net={network}
              rxHistory={history.netRx}
              txHistory={history.netTx}
              globalSearch={globalSearch}
              onToast={pushToast}
            />
          )}
          {tab === "ai" && (
            <AiHubView
              subTab={aiSubTab}
              onSubTabChange={setAiSubTab}
              radar={aiRadar}
              diagnostics={diagnostics}
              appErrors={appErrors}
              initialDraft={aiDraft}
              onClearInitialDraft={() => setAiDraft(null)}
              onRefreshRadar={refreshAiRadar}
              onRefreshDiagnostics={refreshDiagnostics}
              onToast={pushToast}
            />
          )}
          {tab === "rgb" && (
            <RgbView
              rgb={rgb}
              cpuTemp={perf?.cpu_temp_c ?? null}
              onRefresh={refreshRgb}
              onToast={pushToast}
            />
          )}
          {tab === "services" && (
            <ServicesView
              services={services}
              scope={serviceScope}
              onScopeChange={setServiceScope}
              globalSearch={globalSearch}
              onRefresh={refreshServices}
              onToast={pushToast}
            />
          )}
          {tab === "users" && (
            <UsersView
              users={users}
              onRefresh={refreshUsers}
              onToast={pushToast}
            />
          )}
          {tab === "settings" && (
            <SettingsView
              updateInfo={updateInfo}
              checkingUpdate={checkingUpdate}
              trayStatus={trayStatus}
              onCheckUpdates={() => runCheckUpdates(true)}
              onRefreshTray={refreshTrayStatus}
              onToast={pushToast}
            />
          )}
        </main>
      </div>

      {/* Bottom Live Status Bar */}
      <footer className="statusbar">
        <div className="statusbar-group">
          <span className="statusbar-item">
            <span style={{ color: "#4cc2ff" }}>CPU:</span>
            {perf ? `${perf.cpu_total_percent.toFixed(1)}%` : "—"}
          </span>
          <span className="statusbar-item">
            <span style={{ color: "#b57bff" }}>RAM:</span>
            {perf
              ? `${formatBytes(perf.mem_used_bytes)} / ${formatBytes(
                  perf.mem_total_bytes
                )} (${perf.mem_percent.toFixed(0)}%)`
              : "—"}
          </span>
          <span className="statusbar-item">
            <span style={{ color: "#2dd4bf" }}>REDE:</span>
            {perf
              ? `↓${formatMbps(perf.net_rx_bytes_per_sec)} ↑${formatMbps(
                  perf.net_tx_bytes_per_sec
                )}`
              : "—"}
          </span>
          {perf?.cpu_temp_c != null && (
            <span className="statusbar-item">
              <span style={{ color: "#f59e0b" }}>TEMP:</span>
              {perf.cpu_temp_c.toFixed(1)}°C
            </span>
          )}
        </div>
        <div className="statusbar-group">
          <span className="statusbar-item">
            Processos: {perf?.process_count ?? "—"}
          </span>
          <span className="statusbar-item">
            Uptime: {perf ? formatUptime(perf.uptime_secs) : "—"}
          </span>
        </div>
      </footer>

      {/* Quick Run New Task Modal */}
      {runModalOpen && (
        <div
          className="modal-backdrop"
          onClick={() => setRunModalOpen(false)}
        >
          <form
            className="modal-box"
            style={{ width: "min(520px, 92vw)" }}
            onClick={(e) => e.stopPropagation()}
            onSubmit={handleQuickRun}
          >
            <div className="modal-header">
              <div style={{ fontWeight: 700, display: "flex", alignItems: "center", gap: 8 }}>
                <Rocket size={16} color="#4cc2ff" /> Executar Nova Tarefa
              </div>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => setRunModalOpen(false)}
              >
                <X size={13} />
              </button>
            </div>
            <div style={{ padding: 16, display: "flex", flexDirection: "column", gap: 12 }}>
              <div style={{ fontSize: 12.5, color: "var(--text-secondary)" }}>
                Digite o nome de um programa, script ou comando Linux e o EasyTask
                o abrirá imediatamente.
              </div>
              <input
                className="input mono"
                autoFocus
                value={quickCmd}
                onChange={(e) => setQuickCmd(e.target.value)}
                placeholder="Ex: firefox, code, konsole, nautilus, /caminho/script.sh"
                required
              />
              <input
                className="input mono"
                value={quickDir}
                onChange={(e) => setQuickDir(e.target.value)}
                placeholder="Diretório de trabalho (opcional)"
              />
              <label
                style={{
                  display: "inline-flex",
                  alignItems: "center",
                  gap: 6,
                  fontSize: 12.5,
                  color: "var(--text-secondary)",
                  cursor: "pointer",
                }}
              >
                <input
                  type="checkbox"
                  checked={quickRoot}
                  onChange={(e) => setQuickRoot(e.target.checked)}
                />
                <Shield size={13} color="#f59e0b" /> Criar esta tarefa com
                privilégios administrativos (pkexec)
              </label>
              <div className="btn-row" style={{ justifyContent: "flex-end", marginTop: 4 }}>
                <button
                  type="button"
                  className="btn"
                  onClick={() => {
                    setRunModalOpen(false);
                    setTab("startup");
                  }}
                >
                  Ver Todos Aplicativos &amp; Agenda
                </button>
                <button type="submit" className="btn btn-primary">
                  <Play size={13} /> Executar
                </button>
              </div>
            </div>
          </form>
        </div>
      )}

      {/* Toasts */}
      {toasts.length > 0 && (
        <div className="toast-stack">
          {toasts.map((t) => (
            <div key={t.id} className={`toast ${t.ok ? "ok" : "err"}`}>
              <span style={{ flex: 1 }}>{t.message}</span>
              {!t.ok && (
                <button
                  className="btn btn-sm btn-primary"
                  onClick={() => {
                    setAiDraft({
                      title: "Erro ao executar ação no EasyTask",
                      details: t.message,
                    });
                    setAiSubTab("fixer");
                    setTab("ai");
                  }}
                  title="Enviar este erro para o agy ou claude corrigir"
                >
                  <Wrench size={11} /> Corrigir com IA
                </button>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
