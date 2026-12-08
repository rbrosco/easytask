import React, { useState } from "react";
import {
  Palette,
  Power,
  RefreshCw,
  Server,
  Sparkles,
  Sun,
  Thermometer,
} from "lucide-react";
import type { ActionResult, RgbDevice, RgbSnapshot } from "../types";
import { api } from "../api";

interface Props {
  rgb: RgbSnapshot | null;
  cpuTemp: number | null;
  onRefresh: () => void;
  onToast: (res: ActionResult) => void;
}

const PRESETS = [
  { name: "Fluent Cyan", hex: "#4CC2FF" },
  { name: "ROG Red", hex: "#FF2A4B" },
  { name: "Neon Violet", hex: "#B57BFF" },
  { name: "Matrix Emerald", hex: "#22E568" },
  { name: "Sunset Amber", hex: "#FF8C1A" },
  { name: "AI Magenta", hex: "#FF4D8D" },
  { name: "Pure White", hex: "#F8FAFC" },
  { name: "Desligar", hex: "#000000" },
];

const MODES = [
  { id: "Static", label: "Estático" },
  { id: "Breathing", label: "Respiração" },
  { id: "Rainbow Wave", label: "Arco-Íris" },
  { id: "Direct", label: "Direto" },
  { id: "Thermal", label: "Térmico (CPU)" },
  { id: "Off", label: "Apagado" },
];

function thermalColor(tempC: number | null): string {
  const t = tempC ?? 45;
  if (t >= 78) return "#FF2424";
  if (t >= 62) return "#FF9900";
  if (t >= 48) return "#22E568";
  return "#4CC2FF";
}

