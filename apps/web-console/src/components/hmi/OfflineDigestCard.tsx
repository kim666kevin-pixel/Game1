import { useState } from "react";
import type { OfflineReportDto } from "../../tauriBridge";

interface OfflineDigestCardProps {
  report: OfflineReportDto;
  compact?: boolean;
  summaryLine?: string | null;
  onNavigate: (era: "era1" | "era2" | "era3" | "era4" | "era5" | "era6", tab: string) => void;
  onDismiss: () => void;
}

function formatDuration(secs: number): string {
  const mins = Math.floor(secs / 60);
  if (mins >= 60) {
    const h = Math.floor(mins / 60);
    const m = mins % 60;
    return m > 0 ? `${h}h ${m}m` : `${h}h`;
  }
  return `${Math.max(1, mins)}m`;
}

export function OfflineDigestCard({
  report,
  compact = false,
  summaryLine,
  onNavigate,
  onDismiss,
}: OfflineDigestCardProps) {
  const [expanded, setExpanded] = useState(!compact);
  if (!report.show_digest) return null;
  const highlights = (report.highlights ?? []).slice(0, 3);
  const durLabel = formatDuration(report.elapsed_secs);
  const fluxMins = Math.round(report.flux_gained_secs / 60);

  if (compact && !expanded) {
    return (
      <div
        className="offline-digest-card tabular compact"
        style={{ padding: "5px 8px", display: "flex", flexDirection: "column", gap: 4 }}
      >
        <div
          style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 6, cursor: "pointer" }}
          onClick={() => setExpanded(true)}
          title="点击展开离线高光明细"
        >
          <span style={{ display: "inline-flex", alignItems: "center", gap: 5, fontSize: 11, minWidth: 0 }}>
            <span className="offline-digest-dot" />
            <strong style={{ whiteSpace: "nowrap" }}>离线 {durLabel}</strong>
            {report.currency_label && report.currency_gained_display && (
              <span className="offline-digest-gain" style={{ fontSize: 11 }}>
                +{report.currency_gained_display} {report.currency_label}
              </span>
            )}
            <span className="offline-digest-flux" style={{ fontSize: 10 }}>+{fluxMins}m</span>
          </span>
          <span style={{ display: "inline-flex", alignItems: "center", gap: 4, flexShrink: 0 }}>
            <span style={{ fontSize: 10, color: "var(--ink-muted)" }}>展开▾</span>
            <button
              type="button"
              className="btn-primary-hmi btn-tiny pressable"
              style={{ padding: "1px 6px", fontSize: 10 }}
              onClick={(e) => {
                e.stopPropagation();
                onDismiss();
              }}
            >
              收下
            </button>
          </span>
        </div>
        {summaryLine && (
          <div style={{ fontSize: 10, color: "var(--ink-secondary)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
            {summaryLine}
          </div>
        )}
      </div>
    );
  }

  return (
    <div className={`offline-digest-card tabular ${compact ? "compact" : ""}`}>
      <div className="offline-digest-head">
        <div className="offline-digest-title">
          <span className="offline-digest-dot" />
          <strong>离线 {durLabel} 收成日报</strong>
          {report.era_label && <span className="muted-line">· {report.era_label}</span>}
        </div>
        <div className="offline-digest-kpi">
          {report.currency_label && report.currency_gained_display && (
            <span className="offline-digest-gain">
              +{report.currency_gained_display} {report.currency_label}
            </span>
          )}
          <span className="offline-digest-flux">沙漏 +{fluxMins}m</span>
          {compact && (
            <button
              type="button"
              className="btn-tiny"
              style={{ padding: "1px 5px", fontSize: 10 }}
              onClick={() => setExpanded(false)}
            >
              收起▴
            </button>
          )}
        </div>
      </div>

      {summaryLine && (
        <div style={{ fontSize: 11, color: "var(--ink-secondary)", marginTop: 2 }}>{summaryLine}</div>
      )}

      {highlights.length > 0 && (
        <div className="offline-digest-list">
          {highlights.map((hl, idx) => {
            const targetEra =
              hl.target_era === "era6"
                ? "era6"
                : hl.target_era === "era5"
                  ? "era5"
                  : hl.target_era === "era4"
                    ? "era4"
                    : hl.target_era === "era3"
                      ? "era3"
                      : hl.target_era === "era2"
                        ? "era2"
                        : "era1";
            return (
              <button
                key={`${hl.target_tab}-${idx}`}
                type="button"
                className="offline-digest-item pressable"
                onClick={() => onNavigate(targetEra, hl.target_tab)}
              >
                <span>{hl.text}</span>
                <span className="offline-digest-arrow">→</span>
              </button>
            );
          })}
        </div>
      )}

      <div className="offline-digest-foot">
        <span className="muted-line">点击任意高光可直达对应页签</span>
        <button type="button" className="btn-primary-hmi btn-tiny pressable" onClick={onDismiss}>
          收入囊中
        </button>
      </div>
    </div>
  );
}
