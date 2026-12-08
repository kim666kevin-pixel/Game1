import { useEffect, useRef, useState } from "react";
import type { FocusSensorMode, HudSummary, SaveStatusDto } from "../tauriBridge";
import {
  getL1Position,
  moveL1To,
  openL3Console,
  snapL1ToEdge,
  toggleL2Drawer,
} from "../tauriBridge";
import { HomeIcon, SproutIcon } from "../components/hmi/Icons";

const OPACITIES = [1.0, 0.85, 0.65, 0.45] as const;

function formatL1Ticker(hud: HudSummary, frame: number): string {
  if (hud.offline_digest_pending_label && frame % 4 === 3) {
    return hud.offline_digest_pending_label;
  }
  if (hud.era6_unlocked) {
    switch (frame % 4) {
      case 0:
        return `信用点 ${hud.global_credits_display ?? "0"} · 算力 ${hud.era6_flops_display ?? "0"}`;
      case 1:
        return `线程 ${hud.era6_workforce_allocated ?? 0}/${hud.era6_workforce_capacity ?? 100} · 闲 ${hud.era6_workforce_idle ?? 0}`;
      case 2:
        return `奇点脉冲 ${hud.singularity_pulse ?? 0}/${hud.singularity_pulse_max ?? 400} · 专注 ${hud.focus_pct}%`;
      default:
        return `产速 +${hud.era6_rate_display ?? "0/s"} · ${hud.focus_tier_label}`;
    }
  }
  if (hud.era5_unlocked) {
    switch (frame % 4) {
      case 0:
        return `金镑 ${hud.treasury_pounds_display ?? "0"} · 软实力 ${hud.era5_soft_power_display ?? "0"}`;
      case 1:
        return `编制 ${hud.era5_workforce_allocated ?? 0}/${hud.era5_workforce_capacity ?? 50} · 闲 ${hud.era5_workforce_idle ?? 0}`;
      case 2:
        return `执行力 ${hud.executive_energy ?? 0}/${hud.executive_energy_max ?? 300} · 边疆 ${hud.era5_frontier_stage ?? 0}/100`;
      default:
        return `产速 +${hud.era5_rate_display ?? "0/s"} · 专注 ${hud.focus_pct}%`;
    }
  }
  if (hud.era4_unlocked) {
    switch (frame % 4) {
      case 0:
        return `士气 ${hud.era4_morale_pct ?? 120}% · 文化 ${hud.era4_culture_display ?? "0"}`;
      case 1:
        return `市民 ${hud.era4_workforce_allocated ?? 0}/${hud.era4_workforce_capacity ?? 500} · 闲 ${hud.era4_workforce_idle ?? 0}`;
      case 2:
        return `超频 ${hud.overclock_energy ?? 0}/${hud.overclock_energy_max ?? 250} · 远征 ${hud.era4_expedition_stage ?? 0}/60`;
      default:
        return `传承预计 +${hud.era4_preview_legacy_points ?? 0} · 专注 ${hud.focus_pct}%`;
    }
  }
  if (hud.era3_unlocked) {
    switch (frame % 4) {
      case 0:
        return `士气 ${hud.era3_morale_pct ?? 100}% · 水力 ${hud.era3_hydro_kw ?? 0} kW`;
      case 1:
        return `村民 ${hud.era3_workforce_allocated ?? 0}/${hud.era3_workforce_capacity ?? 30} · 闲 ${hud.era3_workforce_idle ?? 0}`;
      case 2:
        return `科研 ${hud.era3_science_display ?? "0"} · 干劲 ${hud.collective_flow_energy ?? 0}/${hud.collective_flow_energy_max ?? 200}`;
      default:
        return `清剿 第${hud.era3_combat_stage ?? 0}/40 关 · 专注 ${hud.focus_pct}%`;
    }
  }
  if (hud.era2_unlocked) {
    switch (frame % 4) {
      case 0:
        return `产速 ${hud.era2_rate_display ?? "0/s"} · 口碑 ${hud.era2_reputation ?? 0}`;
      case 1:
        return `牧场待收 ${hud.era2_pending_count ?? 0} · 雇工 ${hud.era2_workforce_allocated ?? 0}/${hud.era2_workforce_capacity ?? 12}`;
      case 2:
        return `匠心 ${hud.craftsmanship_energy ?? 0}/${hud.craftsmanship_energy_max ?? 150} · 专注 ${hud.focus_pct}%`;
      default:
        return (
          hud.era2_highlight_hint ??
          ((hud.era2_workforce_idle ?? 0) > 0
            ? `空闲雇工(${hud.era2_workforce_idle}) · 专注 ${hud.focus_pct}%`
            : `专注 ${hud.focus_pct}% · 节气 ${hud.season_label}`)
        );
    }
  }
  switch (frame % 4) {
    case 0:
      return `产速 ${hud.rate_display} · 待收 ${hud.pending_count}`;
    case 1:
      return `仓库 ${hud.warehouse_used}/${hud.warehouse_capacity} · 估 ${hud.warehouse_value_display}`;
    case 2: {
      const bottle = hud.bottle_count > 0 ? ` 瓶${hud.bottle_count}` : "";
      return `垂钓 ${hud.fishing_spot_name} ${hud.fishing_progress_pct}%${bottle}`;
    }
    default:
      if (hud.workforce_idle > 0) {
        return `空闲人口(${hud.workforce_idle}) · 专注 ${hud.focus_pct}%`;
      }
      if (hud.has_traveler) {
        return `旅人来访! · 专注 ${hud.focus_pct}%`;
      }
      if (hud.active_tea_name) {
        const mins = Math.ceil(hud.tea_remaining_secs / 60);
        return `${hud.active_tea_name} ${mins}m · 专注 ${hud.focus_pct}%`;
      }
      return hud.claimable_tasks > 0
        ? `任务可领(${hud.claimable_tasks}) · 专注 ${hud.focus_pct}%`
        : `专注 ${hud.focus_pct}% · 节气剩 ${hud.solar_remaining_secs}s`;
  }
}