export const RgbView: React.FC<Props> = ({
  rgb,
  cpuTemp,
  onRefresh,
  onToast,
}) => {
  const [color, setColor] = useState("#4CC2FF");
  const [mode, setMode] = useState("Static");
  const [brightness, setBrightness] = useState(100);
  const [busyId, setBusyId] = useState<string | null>(null);

  const effectiveColor =
    mode === "Thermal"
      ? thermalColor(cpuTemp)
      : mode === "Off"
      ? "#11161f"
      : color;

  const applyToDevice = async (dev: RgbDevice) => {
    setBusyId(dev.id);
    try {
      const targetMode = mode === "Thermal" ? "Static" : mode;
      const res = await api.applyRgb(
        dev.id,
        effectiveColor,
        targetMode,
        brightness
      );
      onToast(res);
      onRefresh();
    } finally {
      setBusyId(null);
    }
  };

  const applyToAll = async () => {
    if (!rgb || rgb.devices.length === 0) return;
    setBusyId("ALL");
    try {
      const targetMode = mode === "Thermal" ? "Static" : mode;
      const hasOpenRgb = rgb.devices.some((d) => d.backend === "openrgb");
      if (hasOpenRgb) {
        const res = await api.applyRgb(
          "openrgb:all",
          effectiveColor,
          targetMode,
          brightness
        );
        onToast(res);
      } else {
        for (const dev of rgb.devices) {
          const res = await api.applyRgb(
            dev.id,
            effectiveColor,
            targetMode,
            brightness
          );
          onToast(res);
        }
      }
      onRefresh();
    } finally {
      setBusyId(null);
    }
  };

  const startServer = async () => {
    const res = await api.startOpenRgbServer();
    onToast(res);
    setTimeout(onRefresh, 1800);
  };

  const stripAnimClass =
    mode === "Breathing"
      ? "rgb-anim-breathing"
      : mode === "Rainbow Wave"
      ? "rgb-anim-rainbow"
      : "";

  const rainbowColors = [
    "#ff2a5f",
    "#ff8c1a",
    "#facc15",
    "#3bd16f",
    "#2dd4bf",
    "#4cc2ff",
    "#6366f1",
    "#b57bff",
    "#ff4d8d",
    "#ff2a5f",
    "#ff8c1a",
    "#3bd16f",
  ];

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Palette size={20} color="#b57bff" /> Controle RGB &amp; Iluminação
            de Hardware
          </div>
          <div className="view-subtitle">
            Integração nativa com OpenRGB (placas-mãe, RAM, GPU, fans, teclados)
            e controladores LED sysfs do Kernel Linux
          </div>
        </div>
        <div className="btn-row">
          {rgb?.openrgb_installed && !rgb.openrgb_server_running && (
            <button className="btn btn-primary" onClick={startServer}>
              <Server size={13} /> Iniciar OpenRGB Server
            </button>
          )}
          <button className="btn" onClick={onRefresh}>
            <RefreshCw size={13} /> Redetectar RGB
          </button>
        </div>
      </div>

      <div className="view-scroll">
        {/* Live Virtual RGB Preview Strip */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <Sparkles size={14} color={effectiveColor} /> Prévia em Tempo Real
              — {mode === "Thermal" ? `Sincronizado à CPU (${cpuTemp ?? "—"}°C)` : mode}
            </span>
            <span className="mono" style={{ color: effectiveColor }}>
              {effectiveColor.toUpperCase()} · {brightness}%
            </span>
          </div>
          <div className={`rgb-preview-strip ${stripAnimClass}`}>
            {Array.from({ length: 12 }).map((_, idx) => {
              const nodeColor =
                mode === "Rainbow Wave"
                  ? rainbowColors[idx % rainbowColors.length]
                  : effectiveColor;
              const opacity =
                mode === "Off" ? 0.12 : Math.max(0.18, brightness / 100);
              return (
                <div
                  key={idx}
                  className="rgb-led-node"
                  style={{
                    background: nodeColor,
                    opacity,
                    boxShadow:
                      mode === "Off"
                        ? "none"
                        : `0 0 18px 4px ${nodeColor}aa`,
                  }}
                />
              );
            })}
          </div>
        </div>

        {/* Controls Panel */}
        <div className="grid-2">
          <div className="card">
            <div className="card-title">Cor &amp; Paleta Rápida</div>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 12,
                marginBottom: 12,
              }}
            >
              <input
                type="color"
                value={color}
                onChange={(e) => {
                  setColor(e.target.value.toUpperCase());
                  if (mode === "Off") setMode("Static");
                }}
                style={{
                  width: 52,
                  height: 36,
                  borderRadius: 6,
                  border: "1px solid var(--border-strong)",
                  background: "transparent",
                  cursor: "pointer",
                }}
              />
              <input
                className="input mono"
                value={color}
                onChange={(e) => setColor(e.target.value)}
                style={{ width: 110 }}
              />
              <button
                className="btn btn-primary"
                disabled={busyId !== null || !rgb?.devices.length}
                onClick={applyToAll}
              >
                <Power size={13} /> Aplicar em Todos ({rgb?.devices.length ?? 0})
              </button>
            </div>
            <div style={{ display: "flex", flexWrap: "wrap", gap: 7 }}>
              {PRESETS.map((p) => (
                <button
                  key={p.name}
                  className="btn btn-sm"
                  onClick={() => {
                    if (p.hex === "#000000") {
                      setMode("Off");
                    } else {
                      setColor(p.hex);
                      if (mode === "Off") setMode("Static");
                    }
                  }}
                >
                  <span
                    style={{
                      width: 10,
                      height: 10,
                      borderRadius: "50%",
                      background: p.hex,
                      border: "1px solid rgba(255,255,255,0.25)",
                    }}
                  />
                  {p.name}
                </button>
              ))}
            </div>
          </div>

          <div className="card">
            <div className="card-title">Efeito &amp; Brilho</div>
            <div
              className="chip-group"
              style={{ marginBottom: 14 }}
            >
              {MODES.map((m) => (
                <button
                  key={m.id}
                  className={`chip ${mode === m.id ? "active" : ""}`}
                  onClick={() => setMode(m.id)}
                >
                  {m.id === "Thermal" && <Thermometer size={12} />}
                  {m.label}
                </button>
              ))}
            </div>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 10,
              }}
            >
              <Sun size={15} color="#fbbf24" />
              <span style={{ fontSize: 12, color: "var(--text-secondary)" }}>
                Brilho
              </span>
              <input
                type="range"
                min={0}
                max={100}
                value={brightness}
                onChange={(e) => setBrightness(Number(e.target.value))}
                style={{ flex: 1, accentColor: effectiveColor }}
              />
              <span className="mono" style={{ width: 40, textAlign: "right" }}>
                {brightness}%
              </span>
            </div>
          </div>
        </div>

        {/* Status + Devices List */}
        <div className="card">
          <div className="card-title">
            <span>Controladores Detectados ({rgb?.devices.length ?? 0})</span>
            <span
              className={`badge ${
                rgb?.openrgb_server_running ? "badge-ok" : "badge-info"
              }`}
            >
              {rgb?.openrgb_server_running
                ? "OpenRGB SDK Online (:6742)"
                : rgb?.openrgb_installed
                ? "OpenRGB CLI + sysfs"
                : "Kernel sysfs LEDs"}
            </span>
          </div>
          {rgb && (
            <div
              style={{
                fontSize: 12,
                color: "var(--text-secondary)",
                marginBottom: 12,
              }}
            >
              {rgb.status_message}
            </div>
          )}

          {!rgb || rgb.devices.length === 0 ? (
            <div style={{ color: "var(--text-muted)" }}>
              Nenhum controlador RGB/LED encontrado.
            </div>
          ) : (
            <div className="grid-2">
              {rgb.devices.map((dev) => (
                <div key={dev.id} className="core-card" style={{ gap: 8 }}>
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                    }}
                  >
                    <div style={{ fontWeight: 700 }}>{dev.name}</div>
                    <span
                      className={`badge ${
                        dev.backend === "openrgb" ? "badge-ai" : "badge-info"
                      }`}
                    >
                      {dev.backend.toUpperCase()}
                    </span>
                  </div>
                  <div style={{ fontSize: 11.5, color: "var(--text-secondary)" }}>
                    {dev.device_type} · {dev.led_count} LED(s) · Brilho atual{" "}
                    {dev.brightness}%
                  </div>
                  <div className="btn-row">
                    <button
                      className="btn btn-sm btn-primary"
                      disabled={busyId === dev.id}
                      onClick={() => applyToDevice(dev)}
                    >
                      Aplicar Cor / Modo
                    </button>
                    <button
                      className="btn btn-sm"
                      disabled={busyId === dev.id}
                      onClick={async () => {
                        setBusyId(dev.id);
                        try {
                          const res = await api.applyRgb(
                            dev.id,
                            "#000000",
                            "Off",
                            0
                          );
                          onToast(res);
                          onRefresh();
                        } finally {
                          setBusyId(null);
                        }
                      }}
                    >
                      Desligar LED
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
