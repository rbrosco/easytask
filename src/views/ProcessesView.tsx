import React, { useMemo, useState } from "react";
import {
  AlertTriangle,
  AppWindow,
  Brain,
  ChevronDown,
  ChevronRight,
  ChevronsDownUp,
  ChevronsUpDown,
  Code2,
  Cpu,
  Database,
  FolderTree,
  Gamepad2,
  Globe,
  Layers,
  List,
  Pause,
  Play,
  Skull,
  Sliders,
  Trash2,
  XOctagon,
} from "lucide-react";
import type { ActionResult, ProcessInfo } from "../types";
import { api } from "../api";
import { formatBytes, formatUptime, heatCellClass } from "../utils/format";

interface Props {
  processes: ProcessInfo[];
  globalSearch: string;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

type ViewMode = "category" | "app" | "flat";
type StatusFilter = "all" | "hung" | "ai" | "heavy";
type BarMetric = "memory" | "cpu";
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

interface CategoryMeta {
  id: string;
  label: string;
  color: string;
  defaultOpen: boolean;
  icon: React.ReactNode;
}

const CATEGORY_ORDER: CategoryMeta[] = [
  {
    id: "apps",
    label: "Aplicativos",
    color: "#4cc2ff",
    defaultOpen: true,
    icon: <AppWindow size={13} />,
  },
  {
    id: "browsers",
    label: "Navegadores",
    color: "#38bdf8",
    defaultOpen: true,
    icon: <Globe size={13} />,
  },
  {
    id: "ai",
    label: "Inteligência Artificial",
    color: "#ff4d8d",
    defaultOpen: true,
    icon: <Brain size={13} />,
  },
  {
    id: "dev",
    label: "Desenvolvimento",
    color: "#a78bfa",
    defaultOpen: true,
    icon: <Code2 size={13} />,
  },
  {
    id: "media",
    label: "Áudio, Vídeo & Jogos",
    color: "#f59e0b",
    defaultOpen: true,
    icon: <Gamepad2 size={13} />,
  },
  {
    id: "infra",
    label: "Containers, Bancos & Rede",
    color: "#2dd4bf",
    defaultOpen: true,
    icon: <Database size={13} />,
  },
  {
    id: "background",
    label: "Segundo Plano & Serviços",
    color: "#94a3b8",
    defaultOpen: false,
    icon: <Layers size={13} />,
  },
  {
    id: "system",
    label: "Sistema & Kernel",
    color: "#64748b",
    defaultOpen: false,
    icon: <Cpu size={13} />,
  },
];

const CATEGORY_MAP: Record<string, CategoryMeta> = Object.fromEntries(
  CATEGORY_ORDER.map((c) => [c.id, c])
);

const getCatMeta = (catId: string): CategoryMeta =>
  CATEGORY_MAP[catId] ?? CATEGORY_MAP.background;

interface AppGroupBucket {
  key: string;
  appGroup: string;
  category: string;
  categoryLabel: string;
  description: string;
  primaryRawName: string;
  processes: ProcessInfo[];
  totalCpu: number;
  totalMem: number;
  totalMemPct: number;
  totalDisk: number;
  totalThreads: number;
  hasHung: boolean;
  hasAi: boolean;
  aiEngine: string | null;
  users: string[];
}

interface CategoryBucket {
  meta: CategoryMeta;
  apps: AppGroupBucket[];
  processCount: number;
  totalCpu: number;
  totalMem: number;
  totalMemPct: number;
  totalDisk: number;
  totalThreads: number;
  hungCount: number;
  aiCount: number;
}

const compareProcs = (
  a: ProcessInfo,
  b: ProcessInfo,
  sortKey: SortKey,
  sortDesc: boolean
): number => {
  let cmp = 0;
  switch (sortKey) {
    case "name":
      cmp = a.display_name.localeCompare(b.display_name);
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
  if (cmp === 0) {
    cmp = a.memory_bytes - b.memory_bytes;
  }
  return sortDesc ? -cmp : cmp;
};

const compareGroups = (
  a: AppGroupBucket,
  b: AppGroupBucket,
  sortKey: SortKey,
  sortDesc: boolean
): number => {
  let cmp = 0;
  switch (sortKey) {
    case "name":
      cmp = a.appGroup.localeCompare(b.appGroup);
      break;
    case "pid":
      cmp = (a.processes[0]?.pid ?? 0) - (b.processes[0]?.pid ?? 0);
      break;
    case "user":
      cmp = (a.users[0] ?? "").localeCompare(b.users[0] ?? "");
      break;
    case "status":
      cmp = Number(a.hasHung) - Number(b.hasHung);
      break;
    case "cpu_percent":
      cmp = a.totalCpu - b.totalCpu;
      break;
    case "memory_bytes":
      cmp = a.totalMem - b.totalMem;
      break;
    case "disk":
      cmp = a.totalDisk - b.totalDisk;
      break;
    case "threads":
      cmp = a.totalThreads - b.totalThreads;
      break;
    case "nice":
      cmp = (a.processes[0]?.nice ?? 0) - (b.processes[0]?.nice ?? 0);
      break;
  }
  if (cmp === 0) {
    cmp = a.totalMem - b.totalMem;
  }
  return sortDesc ? -cmp : cmp;
};

const buildAppGroups = (
  list: ProcessInfo[],
  sortKey: SortKey,
  sortDesc: boolean,
  groupByCategory: boolean
): AppGroupBucket[] => {
  const map = new Map<string, ProcessInfo[]>();
  for (const p of list) {
    const k = groupByCategory ? `${p.category}::${p.app_group}` : p.app_group;
    const arr = map.get(k);
    if (arr) arr.push(p);
    else map.set(k, [p]);
  }

  const groups: AppGroupBucket[] = [];
  for (const [key, procs] of map.entries()) {
    const sorted = [...procs].sort((a, b) =>
      compareProcs(a, b, sortKey, sortDesc)
    );
    const primary = sorted[0];
    let totalCpu = 0;
    let totalMem = 0;
    let totalMemPct = 0;
    let totalDisk = 0;
    let totalThreads = 0;
    let hasHung = false;
    let hasAi = false;
    let aiEngine: string | null = null;
    const userSet = new Set<string>();

    for (const p of sorted) {
      totalCpu += p.cpu_percent;
      totalMem += p.memory_bytes;
      totalMemPct += p.memory_percent;
      totalDisk += p.disk_read_bytes + p.disk_write_bytes;
      totalThreads += p.threads;
      if (p.is_hung) hasHung = true;
      if (p.is_ai) {
        hasAi = true;
        if (!aiEngine && p.ai_engine) aiEngine = p.ai_engine;
      }
      userSet.add(p.user);
    }

    groups.push({
      key,
      appGroup: primary.app_group,
      category: primary.category,
      categoryLabel: primary.category_label,
      description: primary.description,
      primaryRawName: primary.name,
      processes: sorted,
      totalCpu,
      totalMem,
      totalMemPct,
      totalDisk,
      totalThreads,
      hasHung,
      hasAi,
      aiEngine,
      users: Array.from(userSet),
    });
  }

  groups.sort((a, b) => compareGroups(a, b, sortKey, sortDesc));
  return groups;
};

export const ProcessesView: React.FC<Props> = ({
  processes,
  globalSearch,
  onRefresh,
  onToast,
}) => {
  const [viewMode, setViewMode] = useState<ViewMode>("category");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [selectedCategory, setSelectedCategory] = useState<string | null>(null);
  const [barMetric, setBarMetric] = useState<BarMetric>("memory");
  const [sortKey, setSortKey] = useState<SortKey>("memory_bytes");
  const [sortDesc, setSortDesc] = useState(true);

  const [selectedPid, setSelectedPid] = useState<number | null>(null);
  const [selectedGroupKey, setSelectedGroupKey] = useState<string | null>(null);
  const [niceValue, setNiceValue] = useState<number>(0);

  // Expanded state for categories & multi-process app groups
  const [expandedCats, setExpandedCats] = useState<Record<string, boolean>>(
    () =>
      Object.fromEntries(CATEGORY_ORDER.map((c) => [c.id, c.defaultOpen]))
  );
  const [expandedApps, setExpandedApps] = useState<Record<string, boolean>>({});

  const hungCount = useMemo(
    () => processes.filter((p) => p.is_hung).length,
    [processes]
  );
  const aiCount = useMemo(
    () => processes.filter((p) => p.is_ai).length,
    [processes]
  );

  // Category stats computed on ALL processes for the overview strip
  const categoryStats = useMemo(() => {
    const map = new Map<
      string,
      {
        meta: CategoryMeta;
        procs: number;
        apps: Set<string>;
        mem: number;
        cpu: number;
      }
    >();
    for (const meta of CATEGORY_ORDER) {
      map.set(meta.id, {
        meta,
        procs: 0,
        apps: new Set(),
        mem: 0,
        cpu: 0,
      });
    }
    let grandMem = 0;
    let grandCpu = 0;
    for (const p of processes) {
      const id = CATEGORY_MAP[p.category] ? p.category : "background";
      const entry = map.get(id)!;
      entry.procs += 1;
      entry.apps.add(p.app_group);
      entry.mem += p.memory_bytes;
      entry.cpu += p.cpu_percent;
      grandMem += p.memory_bytes;
      grandCpu += p.cpu_percent;
    }
    return {
      items: CATEGORY_ORDER.map((c) => map.get(c.id)!).filter(
        (s) => s.procs > 0
      ),
      grandMem: Math.max(grandMem, 1),
      grandCpu: Math.max(grandCpu, 0.1),
    };
  }, [processes]);

  const forceExpandAll =
    globalSearch.trim().length > 0 ||
    statusFilter !== "all" ||
    selectedCategory !== null;

  const filtered = useMemo(() => {
    const q = globalSearch.trim().toLowerCase();
    return processes.filter((p) => {
      if (selectedCategory && p.category !== selectedCategory) return false;
      if (statusFilter === "hung" && !p.is_hung) return false;
      if (statusFilter === "ai" && !p.is_ai) return false;
      if (statusFilter === "heavy" && p.cpu_percent < 5 && p.memory_percent < 3)
        return false;
      if (!q) return true;
      return (
        p.display_name.toLowerCase().includes(q) ||
        p.app_group.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q) ||
        p.category_label.toLowerCase().includes(q) ||
        (p.process_role?.toLowerCase().includes(q) ?? false) ||
        p.name.toLowerCase().includes(q) ||
        p.cmd.toLowerCase().includes(q) ||
        p.user.toLowerCase().includes(q) ||
        String(p.pid).includes(q) ||
        (p.ai_engine?.toLowerCase().includes(q) ?? false)
      );
    });
  }, [processes, selectedCategory, statusFilter, globalSearch]);

  const flatSorted = useMemo(
    () =>
      [...filtered].sort((a, b) => compareProcs(a, b, sortKey, sortDesc)),
    [filtered, sortKey, sortDesc]
  );

  const appGroupsGlobal = useMemo(
    () => buildAppGroups(filtered, sortKey, sortDesc, false),
    [filtered, sortKey, sortDesc]
  );

  const categoryBuckets = useMemo<CategoryBucket[]>(() => {
    const byCat = new Map<string, ProcessInfo[]>();
    for (const p of filtered) {
      const catId = CATEGORY_MAP[p.category] ? p.category : "background";
      const arr = byCat.get(catId);
      if (arr) arr.push(p);
      else byCat.set(catId, [p]);
    }

    const buckets: CategoryBucket[] = [];
    for (const meta of CATEGORY_ORDER) {
      const list = byCat.get(meta.id);
      if (!list || list.length === 0) continue;
      const apps = buildAppGroups(list, sortKey, sortDesc, true);
      let totalCpu = 0;
      let totalMem = 0;
      let totalMemPct = 0;
      let totalDisk = 0;
      let totalThreads = 0;
      let hung = 0;
      let ai = 0;
      for (const p of list) {
        totalCpu += p.cpu_percent;
        totalMem += p.memory_bytes;
        totalMemPct += p.memory_percent;
        totalDisk += p.disk_read_bytes + p.disk_write_bytes;
        totalThreads += p.threads;
        if (p.is_hung) hung += 1;
        if (p.is_ai) ai += 1;
      }
      buckets.push({
        meta,
        apps,
        processCount: list.length,
        totalCpu,
        totalMem,
        totalMemPct,
        totalDisk,
        totalThreads,
        hungCount: hung,
        aiCount: ai,
      });
    }
    return buckets;
  }, [filtered, sortKey, sortDesc]);

  const selectedProc = useMemo(
    () => processes.find((p) => p.pid === selectedPid) ?? null,
    [processes, selectedPid]
  );

  const selectedGroup = useMemo(() => {
    if (!selectedGroupKey) return null;
    if (viewMode === "category") {
      for (const b of categoryBuckets) {
        const found = b.apps.find((g) => g.key === selectedGroupKey);
        if (found) return found;
      }
    } else if (viewMode === "app") {
      return appGroupsGlobal.find((g) => g.key === selectedGroupKey) ?? null;
    }
    return null;
  }, [selectedGroupKey, viewMode, categoryBuckets, appGroupsGlobal]);

  const toggleSort = (key: SortKey) => {
    if (sortKey === key) setSortDesc(!sortDesc);
    else {
      setSortKey(key);
      setSortDesc(key !== "name" && key !== "user");
    }
  };

  const toggleCat = (catId: string) =>
    setExpandedCats((prev) => ({ ...prev, [catId]: !prev[catId] }));

  const toggleApp = (groupKey: string) =>
    setExpandedApps((prev) => ({ ...prev, [groupKey]: !prev[groupKey] }));

  const anyCatOpen = useMemo(
    () => categoryBuckets.some((b) => expandedCats[b.meta.id]),
    [categoryBuckets, expandedCats]
  );

  const handleToggleAll = () => {
    if (viewMode === "category") {
      const next = !anyCatOpen;
      const catState: Record<string, boolean> = {};
      for (const c of CATEGORY_ORDER) catState[c.id] = next;
      setExpandedCats(catState);
      if (!next) setExpandedApps({});
    } else if (viewMode === "app") {
      const anyAppOpen = appGroupsGlobal.some(
        (g) => g.processes.length > 1 && expandedApps[g.key]
      );
      const nextState: Record<string, boolean> = {};
      if (!anyAppOpen) {
        for (const g of appGroupsGlobal) {
          if (g.processes.length > 1) nextState[g.key] = true;
        }
      }
      setExpandedApps(nextState);
    }
  };

  const runAction = async (fn: () => Promise<ActionResult>) => {
    const res = await fn();
    onToast(res);
    onRefresh();
  };

  const selectSingleProcess = (p: ProcessInfo) => {
    setSelectedPid(p.pid);
    setSelectedGroupKey(null);
    setNiceValue(p.nice);
  };

  const selectAppGroup = (g: AppGroupBucket) => {
    setSelectedGroupKey(g.key);
    setSelectedPid(null);
  };

  const renderSingleProcessRow = (
    p: ProcessInfo,
    options: { indented?: boolean; showCategoryBadge?: boolean } = {}
  ) => {
    const isSel = p.pid === selectedPid;
    const catMeta = getCatMeta(p.category);
    const { indented = false, showCategoryBadge = false } = options;

    const mainTitle = indented
      ? p.process_role ?? p.display_name
      : p.display_name;

    const showRawDiff =
      p.name.toLowerCase() !== mainTitle.toLowerCase() &&
      p.name.toLowerCase() !== p.app_group.toLowerCase();

    return (
      <tr
        key={p.pid}
        className={`${indented ? "child-proc-row" : ""} ${
          isSel ? "selected" : ""
        } ${p.is_hung ? "hung-row" : ""}`}
        onClick={() => selectSingleProcess(p)}
      >
        <td className="proc-name-cell" title={`${p.display_name}\n${p.description}\n${p.cmd}`}>
          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 6,
              paddingLeft: indented ? 28 : viewMode === "category" ? 18 : 0,
            }}
          >
            {indented ? (
              <span className="tree-branch">└</span>
            ) : (
              <span
                className="cat-pill-dot"
                style={{ background: catMeta.color, opacity: 0.85 }}
                title={catMeta.label}
              />
            )}
            <div style={{ minWidth: 0, flex: 1 }}>
              <div className="proc-main-line">
                <span className="proc-title" style={indented ? { fontWeight: 500 } : undefined}>
                  {mainTitle}
                </span>
                {!indented && p.process_role && (
                  <span className="proc-role-badge">{p.process_role}</span>
                )}
                {showCategoryBadge && (
                  <span
                    className="badge badge-muted"
                    style={{
                      fontSize: 9.5,
                      borderColor: `${catMeta.color}44`,
                      color: catMeta.color,
                    }}
                  >
                    {catMeta.label}
                  </span>
                )}
                {p.is_ai && (
                  <span className="badge badge-ai">IA: {p.ai_engine}</span>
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
              <div className="proc-sub-line">
                {indented ? (
                  <>
                    <span className="proc-raw-tag">{p.name}</span>
                    <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                      {p.display_name !== mainTitle
                        ? `${p.display_name} · ${p.description}`
                        : p.description}
                    </span>
                  </>
                ) : (
                  <>
                    <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                      {p.description}
                    </span>
                    {showRawDiff && <span className="proc-raw-tag">{p.name}</span>}
                  </>
                )}
              </div>
            </div>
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
  };

  const renderAppGroupRows = (
    g: AppGroupBucket,
    options: { insideCategory?: boolean } = {}
  ) => {
    const { insideCategory = false } = options;
    if (g.processes.length === 1) {
      return renderSingleProcessRow(g.processes[0], {
        indented: false,
        showCategoryBadge: !insideCategory,
      });
    }

    const isOpen = !!expandedApps[g.key] || globalSearch.trim().length > 0;
    const isSel = selectedGroupKey === g.key;
    const catMeta = getCatMeta(g.category);

    return (
      <React.Fragment key={g.key}>
        <tr
          className={`app-group-row ${isSel ? "selected" : ""} ${
            g.hasHung ? "hung-row" : ""
          }`}
          onClick={() => selectAppGroup(g)}
          onDoubleClick={() => toggleApp(g.key)}
        >
          <td
            className="proc-name-cell"
            title={`${g.appGroup} (${g.processes.length} processos)\n${g.description}\nClique duplo para expandir`}
          >
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 6,
                paddingLeft: insideCategory ? 12 : 0,
              }}
            >
              <button
                className="expand-btn"
                onClick={(e) => {
                  e.stopPropagation();
                  toggleApp(g.key);
                }}
                title={isOpen ? "Recolher subprocessos" : "Expandir subprocessos"}
              >
                {isOpen ? (
                  <ChevronDown size={14} />
                ) : (
                  <ChevronRight size={14} />
                )}
              </button>
              <span
                className="cat-pill-dot"
                style={{ background: catMeta.color }}
                title={catMeta.label}
              />
              <div style={{ minWidth: 0, flex: 1 }}>
                <div className="proc-main-line">
                  <span className="proc-title">{g.appGroup}</span>
                  <span className="badge badge-info" style={{ fontSize: 10 }}>
                    {g.processes.length} proc.
                  </span>
                  {!insideCategory && (
                    <span
                      className="badge badge-muted"
                      style={{
                        fontSize: 9.5,
                        borderColor: `${catMeta.color}44`,
                        color: catMeta.color,
                      }}
                    >
                      {catMeta.label}
                    </span>
                  )}
                  {g.hasAi && (
                    <span className="badge badge-ai">
                      IA{g.aiEngine ? `: ${g.aiEngine}` : ""}
                    </span>
                  )}
                  {g.hasHung && (
                    <span className="badge badge-danger">Travado</span>
                  )}
                </div>
                <div className="proc-sub-line">
                  <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                    {g.description}
                  </span>
                  <span className="proc-raw-tag">{g.primaryRawName}</span>
                </div>
              </div>
            </div>
          </td>
          <td className="num" style={{ color: "var(--text-muted)" }}>
            —
          </td>
          <td style={{ color: "var(--text-secondary)" }}>
            {g.users.length === 1 ? g.users[0] : `${g.users.length} usuários`}
          </td>
          <td>
            <span className="badge badge-muted">Grupo</span>
          </td>
          <td className={`num ${heatCellClass(g.totalCpu)}`}>
            {g.totalCpu.toFixed(1)}%
          </td>
          <td className={`num ${heatCellClass(g.totalMemPct * 2)}`}>
            {formatBytes(g.totalMem)}
          </td>
          <td className="num" style={{ color: "var(--text-secondary)" }}>
            {formatBytes(g.totalDisk)}
          </td>
          <td className="num">{g.totalThreads}</td>
          <td className="num" style={{ color: "var(--text-muted)" }}>
            —
          </td>
        </tr>
        {isOpen &&
          g.processes.map((child) =>
            renderSingleProcessRow(child, { indented: true })
          )}
      </React.Fragment>
    );
  };

