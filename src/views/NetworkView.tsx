import React, { useMemo, useState } from "react";
import {
  Activity,
  Globe,
  Network,
  Radio,
  Router,
  Search,
  ShieldAlert,
  Wifi,
  XOctagon,
} from "lucide-react";
import type {
  ActionResult,
  NetworkSnapshot,
  PingResult,
  PortCheckResult,
} from "../types";
import { api } from "../api";
import { LiveChart } from "../components/LiveChart";
import { formatBytes, formatMbps, formatRate } from "../utils/format";

interface Props {
  net: NetworkSnapshot | null;
  rxHistory: number[];
  txHistory: number[];
  globalSearch: string;
  onToast: (res: ActionResult) => void;
}

export const NetworkView: React.FC<Props> = ({
  net,
  rxHistory,
  txHistory,
  globalSearch,
  onToast,
}) => {
  const [connFilter, setConnFilter] = useState<"ALL" | "ESTAB" | "LISTEN" | "UDP">("ALL");
  const [pingHostInput, setPingHostInput] = useState("1.1.1.1");
  const [pingLoading, setPingLoading] = useState(false);
  const [pingResult, setPingResult] = useState<PingResult | null>(null);

  const [portHost, setPortHost] = useState("github.com");
  const [portNum, setPortNum] = useState(443);
  const [portLoading, setPortLoading] = useState(false);
  const [portResult, setPortResult] = useState<PortCheckResult | null>(null);

  const filteredConns = useMemo(() => {
    if (!net) return [];
    const q = globalSearch.trim().toLowerCase();
    return net.connections.filter((c) => {
      if (connFilter === "ESTAB" && c.state !== "ESTAB") return false;
      if (connFilter === "LISTEN" && c.state !== "LISTEN") return false;
      if (connFilter === "UDP" && !c.protocol.includes("UDP")) return false;
      if (!q) return true;
      return (
        c.process_name.toLowerCase().includes(q) ||
        c.local_addr.toLowerCase().includes(q) ||
        c.local_port.includes(q) ||
        c.remote_addr.toLowerCase().includes(q) ||
        c.remote_port.includes(q) ||
        String(c.pid ?? "").includes(q)
      );
    });
  }, [net, connFilter, globalSearch]);

  const handlePing = async (target?: string) => {
    const h = target ?? pingHostInput;
    if (target) setPingHostInput(target);
    setPingLoading(true);
    try {
      const res = await api.pingHost(h);
      setPingResult(res);
    } finally {
      setPingLoading(false);
    }
  };

  const handlePortCheck = async () => {
    setPortLoading(true);
    try {
      const res = await api.checkPort(portHost, portNum);
      setPortResult(res);
    } finally {
      setPortLoading(false);
    }
  };

  if (!net) {
    return (
      <div className="view-container">
        <div className="card">Carregando monitor completo de rede...</div>
      </div>
    );
  }

  return (
    <div className="view-container">
      <div className="view-header">
        <div>
          <div className="view-title">
            <Network size={20} color="#2dd4bf" /> Monitoramento Completo de Rede
          </div>
          <div className="view-subtitle">
            Interfaces, largura de banda RX/TX, conexões TCP/UDP por PID, portas
            abertas, DNS, rotas, Ping e teste de porta
          </div>
        </div>
        <div className="btn-row">
          <span className="badge badge-ok mono">
            ↓ {formatMbps(net.total_rx_per_sec)}
          </span>
          <span className="badge badge-info mono">
            ↑ {formatMbps(net.total_tx_per_sec)}
          </span>
          <span className="badge badge-muted mono">
            ESTAB: {net.established_count} · LISTEN: {net.listening_count}
          </span>
        </div>
      </div>

      <div className="view-scroll">
        {/* Live Traffic Graph + Gateway/DNS Summary */}
        <div className="grid-2">
          <div className="card">
            <div className="card-title">
              <span>Tráfego Global em Tempo Real (Mbps)</span>
              <span className="mono" style={{ fontSize: 11 }}>
                <span style={{ color: "#2dd4bf" }}>━ RX</span>{" "}
                <span style={{ color: "#b57bff" }}>┅ TX</span>
              </span>
            </div>
            <LiveChart
              data={rxHistory}
              secondaryData={txHistory}
              color="#2dd4bf"
              secondaryColor="#b57bff"
              maxValue={5}
              height={165}
              topRightLabel={`↓ ${formatRate(net.total_rx_per_sec)} · ↑ ${formatRate(net.total_tx_per_sec)}`}
            />
          </div>

          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Router size={14} color="#4cc2ff" /> Gateway, DNS &amp; Rotas
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Gateway Padrão</span>
              <span className="spec-val" style={{ color: "#2dd4bf" }}>
                {net.default_gateway}
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Servidores DNS</span>
              <span className="spec-val">
                {net.dns_servers.length > 0 ? net.dns_servers.join(", ") : "N/D"}
              </span>
            </div>
            <div className="spec-row">
              <span className="spec-key">Conexões Ativas / Portas Escutando</span>
              <span className="spec-val">
                {net.established_count} ESTAB / {net.listening_count} LISTEN
              </span>
            </div>
            <div style={{ marginTop: 8, maxHeight: 82, overflowY: "auto" }}>
              {net.routes.slice(0, 6).map((r, i) => (
                <div
                  key={i}
                  className="mono"
                  style={{
                    fontSize: 11,
                    color: "var(--text-muted)",
                    display: "flex",
                    justifyContent: "space-between",
                    padding: "2px 0",
                  }}
                >
                  <span>{r.destination}</span>
                  <span>
                    via {r.gateway} ({r.interface})
                  </span>
                </div>
              ))}
            </div>
          </div>
        </div>

        {/* Network Interfaces */}
        <div className="card">
          <div className="card-title">
            Interfaces de Rede ({net.interfaces.length})
          </div>
          <div className="grid-2">
            {net.interfaces.map((iface) => {
              const isUp = iface.state === "up";
              return (
                <div key={iface.name} className="core-card" style={{ gap: 6 }}>
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                    }}
                  >
                    <div style={{ display: "flex", alignItems: "center", gap: 7 }}>
                      {iface.kind === "Wi-Fi" ? (
                        <Wifi size={15} color="#2dd4bf" />
                      ) : (
                        <Globe size={15} color="#4cc2ff" />
                      )}
                      <span style={{ fontWeight: 700 }}>{iface.name}</span>
                      <span className="badge badge-muted">{iface.kind}</span>
                    </div>
                    <span
                      className={`badge ${isUp ? "badge-ok" : "badge-muted"}`}
                    >
                      {iface.state.toUpperCase()}
                    </span>
                  </div>
                  <div className="spec-row">
                    <span className="spec-key">IPv4</span>
                    <span className="spec-val">
                      {iface.ipv4.length > 0 ? iface.ipv4.join(", ") : "—"}
                    </span>
                  </div>
                  <div className="spec-row">
                    <span className="spec-key">MAC / MTU / Link</span>
                    <span className="spec-val">
                      {iface.mac} · MTU {iface.mtu}
                      {iface.speed_mbps ? ` · ${iface.speed_mbps} Mbps` : ""}
                    </span>
                  </div>
                  {iface.wifi_ssid && (
                    <div className="spec-row">
                      <span className="spec-key">Wi-Fi SSID / Sinal</span>
                      <span className="spec-val" style={{ color: "#2dd4bf" }}>
                        {iface.wifi_ssid} ({iface.wifi_signal_dbm ?? "—"} dBm)
                      </span>
                    </div>
                  )}
                  <div className="spec-row">
                    <span className="spec-key">Taxa Atual (↓ / ↑)</span>
                    <span className="spec-val">
                      <span style={{ color: "#2dd4bf" }}>
                        ↓ {formatRate(iface.rx_bytes_per_sec)}
                      </span>{" "}
                      /{" "}
                      <span style={{ color: "#b57bff" }}>
                        ↑ {formatRate(iface.tx_bytes_per_sec)}
                      </span>
                    </span>
                  </div>
                  <div className="spec-row">
                    <span className="spec-key">Total Transferido / Erros</span>
                    <span className="spec-val">
                      ↓ {formatBytes(iface.total_rx_bytes)} · ↑{" "}
                      {formatBytes(iface.total_tx_bytes)} · Err{" "}
                      {iface.rx_errors + iface.tx_errors}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* Network Diagnostics: Ping & Port Scanner */}
        <div className="grid-2">
          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Activity size={14} color="#2dd4bf" /> Teste de Latência (Ping)
              </span>
              <div className="btn-row">
                {["1.1.1.1", "8.8.8.8", "github.com"].map((preset) => (
                  <button
                    key={preset}
                    className="btn btn-sm"
                    onClick={() => handlePing(preset)}
                    disabled={pingLoading}
                  >
                    {preset}
                  </button>
                ))}
              </div>
            </div>
            <div style={{ display: "flex", gap: 8, marginBottom: 10 }}>
              <input
                className="input"
                style={{ flex: 1 }}
                value={pingHostInput}
                onChange={(e) => setPingHostInput(e.target.value)}
                placeholder="Host ou IP (ex: 1.1.1.1, google.com)"
              />
              <button
                className="btn btn-primary"
                disabled={pingLoading}
                onClick={() => handlePing()}
              >
                <Radio size={13} /> {pingLoading ? "Testando..." : "Ping"}
              </button>
            </div>
            {pingResult && (
              <div className="core-card" style={{ gap: 6 }}>
                <div style={{ display: "flex", justifyContent: "space-between" }}>
                  <span style={{ fontWeight: 600 }}>{pingResult.host}</span>
                  <span
                    className={`badge ${
                      pingResult.reachable ? "badge-ok" : "badge-danger"
                    }`}
                  >
                    {pingResult.reachable ? "Online" : "Inacessível"} · Perda{" "}
                    {pingResult.packet_loss_percent}%
                  </span>
                </div>
                {pingResult.avg_ms != null && (
                  <div className="mono" style={{ fontSize: 12, color: "#2dd4bf" }}>
                    Min: {pingResult.min_ms} ms · Média: {pingResult.avg_ms} ms ·
                    Máx: {pingResult.max_ms} ms
                  </div>
                )}
              </div>
            )}
          </div>

          <div className="card">
            <div className="card-title">
              <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
                <Search size={14} color="#4cc2ff" /> Verificador de Porta TCP &amp;
                DNS
              </span>
            </div>
            <div style={{ display: "flex", gap: 8, marginBottom: 10 }}>
              <input
                className="input"
                style={{ flex: 1 }}
                value={portHost}
                onChange={(e) => setPortHost(e.target.value)}
                placeholder="Host ou domínio"
              />
              <input
                className="input mono"
                type="number"
                style={{ width: 90 }}
                value={portNum}
                onChange={(e) => setPortNum(Number(e.target.value))}
                min={1}
                max={65535}
              />
              <button
                className="btn btn-primary"
                disabled={portLoading}
                onClick={handlePortCheck}
              >
                Testar
              </button>
            </div>
            {portResult && (
              <div className="core-card" style={{ gap: 4 }}>
                <div style={{ display: "flex", justifyContent: "space-between" }}>
                  <span className="mono">
                    {portResult.host}:{portResult.port}
                  </span>
                  <span
                    className={`badge ${
                      portResult.open ? "badge-ok" : "badge-danger"
                    }`}
                  >
                    {portResult.open ? "ABERTA" : "FECHADA"} ({portResult.latency_ms} ms)
                  </span>
                </div>
                <div style={{ fontSize: 11.5, color: "var(--text-secondary)" }}>
                  {portResult.message}
                </div>
                {portResult.resolved_ips.length > 0 && (
                  <div className="mono" style={{ fontSize: 11, color: "var(--text-muted)" }}>
                    DNS: {portResult.resolved_ips.slice(0, 4).join(", ")}
                  </div>
                )}
              </div>
            )}
          </div>
        </div>

        {/* Active Connections & Sockets Table */}
        <div className="card">
          <div className="card-title">
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <ShieldAlert size={14} color="#f59e0b" /> Conexões Ativas &amp;
              Portas em Escuta ({filteredConns.length})
            </span>
            <div className="chip-group">
              {(["ALL", "ESTAB", "LISTEN", "UDP"] as const).map((f) => (
                <button
                  key={f}
                  className={`chip ${connFilter === f ? "active" : ""}`}
                  style={{ height: 23, fontSize: 11 }}
                  onClick={() => setConnFilter(f)}
                >
                  {f === "ALL" ? "Todas" : f}
                </button>
              ))}
            </div>
          </div>

          <div style={{ maxHeight: 340, overflow: "auto" }}>
            <table className="tm-table">
              <thead>
                <tr>
                  <th>Proto</th>
                  <th>Estado</th>
                  <th>Endereço Local</th>
                  <th>Endereço Remoto</th>
                  <th>Processo</th>
                  <th className="num">PID</th>
                  <th className="num">Ação</th>
                </tr>
              </thead>
              <tbody>
                {filteredConns.map((c, idx) => (
                  <tr key={idx}>
                    <td className="mono">{c.protocol}</td>
                    <td>
                      <span
                        className={`badge ${
                          c.state === "ESTAB"
                            ? "badge-ok"
                            : c.state === "LISTEN"
                            ? "badge-info"
                            : "badge-muted"
                        }`}
                      >
                        {c.state}
                      </span>
                    </td>
                    <td className="mono">
                      {c.local_addr}:{c.local_port}
                    </td>
                    <td className="mono" style={{ color: "var(--text-secondary)" }}>
                      {c.remote_addr}:{c.remote_port}
                    </td>
                    <td style={{ fontWeight: 500 }}>{c.process_name}</td>
                    <td className="num">{c.pid ?? "—"}</td>
                    <td className="num">
                      {c.pid ? (
                        <button
                          className="btn btn-sm btn-danger"
                          onClick={async () => {
                            const res = await api.killProcess(c.pid!, false);
                            onToast(res);
                          }}
                        >
                          <XOctagon size={11} /> Encerrar
                        </button>
                      ) : (
                        "—"
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      </div>
    </div>
  );
};
