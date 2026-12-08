import React, { useState } from "react";
import { Cpu, Layers, RefreshCw } from "lucide-react";
import type { CpuZInfo } from "../types";
import { formatGhz } from "../utils/format";

interface Props {
  data: CpuZInfo | null;
  onRefresh: () => void;
}

export const CpuZView: React.FC<Props> = ({ data, onRefresh }) => {
  const [showAllFlags, setShowAllFlags] = useState(false);

  if (!data) {
    return (
      <div className="view-container">
        <div className="card">Lendo registradores e especificações CPU-Z...</div>
      </div>
    );
  }

  const avgClock = data.current_clocks_mhz.length
    ? Math.round(
        data.current_clocks_mhz.reduce((a, b) => a + b, 0) /
          data.current_clocks_mhz.length
      )
    : data.base_clock_mhz;

  const isAmd = data.vendor_id.toLowerCase().includes("amd");
  const isIntel = data.vendor_id.toLowerCase().includes("intel");
  const crestColor = isAmd ? "#ff5757" : isIntel ? "#4cc2ff" : "#b57bff";

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Cpu size={20} color={crestColor} /> CPU-Z — Especificações do
            Processador &amp; Placa-Mãe
          </div>
          <div className="view-subtitle">
            Leitura direta de /proc/cpuinfo, cpufreq, hierarquia de cache e SMBIOS/DMI
          </div>
        </div>
        <button className="btn" onClick={onRefresh}>
          <RefreshCw size={13} /> Atualizar Clocks
        </button>
      </div>

      <div className="view-scroll">
        {/* Hero CPU Banner */}
        <div
          className="card"
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 16,
            borderColor: `${crestColor}44`,
            background: `linear-gradient(120deg, ${crestColor}12, var(--bg-surface) 55%)`,
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 14 }}>
            <div
              style={{
                width: 58,
                height: 58,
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
              }}
            >
              <span>{isAmd ? "AMD" : isIntel ? "INTEL" : "CPU"}</span>
              <span style={{ fontSize: 10, opacity: 0.8 }}>
                {data.architecture}
              </span>
            </div>
            <div>
              <div style={{ fontSize: 17, fontWeight: 700 }}>{data.brand}</div>
              <div
                className="mono"
                style={{ fontSize: 12, color: "var(--text-secondary)" }}
              >
                {data.physical_cores} Núcleos Físicos / {data.logical_cores}{" "}
                Threads · Família {data.family} · Modelo {data.model} · Stepping{" "}
                {data.stepping} · Microcode {data.microcode}
              </div>
            </div>
          </div>
          <div style={{ textAlign: "right" }}>
            <div className="kpi-label">Clock Médio Atual</div>
            <div className="kpi-value" style={{ color: crestColor }}>
              {formatGhz(avgClock)}
            </div>
            <div className="kpi-sub mono">
              Min {data.min_clock_mhz} / Max {data.max_clock_mhz} MHz
            </div>
          </div>
        </div>

        {/* Processor + Mainboard */}
        <div className="grid-2">
          <div className="card">
            <div className="card-title">Processador (CPU)</div>
            <div className="spec-row">
              <span className="spec-key">Fabricante (Vendor ID)</span>
              <span className="spec-val">{data.vendor_id}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Arquitetura</span>
              <span className="spec-val">{data.architecture}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Virtualização</span>
              <span className="spec-val">{data.virtualization}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Clock Base / Turbo Max</span>
              <span className="spec-val">
                {data.base_clock_mhz} MHz / {data.max_clock_mhz} MHz
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Governor / Driver</span>
              <span className="spec-val">
                {data.governor} ({data.driver})
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Endereçamento</span>
              <span className="spec-val">{data.address_sizes}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">BogoMIPS</span>
              <span className="spec-val">{data.bogomips}</span>
            </div>
          </div>

          <div className="card">
            <div className="card-title">
              <span>Placa-Mãe, BIOS &amp; Memória (SMBIOS)</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Fabricante da Placa</span>
              <span className="spec-val">{data.board_vendor}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Modelo da Placa-Mãe</span>
              <span className="spec-val">{data.board_name}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Sistema / Produto</span>
              <span className="spec-val">
                {data.system_vendor} {data.system_product}
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Fabricante BIOS</span>
              <span className="spec-val">{data.bios_vendor}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Versão BIOS</span>
              <span className="spec-val">{data.bios_version}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Data BIOS</span>
              <span className="spec-val">{data.bios_date}</span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Memória Total Instalada</span>
              <span className="spec-val">{data.mem_total_gb} GB</span>
            </div>
          </div>
        </div>

        {/* Caches */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Layers size={14} /> Hierarquia de Cache
            </span>
          </div>
          <table className="tm-table">
            <thead>
              <tr>
                <th>Nível</th>
                <th>Tipo</th>
                <th className="num">Tamanho</th>
                <th className="num">Associatividade</th>
                <th className="num">Linha de Cache</th>
              </tr>
            </thead>
            <tbody>
              {data.caches.map((c, idx) => (
                <tr key={idx}>
                  <td style={{ fontWeight: 700, color: crestColor }}>{c.level}</td>
                  <td>{c.cache_type}</td>
                  <td className="num">{c.size}</td>
                  <td className="num">{c.ways}</td>
                  <td className="num">{c.line_size}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        {/* Live Clocks per Core */}
        <div className="card">
          <div className="card-title">
            Frequência em Tempo Real por Núcleo Lógico
          </div>
          <div className="core-grid">
            {data.current_clocks_mhz.map((mhz, idx) => {
              const pct =
                data.max_clock_mhz > 0
                  ? Math.min(100, (mhz / data.max_clock_mhz) * 100)
                  : 50;
              return (
                <div key={idx} className="core-card">
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      fontSize: 11.5,
                    }}
                  >
                    <span style={{ color: "var(--text-secondary)" }}>
                      CPU #{idx}
                    </span>
                    <span className="mono" style={{ color: crestColor }}>
                      {mhz} MHz
                    </span>
                  </div>
                  <div className="bar-track">
                    <div
                      className="bar-fill"
                      style={{ width: `${pct}%`, background: crestColor }}
                    />
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* Instruction Sets */}
        <div className="card">
          <div className="card-title">
            <span>Conjuntos de Instruções ({data.instruction_sets.length})</span>
            <button
              className="btn btn-sm"
              onClick={() => setShowAllFlags(!showAllFlags)}
            >
              {showAllFlags
                ? "Ocultar todas as flags"
                : `Ver todas (${data.all_flags.length} flags)`}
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
            <div
              className="mono"
              style={{
                marginTop: 10,
                padding: 10,
                borderRadius: 6,
                background: "#11151d",
                fontSize: 11,
                color: "var(--text-secondary)",
                lineHeight: 1.7,
              }}
            >
              {data.all_flags.join("  ")}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
