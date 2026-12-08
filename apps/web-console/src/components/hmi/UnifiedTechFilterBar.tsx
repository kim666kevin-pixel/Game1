export interface TechBranchOption {
  key: string;
  label: string;
}

export interface UnifiedTechFilterBarProps {
  branches: TechBranchOption[];
  activeBranch: string;
  onChangeBranch: (branch: string) => void;
  hideUnlocked?: boolean;
  onToggleHideUnlocked?: (next: boolean) => void;
}

export function UnifiedTechFilterBar({
  branches,
  activeBranch,
  onChangeBranch,
  hideUnlocked,
  onToggleHideUnlocked,
}: UnifiedTechFilterBarProps) {
  return (
    <div className="row-wrap" style={{ marginTop: 8, justifyContent: "space-between" }}>
      <div className="row-actions" style={{ gap: 6, flexWrap: "wrap" }}>
        {branches.map((b) => (
          <button
            key={b.key}
            type="button"
            className={activeBranch === b.key ? "btn-primary" : "btn-secondary"}
            onClick={() => onChangeBranch(b.key)}
          >
            {b.label}
          </button>
        ))}
      </div>
      {onToggleHideUnlocked !== undefined && hideUnlocked !== undefined && (
        <label style={{ display: "inline-flex", alignItems: "center", gap: 6, fontSize: 12, cursor: "pointer" }}>
          <input
            type="checkbox"
            checked={hideUnlocked}
            onChange={(e) => onToggleHideUnlocked(e.target.checked)}
            style={{ accentColor: "var(--sage-600)" }}
          />
          <span>隐藏已研发</span>
        </label>
      )}
    </div>
  );
}
