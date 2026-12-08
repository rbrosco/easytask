import React from "react";

interface LiveChartProps {
  data: number[];
  secondaryData?: number[];
  color: string;
  secondaryColor?: string;
  maxValue?: number;
  height?: number;
  mini?: boolean;
  topRightLabel?: string;
  bottomLeftLabel?: string;
  bottomRightLabel?: string;
}

export const LiveChart: React.FC<LiveChartProps> = ({
  data,
  secondaryData,
  color,
  secondaryColor = "#f59e0b",
  maxValue = 100,
  height = 200,
  mini = false,
  topRightLabel,
  bottomLeftLabel = "60 segundos",
  bottomRightLabel = "0",
}) => {
  const width = mini ? 72 : 600;
  const h = mini ? 42 : height;
  const maxVal = Math.max(
    maxValue,
    ...data,
    ...(secondaryData ?? []),
    1
  );

  const buildPath = (series: number[]) => {
    const padded =
      series.length >= 60
        ? series.slice(-60)
        : [...Array(60 - series.length).fill(0), ...series];
    const stepX = width / (padded.length - 1);
    const points = padded.map((v, idx) => {
      const x = idx * stepX;
      const clamped = Math.max(0, Math.min(v, maxVal));
      const y = h - (clamped / maxVal) * (h - 4) - 2;
      return { x, y };
    });

    const line = points
      .map((p, i) => `${i === 0 ? "M" : "L"} ${p.x.toFixed(1)} ${p.y.toFixed(1)}`)
      .join(" ");
    const area = `${line} L ${width} ${h} L 0 ${h} Z`;
    return { line, area };
  };

  const primary = buildPath(data);
  const secondary = secondaryData ? buildPath(secondaryData) : null;
  const gradId = `grad-${color.replace(/[^a-zA-Z0-9]/g, "")}-${mini ? "m" : "f"}`;

  if (mini) {
    return (
      <svg
        width={width}
        height={h}
        viewBox={`0 0 ${width} ${h}`}
        style={{
          flexShrink: 0,
          background: "var(--bg-chart)",
          border: `1px solid ${color}55`,
          borderRadius: 4,
        }}
      >
        <defs>
          <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor={color} stopOpacity="0.42" />
            <stop offset="100%" stopColor={color} stopOpacity="0.04" />
          </linearGradient>
        </defs>
        <path d={primary.area} fill={`url(#${gradId})`} />
        <path
          d={primary.line}
          fill="none"
          stroke={color}
          strokeWidth="1.6"
          strokeLinejoin="round"
        />
      </svg>
    );
  }

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
      <div
        style={{
          position: "relative",
          background: "var(--bg-chart)",
          border: `1px solid ${color}55`,
          borderRadius: 6,
          overflow: "hidden",
        }}
      >
        {topRightLabel && (
          <div
            className="mono"
            style={{
              position: "absolute",
              top: 6,
              right: 10,
              fontSize: 11,
              color: "var(--text-secondary)",
              zIndex: 2,
              background: "var(--bg-topbar)",
              padding: "1px 6px",
              borderRadius: 4,
            }}
          >
            {topRightLabel}
          </div>
        )}
        <svg
          width="100%"
          height={h}
          viewBox={`0 0 ${width} ${h}`}
          preserveAspectRatio="none"
          style={{ display: "block" }}
        >
          <defs>
            <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor={color} stopOpacity="0.34" />
              <stop offset="100%" stopColor={color} stopOpacity="0.02" />
            </linearGradient>
          </defs>
          {/* Windows Task Manager Grid Lines */}
          {[0.2, 0.4, 0.6, 0.8].map((r) => (
            <line
              key={`h-${r}`}
              x1={0}
              x2={width}
              y1={h * r}
              y2={h * r}
              stroke={`${color}22`}
              strokeWidth="1"
            />
          ))}
          {[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9].map((c) => (
            <line
              key={`v-${c}`}
              x1={width * c}
              x2={width * c}
              y1={0}
              y2={h}
              stroke={`${color}1b`}
              strokeWidth="1"
            />
          ))}

          {secondary && (
            <path
              d={secondary.line}
              fill="none"
              stroke={secondaryColor}
              strokeWidth="1.8"
              strokeDasharray="4 3"
              strokeLinejoin="round"
            />
          )}
          <path d={primary.area} fill={`url(#${gradId})`} />
          <path
            d={primary.line}
            fill="none"
            stroke={color}
            strokeWidth="2"
            strokeLinejoin="round"
          />
        </svg>
      </div>
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          fontSize: 11,
          color: "var(--text-muted)",
        }}
      >
        <span>{bottomLeftLabel}</span>
        <span>{bottomRightLabel}</span>
      </div>
    </div>
  );
};
