import { useState } from "react";
import type { FocusSensorMode } from "../../tauriBridge";
import { LockIcon, SettingsIcon } from "./Icons";

export interface NavItemDef {
  id: string;
  label: string;
  badge?: string | number | null;
}

export interface NavGroupDef {
  title: string;
  items: NavItemDef[];
}

interface SidebarNavProps {
  groups: NavGroupDef[];
  activeTab: string;
  onSelectTab: (tabId: string) => void;
  nextUnlockHint?: string | null;
  captureExcluded: boolean;
  onToggleCaptureExcluded: (val: boolean) => void;
  themeDim: boolean;
  onToggleTheme: (val: boolean) => void;
  sensorMode: FocusSensorMode;
  onChangeSensorMode: (mode: FocusSensorMode) => void;
}

export function SidebarNav({
  groups,
  activeTab,
  onSelectTab,
  nextUnlockHint,
  captureExcluded,
  onToggleCaptureExcluded,
  themeDim,
  onToggleTheme,
  sensorMode,
  onChangeSensorMode,
}: SidebarNavProps) {
  const [settingsOpen, setSettingsOpen] = useState(false);

  return (
    <aside className="hmi-sidebar">
      <div className="hmi-nav-groups">
        {groups.map((g, gIdx) => {
          if (g.items.length === 0) return null;
          return (
            <div key={g.title} className={`hmi-nav-group ${gIdx === 0 ? "first" : ""}`}>
              <div className="hmi-nav-group-title">
                <span className="hmi-nav-group-dot" />
                <span>{g.title}</span>
              </div>
              <div className="hmi-nav-list">
                {g.items.map((it) => {
                  const active = activeTab === it.id;
                  const hasBadge =
                    it.badge !== undefined && it.badge !== null && it.badge !== "" && it.badge !== 0;
                  return (
                    <button
                      key={it.id}
                      type="button"
                      className={`hmi-nav-btn pressable ${active ? "active" : ""}`}
                      onClick={() => onSelectTab(it.id)}
                    >
                      <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                        {it.label}
                      </span>
                      {hasBadge && <span className="hmi-nav-badge tabular">{it.badge}</span>}
                    </button>
                  );
                })}
              </div>
            </div>
          );
        })}
      </div>

      <div className="hmi-sidebar-foot">
        {nextUnlockHint && (
          <div className="hmi-next-unlock">
            <LockIcon size={13} style={{ marginTop: 2, flexShrink: 0 }} />
            <span>
              <strong>下项解锁：</strong>
              {nextUnlockHint}
            </span>
          </div>
        )}

        <div>
          <button
            type="button"
            className="hmi-settings-toggle pressable"
            onClick={() => setSettingsOpen((v) => !v)}
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <SettingsIcon size={13} />
              <span>系统设置</span>
            </span>
            <span>{settingsOpen ? "▾" : "▸"}</span>
          </button>

          {settingsOpen && (
            <div className="hmi-settings-drawer" style={{ marginTop: 6 }}>
              <label style={{ display: "flex", alignItems: "center", justifyContent: "space-between", cursor: "pointer" }}>
                <span>防截屏 / 投屏隐形</span>
                <input
                  type="checkbox"
                  checked={captureExcluded}
                  onChange={(e) => onToggleCaptureExcluded(e.target.checked)}
                  style={{ accentColor: "var(--sage-600)" }}
                />
              </label>
              <label style={{ display: "flex", alignItems: "center", justifyContent: "space-between", cursor: "pointer" }}>
                <span>护眼暗灰主题</span>
                <input
                  type="checkbox"
                  checked={themeDim}
                  onChange={(e) => onToggleTheme(e.target.checked)}
                  style={{ accentColor: "var(--sage-600)" }}
                />
              </label>
              <label style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 6 }}>
                <span>专注采集</span>
                <select
                  value={sensorMode}
                  onChange={(e) => onChangeSensorMode(e.target.value as FocusSensorMode)}
                  style={{
                    borderRadius: 6,
                    border: "1px solid var(--border-strong)",
                    background: "var(--bg-elevated)",
                    color: "var(--ink-primary)",
                    padding: "2px 6px",
                    fontSize: 11,
                  }}
                >
                  <option value="activity_poll">键鼠脱敏（零钩子）</option>
                  <option value="pure_time">纯时间挂机</option>
                  <option value="pomodoro">番茄钟稳态</option>
                </select>
              </label>
              <div className="muted-line" style={{ fontSize: 10 }}>
                自动原子存档：`saves/save_latest.g1z`（每 60s 及退出保存）
              </div>
            </div>
          )}
        </div>
      </div>
    </aside>
  );
}