  return (
    <div className="view-container">
      {/* Header & Contextual Actions */}
      <div className="view-header">
        <div>
          <div className="view-title">Processos por Categoria</div>
          <div className="view-subtitle">
            {filtered.length} processos em {appGroupsGlobal.length} aplicativo(s)
            {" · "}
            {categoryBuckets.length} categoria(s) ativa(s)
            {selectedCategory
              ? ` · Filtro: ${getCatMeta(selectedCategory).label}`
              : ""}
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

          {selectedGroup ? (
            <>
              <button
                className="btn btn-warn"
                onClick={() =>
                  runAction(() =>
                    api.killProcessesBatch(
                      selectedGroup.processes.map((p) => p.pid),
                      false
                    )
                  )
                }
                title={`Envia SIGTERM para todos os ${selectedGroup.processes.length} processos de ${selectedGroup.appGroup}`}
              >
                <XOctagon size={14} />
                Encerrar {selectedGroup.appGroup} ({selectedGroup.processes.length})
              </button>
              <button
                className="btn btn-danger"
                onClick={() =>
                  runAction(() =>
                    api.killProcessesBatch(
                      selectedGroup.processes.map((p) => p.pid),
                      true
                    )
                  )
                }
                title="Força o encerramento (SIGKILL -9) de todos os processos deste aplicativo"
              >
                <Skull size={14} />
                Forçar Grupo (-9)
              </button>
            </>
          ) : (
            <>
              <button
                className="btn btn-warn"
                disabled={!selectedProc}
                onClick={() =>
                  selectedProc &&
                  runAction(() => api.killProcess(selectedProc.pid, false))
                }
              >
                <XOctagon size={14} />
                Finalizar tarefa
              </button>
              <button
                className="btn btn-danger"
                disabled={!selectedProc}
                onClick={() =>
                  selectedProc &&
                  runAction(() => api.killProcess(selectedProc.pid, true))
                }
              >
                <Skull size={14} />
                Forçar Kill (-9)
              </button>
              <button
                className="btn"
                disabled={!selectedProc}
                onClick={() =>
                  selectedProc &&
                  runAction(() => api.killProcessTree(selectedProc.pid, true))
                }
              >
                Matar Árvore
              </button>
            </>
          )}
        </div>
      </div>

      {/* Category Distribution Bar & Quick Category Filter Pills */}
      <div className="cat-overview">
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 8,
            flexWrap: "wrap",
          }}
        >
          <span
            style={{
              fontSize: 11,
              fontWeight: 700,
              textTransform: "uppercase",
              letterSpacing: "0.06em",
              color: "var(--text-secondary)",
            }}
          >
            Consumo por Categoria ({barMetric === "memory" ? "RAM" : "CPU"}) —
            clique para filtrar
          </span>
          <div style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
            {selectedCategory && (
              <button
                className="btn btn-sm"
                onClick={() => setSelectedCategory(null)}
              >
                Limpar Categoria
              </button>
            )}
            <div className="segmented-control">
              <button
                className={`segmented-btn ${
                  barMetric === "memory" ? "active" : ""
                }`}
                onClick={() => setBarMetric("memory")}
              >
                RAM
              </button>
              <button
                className={`segmented-btn ${
                  barMetric === "cpu" ? "active" : ""
                }`}
                onClick={() => setBarMetric("cpu")}
              >
                CPU
              </button>
            </div>
          </div>
        </div>

        <div className="cat-bar-track">
          {categoryStats.items.map((item) => {
            const pct =
              barMetric === "memory"
                ? (item.mem / categoryStats.grandMem) * 100
                : (item.cpu / categoryStats.grandCpu) * 100;
            if (pct < 0.3) return null;
            const dimmed =
              selectedCategory !== null && selectedCategory !== item.meta.id;
            return (
              <div
                key={item.meta.id}
                className="cat-bar-segment"
                style={{
                  width: `${pct}%`,
                  background: item.meta.color,
                  opacity: dimmed ? 0.25 : 1,
                }}
                title={`${item.meta.label}: ${formatBytes(item.mem)} RAM · ${item.cpu.toFixed(
                  1
                )}% CPU (${item.procs} processos)`}
                onClick={() =>
                  setSelectedCategory((prev) =>
                    prev === item.meta.id ? null : item.meta.id
                  )
                }
              />
            );
          })}
        </div>

        <div className="cat-pills-grid">
          <button
            className={`cat-pill ${selectedCategory === null ? "active" : ""}`}
            onClick={() => setSelectedCategory(null)}
          >
            <span>Todas</span>
            <span className="cat-pill-stat">{processes.length}</span>
          </button>
          {categoryStats.items.map((item) => {
            const active = selectedCategory === item.meta.id;
            return (
              <button
                key={item.meta.id}
                className={`cat-pill ${active ? "active" : ""}`}
                style={
                  active
                    ? {
                        borderColor: item.meta.color,
                        boxShadow: `inset 0 0 0 1px ${item.meta.color}55`,
                      }
                    : undefined
                }
                onClick={() =>
                  setSelectedCategory((prev) =>
                    prev === item.meta.id ? null : item.meta.id
                  )
                }
                title={`${item.meta.label}: ${item.apps.size} app(s), ${item.procs} processo(s), ${formatBytes(
                  item.mem
                )} RAM, ${item.cpu.toFixed(1)}% CPU`}
              >
                <span
                  className="cat-pill-dot"
                  style={{ background: item.meta.color }}
                />
                <span>{item.meta.label}</span>
                <span className="cat-pill-stat">
                  {item.apps.size} ·{" "}
                  {barMetric === "memory"
                    ? formatBytes(item.mem, 0)
                    : `${item.cpu.toFixed(1)}%`}
                </span>
              </button>
            );
          })}
        </div>
      </div>

      {/* View Mode + Quick Status Filters + Single-Process Controls */}
      <div className="filter-bar">
        <div className="chip-group">
          <div className="segmented-control">
            <button
              className={`segmented-btn ${
                viewMode === "category" ? "active" : ""
              }`}
              onClick={() => setViewMode("category")}
              title="Agrupa processos por categoria e por aplicativo"
            >
              <FolderTree size={12} /> Por Categoria
            </button>
            <button
              className={`segmented-btn ${viewMode === "app" ? "active" : ""}`}
              onClick={() => setViewMode("app")}
              title="Agrupa subprocessos pelo nome do aplicativo"
            >
              <Layers size={12} /> Por Aplicativo
            </button>
            <button
              className={`segmented-btn ${viewMode === "flat" ? "active" : ""}`}
              onClick={() => setViewMode("flat")}
              title="Lista completa sem agrupamento"
            >
              <List size={12} /> Lista Plana
            </button>
          </div>

          <button
            className={`chip ${statusFilter === "all" ? "active" : ""}`}
            onClick={() => setStatusFilter("all")}
          >
            Todos ({processes.length})
          </button>
          <button
            className={`chip danger ${statusFilter === "hung" ? "active" : ""}`}
            onClick={() => setStatusFilter("hung")}
          >
            <AlertTriangle size={12} />
            Travados ({hungCount})
          </button>
          <button
            className={`chip ai ${statusFilter === "ai" ? "active" : ""}`}
            onClick={() => setStatusFilter("ai")}
          >
            <Brain size={12} />
            IA ({aiCount})
          </button>
          <button
            className={`chip ${statusFilter === "heavy" ? "active" : ""}`}
            onClick={() => setStatusFilter("heavy")}
          >
            Alto Consumo
          </button>
        </div>

        <div className="btn-row">
          {viewMode !== "flat" && (
            <button
              className="btn btn-sm"
              onClick={handleToggleAll}
              title="Expandir ou recolher grupos"
            >
              {anyCatOpen ? (
                <>
                  <ChevronsDownUp size={12} /> Recolher
                </>
              ) : (
                <>
                  <ChevronsUpDown size={12} /> Expandir Tudo
                </>
              )}
            </button>
          )}

          {selectedProc && (
            <>
              <button
                className="btn btn-sm"
                onClick={() =>
                  runAction(() =>
                    api.suspendResumeProcess(
                      selectedProc.pid,
                      selectedProc.state_code !== "T"
                    )
                  )
                }
              >
                {selectedProc.state_code === "T" ? (
                  <>
                    <Play size={12} /> Retomar
                  </>
                ) : (
                  <>
                    <Pause size={12} /> Congelar
                  </>
                )}
              </button>
              <div
                style={{ display: "inline-flex", alignItems: "center", gap: 4 }}
              >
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
                      api.setProcessPriority(selectedProc.pid, niceValue)
                    )
                  }
                >
                  Aplicar Nice
                </button>
              </div>
            </>
          )}
        </div>
      </div>

      {/* Main Process Table */}
      <div className="table-wrap">
        <table className="tm-table">
          <thead>
            <tr>
              <th onClick={() => toggleSort("name")}>
                Aplicativo / Processo{" "}
                {sortKey === "name" ? (sortDesc ? "▼" : "▲") : ""}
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
            {viewMode === "category" &&
              categoryBuckets.map((bucket) => {
                const isOpen = forceExpandAll || !!expandedCats[bucket.meta.id];
                return (
                  <React.Fragment key={bucket.meta.id}>
                    <tr
                      className="cat-header-row"
                      style={{
                        boxShadow: `inset 3px 0 0 ${bucket.meta.color}`,
                      }}
                      onClick={() => toggleCat(bucket.meta.id)}
                    >
                      <td colSpan={4}>
                        <div
                          style={{
                            display: "flex",
                            alignItems: "center",
                            gap: 8,
                          }}
                        >
                          {isOpen ? (
                            <ChevronDown
                              size={15}
                              color="var(--text-secondary)"
                            />
                          ) : (
                            <ChevronRight
                              size={15}
                              color="var(--text-secondary)"
                            />
                          )}
                          <span
                            className="cat-icon-box"
                            style={{
                              background: `${bucket.meta.color}22`,
                              color: bucket.meta.color,
                              border: `1px solid ${bucket.meta.color}44`,
                            }}
                          >
                            {bucket.meta.icon}
                          </span>
                          <span style={{ fontSize: 13 }}>
                            {bucket.meta.label}
                          </span>
                          <span className="badge badge-muted mono">
                            {bucket.apps.length} app(s) · {bucket.processCount}{" "}
                            proc.
                          </span>
                          {bucket.aiCount > 0 && (
                            <span className="badge badge-ai">
                              {bucket.aiCount} IA
                            </span>
                          )}
                          {bucket.hungCount > 0 && (
                            <span className="badge badge-danger">
                              {bucket.hungCount} travado(s)
                            </span>
                          )}
                        </div>
                      </td>
                      <td className={`num ${heatCellClass(bucket.totalCpu)}`}>
                        {bucket.totalCpu.toFixed(1)}%
                      </td>
                      <td
                        className={`num ${heatCellClass(
                          bucket.totalMemPct * 1.5
                        )}`}
                      >
                        {formatBytes(bucket.totalMem)}
                      </td>
                      <td
                        className="num"
                        style={{ color: "var(--text-secondary)" }}
                      >
                        {formatBytes(bucket.totalDisk)}
                      </td>
                      <td className="num">{bucket.totalThreads}</td>
                      <td
                        className="num"
                        style={{ color: "var(--text-muted)" }}
                      >
                        —
                      </td>
                    </tr>
                    {isOpen &&
                      bucket.apps.map((g) =>
                        renderAppGroupRows(g, { insideCategory: true })
                      )}
                  </React.Fragment>
                );
              })}

            {viewMode === "app" &&
              appGroupsGlobal.map((g) =>
                renderAppGroupRows(g, { insideCategory: false })
              )}

            {viewMode === "flat" &&
              flatSorted.map((p) =>
                renderSingleProcessRow(p, {
                  indented: false,
                  showCategoryBadge: true,
                })
              )}

            {filtered.length === 0 && (
              <tr>
                <td
                  colSpan={9}
                  style={{
                    textAlign: "center",
                    padding: "24px 12px",
                    color: "var(--text-muted)",
                  }}
                >
                  Nenhum processo encontrado com os filtros atuais.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>

      {/* Bottom Selected Details Panel */}
      {selectedProc && (
        <div
          className="card"
          style={{
            padding: "9px 13px",
            display: "flex",
            flexDirection: "column",
            gap: 4,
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
            <div style={{ display: "flex", alignItems: "center", gap: 7, flexWrap: "wrap" }}>
              <span style={{ fontWeight: 700, fontSize: 13 }}>
                {selectedProc.display_name}
              </span>
              {selectedProc.process_role && (
                <span className="proc-role-badge">
                  {selectedProc.process_role}
                </span>
              )}
              <span
                className="badge badge-muted"
                style={{
                  color: getCatMeta(selectedProc.category).color,
                  borderColor: `${getCatMeta(selectedProc.category).color}55`,
                }}
              >
                {selectedProc.category_label}
              </span>
              <span style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                — {selectedProc.description}
              </span>
            </div>
            <div
              className="mono"
              style={{ fontSize: 11, color: "var(--text-muted)" }}
            >
              Binário: {selectedProc.name} · PID {selectedProc.pid} · PPID{" "}
              {selectedProc.ppid} · Ativo há{" "}
              {formatUptime(selectedProc.run_time_secs)}
            </div>
          </div>
          <div
            className="mono"
            style={{
              fontSize: 11,
              color: "var(--text-secondary)",
              overflow: "hidden",
              textOverflow: "ellipsis",
              whiteSpace: "nowrap",
            }}
            title={selectedProc.cmd}
          >
            CMD: {selectedProc.cmd}
          </div>
          {selectedProc.hang_reason && (
            <div style={{ color: "#ff9494", fontSize: 11.5 }}>
              Alerta: {selectedProc.hang_reason}
            </div>
          )}
        </div>
      )}

      {selectedGroup && (
        <div
          className="card"
          style={{
            padding: "9px 13px",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
            flexWrap: "wrap",
          }}
        >
          <div style={{ minWidth: 0, flex: 1 }}>
            <div style={{ display: "flex", alignItems: "center", gap: 7, flexWrap: "wrap" }}>
              <span style={{ fontWeight: 700, fontSize: 13 }}>
                {selectedGroup.appGroup}
              </span>
              <span className="badge badge-info">
                {selectedGroup.processes.length} processos agrupados
              </span>
              <span
                className="badge badge-muted"
                style={{
                  color: getCatMeta(selectedGroup.category).color,
                  borderColor: `${getCatMeta(selectedGroup.category).color}55`,
                }}
              >
                {selectedGroup.categoryLabel}
              </span>
              <span style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                — {selectedGroup.description}
              </span>
            </div>
            <div
              className="mono"
              style={{
                fontSize: 11,
                color: "var(--text-muted)",
                marginTop: 2,
              }}
            >
              Total do Aplicativo: CPU {selectedGroup.totalCpu.toFixed(1)}% ·
              RAM {formatBytes(selectedGroup.totalMem)} · Disco{" "}
              {formatBytes(selectedGroup.totalDisk)} ·{" "}
              {selectedGroup.totalThreads} threads · Clique duplo na linha para
              inspecionar subprocessos
            </div>
          </div>
          <button
            className="btn btn-sm"
            onClick={() => toggleApp(selectedGroup.key)}
          >
            {expandedApps[selectedGroup.key]
              ? "Recolher Subprocessos"
              : "Ver Subprocessos"}
          </button>
        </div>
      )}
    </div>
  );
};