export interface L1BarViewProps {
  hud: HudSummary;
  saveStatus: SaveStatusDto | null;
  tickerTick: number;
  sensor: FocusSensorMode;
  silentSlacking?: boolean;
  onChangeSensorMode: (next: FocusSensorMode) => void;
  onHoverPausedChange: (paused: boolean) => void;
}

export function L1BarView({
  hud,
  saveStatus,
  tickerTick,
  sensor,
  silentSlacking,
  onChangeSensorMode,
  onHoverPausedChange,
}: L1BarViewProps) {
  const [opacityIdx, setOpacityIdx] = useState<number>(0);
  const [localSilent, setLocalSilent] = useState<boolean>(() => {
    try {
      return localStorage.getItem("game1_silent_slacking") === "1";
    } catch {
      return false;
    }
  });
  useEffect(() => {
    const onStorage = (e: StorageEvent) => {
      if (e.key === "game1_silent_slacking") {
        setLocalSilent(e.newValue === "1");
      }
    };
    window.addEventListener("storage", onStorage);
    return () => window.removeEventListener("storage", onStorage);
  }, []);
  const isSilent = silentSlacking ?? localSilent;
  const l1ClickTimerRef = useRef<number | null>(null);
  const dragRef = useRef<{
    pointerId: number;
    startScreenX: number;
    startScreenY: number;
    winX: number | null;
    winY: number | null;
    didDrag: boolean;
  } | null>(null);

  const frame = isSilent ? 0 : Math.floor(tickerTick / 3) % 4;
  const saveError = saveStatus && !saveStatus.last_save_ok;
  const rightText =
    saveError && frame % 2 === 1
      ? `存档异常：${saveStatus?.last_save_error ?? "请检查目录权限或磁盘空间"}`
      : formatL1Ticker(hud, frame);

  const hasAlert =
    Boolean(saveError) ||
    Boolean(hud.offline_digest_pending_label) ||
    (hud.ready_heirloom_count ?? 0) > 0 ||
    (hud.era6_unlocked
      ? (hud.era6_workforce_idle ?? 0) > 0
      : hud.era5_unlocked
        ? (hud.era5_workforce_idle ?? 0) > 0
        : hud.era4_unlocked
          ? (hud.era4_workforce_idle ?? 0) > 0
          : hud.era3_unlocked
            ? (hud.era3_workforce_idle ?? 0) > 0
            : hud.era2_unlocked
              ? Boolean(
                  (hud.era2_pending_count ?? 0) > 0 ||
                    (hud.era2_workforce_idle ?? 0) > 0 ||
                    (hud.era2_highlight_hint ?? "").includes("可"),
                )
              : hud.pending_count > 0 ||
                hud.bottle_count > 0 ||
                hud.workforce_idle > 0 ||
                hud.has_traveler);

  // Three-stage focus hairline visual sync:
  // - buffer / gentle_decay / pomodoro -> solid sage or amber with gentle breathing
  // - fast_decay -> muted grey-green without breathing
  const phase = hud.focus_inertia_phase ?? (sensor === "pomodoro" ? "pomodoro" : "fast_decay");
  const isProtectedPhase =
    phase === "buffer" || phase === "gentle_decay" || phase === "pomodoro";
  const focusColor =
    phase === "pomodoro"
      ? "var(--amber-600)"
      : isProtectedPhase
        ? hud.focus_pct >= 70
          ? "var(--amber-600)"
          : "var(--sage-600)"
        : "#7D8C82";

  const isPomodoro = sensor === "pomodoro" || phase === "pomodoro";

  return (
    <div
      className={`l1-bar ${hasAlert && !isSilent ? "alert-state" : ""} ${saveError ? "save-error-state" : ""}`}
      style={{ opacity: OPACITIES[opacityIdx] }}
      title={
        saveError
          ? `存档失败：${saveStatus?.last_save_error ?? "请检查 saves 目录权限或磁盘空间"}`
          : "单击展开快捷操作栏 | 双击打开控制台 | 悬停暂停轮播 | Alt+单击调透明度"
      }
      onMouseEnter={() => onHoverPausedChange(true)}
      onMouseLeave={() => onHoverPausedChange(false)}
      onPointerDown={(e) => {
        if (e.button === 0 && !e.altKey) {
          e.currentTarget.setPointerCapture(e.pointerId);
          const state = {
            pointerId: e.pointerId,
            startScreenX: e.screenX,
            startScreenY: e.screenY,
            winX: null as number | null,
            winY: null as number | null,
            didDrag: false,
          };
          dragRef.current = state;
          void getL1Position().then((pos) => {
            if (pos && dragRef.current === state) {
              state.winX = pos[0];
              state.winY = pos[1];
            }
          });
        }
      }}
      onPointerMove={(e) => {
        const st = dragRef.current;
        if (!st || st.pointerId !== e.pointerId) return;
        const dx = e.screenX - st.startScreenX;
        const dy = e.screenY - st.startScreenY;
        if (!st.didDrag && Math.hypot(dx, dy) > 4) {
          st.didDrag = true;
        }
        if (st.didDrag && st.winX != null && st.winY != null) {
          const dpr = window.devicePixelRatio || 1;
          const nx = Math.round(st.winX + dx * dpr);
          const ny = Math.round(st.winY + dy * dpr);
          void moveL1To(nx, ny);
        }
      }}
      onPointerUp={(e) => {
        const st = dragRef.current;
        if (!st || st.pointerId !== e.pointerId) return;
        if (e.currentTarget.hasPointerCapture(e.pointerId)) {
          e.currentTarget.releasePointerCapture(e.pointerId);
        }
        dragRef.current = null;
        if (st.didDrag) {
          void snapL1ToEdge();
        } else if (e.button === 0 && !e.altKey) {
          if (l1ClickTimerRef.current) window.clearTimeout(l1ClickTimerRef.current);
          l1ClickTimerRef.current = window.setTimeout(() => {
            void toggleL2Drawer();
          }, 180);
        }
      }}
      onPointerCancel={(e) => {
        const st = dragRef.current;
        if (st && st.pointerId === e.pointerId) {
          if (e.currentTarget.hasPointerCapture(e.pointerId)) {
            e.currentTarget.releasePointerCapture(e.pointerId);
          }
          dragRef.current = null;
          if (st.didDrag) {
            void snapL1ToEdge();
          }
        }
      }}
      onDoubleClick={() => {
        if (l1ClickTimerRef.current) window.clearTimeout(l1ClickTimerRef.current);
        void openL3Console();
      }}
      onClick={(e) => {
        if (e.altKey) {
          setOpacityIdx((i) => (i + 1) % OPACITIES.length);
        }
      }}
    >
      <span className="l1-left tabular">
        <span style={{ color: saveError ? "var(--rose-600)" : "var(--sage-600)", display: "inline-flex" }}>
          {hud.era2_unlocked ? <HomeIcon size={12} /> : <SproutIcon size={12} />}
        </span>
        <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
          {hud.era6_unlocked
            ? `文明 · ${hud.global_credits_display ?? "0"}`
            : hud.era5_unlocked
              ? `邦国 · ${hud.treasury_pounds_display ?? "0"}`
              : hud.era4_unlocked
                ? `商埠 · ${hud.guild_gold_display ?? "0"}`
                : hud.era3_unlocked
                  ? `村落 · ${hud.town_coins_display ?? "0"}`
                  : hud.era2_unlocked
                    ? `庄园 · ${hud.silver_display ?? "0"}`
                    : `${hud.season_label}${hud.weather_label !== "晴朗" ? `·${hud.weather_label}` : ""} · ${hud.coin_display}`}
        </span>
      </span>
      <span
        className={`l1-right tabular ${hasAlert ? "alert" : ""}`}
        style={saveError ? { color: "var(--rose-600)" } : undefined}
      >
        {hasAlert && (
          <span
            className="pulse-dot"
            style={saveError ? { background: "var(--rose-600)" } : undefined}
          />
        )}
        <span>{rightText}</span>
        <button
          type="button"
          className={`l1-pomo-pill ${isPomodoro ? "active" : ""}`}
          title={
            isPomodoro
              ? "当前：番茄钟稳态（75% 心流）· 点击切回键鼠脱敏"
              : "点击开启番茄钟稳态（75% 心流）"
          }
          onPointerDown={(e) => e.stopPropagation()}
          onPointerUp={(e) => e.stopPropagation()}
          onClick={(e) => {
            e.stopPropagation();
            onChangeSensorMode(isPomodoro ? "activity_poll" : "pomodoro");
          }}
        >
          {isPomodoro ? "🍅" : "⏱"}
        </button>
        <span className="l1-dots" aria-hidden="true">
          {[0, 1, 2, 3].map((idx) => (
            <span
              key={idx}
              className={`l1-dot ${idx === frame ? "active" : ""} ${idx === frame && hasAlert ? "alert" : ""}`}
            />
          ))}
        </span>
      </span>
      <div
        className={`l1-focus-hairline ${isProtectedPhase ? "breathe" : "fast-decay"}`}
        style={{ width: `${hud.focus_pct}%`, background: focusColor }}
      />
    </div>
  );
}
