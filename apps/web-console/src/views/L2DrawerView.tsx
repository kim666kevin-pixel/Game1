import type {
  DrawerQuickDto,
  FocusSensorMode,
  GameCommand,
  SaveStatusDto,
} from "../tauriBridge";
import { openL3Console } from "../tauriBridge";
import {
  ArrowUpRightIcon,
  HomeIcon,
  HourglassIcon,
  SparkIcon,
  SproutIcon,
  UsersIcon,
} from "../components/hmi/Icons";
import { OfflineDigestCard } from "../components/hmi/OfflineDigestCard";

export interface L2DrawerViewProps {
  drawer: DrawerQuickDto;
  saveStatus: SaveStatusDto | null;
  sensor: FocusSensorMode;
  onChangeSensorMode: (next: FocusSensorMode) => void;
  onRunQuickAction: (actionId: string) => Promise<void>;
  onExecCommand: (cmd: GameCommand | Record<string, unknown>) => Promise<unknown>;
}

export function L2DrawerView({
  drawer,
  saveStatus,
  sensor,
  onChangeSensorMode,
  onRunQuickAction,
  onExecCommand,
}: L2DrawerViewProps) {
  const isEra6 = Boolean(drawer.hud.era6_unlocked);
  const isEra5 = !isEra6 && Boolean(drawer.hud.era5_unlocked);
  const isEra4 = !isEra6 && !isEra5 && Boolean(drawer.hud.era4_unlocked);
  const isEra3 = !isEra6 && !isEra5 && !isEra4 && Boolean(drawer.hud.era3_unlocked);
  const isEra2 = !isEra6 && !isEra5 && !isEra4 && !isEra3 && Boolean(drawer.hud.era2_unlocked);
  const activeEraKey = isEra6
    ? "era6"
    : isEra5
      ? "era5"
      : isEra4
        ? "era4"
        : isEra3
          ? "era3"
          : isEra2
            ? "era2"
            : "era1";

  const wfAlloc = isEra6
    ? drawer.hud.era6_workforce_allocated ?? 0
    : isEra5
      ? drawer.hud.era5_workforce_allocated ?? 0
      : isEra4
        ? drawer.hud.era4_workforce_allocated ?? 0
        : isEra3
          ? drawer.hud.era3_workforce_allocated ?? 0
          : isEra2
            ? drawer.hud.era2_workforce_allocated ?? 0
            : drawer.hud.workforce_allocated;
  const wfCap = isEra6
    ? drawer.hud.era6_workforce_capacity ?? 100
    : isEra5
      ? drawer.hud.era5_workforce_capacity ?? 50
      : isEra4
        ? drawer.hud.era4_workforce_capacity ?? 500
        : isEra3
          ? drawer.hud.era3_workforce_capacity ?? 30
          : isEra2
            ? drawer.hud.era2_workforce_capacity ?? 12
            : drawer.hud.workforce_capacity;
  const wfIdle = isEra6
    ? drawer.hud.era6_workforce_idle ?? 0
    : isEra5
      ? drawer.hud.era5_workforce_idle ?? 0
      : isEra4
        ? drawer.hud.era4_workforce_idle ?? 0
        : isEra3
          ? drawer.hud.era3_workforce_idle ?? 0
          : isEra2
            ? drawer.hud.era2_workforce_idle ?? 0
            : drawer.hud.workforce_idle;
  const eCur = isEra6
    ? drawer.hud.singularity_pulse ?? 0
    : isEra5
      ? drawer.hud.executive_energy ?? 0
      : isEra4
        ? drawer.hud.overclock_energy ?? 0
        : isEra3
          ? drawer.hud.collective_flow_energy ?? 0
          : isEra2
            ? drawer.hud.craftsmanship_energy ?? 0
            : drawer.hud.workflow_energy;
  const eMax = isEra6
    ? drawer.hud.singularity_pulse_max ?? 400
    : isEra5
      ? drawer.hud.executive_energy_max ?? 300
      : isEra4
        ? drawer.hud.overclock_energy_max ?? 250
        : isEra3
          ? drawer.hud.collective_flow_energy_max ?? 200
          : isEra2
            ? drawer.hud.craftsmanship_energy_max ?? 150
            : drawer.hud.workflow_energy_max;

  const isPomodoro = sensor === "pomodoro" || drawer.hud.focus_inertia_phase === "pomodoro";

  return (
    <div className="l2-drawer">
      {/* 0. Save Failure Rose Alert (AUD-01) */}
      {saveStatus && !saveStatus.last_save_ok && (
        <div className="save-error-banner" role="alert">
          <strong>存档失败</strong>
          <span>
            {saveStatus.last_save_error || "写入失败"}（请检查 saves 目录权限或磁盘空间）
          </span>
        </div>
      )}

      {/* 1. Header */}
      <div className="l2-header">
        <span className="l2-header-title">
          <span style={{ color: "var(--sage-600)", display: "inline-flex" }}>
            {isEra4 || isEra2 ? <HomeIcon size={13} /> : <SproutIcon size={13} />}
          </span>
          <span>
            {isEra6
              ? `人类文明 · 算力 ${drawer.hud.era6_flops_display ?? "0"}`
              : isEra5
                ? `铁血邦国 · 软实力 ${drawer.hud.era5_soft_power_display ?? "0"}`
                : isEra4
                  ? `商业城镇 · 士气 ${drawer.hud.era4_morale_pct ?? 120}%`
                  : isEra3
                    ? `繁荣村庄 · 士气 ${drawer.hud.era3_morale_pct ?? 100}%`
                    : isEra2
                      ? `自给家园 · ${drawer.hud.era2_nobility_title ?? "庄园"}`
                      : `一亩农田 · ${drawer.hud.season_label}`}
          </span>
        </span>
        <span className="l2-header-rate tabular">
          {isEra6
            ? `${drawer.hud.global_credits_display ?? "0"} 信用点`
            : isEra5
              ? `${drawer.hud.treasury_pounds_display ?? "0"} 金镑`
              : isEra4
                ? `${drawer.hud.guild_gold_display ?? "0"} 金币`
                : isEra3
                  ? `${drawer.hud.town_coins_display ?? "0"} 通宝`
                  : isEra2
                    ? `${drawer.hud.era2_rate_display ?? "0/s"} · ${drawer.hud.silver_display ?? "0"} 银`
                    : `${drawer.hud.rate_display} · ${drawer.hud.coin_display} 铜`}
        </span>
      </div>

      {/* 2. Micro Status Bar */}
      <div className="l2-micro-bar tabular">
        <span
          style={{
            display: "inline-flex",
            alignItems: "center",
            gap: 4,
            color: wfIdle > 0 ? "var(--amber-600)" : "var(--ink-secondary)",
            fontWeight: wfIdle > 0 ? 600 : 500,
          }}
        >
          <UsersIcon size={11} />
          {isEra3 ? "村民" : isEra2 ? "雇工" : "人口"} {wfAlloc}/{wfCap}
          {wfIdle > 0 ? ` (闲${wfIdle})` : ""}
        </span>
        <span style={{ display: "inline-flex", alignItems: "center", gap: 3 }}>
          <SparkIcon size={11} style={{ color: "var(--amber-600)" }} />
          {eCur}/{eMax}
        </span>
        <span style={{ display: "inline-flex", alignItems: "center", gap: 3, color: "var(--blue-600)" }}>
          <HourglassIcon size={11} />
          {Math.floor(drawer.offline_flux_secs / 60)}m
        </span>
        <button
          type="button"
          className={`l2-pomo-btn ${isPomodoro ? "active" : ""}`}
          title="切换番茄钟稳态（75% 心流，开会不掉档）"
          onClick={() => onChangeSensorMode(isPomodoro ? "activity_poll" : "pomodoro")}
        >
          {isPomodoro ? "🍅 番茄钟" : "⏱ 键鼠"}
        </button>
      </div>

      {/* 2.5 Offline Harvest Digest (≥15m) */}
      {drawer.last_offline_report?.show_digest && (
        <OfflineDigestCard
          report={drawer.last_offline_report}
          compact
          summaryLine={(() => {
            const parts: string[] = [];
            if (
              !isEra2 &&
              !isEra3 &&
              !isEra4 &&
              !isEra5 &&
              !isEra6 &&
              drawer.hud.warehouse_capacity > 0 &&
              drawer.hud.warehouse_used >= drawer.hud.warehouse_capacity
            ) {
              parts.push("仓库已满");
            }
            if (wfIdle > 0) {
              parts.push(`闲置编制 ${wfIdle} 人`);
            }
            return parts.length > 0 ? parts.join(" · ") : null;
          })()}
          onNavigate={(era, tab) => void openL3Console(era, tab)}
          onDismiss={() => void onExecCommand({ cmd: "dismiss_offline_digest" })}
        />
      )}

      {/* 3. 3x2 Tiered Action Grid */}
      <div className="l2-actions">
        {drawer.quick_actions.slice(0, 6).map((act) => {
          const isPrimary = act.enabled && act.priority === "primary";
          const sub = act.sub_label ?? act.badge ?? "";
          return (
            <button
              key={act.id}
              type="button"
              className={`l2-act-btn pressable ${isPrimary ? "primary" : ""}`}
              disabled={!act.enabled}
              title={
                !act.enabled
                  ? sub
                    ? `暂不可用：${sub}`
                    : "当前条件未满足，暂不可用"
                  : undefined
              }
              onClick={() => void onRunQuickAction(act.id)}
            >
              <span className="l2-act-label">{act.label}</span>
              {sub && <span className="l2-act-sub tabular">{sub}</span>}
            </button>
          );
        })}
      </div>

      {/* 4. 5-Line Semantic Event Feed (Click to Deep-Link L3) */}
      <div className="l2-events">
        {drawer.recent_events.slice(0, 5).map((ev, idx) => {
          const lvl =
            ev.level === "gold" || ev.level === "sage" || ev.level === "blue" ? ev.level : "muted";
          return (
            <button
              key={`${ev.ts_ms}-${idx}`}
              type="button"
              className="l2-ev-link"
              title="点击直达 L3 对应业务页签"
              onClick={() => void openL3Console(activeEraKey, ev.target_tab ?? undefined)}
            >
              <span className={`l2-ev-dot ${lvl}`} />
              <span className="l2-ev-text">{ev.text}</span>
            </button>
          );
        })}
      </div>

      {/* 5. Footer */}
      <div className="l2-footer">
        <span className="l2-hint">
          {isEra6
            ? drawer.era6_next_unlock_hint
              ? `下项：${drawer.era6_next_unlock_hint}`
              : "奇点文明全板块运转中，点击动态直达控制台"
            : isEra5
              ? drawer.era5_next_unlock_hint
                ? `下项：${drawer.era5_next_unlock_hint}`
                : "邦国全板块运转中，点击动态直达控制台"
              : isEra4
                ? drawer.era4_next_unlock_hint
                  ? `下项：${drawer.era4_next_unlock_hint}`
                  : "城镇全板块运转中，点击动态直达控制台"
                : isEra3
                  ? drawer.era3_next_unlock_hint
                    ? `下项：${drawer.era3_next_unlock_hint}`
                    : "村庄全板块运转中，点击动态直达控制台"
                  : isEra2
                    ? drawer.era2_next_unlock_hint
                      ? `下项：${drawer.era2_next_unlock_hint}`
                      : drawer.hud.era2_highlight_hint ?? "点击动态可直达庄园对应页签"
                    : drawer.next_unlock_hint
                      ? `下项：${drawer.next_unlock_hint}`
                      : "全板块已解锁，挂机稳步增值中"}
        </span>
        <button
          type="button"
          className="l2-console-btn"
          onClick={() => void openL3Console(activeEraKey)}
        >
          <span>控制台</span>
          <ArrowUpRightIcon size={11} />
        </button>
      </div>
    </div>
  );
}
