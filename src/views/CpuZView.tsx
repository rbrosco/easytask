import React, { useMemo, useState } from "react";
import {
  CircuitBoard,
  Cpu,
  Layers,
  MemoryStick,
  RefreshCw,
  ShieldCheck,
  Thermometer,
  Zap,
} from "lucide-react";
import type { CpuZInfo } from "../types";
import { formatGhz } from "../utils/format";

interface Props {
  data: CpuZInfo | null;
  onRefresh: () => void;
}

type CpuZTab = "cpu" | "caches" | "mainboard" | "memory" | "security";

export const CpuZView: React.FC<Props> = ({ data, onRefresh }) => {
  const [subTab, setSubTab] = useState<CpuZTab>("cpu");
  const [showAllFlags, setShowAllFlags] = useState(false);
  const [flagSearch, setFlagSearch] = useState("");

  const filteredFlags = useMemo(() => {
    if (!data) return [];
    const q = flagSearch.trim().toLowerCase();
    if (!q) return data.all_flags;
    return data.all_flags.filter((f) => f.toLowerCase().includes(q));
  }, [data, flagSearch]);

  if (!data) {
    return (
      <div className="view-container">
        <div className="card">Lendo registradores e especificações da CPU...</div>
      </div>
    );
  }

  const avgClock = data.current_clocks_mhz.length
    ? Math.round(
        data.current_clocks_mhz.reduce((a, b) => a + b, 0) /
          data.current_clocks_mhz.length
      )
    : data.base_clock_mhz;
  const maxLiveClock = data.current_clocks_mhz.length
    ? Math.max(...data.current_clocks_mhz)
    : avgClock;
  const minLiveClock = data.current_clocks_mhz.length
    ? Math.min(...data.current_clocks_mhz)
    : avgClock;

  const isAmd =
    data.vendor_id.toLowerCase().includes("amd") ||
    data.brand.toLowerCase().includes("amd");
  const isIntel =
    data.vendor_id.toLowerCase().includes("intel") ||
    data.brand.toLowerCase().includes("intel");
  const crestColor = isAmd ? "#ff5757" : isIntel ? "#4cc2ff" : "#b57bff";

  const memPct =
    data.mem_total_gb > 0
      ? Math.min(100, (data.mem_used_gb / data.mem_total_gb) * 100)
      : 0;
  const swapPct =
    data.mem_swap_total_gb > 0
      ? Math.min(100, (data.mem_swap_used_gb / data.mem_swap_total_gb) * 100)
      : 0;

  const vulnNotAffected = data.vulnerabilities.filter(
    (v) => v.status === "Not affected"
  ).length;
  const vulnMitigated = data.vulnerabilities.filter(
    (v) => v.status === "Mitigated"
  ).length;
  const vulnExposed = data.vulnerabilities.filter(
    (v) => v.status === "Vulnerable"
  ).length;

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Cpu size={20} color={crestColor} /> CPU — Processador, Caches,
            Placa-Mãe &amp; Memória
          </div>
          <div className="view-subtitle">
            Telemetria completa: registradores CPUID, cpufreq, hierarquia de
            cache, SMBIOS/DMI, RAM e mitigações de hardware
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Atualizar Clocks
        </button>
      </div>

      {/* Hero CPU Banner */}
      <div
        className="card"
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 16,
          flexWrap: "wrap",
          borderColor: `${crestColor}44`,
          background: `linear-gradient(120deg, ${crestColor}14, var(--bg-surface) 58%)`,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 14, minWidth: 0 }}>
          <div
            style={{
              width: 60,
              height: 60,
              borderRadius: 10,
              background: `${crestColor}1c`,
              border: `1px solid ${crestColor}55`,
              display: "flex",
              flexDirection: "column",
              alignItems: "center",
              justifyContent: "center",
              fontWeight: 800,
              color: crestColor,
              fontSize: 13,
              flexShrink: 0,
            }}
          >
            <span>{isAmd ? "AMD" : isIntel ? "INTEL" : "CPU"}</span>
            <span style={{ fontSize: 10, opacity: 0.85 }}>
              {data.architecture}
            </span>
          </div>
          <div style={{ minWidth: 0 }}>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                flexWrap: "wrap",
              }}
            >
              <span style={{ fontSize: 16.5, fontWeight: 700 }}>
                {data.brand}
              </span>
              <span className="badge badge-info">{data.codename_hint}</span>
            </div>
            <div
              className="mono"
              style={{ fontSize: 11.5, color: "var(--text-secondary)", marginTop: 2 }}
            >
              {data.physical_cores} Núcleos / {data.logical_cores} Threads (
              {data.sockets} Socket) · Família {data.family} · Modelo{" "}
              {data.model} · Stepping {data.stepping} · Microcode{" "}
              {data.microcode}
            </div>
          </div>
        </div>

        <div style={{ display: "flex", alignItems: "center", gap: 20 }}>
          {data.temperature_c != null && (
            <div style={{ textAlign: "right" }}>
              <div className="kpi-label">
                <Thermometer size={10} /> Temp. Pacote
              </div>
              <div
                className="kpi-value"
                style={{
                  color:
                    data.temperature_c >= 80
                      ? "#ff5757"
                      : data.temperature_c >= 65
                      ? "#f59e0b"
                      : "#3bd16f",
                }}
              >
                {data.temperature_c.toFixed(1)} °C
              </div>
              <div className="kpi-sub">Sensor térmico CPU</div>
            </div>
          )}
          <div style={{ textAlign: "right" }}>
            <div className="kpi-label">Clock Médio Atual</div>
            <div className="kpi-value" style={{ color: crestColor }}>
              {formatGhz(avgClock)}
            </div>
            <div className="kpi-sub mono">
              Atual {minLiveClock}–{maxLiveClock} · Limite {data.min_clock_mhz}–
              {data.max_clock_mhz} MHz
            </div>
          </div>
        </div>
      </div>

      {/* CPU-Z Classic Navigation Tabs */}
      <div className="chip-group">
        <button
          className={`chip ${subTab === "cpu" ? "active" : ""}`}
          onClick={() => setSubTab("cpu")}
        >
          <Cpu size={12} /> CPU &amp; Clocks
        </button>
        <button
          className={`chip ${subTab === "caches" ? "active" : ""}`}
          onClick={() => setSubTab("caches")}
        >
          <Layers size={12} /> Caches ({data.caches.length})
        </button>
        <button
          className={`chip ${subTab === "mainboard" ? "active" : ""}`}
          onClick={() => setSubTab("mainboard")}
        >
          <CircuitBoard size={12} /> Placa-Mãe &amp; BIOS
        </button>
        <button
          className={`chip ${subTab === "memory" ? "active" : ""}`}
          onClick={() => setSubTab("memory")}
        >
          <MemoryStick size={12} /> Memória ({data.mem_total_gb} GB)
        </button>
        <button
          className={`chip ${subTab === "security" ? "active" : ""}`}
          onClick={() => setSubTab("security")}
        >
          <ShieldCheck size={12} /> Mitigações ({data.vulnerabilities.length})
        </button>
      </div>

      <div className="view-scroll">
        {/* TAB 1: CPU & CLOCKS */}
        {subTab === "cpu" && (
          <>
            <div className="grid-2">
              <div className="card">
                <div className="card-title">Identificação &amp; Topologia</div>
                <div className="spec-row">
                  <span className="spec-key">Fabricante (Vendor ID)</span>
                  <span className="spec-val">{data.vendor_id}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Codinome / Geração</span>
                  <span className="spec-val">{data.codename_hint}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Arquitetura / Ordem de Bytes</span>
                  <span className="spec-val">
                    {data.architecture} ({data.byte_order})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Família / Modelo / Stepping</span>
                  <span className="spec-val">
                    {data.family} / {data.model} / {data.stepping}
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Revisão do Microcode</span>
                  <span className="spec-val">{data.microcode}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Núcleos / Threads / SMT</span>
                  <span className="spec-val">
                    {data.physical_cores}C / {data.logical_cores}T (
                    {data.threads_per_core}T por núcleo · SMT{" "}
                    {data.smt_active ? "Ativo" : "Inativo"})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Endereçamento (Físico / Virtual)</span>
                  <span className="spec-val">{data.address_sizes}</span>
                </div>
              </div>

              <div className="card">
                <div className="card-title">
                  <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                    <Zap size={13} color={crestColor} /> Clocks, Energia &amp;
                    Virtualização
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Clock Base / Turbo Máximo</span>
                  <span className="spec-val">
                    {data.base_clock_mhz} MHz / {data.max_clock_mhz} MHz
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Faixa Suportada (Min — Max)</span>
                  <span className="spec-val">
                    {data.min_clock_mhz} MHz — {data.max_clock_mhz} MHz
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Turbo Boost / Core Boost</span>
                  <span className="spec-val">
                    <span
                      className={`badge ${
                        data.turbo_boost_enabled === true
                          ? "badge-ok"
                          : data.turbo_boost_enabled === false
                          ? "badge-warn"
                          : "badge-muted"
                      }`}
                    >
                      {data.turbo_boost_enabled === true
                        ? "Habilitado"
                        : data.turbo_boost_enabled === false
                        ? "Desabilitado"
                        : "Gerenciado por Firmware"}
                    </span>
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Driver &amp; Governor Ativo</span>
                  <span className="spec-val">
                    {data.governor} ({data.driver})
                  </span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Perfil de Energia (EPP)</span>
                  <span className="spec-val">{data.energy_preference}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">Virtualização Hardware</span>
                  <span className="spec-val">{data.virtualization}</span>
                </div>
                <div className="spec-row">
                  <span className="spec-key">BogoMIPS</span>
                  <span className="spec-val">{data.bogomips}</span>
                </div>
                {data.available_governors.length > 0 && (
                  <div className="spec-row">
                    <span className="spec-key">Governors Disponíveis</span>
                    <span className="spec-val">
                      {data.available_governors.join(", ")}
                    </span>
                  </div>
                )}
              </div>
            </div>

            {/* Live Clocks + Usage per Core */}
            <div className="card">
              <div className="card-title">
                <span>
                  Frequência &amp; Carga em Tempo Real por Núcleo Lógico (
                  {data.current_clocks_mhz.length} threads)
                </span>
                <span className="mono" style={{ fontSize: 11, color: "var(--text-muted)" }}>
                  Média: {avgClock} MHz · Pico: {maxLiveClock} MHz
                </span>
              </div>
              <div className="core-grid">
                {data.current_clocks_mhz.map((mhz, idx) => {
                  const pct =
                    data.max_clock_mhz > 0
                      ? Math.min(100, (mhz / data.max_clock_mhz) * 100)
                      : 50;
                  const usage = data.per_core_usage[idx] ?? 0;
                  return (
                    <div key={idx} className="core-card">
                      <div
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          fontSize: 11.5,
                        }}
                      >
                        <span style={{ color: "var(--text-secondary)", fontWeight: 600 }}>
                          CPU #{idx}
                        </span>
                        <span className="mono" style={{ color: crestColor, fontWeight: 600 }}>
                          {mhz} MHz
                        </span>
                      </div>
                      <div className="bar-track">
                        <div
                          className="bar-fill"
                          style={{ width: `${pct}%`, background: crestColor }}
                        />
                      </div>
                      <div
                        className="mono"
                        style={{
                          display: "flex",
                          justifyContent: "space-between",
                          fontSize: 10.5,
                          color: "var(--text-muted)",
                        }}
                      >
                        <span>Carga</span>
                        <span
                          style={{
                            color:
                              usage >= 80
                                ? "#ff5757"
                                : usage >= 45
                                ? "#f59e0b"
                                : "var(--text-secondary)",
                          }}
                        >
                          {usage.toFixed(1)}%
                        </span>
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>

            {/* Instruction Sets */}
            <div className="card">
              <div className="card-title">
                <span>
                  Conjuntos de Instruções Suportados ({data.instruction_sets.length})
                </span>
                <button
                  className="btn btn-sm"
                  onClick={() => setShowAllFlags(!showAllFlags)}
                >
                  {showAllFlags
                    ? "Ocultar todas as flags"
                    : `Inspecionar todas (${data.all_flags.length} flags)`}
                </button>
              </div>
              <div style={{ display: "flex", flexWrap: "wrap", gap: 6 }}>
                {data.instruction_sets.map((s) => (
                  <span key={s} className="badge badge-info mono">
                    {s}
                  </span>
                ))}
              </div>
              {showAllFlags && (
                <div style={{ marginTop: 10 }}>
                  <input
                    className="input"
                    style={{ width: 260, marginBottom: 8, height: 26 }}
                    placeholder="Filtrar flags (ex: avx, sse, vmx, aes)..."
                    value={flagSearch}
                    onChange={(e) => setFlagSearch(e.target.value)}
                  />
                  <div
                    className="mono"
                    style={{
                      padding: 10,
                      borderRadius: 6,
                      background: "var(--bg-log)",
                      border: "1px solid var(--border)",
                      fontSize: 11,
                      color: "var(--text-secondary)",
                      lineHeight: 1.7,
                      maxHeight: 190,
                      overflowY: "auto",
                    }}
                  >
                    {filteredFlags.join("  ")}
                  </div>
                </div>
              )}
            </div>
          </>
        )}

        {/* TAB 2: CACHES */}
        {subTab === "caches" && (
          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Layers size={14} color={crestColor} /> Hierarquia Completa de
                Cache do Processador
              </span>
            </div>
            {data.caches.length === 0 ? (
              <div style={{ color: "var(--text-muted)" }}>
                Hierarquia de cache não exposta pelo sistema.
              </div>
            ) : (
              <div className="table-scroll">
                <table className="tm-table">
                  <thead>
                    <tr>
                      <th>Nível</th>
                      <th>Tipo</th>
                      <th className="num">Por Instância</th>
                      <th className="num">Instâncias</th>
                      <th className="num">Total na CPU</th>
                      <th className="num">Associatividade</th>
                      <th className="num">Linha de Cache</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.caches.map((c, idx) => (
                      <tr key={idx}>
                        <td style={{ fontWeight: 700, color: crestColor }}>
                          {c.level}
                        </td>
                        <td>{c.cache_type}</td>
                        <td className="num">{c.size}</td>
                        <td className="num">{c.instances}×</td>
                        <td className="num" style={{ fontWeight: 700 }}>
                          {c.total_size}
                        </td>
                        <td className="num">{c.ways}</td>
                        <td className="num">{c.line_size}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </div>
        )}

        {/* TAB 3: MAINBOARD & BIOS */}
        {subTab === "mainboard" && (
          <div className="grid-2">
            <div className="card">
              <div className="card-title">Placa-Mãe &amp; Chassi (SMBIOS)</div>
              <div className="spec-row">
                <span className="spec-key">Fabricante da Placa-Mãe</span>
                <span className="spec-val">{data.board_vendor}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Modelo da Placa-Mãe</span>
                <span className="spec-val">{data.board_name}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Revisão / Versão da Placa</span>
                <span className="spec-val">{data.board_version}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Fabricante do Sistema</span>
                <span className="spec-val">{data.system_vendor}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Modelo do Produto</span>
                <span className="spec-val">{data.system_product}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Família / SKU</span>
                <span className="spec-val">
                  {data.product_family} · {data.product_sku}
                </span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Tipo de Chassi / Gabinete</span>
                <span className="spec-val">
                  {data.chassis_type} ({data.chassis_vendor})
                </span>
              </div>
            </div>

            <div className="card">
              <div className="card-title">BIOS / Firmware UEFI</div>
              <div className="spec-row">
                <span className="spec-key">Modo de Inicialização</span>
                <span className="spec-val">
                  <span
                    className={`badge ${
                      data.uefi_boot ? "badge-ok" : "badge-warn"
                    }`}
                  >
                    {data.uefi_boot ? "UEFI Ativo" : "Legacy BIOS"}
                  </span>
                </span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Fabricante do Firmware</span>
                <span className="spec-val">{data.bios_vendor}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Versão BIOS / UEFI</span>
                <span className="spec-val">{data.bios_version}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Data da Compilação BIOS</span>
                <span className="spec-val">{data.bios_date}</span>
              </div>
              <div className="spec-row">
                <span className="spec-key">Revisão Firmware (Release)</span>
                <span className="spec-val">{data.bios_release}</span>
              </div>
            </div>
          </div>
        )}

        {/* TAB 4: MEMORY */}
        {subTab === "memory" && (
          <>
            <div className="grid-4">
              <div className="kpi-card">
                <div className="kpi-label">Memória Total</div>
                <div className="kpi-value" style={{ color: "#b57bff" }}>
                  {data.mem_total_gb} GB
                </div>
                <div className="kpi-sub">RAM física instalada</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Em Uso</div>
                <div className="kpi-value">{data.mem_used_gb} GB</div>
                <div className="kpi-sub">{memPct.toFixed(1)}% ocupada</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Disponível / Cache</div>
                <div className="kpi-value" style={{ color: "#3bd16f" }}>
                  {data.mem_available_gb} GB
                </div>
                <div className="kpi-sub">Cache: {data.mem_cached_gb} GB</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Swap / Paginação</div>
                <div className="kpi-value">
                  {data.mem_swap_used_gb} / {data.mem_swap_total_gb} GB
                </div>
                <div className="kpi-sub">{swapPct.toFixed(1)}% usada</div>
              </div>
            </div>

            <div className="card">
              <div className="card-title">
                <span>Ocupação de RAM Física</span>
                <span className="mono">
                  {data.mem_used_gb} GB / {data.mem_total_gb} GB (
                  {memPct.toFixed(1)}%)
                </span>
              </div>
              <div className="bar-track" style={{ height: 10 }}>
                <div
                  className="bar-fill"
                  style={{ width: `${memPct}%`, background: "#b57bff" }}
                />
              </div>
            </div>

            {data.mem_modules.length > 0 && (
              <div className="card">
                <div className="card-title">
                  Módulos Físicos Instalados (SPD / DIMM)
                </div>
                <div className="table-scroll">
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Slot</th>
                        <th>Tipo</th>
                        <th className="num">Capacidade</th>
                        <th className="num">Frequência</th>
                        <th>Fabricante</th>
                        <th>Part Number</th>
                      </tr>
                    </thead>
                    <tbody>
                      {data.mem_modules.map((m, i) => (
                        <tr key={i}>
                          <td className="mono" style={{ fontWeight: 600 }}>
                            {m.slot}
                          </td>
                          <td>
                            <span className="badge badge-info">{m.mem_type}</span>
                          </td>
                          <td className="num">{m.capacity_gb} GB</td>
                          <td className="num">{m.speed_mhz} MHz</td>
                          <td>{m.manufacturer}</td>
                          <td className="mono">{m.part_number}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            )}

            {data.mem_slots_info.length > 0 && (
              <div className="card">
                <div className="card-title">
                  Mapeamento de Páginas &amp; Kernel (/proc/meminfo)
                </div>
                <div className="spec-grid">
                  {data.mem_slots_info.map((line, i) => {
                    const [k, v] = line.split(":");
                    return (
                      <div key={i} className="spec-row">
                        <span className="spec-key">{k}</span>
                        <span className="spec-val">{v?.trim()}</span>
                      </div>
                    );
                  })}
                </div>
              </div>
            )}
          </>
        )}

        {/* TAB 5: SECURITY MITIGATIONS */}
        {subTab === "security" && (
          <>
            <div className="grid-3">
              <div className="kpi-card">
                <div className="kpi-label">Não Afetado (Seguro em HW)</div>
                <div className="kpi-value" style={{ color: "#3bd16f" }}>
                  {vulnNotAffected}
                </div>
                <div className="kpi-sub">Imune nesta microarquitetura</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Mitigado pelo Kernel/Microcode</div>
                <div className="kpi-value" style={{ color: "#4cc2ff" }}>
                  {vulnMitigated}
                </div>
                <div className="kpi-sub">Proteção ativa via software/BIOS</div>
              </div>
              <div className="kpi-card">
                <div className="kpi-label">Vulnerável / Atenção</div>
                <div
                  className="kpi-value"
                  style={{ color: vulnExposed > 0 ? "#ff5757" : "#3bd16f" }}
                >
                  {vulnExposed}
                </div>
                <div className="kpi-sub">
                  {vulnExposed > 0
                    ? "Verifique microcode/BIOS"
                    : "Nenhuma vulnerabilidade exposta"}
                </div>
              </div>
            </div>

            <div className="card">
              <div className="card-title">
                Mitigações de Vulnerabilidades de CPU (/sys/devices/system/cpu/vulnerabilities)
              </div>
              {data.vulnerabilities.length === 0 ? (
                <div style={{ color: "var(--text-muted)" }}>
                  Tabela de vulnerabilidades não disponível nesta plataforma.
                </div>
              ) : (
                <div className="table-scroll">
                  <table className="tm-table">
                    <thead>
                      <tr>
                        <th>Vulnerabilidade</th>
                        <th>Estado</th>
                        <th>Detalhes da Mitigação</th>
                      </tr>
                    </thead>
                    <tbody>
                      {data.vulnerabilities.map((v) => (
                        <tr key={v.name}>
                          <td style={{ fontWeight: 600 }}>{v.name}</td>
                          <td>
                            <span
                              className={`badge ${
                                v.status === "Not affected"
                                  ? "badge-ok"
                                  : v.status === "Mitigated"
                                  ? "badge-info"
                                  : "badge-danger"
                              }`}
                            >
                              {v.status === "Not affected"
                                ? "Não Afetado"
                                : v.status === "Mitigated"
                                ? "Mitigado"
                                : "Vulnerável"}
                            </span>
                          </td>
                          <td
                            className="mono"
                            style={{
                              color: "var(--text-secondary)",
                              fontSize: 11,
                              maxWidth: 480,
                            }}
                            title={v.details}
                          >
                            {v.details}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
};
