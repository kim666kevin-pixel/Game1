import type { OfflineReportDto } from "../../tauriBridge";

interface OfflineDigestCardProps {
  report: OfflineReportDto;
  compact?: boolean;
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
  onNavigate,
  onDismiss,
}: OfflineDigestCardProps) {
  if (!report.show_digest) return null;
  const highlights = (report.highlights ?? []).slice(0, 3);
  const durLabel = formatDuration(report.elapsed_secs);
  const fluxMins = Math.round(report.flux_gained_secs / 60);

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
        </div>
      </div>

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
