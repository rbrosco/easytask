import React, { useMemo, useState } from "react";
import {
  AlertTriangle,
  AppWindow,
  Brain,
  ChevronDown,
  ChevronRight,
  ChevronsDownUp,
  ChevronsUpDown,
  Cog,
  Cpu,
  Database,
  Eye,
  EyeOff,
  FileText,
  FolderTree,
  Gamepad2,
  List,
  Network,
  Play,
  RefreshCw,
  RotateCcw,
  Shield,
  Sliders,
  Square,
  Wrench,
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

type ViewMode = "category" | "flat";
type StatusFilter = "all" | "active" | "failed" | "inactive";

interface ServiceCategoryMeta {
  id: string;
  label: string;
  color: string;
  defaultOpen: boolean;
  icon: React.ReactNode;
}

const SERVICE_CATEGORIES: ServiceCategoryMeta[] = [
  {
    id: "ai",
    label: "Inteligência Artificial",
    color: "#ff4d8d",
    defaultOpen: true,
    icon: <Brain size={13} />,
  },
  {
    id: "containers",
    label: "Containers & Bancos",
    color: "#2dd4bf",
    defaultOpen: true,
    icon: <Database size={13} />,
  },
  {
    id: "network",
    label: "Rede & Remoto",
    color: "#38bdf8",
    defaultOpen: true,
    icon: <Network size={13} />,
  },
  {
    id: "audio_video",
    label: "Áudio, Vídeo & Jogos",
    color: "#f59e0b",
    defaultOpen: true,
    icon: <Gamepad2 size={13} />,
  },
  {
    id: "desktop",
    label: "Área de Trabalho & Apps",
    color: "#4cc2ff",
    defaultOpen: true,
    icon: <AppWindow size={13} />,
  },
  {
    id: "hardware",
    label: "Hardware, Energia & Impressão",
    color: "#3bd16f",
    defaultOpen: true,
    icon: <Sliders size={13} />,
  },
  {
    id: "security",
    label: "Segurança & Chaves",
    color: "#a78bfa",
    defaultOpen: true,
    icon: <Shield size={13} />,
  },
  {
    id: "system",
    label: "Sistema & Manutenção",
    color: "#94a3b8",
    defaultOpen: true,
    icon: <Wrench size={13} />,
  },
  {
    id: "boot",
    label: "Inicialização (Boot & Kernel)",
    color: "#64748b",
    defaultOpen: false,
    icon: <Cpu size={13} />,
  },
];

const CAT_MAP: Record<string, ServiceCategoryMeta> = Object.fromEntries(
  SERVICE_CATEGORIES.map((c) => [c.id, c])
);

const getCatMeta = (id: string): ServiceCategoryMeta =>
  CAT_MAP[id] ?? CAT_MAP.system;

const statusBadgeClass = (s: ServiceInfo): string => {
  if (!s.is_installed) return "badge-muted";
  if (s.active_state === "failed") return "badge-danger";
  if (s.active_state === "active" && s.sub_state === "running") return "badge-ok";
  if (s.active_state === "active") return "badge-info";
  if (s.active_state === "activating" || s.active_state === "reloading")
    return "badge-warn";
  return "badge-muted";
};

export const ServicesView: React.FC<Props> = ({
  services,
  scope,
  onScopeChange,
  globalSearch,
  onRefresh,
  onToast,
}) => {
  const [viewMode, setViewMode] = useState<ViewMode>("category");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [selectedCategory, setSelectedCategory] = useState<string | null>(null);
  const [showNotFound, setShowNotFound] = useState(false);
  const [selectedName, setSelectedName] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [expandedCats, setExpandedCats] = useState<Record<string, boolean>>(
    () =>
      Object.fromEntries(SERVICE_CATEGORIES.map((c) => [c.id, c.defaultOpen]))
  );
  const [logModal, setLogModal] = useState<{
    unit: string;
    title: string;
    content: string;
  } | null>(null);

  const visibleBase = useMemo(
    () => (showNotFound ? services : services.filter((s) => s.is_installed)),
    [services, showNotFound]
  );

  const notFoundCount = useMemo(
    () => services.filter((s) => !s.is_installed).length,
    [services]
  );

  const activeCount = useMemo(
    () => visibleBase.filter((s) => s.active_state === "active").length,
    [visibleBase]
  );
  const failedCount = useMemo(
    () => visibleBase.filter((s) => s.active_state === "failed").length,
    [visibleBase]
  );
  const inactiveCount = useMemo(
    () => visibleBase.filter((s) => s.active_state !== "active").length,
    [visibleBase]
  );

  const categoryStats = useMemo(() => {
    const map = new Map<
      string,
      { meta: ServiceCategoryMeta; total: number; active: number; failed: number }
    >();
    for (const m of SERVICE_CATEGORIES) {
      map.set(m.id, { meta: m, total: 0, active: 0, failed: 0 });
    }
    for (const s of visibleBase) {
      const id = CAT_MAP[s.category] ? s.category : "system";
      const e = map.get(id)!;
      e.total += 1;
      if (s.active_state === "active") e.active += 1;
      if (s.active_state === "failed") e.failed += 1;
    }
    return SERVICE_CATEGORIES.map((m) => map.get(m.id)!).filter(
      (x) => x.total > 0
    );
  }, [visibleBase]);

  const forceExpandAll =
    globalSearch.trim().length > 0 ||
    statusFilter !== "all" ||
    selectedCategory !== null;

  const filtered = useMemo(() => {
    const q = globalSearch.trim().toLowerCase();
    return visibleBase.filter((s) => {
      if (selectedCategory && s.category !== selectedCategory) return false;
      if (statusFilter === "active" && s.active_state !== "active") return false;
      if (statusFilter === "failed" && s.active_state !== "failed") return false;
      if (statusFilter === "inactive" && s.active_state === "active")
        return false;
      if (!q) return true;
      return (
        s.display_name.toLowerCase().includes(q) ||
        s.summary.toLowerCase().includes(q) ||
        s.category_label.toLowerCase().includes(q) ||
        s.status_label.toLowerCase().includes(q) ||
        s.boot_label.toLowerCase().includes(q) ||
        s.name.toLowerCase().includes(q) ||
        s.description.toLowerCase().includes(q)
      );
    });
  }, [visibleBase, selectedCategory, statusFilter, globalSearch]);

  const groupedByCategory = useMemo(() => {
    const map = new Map<string, ServiceInfo[]>();
    for (const s of filtered) {
      const id = CAT_MAP[s.category] ? s.category : "system";
      const arr = map.get(id);
      if (arr) arr.push(s);
      else map.set(id, [s]);
    }
    return SERVICE_CATEGORIES.map((meta) => {
      const items = map.get(meta.id) ?? [];
      return {
        meta,
        items,
        active: items.filter((i) => i.active_state === "active").length,
        failed: items.filter((i) => i.active_state === "failed").length,
      };
    }).filter((b) => b.items.length > 0);
  }, [filtered]);

  const selected = useMemo(
    () => services.find((s) => s.name === selectedName) ?? null,
    [services, selectedName]
  );

  const toggleCat = (id: string) =>
    setExpandedCats((prev) => ({ ...prev, [id]: !prev[id] }));

  const anyCatOpen = useMemo(
    () => groupedByCategory.some((b) => expandedCats[b.meta.id]),
    [groupedByCategory, expandedCats]
  );

  const handleToggleAll = () => {
    const next = !anyCatOpen;
    const state: Record<string, boolean> = {};
    for (const c of SERVICE_CATEGORIES) state[c.id] = next;
    setExpandedCats(state);
  };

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

  const openLogs = async (svc: ServiceInfo) => {
    setLogModal({
      unit: svc.name,
      title: svc.display_name,
      content: "Carregando logs do journalctl...",
    });
    const logs = await api.getServiceLogs(svc.name, scope);
    setLogModal({ unit: svc.name, title: svc.display_name, content: logs });
  };

  const renderServiceRow = (s: ServiceInfo, showCategoryBadge: boolean) => {
    const catMeta = getCatMeta(s.category);
    const isSel = selectedName === s.name;
    return (
      <tr
        key={s.name}
        className={`${isSel ? "selected" : ""} ${
          s.active_state === "failed" ? "hung-row" : ""
        }`}
        onClick={() => setSelectedName(s.name)}
        onDoubleClick={() => openLogs(s)}
      >
        <td
          className="proc-name-cell"
          style={{ maxWidth: 480 }}
          title={`${s.display_name}\n${s.summary}\nUnidade: ${s.name}\nDescrição original: ${s.description}`}
        >
          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 7,
              paddingLeft: viewMode === "category" ? 16 : 0,
            }}
          >
            <span
              className="cat-pill-dot"
              style={{
                background:
                  s.active_state === "failed"
                    ? "#ff5757"
                    : s.active_state === "active"
                    ? catMeta.color
                    : "var(--text-muted)",
                opacity: s.active_state === "active" ? 1 : 0.45,
              }}
            />
            <div style={{ minWidth: 0, flex: 1 }}>
              <div className="proc-main-line">
                <span className="proc-title">{s.display_name}</span>
                {showCategoryBadge && (
                  <span
                    className="badge badge-muted"
                    style={{
                      fontSize: 9.5,
                      color: catMeta.color,
                      borderColor: `${catMeta.color}44`,
                    }}
                  >
                    {catMeta.label}
                  </span>
                )}
              </div>
              <div className="proc-sub-line">
                <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                  {s.summary}
                </span>
              </div>
            </div>
          </div>
        </td>
        <td>
          <span className={`badge ${statusBadgeClass(s)}`}>
            {s.status_label}
          </span>
        </td>
        <td>
          <span
            className={`badge ${
              s.enabled_state === "enabled" ? "badge-info" : "badge-muted"
            }`}
          >
            {s.boot_label}
          </span>
        </td>
        <td
          className="mono"
          style={{
            color: "var(--text-muted)",
            fontSize: 11,
            maxWidth: 260,
          }}
          title={s.name}
        >
          {s.name}
        </td>
      </tr>
    );
  };

  return (
    <div className="view-container">
      {/* Header */}
      <div className="view-header">
        <div>
          <div className="view-title">
            <Cog size={20} color="#4cc2ff" /> Serviços por Categoria
          </div>
          <div className="view-subtitle">
            {activeCount} ativo(s) · {failedCount} com falha ·{" "}
            {visibleBase.length} serviço(s) ({scope === "system" ? "Sistema" : "Usuário"})
            {notFoundCount > 0 && !showNotFound
              ? ` · ${notFoundCount} não instalado(s) oculto(s)`
              : ""}
          </div>
        </div>
        <div className="btn-row">
          <button
            className="btn btn-success"
            disabled={!selected || !selected.is_installed || busy}
            onClick={() => selected && runSvcAction(selected.name, "start")}
          >
            <Play size={13} /> Iniciar
          </button>
          <button
            className="btn btn-danger"
            disabled={!selected || !selected.is_installed || busy}
            onClick={() => selected && runSvcAction(selected.name, "stop")}
          >
            <Square size={13} /> Parar
          </button>
          <button
            className="btn btn-warn"
            disabled={!selected || !selected.is_installed || busy}
            onClick={() => selected && runSvcAction(selected.name, "restart")}
          >
            <RotateCcw size={13} /> Reiniciar
          </button>
          <button
            className="btn"
            disabled={!selected}
            onClick={() => selected && openLogs(selected)}
          >
            <FileText size={13} /> Ver Logs
          </button>
          <button className="btn" onClick={onRefresh} title="Atualizar lista">
            <RefreshCw size={13} />
          </button>
        </div>
      </div>

      {/* Category Filter Strip */}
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
            Categorias de Serviços (ativos / total) — clique para filtrar
          </span>
          {selectedCategory && (
            <button
              className="btn btn-sm"
              onClick={() => setSelectedCategory(null)}
            >
              Limpar Categoria
            </button>
          )}
        </div>
        <div className="cat-pills-grid">
          <button
            className={`cat-pill ${selectedCategory === null ? "active" : ""}`}
            onClick={() => setSelectedCategory(null)}
          >
            <span>Todas</span>
            <span className="cat-pill-stat">
              {activeCount}/{visibleBase.length}
            </span>
          </button>
          {categoryStats.map((item) => {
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
              >
                <span
                  className="cat-pill-dot"
                  style={{ background: item.meta.color }}
                />
                <span>{item.meta.label}</span>
                <span className="cat-pill-stat">
                  {item.active}/{item.total}
                </span>
                {item.failed > 0 && (
                  <AlertTriangle size={11} color="#ff5757" />
                )}
              </button>
            );
          })}
        </div>
      </div>

      {/* Scope, View Mode & Status Filter Bar */}
      <div className="filter-bar">
        <div className="chip-group">
          <div className="segmented-control">
            <button
              className={`segmented-btn ${scope === "system" ? "active" : ""}`}
              onClick={() => {
                onScopeChange("system");
                setSelectedName(null);
              }}
            >
              Sistema
            </button>
            <button
              className={`segmented-btn ${scope === "user" ? "active" : ""}`}
              onClick={() => {
                onScopeChange("user");
                setSelectedName(null);
              }}
            >
              Usuário (--user)
            </button>
          </div>

          <div className="segmented-control">
            <button
              className={`segmented-btn ${
                viewMode === "category" ? "active" : ""
              }`}
              onClick={() => setViewMode("category")}
            >
              <FolderTree size={12} /> Por Categoria
            </button>
            <button
              className={`segmented-btn ${viewMode === "flat" ? "active" : ""}`}
              onClick={() => setViewMode("flat")}
            >
              <List size={12} /> Lista Plana
            </button>
          </div>

          <button
            className={`chip ${statusFilter === "all" ? "active" : ""}`}
            onClick={() => setStatusFilter("all")}
          >
            Todos ({visibleBase.length})
          </button>
          <button
            className={`chip ${statusFilter === "active" ? "active" : ""}`}
            onClick={() => setStatusFilter("active")}
          >
            Ativos ({activeCount})
          </button>
          <button
            className={`chip danger ${
              statusFilter === "failed" ? "active" : ""
            }`}
            onClick={() => setStatusFilter("failed")}
          >
            Com Falha ({failedCount})
          </button>
          <button
            className={`chip ${statusFilter === "inactive" ? "active" : ""}`}
            onClick={() => setStatusFilter("inactive")}
          >
            Parados ({inactiveCount})
          </button>

          {notFoundCount > 0 && (
            <button
              className={`chip ${showNotFound ? "active" : ""}`}
              onClick={() => setShowNotFound((v) => !v)}
              title="Exibir ou ocultar unidades referenciadas pelo sistema que não estão instaladas"
            >
              {showNotFound ? <Eye size={12} /> : <EyeOff size={12} />}
              Não instalados ({notFoundCount})
            </button>
          )}
        </div>

        <div className="btn-row">
          {viewMode === "category" && (
            <button className="btn btn-sm" onClick={handleToggleAll}>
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

          {selected && selected.is_installed && (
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
          )}
        </div>
      </div>

      {/* Main Services Table */}
      <div className="table-wrap">
        <table className="tm-table">
          <thead>
            <tr>
              <th>Serviço / O que faz</th>
              <th>Status</th>
              <th>Inicialização</th>
              <th>Unidade Técnica</th>
            </tr>
          </thead>
          <tbody>
            {viewMode === "category" &&
              groupedByCategory.map((bucket) => {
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
                            justifyContent: "space-between",
                            gap: 10,
                          }}
                        >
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
                            <span className="badge badge-ok mono">
                              {bucket.active} ativo(s)
                            </span>
                            <span className="badge badge-muted mono">
                              {bucket.items.length} total
                            </span>
                            {bucket.failed > 0 && (
                              <span className="badge badge-danger">
                                {bucket.failed} com falha
                              </span>
                            )}
                          </div>
                        </div>
                      </td>
                    </tr>
                    {isOpen &&
                      bucket.items.map((s) => renderServiceRow(s, false))}
                  </React.Fragment>
                );
              })}

            {viewMode === "flat" &&
              filtered.map((s) => renderServiceRow(s, true))}

            {filtered.length === 0 && (
              <tr>
                <td
                  colSpan={4}
                  style={{
                    textAlign: "center",
                    padding: "24px 12px",
                    color: "var(--text-muted)",
                  }}
                >
                  Nenhum serviço encontrado com os filtros atuais.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>

      {/* Selected Service Detail Strip */}
      {selected && (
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
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 7,
                flexWrap: "wrap",
              }}
            >
              <span style={{ fontWeight: 700, fontSize: 13 }}>
                {selected.display_name}
              </span>
              <span
                className="badge badge-muted"
                style={{
                  color: getCatMeta(selected.category).color,
                  borderColor: `${getCatMeta(selected.category).color}55`,
                }}
              >
                {selected.category_label}
              </span>
              <span className={`badge ${statusBadgeClass(selected)}`}>
                {selected.status_label}
              </span>
              <span className="badge badge-muted">{selected.boot_label}</span>
            </div>
            <span
              className="mono"
              style={{ fontSize: 11, color: "var(--text-muted)" }}
            >
              Unidade: {selected.name} ({selected.active_state}/
              {selected.sub_state})
            </span>
          </div>
          <div style={{ fontSize: 12, color: "var(--text-primary)" }}>
            {selected.summary}
          </div>
          {selected.description &&
            selected.description !== selected.summary &&
            selected.description !== selected.name && (
              <div
                style={{ fontSize: 11, color: "var(--text-muted)" }}
                className="mono"
              >
                Descrição do sistema: {selected.description}
              </div>
            )}
        </div>
      )}

      {/* Logs Modal */}
      {logModal && (
        <div className="modal-backdrop" onClick={() => setLogModal(null)}>
          <div className="modal-box" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <div>
                <div style={{ fontWeight: 700 }}>{logModal.title}</div>
                <div
                  className="mono"
                  style={{ fontSize: 11, color: "var(--text-muted)" }}
                >
                  journalctl -u {logModal.unit}
                </div>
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
