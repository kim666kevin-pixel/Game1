import { useState } from "react";
import type { FocusSensorMode, SaveStatusDto, UnlockRoadmapItemDto } from "../../tauriBridge";
import { isTauriRuntime } from "../../tauriBridge";
import { LockIcon, SettingsIcon } from "./Icons";

export interface NavItemDef {
  id: string;
  label: string;
  badge?: string | number | null;
  bottleneck?: string | null;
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
  unlockRoadmap?: UnlockRoadmapItemDto[];
  captureExcluded: boolean;
  onToggleCaptureExcluded: (val: boolean) => void;
  themeDim: boolean;
  onToggleTheme: (val: boolean) => void;
  silentSlacking?: boolean;
  onToggleSilentSlacking?: (val: boolean) => void;
  sensorMode: FocusSensorMode;
  onChangeSensorMode: (mode: FocusSensorMode) => void;
  saveStatus?: SaveStatusDto | null;
}

export function SidebarNav({
  groups,
  activeTab,
  onSelectTab,
  nextUnlockHint,
  unlockRoadmap,
  captureExcluded,
  onToggleCaptureExcluded,
  themeDim,
  onToggleTheme,
  silentSlacking = false,
  onToggleSilentSlacking,
  sensorMode,
  onChangeSensorMode,
  saveStatus,
}: SidebarNavProps) {
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [roadmapOpen, setRoadmapOpen] = useState(false);
  const lockedRoadmap = (unlockRoadmap ?? []).filter((item) => !item.unlocked);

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
                      <span style={{ display: "inline-flex", alignItems: "center", gap: 4, flexShrink: 0 }}>
                        {it.bottleneck && (
                          <span className="hmi-nav-bottleneck tabular">{it.bottleneck}</span>
                        )}
                        {hasBadge && <span className="hmi-nav-badge tabular">{it.badge}</span>}
                      </span>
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
          <div className="hmi-next-unlock" style={{ flexDirection: "column", gap: 6 }}>
            <div
              style={{
                display: "flex",
                alignItems: "flex-start",
                gap: 6,
                cursor: lockedRoadmap.length > 0 ? "pointer" : "default",
                width: "100%",
              }}
              onClick={() => {
                if (lockedRoadmap.length > 0) setRoadmapOpen((v) => !v);
              }}
              title={lockedRoadmap.length > 0 ? "点击展开/收起全部解锁条件列表" : undefined}
            >
              <LockIcon size={13} style={{ marginTop: 2, flexShrink: 0 }} />
              <span style={{ flex: 1 }}>
                <strong>下项解锁：</strong>
                {nextUnlockHint}
              </span>
              {lockedRoadmap.length > 0 && (
                <span style={{ fontSize: 10, opacity: 0.75, flexShrink: 0 }}>
                  {roadmapOpen ? "▾" : `▸ (${lockedRoadmap.length})`}
                </span>
              )}
            </div>
            {roadmapOpen && lockedRoadmap.length > 0 && (
              <div
                style={{
                  display: "flex",
                  flexDirection: "column",
                  gap: 6,
                  paddingTop: 4,
                  borderTop: "1px dashed rgba(0,0,0,0.12)",
                  fontSize: 11,
                  width: "100%",
                }}
              >
                {lockedRoadmap.map((item) => (
                  <div key={item.tab_id} style={{ display: "flex", flexDirection: "column", gap: 2 }}>
                    <div style={{ fontWeight: 600 }}>{item.tab_name}</div>
                    <ul style={{ margin: 0, paddingLeft: 14, listStyle: "none" }}>
                      {item.conditions.map((c) => (
                        <li
                          key={c.label}
                          style={{
                            color: c.met ? "var(--sage-700, #2f6b47)" : "inherit",
                            opacity: c.met ? 0.85 : 1,
                          }}
                        >
                          <span>{c.met ? "✓" : "✗"} {c.label}</span>
                          {!c.met && c.source_hint && (
                            <span style={{ opacity: 0.7, fontSize: 10 }}>（{c.source_hint}）</span>
                          )}
                        </li>
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}

        <div>
          {saveStatus && !saveStatus.last_save_ok && (
            <div className="save-error-banner" role="alert" style={{ marginBottom: 6 }}>
              <strong>存档失败</strong>
              <span>
                {saveStatus.last_save_error || "写入失败"}（请检查 saves/ 目录权限或磁盘空间）
              </span>
            </div>
          )}
          <button
            type="button"
            className="hmi-settings-toggle pressable"
            style={
              saveStatus && !saveStatus.last_save_ok
                ? { borderColor: "var(--rose-border)", color: "var(--rose-600)" }
                : undefined
            }
            onClick={() => setSettingsOpen((v) => !v)}
          >
            <span style={{ display: "inline-flex", alignItems: "center", gap: 6 }}>
              <SettingsIcon size={13} />
              <span>系统设置</span>
              {saveStatus && !saveStatus.last_save_ok && (
                <span className="badge-danger" style={{ fontSize: 10 }}>
                  存档异常
                </span>
              )}
            </span>
            <span>{settingsOpen ? "▾" : "▸"}</span>
          </button>

          {settingsOpen && (
            <div className="hmi-settings-drawer" style={{ marginTop: 6 }}>
              {isTauriRuntime() && (
                <label style={{ display: "flex", alignItems: "center", justifyContent: "space-between", cursor: "pointer" }}>
                  <span>防截屏 / 投屏隐形</span>
                  <input
                    type="checkbox"
                    checked={captureExcluded}
                    onChange={(e) => onToggleCaptureExcluded(e.target.checked)}
                    style={{ accentColor: "var(--sage-600)" }}
                  />
                </label>
              )}
              <label style={{ display: "flex", alignItems: "center", justifyContent: "space-between", cursor: "pointer" }}>
                <span>护眼暗灰主题</span>
                <input
                  type="checkbox"
                  checked={themeDim}
                  onChange={(e) => onToggleTheme(e.target.checked)}
                  style={{ accentColor: "var(--sage-600)" }}
                />
              </label>
              {onToggleSilentSlacking && (
                <label
                  style={{ display: "flex", alignItems: "center", justifyContent: "space-between", cursor: "pointer" }}
                  title="开启后 L1 浮条停用 3 秒轮播与呼吸红点动画，保持静默单行"
                >
                  <span>静音摸鱼模式</span>
                  <input
                    type="checkbox"
                    checked={silentSlacking}
                    onChange={(e) => onToggleSilentSlacking(e.target.checked)}
                    style={{ accentColor: "var(--sage-600)" }}
                  />
                </label>
              )}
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
              <div
                className="muted-line"
                style={{
                  fontSize: 10,
                  color: saveStatus && !saveStatus.last_save_ok ? "var(--rose-600)" : undefined,
                }}
              >
                {saveStatus && !saveStatus.last_save_ok
                  ? `存档失败：${saveStatus.last_save_error ?? "未知错误"}（请检查目录权限或磁盘空间）`
                  : "自动原子存档：`saves/save_latest.g1z`（每 60s 及退出保存）"}
              </div>
            </div>
          )}
        </div>
      </div>
    </aside>
  );
}
