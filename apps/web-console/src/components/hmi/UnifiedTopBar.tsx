import { useEffect, useRef, useState } from "react";
import type {
  DrawerQuickDto,
  Era2OverviewPanelDto,
  Era3OverviewPanelDto,
  Era4OverviewPanelDto,
  Era5OverviewPanelDto,
  Era6OverviewPanelDto,
  HeirloomChroniclePanelDto,
} from "../../tauriBridge";
import {
  CoinIcon,
  HomeIcon,
  HourglassIcon,
  MoonIcon,
  SparkIcon,
  SproutIcon,
  SunIcon,
  UsersIcon,
} from "./Icons";

export type EraMode = "era1" | "era2" | "era3" | "era4" | "era5" | "era6";

interface UnifiedTopBarProps {
  eraMode: EraMode;
  onChangeEra: (era: EraMode) => void;
  drawer: DrawerQuickDto;
  era2Overview: Era2OverviewPanelDto | null;
  era3Overview: Era3OverviewPanelDto | null;
  era4Overview: Era4OverviewPanelDto | null;
  era5Overview?: Era5OverviewPanelDto | null;
  era6Overview?: Era6OverviewPanelDto | null;
  heirloomPanel?: HeirloomChroniclePanelDto | null;
  festivalCompleted: boolean;
  expoCompleted: boolean;
  townCharterCompleted: boolean;
  foundingExpoCompleted?: boolean;
  electrificationCharterCompleted?: boolean;
  themeDim: boolean;
  onToggleTheme: () => void;
  onCommand: (cmd: Record<string, unknown>, floatText?: string, evt?: React.MouseEvent) => Promise<void>;
  onJumpTab: (era: EraMode, tab: string) => void;
}

const ERA1_NODE_TAB_MAP: Record<string, string> = {
  farming: "farming",
  fishing: "fishing",
  foraging: "foraging",
  reclaim: "farming",
  craft: "craft",
  wonder: "wonder",
};

const ERA2_NODE_TAB_MAP: Record<string, string> = {
  pasture: "livestock",
  workshops: "workshops",
  cellar: "cellar",
  kitchen: "kitchen",
  crafts: "crafts",
  greenhouse: "greenhouse",
};

const ERA3_NODE_TAB_MAP: Record<string, string> = {
  farmer: "wilderness",
  herder: "wilderness",
  lumberjack: "wilderness",
  quarryman: "wilderness",
  miner: "wilderness",
  river_fisher: "shipping",
  smelter: "metallurgy",
  blacksmith: "metallurgy",
  carpenter: "metallurgy",
  mason: "metallurgy",
  potter: "metallurgy",
  brewer_weaver: "hydro",
  public_chef: "civic",
  tavern_server: "civic",
  herbalist: "civic",
  scholar: "research",
  archaeologist: "research",
  militia: "militia",
};

const ERA4_NODE_TAB_MAP: Record<string, string> = {
  steam_worker: "steam_factories",
  caravan_crew: "trade_warehouse",
  printer: "print_luxury",
  precision_artisan: "print_luxury",
  soldier: "army_council",
  municipal_worker: "army_council",
};

const ERA5_NODE_TAB_MAP: Record<string, string> = {
  prof_great_plains: "provinces",
  prof_rainforest: "provinces",
  prof_desert: "provinces",
  prof_polar: "provinces",
  prof_volcanic: "provinces",
  prof_azure: "provinces",
  prof_heavy_industry: "heavy_industry",
  prof_railways: "railways_governors",
  prof_intelligence: "diplomacy_museum",
  prof_ocean_fleet: "ocean_voyage",
  prof_frontier_army: "frontier",
  prof_wonders_eng: "wonders",
};

const ERA6_NODE_TAB_MAP: Record<string, string> = {
  prof_grid_energy: "grid_fusion",
  prof_compute_flops: "compute_scripts",
  prof_vertical_farm: "vertical_farm_genetics",
  prof_frontier_sci: "university_frontier",
  prof_defense_corps: "council_expedition",
  prof_wonders_eng: "wonders_spark",
  prof_timeline_ops: "timelines_multiverse",
};

function focusColor(pct: number): string {
  if (pct >= 70) return "var(--amber-600)";
  if (pct >= 30) return "var(--sage-600)";
  return "var(--ink-muted)";
}

export function UnifiedTopBar({
  eraMode,
  onChangeEra,
  drawer,
  era2Overview,
  era3Overview,
  era4Overview,
  era5Overview,
  era6Overview,
  heirloomPanel,
  festivalCompleted,
  expoCompleted,
  townCharterCompleted,
  foundingExpoCompleted,
  electrificationCharterCompleted,
  themeDim,
  onToggleTheme,
  onCommand,
  onJumpTab,
}: UnifiedTopBarProps) {
  const [activePopover, setActivePopover] = useState<"energy" | "wf" | "synergy" | null>(null);
  const energyRef = useRef<HTMLDivElement>(null);
  const wfRef = useRef<HTMLDivElement>(null);
  const synergyRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onDocClick = (e: MouseEvent) => {
      if (activePopover === "energy" && energyRef.current && !energyRef.current.contains(e.target as Node)) {
        setActivePopover(null);
      } else if (activePopover === "wf" && wfRef.current && !wfRef.current.contains(e.target as Node)) {
        setActivePopover(null);
      } else if (activePopover === "synergy" && synergyRef.current && !synergyRef.current.contains(e.target as Node)) {
        setActivePopover(null);
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setActivePopover(null);
      }
    };
    document.addEventListener("click", onDocClick);
    document.addEventListener("keydown", onKey);
    return () => {
      document.removeEventListener("click", onDocClick);
      document.removeEventListener("keydown", onKey);
    };
  }, [activePopover]);

  const { hud } = drawer;
  const isE2 = eraMode === "era2";
  const isE3 = eraMode === "era3";
  const isE4 = eraMode === "era4";
  const isE5 = eraMode === "era5";
  const isE6 = eraMode === "era6";
  const era2Unlocked = Boolean(hud.era2_unlocked || era2Overview?.unlocked);
  const era3Unlocked = Boolean(hud.era3_unlocked || era3Overview?.unlocked);
  const era4Unlocked = Boolean(hud.era4_unlocked || era4Overview?.unlocked);
  const era5Unlocked = Boolean(hud.era5_unlocked || era5Overview?.unlocked);
  const era6Unlocked = Boolean(hud.era6_unlocked || era6Overview?.unlocked);
  const focusPct = hud.focus_pct;

  const wf = isE6 && era6Overview
    ? era6Overview.workforce
    : isE5 && era5Overview
      ? era5Overview.workforce
      : isE4 && era4Overview
        ? era4Overview.workforce
        : isE3 && era3Overview
          ? era3Overview.workforce
          : isE2 && era2Overview
            ? era2Overview.workforce
            : drawer.workforce;
  const wfAlloc = isE6
    ? hud.era6_workforce_allocated ?? wf.allocated_total
    : isE5
      ? hud.era5_workforce_allocated ?? wf.allocated_total
      : isE4
        ? hud.era4_workforce_allocated ?? wf.allocated_total
        : isE3
          ? hud.era3_workforce_allocated ?? wf.allocated_total
          : isE2
            ? hud.era2_workforce_allocated ?? wf.allocated_total
            : hud.workforce_allocated;
  const wfCap = isE6
    ? hud.era6_workforce_capacity ?? wf.total_capacity
    : isE5
      ? hud.era5_workforce_capacity ?? wf.total_capacity
      : isE4
        ? hud.era4_workforce_capacity ?? wf.total_capacity
        : isE3
          ? hud.era3_workforce_capacity ?? wf.total_capacity
          : isE2
            ? hud.era2_workforce_capacity ?? wf.total_capacity
            : hud.workforce_capacity;
  const wfIdle = isE6
    ? hud.era6_workforce_idle ?? wf.idle_count
    : isE5
      ? hud.era5_workforce_idle ?? wf.idle_count
      : isE4
        ? hud.era4_workforce_idle ?? wf.idle_count
        : isE3
          ? hud.era3_workforce_idle ?? wf.idle_count
          : isE2
            ? hud.era2_workforce_idle ?? wf.idle_count
            : hud.workforce_idle;

  const energyCur = isE6
    ? hud.singularity_pulse ?? 0
    : isE5
      ? hud.executive_energy ?? 0
      : isE4
        ? hud.overclock_energy ?? 0
        : isE3
          ? hud.collective_flow_energy ?? 0
          : isE2
            ? hud.craftsmanship_energy ?? 0
            : hud.workflow_energy;
  const energyMax = isE6
    ? hud.singularity_pulse_max ?? 400
    : isE5
      ? hud.executive_energy_max ?? 300
      : isE4
        ? hud.overclock_energy_max ?? 250
        : isE3
          ? hud.collective_flow_energy_max ?? 200
          : isE2
            ? hud.craftsmanship_energy_max ?? 150
            : hud.workflow_energy_max;
  const sandglassMins = Math.floor(drawer.offline_flux_secs / 60);

  return (
    <header className="hmi-topbar">
      <div className="hmi-topbar-left">
        <div className="hmi-era-switcher">
          <button
            type="button"
            className={`hmi-era-btn pressable ${!isE2 && !isE3 && !isE4 && !isE5 && !isE6 ? "active" : ""}`}
            title={era2Unlocked ? "后台托管自动运行中（点击可切回查看）" : undefined}
            onClick={() => onChangeEra("era1")}
          >
            <SproutIcon size={13} />
            时代 1 农耕
            {era2Unlocked && (
              <span
                style={{
                  width: 5,
                  height: 5,
                  borderRadius: "50%",
                  background: "var(--sage-600)",
                  display: "inline-block",
                  marginLeft: 2,
                }}
              />
            )}
          </button>
          {era2Unlocked ? (
            <button
              type="button"
              className={`hmi-era-btn pressable ${isE2 ? "active" : ""}`}
              title={era3Unlocked ? "后台托管自动运行中（点击可切回查看）" : undefined}
              onClick={() => onChangeEra("era2")}
            >
              <HomeIcon size={13} />
              时代 2 庄园
              {era3Unlocked && (
                <span
                  style={{
                    width: 5,
                    height: 5,
                    borderRadius: "50%",
                    background: "var(--sage-600)",
                    display: "inline-block",
                    marginLeft: 2,
                  }}
                />
              )}
            </button>
          ) : festivalCompleted ? (
            <button
              type="button"
              className="hmi-era-btn pressable"
              style={{ color: "var(--sage-600)", fontWeight: 600 }}
              onClick={(e) => void onCommand({ cmd: "enter_era2" }, "解锁时代 2！", e)}
            >
              <HomeIcon size={13} />
              开启时代 2 ↗
            </button>
          ) : null}
          {era3Unlocked ? (
            <button
              type="button"
              className={`hmi-era-btn pressable ${isE3 ? "active" : ""}`}
              title={era4Unlocked ? "后台托管自动运行中（点击可切回查看）" : undefined}
              onClick={() => onChangeEra("era3")}
            >
              <UsersIcon size={13} />
              时代 3 村庄
              {era4Unlocked && (
                <span
                  style={{
                    width: 5,
                    height: 5,
                    borderRadius: "50%",
                    background: "var(--sage-600)",
                    display: "inline-block",
                    marginLeft: 2,
                  }}
                />
              )}
            </button>
          ) : expoCompleted ? (
            <button
              type="button"
              className="hmi-era-btn pressable"
              style={{ color: "var(--amber-600)", fontWeight: 600 }}
              onClick={(e) => void onCommand({ cmd: "enter_era3" }, "迈入时代 3！", e)}
            >
              <UsersIcon size={13} />
              开启时代 3 ↗
            </button>
          ) : null}
          {era4Unlocked ? (
            <button
              type="button"
              className={`hmi-era-btn pressable ${isE4 ? "active" : ""}`}
              title={era5Unlocked ? "后台托管自动运行中（点击可切回查看）" : undefined}
              onClick={() => onChangeEra("era4")}
            >
              <HomeIcon size={13} />
              时代 4 城镇
              {era5Unlocked && (
                <span
                  style={{
                    width: 5,
                    height: 5,
                    borderRadius: "50%",
                    background: "var(--sage-600)",
                    display: "inline-block",
                    marginLeft: 2,
                  }}
                />
              )}
            </button>
          ) : townCharterCompleted ? (
            <button
              type="button"
              className="hmi-era-btn pressable"
              style={{ color: "var(--amber-600)", fontWeight: 600 }}
              onClick={(e) => void onCommand({ cmd: "enter_era4" }, "迈入时代 4！", e)}
            >
              <HomeIcon size={13} />
              开启时代 4 ↗
            </button>
          ) : null}
          {era5Unlocked ? (
            <button
              type="button"
              className={`hmi-era-btn pressable ${isE5 ? "active" : ""}`}
              title={era6Unlocked ? "后台托管自动运行中（点击可切回查看）" : undefined}
              onClick={() => onChangeEra("era5")}
            >
              <HomeIcon size={13} />
              时代 5 邦国
              {era6Unlocked && (
                <span
                  style={{
                    width: 5,
                    height: 5,
                    borderRadius: "50%",
                    background: "var(--sage-600)",
                    display: "inline-block",
                    marginLeft: 2,
                  }}
                />
              )}
            </button>
          ) : foundingExpoCompleted ? (
            <button
              type="button"
              className="hmi-era-btn pressable"
              style={{ color: "var(--amber-600)", fontWeight: 600 }}
              onClick={(e) => void onCommand({ cmd: "enter_era5" }, "迈入时代 5！", e)}
            >
              <HomeIcon size={13} />
              开启时代 5 ↗
            </button>
          ) : null}
          {era6Unlocked ? (
            <button
              type="button"
              className={`hmi-era-btn pressable ${isE6 ? "active" : ""}`}
              onClick={() => onChangeEra("era6")}
            >
              <SparkIcon size={13} />
              时代 6 文明
            </button>
          ) : electrificationCharterCompleted ? (
            <button
              type="button"
              className="hmi-era-btn pressable"
              style={{ color: "var(--amber-600)", fontWeight: 600 }}
              onClick={(e) => void onCommand({ cmd: "enter_era6" }, "迈入时代 6！", e)}
            >
              <SparkIcon size={13} />
              开启时代 6 ↗
            </button>
          ) : null}
        </div>

        <span className="hmi-env-pill tabular">
          {isE6
            ? `算力 ${hud.era6_flops_display ?? "0"} · 脉冲 ${hud.singularity_pulse ?? 0}/${hud.singularity_pulse_max ?? 400}`
            : isE5
              ? `软实力 ${hud.era5_soft_power_display ?? "0"} · 边疆 ${hud.era5_frontier_stage ?? 0}/100`
            : isE4
              ? `士气 ${hud.era4_morale_pct ?? 120}% · 文化 ${hud.era4_culture_display ?? "0"} · 远征 ${hud.era4_expedition_stage ?? 0}/60`
              : isE3
                ? `士气 ${hud.era3_morale_pct ?? 100}% · 水力 ${hud.era3_hydro_kw ?? 0} kW · 科研 ${hud.era3_science_display ?? "0"}`
                : isE2
                  ? `${hud.era2_nobility_title || "1 级 · 见习庄园主"} · 口碑 ${hud.era2_reputation ?? 0}`
                  : `${hud.season_label} · ${hud.weather_label}`}
        </span>
      </div>

      <div className="hmi-topbar-right">
        {/* Currency KPI */}
        <div className="hmi-kpi-pill tabular">
          <span className="hmi-kpi-label">
            <CoinIcon size={13} />
            {isE6 ? "信用点" : isE5 ? "金镑" : isE4 ? "金币" : isE3 ? "通宝" : isE2 ? "银币" : "铜钱"}
          </span>
          <span className="hmi-kpi-val">
            {isE6 ? hud.global_credits_display ?? "0" : isE5 ? hud.treasury_pounds_display ?? "0" : isE4 ? hud.guild_gold_display ?? "0" : isE3 ? hud.town_coins_display ?? "0" : isE2 ? hud.silver_display ?? "0" : hud.coin_display}
          </span>
          <span className="hmi-kpi-rate">
            +{isE6 ? hud.era6_rate_display ?? "0/s" : isE5 ? hud.era5_rate_display ?? "0/s" : isE4 ? hud.era4_rate_display ?? "0/s" : isE3 ? hud.era3_rate_display ?? "0/s" : isE2 ? hud.era2_rate_display ?? "0/s" : hud.rate_display}
          </span>
        </div>

        {/* Focus & Energy Popover */}
        <div className="hmi-popover-anchor" ref={energyRef}>
          <button
            type="button"
            className={`hmi-top-trigger pressable tabular ${focusPct >= 70 ? "alert" : ""}`}
            onClick={(e) => {
              e.stopPropagation();
              setActivePopover((v) => (v === "energy" ? null : "energy"));
            }}
          >
            <SparkIcon size={13} style={{ color: "var(--amber-600)" }} />
            <span>
              {isE6 ? "脉冲" : isE5 ? "执行力" : isE4 ? "超频" : isE3 ? "干劲" : isE2 ? "匠心" : "精力"} <strong>{energyCur}/{energyMax}</strong>
            </span>
            <span className="hmi-mini-bar" title={`专注槽 ${focusPct}%（${hud.focus_tier_label}）`}>
              <span style={{ width: `${focusPct}%`, background: focusColor(focusPct) }} />
            </span>
            <span style={{ fontSize: 10, color: "var(--ink-muted)" }}>▾</span>
          </button>

          {activePopover === "energy" && (
            <div className="hmi-popover">
              <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 6 }}>
                <strong>
                  专注槽 {focusPct}%（{hud.focus_tier_label}）
                </strong>
                <span className="tabular" style={{ color: "var(--amber-600)", fontWeight: 600 }}>
                  {isE6 ? "奇点脉冲" : isE5 ? "行政执行力" : isE4 ? "超频商机" : isE3 ? "干劲" : isE2 ? "匠心" : "精力"} {energyCur}/{energyMax}
                </span>
              </div>
              <div
                style={{
                  width: "100%",
                  height: 7,
                  borderRadius: 99,
                  background: "var(--bg-subtle)",
                  overflow: "hidden",
                  marginBottom: 8,
                }}
              >
                <div
                  style={{
                    width: `${focusPct}%`,
                    height: "100%",
                    background: focusColor(focusPct),
                  }}
                />
              </div>
              <p className="muted-line" style={{ marginBottom: 10 }}>
                {isE6
                  ? "键鼠活跃 +12%/min，停手 60s 缓冲后 -15%/min 衰减；≥80% 每分钟自动凝结奇点脉冲。"
                  : isE5
                    ? "键鼠活跃 +12%/min，停手 60s 缓冲后 -15%/min 衰减；≥80% 每分钟自动凝结行政执行力。"
                    : isE4
                      ? "键鼠活跃 +12%/min，停手 60s 缓冲后 -15%/min 衰减；≥80% 每分钟自动凝结超频商机。"
                      : isE3
                        ? "键鼠活跃 +12%/min，停手 60s 缓冲后 -15%/min 衰减；≥80% 每分钟自动凝结 3 点干劲。"
                        : isE2
                          ? "键鼠活跃 +12%/min，停手 60s 缓冲后 -15%/min 衰减；≥80% 每分钟自动凝结 2 点匠心。"
                          : "键鼠活跃 +12%/min，停手 60s 缓冲后 -15%/min 衰减；≥80% 每分钟自动凝结 2 点精力。"}
              </p>
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                {isE6 ? (
                  <>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 50}
                      onClick={(e) => {
                        void onCommand({ cmd: "era6_focus_synchronous_warp" }, "同步折跃 +3h", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>奇观与时间线同步折跃 (+3h)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-50</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 45}
                      onClick={(e) => {
                        void onCommand({ cmd: "era6_focus_quantum_overclock" }, "量子超频 ×3", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>量子算力超频冲榜 (20m ×3 零宕机)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-45</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 40}
                      onClick={(e) => {
                        void onCommand({ cmd: "era6_focus_gene_lossless_fusion" }, "基因无损保护", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>基因 100% 无损融合保护</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-40</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 40}
                      onClick={(e) => {
                        void onCommand({ cmd: "era6_focus_orbital_strike" }, "禁区轨道打击", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>禁区轨道打击 (20m 全攻防 +75%)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-40</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 40}
                      onClick={(e) => {
                        void onCommand({ cmd: "era6_focus_decode_signal" }, "异界信号秒译", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>深空异界信号秒译</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-40</strong>
                    </button>
                  </>
                ) : isE5 ? (
                  <>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 40}
                      onClick={(e) => {
                        void onCommand({ cmd: "era5_focus_wonder_rush" }, "奇观督办 +2h", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>奇观与大工程紧急督办 (+2h + 15m×2)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-40</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 35}
                      onClick={(e) => {
                        void onCommand({ cmd: "era5_focus_futures_insider_lock" }, "期货内幕锁盘", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>期货内幕精准锁盘 (10m免手续费)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-35</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30}
                      onClick={(e) => {
                        void onCommand({ cmd: "era5_focus_spy_lightning" }, "特工闪电行动", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>特工零暴露闪电行动 (瞬间结算)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 35}
                      onClick={(e) => {
                        void onCommand({ cmd: "era5_focus_army_barrage" }, "军团饱和炮击", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>军团饱和炮击 (20m全攻防 +60%)</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-35</strong>
                    </button>
                  </>
                ) : isE4 ? (
                  <>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 35}
                      onClick={(e) => {
                        void onCommand({ cmd: "era4_focus_steam_overclock" }, "蒸汽安全超频 ×2", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>全城蒸汽安全超频（15m ×2 免过压）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-35</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30}
                      onClick={(e) => {
                        void onCommand({ cmd: "era4_focus_caravan_warp" }, "八城商队瞬移套利", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>八城商队瞬移套利（即刻结算）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 35}
                      onClick={(e) => {
                        void onCommand({ cmd: "era4_focus_bank_time_warp" }, "银行复利 +4h", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>金融复利时间折跃（金库/债券 +4h）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-35</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 25}
                      onClick={(e) => {
                        void onCommand({ cmd: "era4_focus_expedition_volley" }, "远征火力齐射 +50%", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>远征火力齐射（20m 攻防 +50%）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-25</strong>
                    </button>
                  </>
                ) : isE3 ? (
                  <>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30}
                      onClick={(e) => {
                        void onCommand({ cmd: "era3_focus_overdrive" }, "全村大干快上 ×2", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>全村大干快上（15m 产速 ×2）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 25}
                      onClick={(e) => {
                        void onCommand({ cmd: "era3_focus_science_burst" }, "格物灵感暴击", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>格物灵感暴击（双倍科研爆发）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-25</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30}
                      onClick={(e) => {
                        void onCommand({ cmd: "era3_focus_relic_accelerate" }, "圣物加速 +1", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>远古圣物加速修复（+2h 进度）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 20}
                      onClick={(e) => {
                        void onCommand({ cmd: "era3_focus_militia_inspire" }, "战前鼓舞 +40%", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>战前鼓舞（20m 攻防 +40%）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-20</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 20}
                      onClick={(e) => {
                        void onCommand({ cmd: "era3_focus_gold_forge" }, "百炼暴击 +1", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>百炼暴击（下件必出金装）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-20</strong>
                    </button>
                  </>
                ) : isE2 ? (
                  <>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 25}
                      onClick={(e) => {
                        void onCommand({ cmd: "era2_focus_overdrive" }, "工坊超频 ×2", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>工坊超频（15m 产速 ×2）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-25</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30}
                      onClick={(e) => {
                        void onCommand({ cmd: "era2_focus_cellar_warp" }, "酒窖 +3h", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>酒窖时间折跃（全桶 +3h）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30}
                      onClick={(e) => {
                        void onCommand({ cmd: "era2_focus_shiny_catalyst" }, "异色催化已激活", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>血统异色催化（突变 ×2）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 20}
                      onClick={(e) => {
                        void onCommand({ cmd: "era2_focus_craft_engrave" }, "工艺铭刻 +1", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>储备工艺双词条铭刻次数</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-20</strong>
                    </button>
                  </>
                ) : (
                  <>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 20}
                      onClick={(e) => {
                        void onCommand({ cmd: "activate_focus_overdrive" }, "农忙狂风 ×2", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>农忙狂风（10m 产速 ×2）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-20</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 15}
                      onClick={(e) => {
                        void onCommand({ cmd: "focus_enchant_tools" }, "工具锋利 +25%", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>专注磨刀石（1h 锋利 +25%）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-15</strong>
                    </button>
                    <button
                      type="button"
                      className="btn-plain pressable"
                      style={{ display: "flex", justifyContent: "space-between" }}
                      disabled={energyCur < 30 || drawer.breeding_catalyst_active}
                      onClick={(e) => {
                        void onCommand({ cmd: "catalyze_breeding" }, "育种催化已激活", e);
                        setActivePopover(null);
                      }}
                    >
                      <span>育种变异催化（紫金 ×2）</span>
                      <strong className="tabular" style={{ color: "var(--amber-600)" }}>-30</strong>
                    </button>
                  </>
                )}
              </div>
            </div>
          )}
        </div>

        {/* WorkforcePool Popover */}
        <div className="hmi-popover-anchor" ref={wfRef}>
          <button
            type="button"
            className={`hmi-top-trigger pressable tabular ${wfIdle > 0 ? "alert" : ""}`}
            onClick={(e) => {
              e.stopPropagation();
              setActivePopover((v) => (v === "wf" ? null : "wf"));
            }}
          >
            <UsersIcon size={13} />
            <span>
              {isE6 ? "线程" : isE5 ? "编制" : isE4 ? "市民" : isE3 ? "村民" : isE2 ? "雇工" : "人口"} {wfAlloc}/{wfCap}
            </span>
            {wfIdle > 0 && <span className="hmi-idle-chip">闲 {wfIdle}</span>}
            <span style={{ fontSize: 10, opacity: 0.65 }}>▾</span>
          </button>

          {activePopover === "wf" && (
            <div className="hmi-popover">
              <div style={{ display: "flex", justifyContent: "space-between", marginBottom: 4 }}>
                <strong>{isE6 ? "全球专家与算力线程分布" : isE5 ? "帝国编制 12 工种分布" : isE4 ? "商业城镇 6 工种分布" : isE3 ? "村落 18 职业分布概览" : isE2 ? "庄园雇工分布概览" : "农田人口分布概览"}</strong>
                <span className="tabular" style={{ color: "var(--sage-600)", fontWeight: 600 }}>
                  {wfAlloc}/{wfCap}（闲 {wfIdle}）
                </span>
              </div>
              {isE6 && (
                <div style={{ display: "flex", gap: 4, flexWrap: "wrap", marginBottom: 8 }}>
                  {[
                    ["balanced", "均衡发展"],
                    ["energy_compute", "能源算力极速"],
                    ["agri_research", "农场科研"],
                    ["wonder_expedition", "奇观远征"],
                  ].map(([pid, pname]) => (
                    <button
                      key={pid}
                      type="button"
                      className={`btn-tiny pressable ${era6Overview?.active_preset === pid ? "active" : ""}`}
                      onClick={(e) => void onCommand({ cmd: "apply_era6_workforce_preset", preset_id: pid }, `切换${pname}`, e)}
                    >
                      {pname}
                    </button>
                  ))}
                </div>
              )}
              {isE5 && (
                <div style={{ display: "flex", gap: 4, flexWrap: "wrap", marginBottom: 8 }}>
                  {[
                    ["balanced", "均衡统筹"],
                    ["heavy_ind", "重工基建"],
                    ["frontier_war", "边疆远征"],
                    ["research_ocean", "科研航海"],
                  ].map(([pid, pname]) => (
                    <button
                      key={pid}
                      type="button"
                      className={`btn-tiny pressable ${era5Overview?.active_preset === pid ? "active" : ""}`}
                      onClick={(e) => void onCommand({ cmd: "apply_era5_workforce_preset", preset_id: pid }, `切换${pname}`, e)}
                    >
                      {pname}
                    </button>
                  ))}
                </div>
              )}
              {isE4 && (
                <div style={{ display: "flex", gap: 4, flexWrap: "wrap", marginBottom: 8 }}>
                  {[
                    ["balanced", "均衡流"],
                    ["industrial", "重工流"],
                    ["commerce", "商贸流"],
                    ["expedition", "远征流"],
                  ].map(([pid, pname]) => (
                    <button
                      key={pid}
                      type="button"
                      className={`btn-tiny pressable ${era4Overview?.active_preset === pid ? "active" : ""}`}
                      onClick={(e) => void onCommand({ cmd: "apply_era4_workforce_preset", preset_id: pid }, `切换${pname}`, e)}
                    >
                      {pname}
                    </button>
                  ))}
                </div>
              )}
              {isE3 && (
                <div style={{ display: "flex", gap: 4, flexWrap: "wrap", marginBottom: 8 }}>
                  {[
                    ["balanced", "均衡流"],
                    ["science", "科研流"],
                    ["infra", "基建流"],
                    ["militia", "战备流"],
                  ].map(([pid, pname]) => (
                    <button
                      key={pid}
                      type="button"
                      className={`btn-tiny pressable ${era3Overview?.active_preset === pid ? "active" : ""}`}
                      onClick={(e) => void onCommand({ cmd: "apply_era3_workforce_preset", preset_id: pid }, `切换${pname}`, e)}
                    >
                      {pname}
                    </button>
                  ))}
                </div>
              )}
              <p className="muted-line" style={{ marginBottom: 8 }}>
                无独立人口页，点击任意模块直达就地调配。
              </p>
              <div
                style={{
                  display: "flex",
                  flexDirection: "column",
                  gap: 3,
                  padding: 8,
                  borderRadius: 10,
                  background: "var(--bg-elevated)",
                  border: "1px solid var(--border-hairline)",
                  marginBottom: 10,
                }}
              >
                {wf.allocations.map((a) => {
                  const targetTab = (isE6 ? ERA6_NODE_TAB_MAP : isE5 ? ERA5_NODE_TAB_MAP : isE4 ? ERA4_NODE_TAB_MAP : isE3 ? ERA3_NODE_TAB_MAP : isE2 ? ERA2_NODE_TAB_MAP : ERA1_NODE_TAB_MAP)[a.node_id];
                  return (
                    <button
                      key={a.node_id}
                      type="button"
                      className="l2-ev-link"
                      style={{ justifyContent: "space-between" }}
                      onClick={() => {
                        if (targetTab) {
                          onJumpTab(eraMode, targetTab);
                          setActivePopover(null);
                        }
                      }}
                    >
                      <span style={{ color: "var(--ink-secondary)" }}>{a.label}</span>
                      <span className="tabular" style={{ fontWeight: 600 }}>
                        {a.allocated} 人{" "}
                        {targetTab && <span style={{ color: "var(--blue-600)" }}>→</span>}
                      </span>
                    </button>
                  );
                })}
              </div>
              <div style={{ display: "flex", gap: 6 }}>
                {wf.next_housing_name && wf.next_housing_cost != null && (
                  <button
                    type="button"
                    className="btn-primary-hmi pressable"
                    style={{ flex: 1 }}
                    onClick={(e) => {
                      void onCommand(
                        { cmd: isE3 ? "upgrade_era3_housing" : isE2 ? "upgrade_era2_dorm" : "upgrade_housing" },
                        `扩建${wf.next_housing_name}`,
                        e
                      );
                    }}
                  >
                    扩建{wf.next_housing_name} ({wf.next_housing_cost})
                  </button>
                )}
                <button
                  type="button"
                  className="btn-plain pressable"
                  disabled={wfAlloc === 0}
                  onClick={(e) => {
                    void onCommand(
                      { cmd: isE6 ? "reclaim_era6_idle_workforce" : isE5 ? "reclaim_era5_idle_workforce" : isE4 ? "reclaim_era4_idle_workforce" : isE3 ? "reclaim_era3_idle_workforce" : isE2 ? "reclaim_era2_idle_workforce" : "reclaim_idle_workforce" },
                      "已召回全部人力",
                      e
                    );
                  }}
                >
                  一键召回
                </button>
              </div>
            </div>
          )}
        </div>

        {/* Cross-Era Synergy Overview Card */}
        <div className="hmi-pop-anchor" ref={synergyRef}>
          <button
            type="button"
            className="hmi-top-trigger pressable"
            title="只读查看跨时代反哺链路（厩肥/蒸汽化肥/石化复合肥/基因作物/博物院与传家宝共鸣）"
            onClick={(e) => {
              e.stopPropagation();
              setActivePopover((v) => (v === "synergy" ? null : "synergy"));
            }}
          >
            <SproutIcon size={13} />
            <span>反哺链路</span>
          </button>
          {activePopover === "synergy" && (
            <div className="hmi-popover" style={{ width: 320 }}>
              <div className="hmi-pop-title">
                <span>跨时代反哺链路（只读总览）</span>
                <span className="tabular" style={{ color: "var(--sage-600)" }}>
                  {era6Unlocked ? "Era 1–6" : era5Unlocked ? "Era 1–5" : era4Unlocked ? "Era 1–4" : era2Unlocked ? "Era 1–2" : "Era 1"}
                </span>
              </div>
              <div style={{ display: "flex", flexDirection: "column", gap: 6, fontSize: 12 }}>
                <div className="hmi-synergy-row">
                  <span>Era 2 厩肥 → Era 1 农田</span>
                  <strong className="tabular" style={{ color: era2Unlocked ? "var(--sage-600)" : "var(--ink-muted)" }}>
                    {era2Unlocked ? "+30%" : "未解锁"}
                  </strong>
                </div>
                <div className="hmi-synergy-row">
                  <span>Era 4 蒸汽化肥 → 农牧产线</span>
                  <strong className="tabular" style={{ color: era4Unlocked ? "var(--sage-600)" : "var(--ink-muted)" }}>
                    {era4Unlocked ? "×10" : "未解锁"}
                  </strong>
                </div>
                <div className="hmi-synergy-row">
                  <span>Era 5 石化复合肥 → 全农牧</span>
                  <strong className="tabular" style={{ color: era5Unlocked ? "var(--sage-600)" : "var(--ink-muted)" }}>
                    {era5Unlocked ? "×20" : "未解锁"}
                  </strong>
                </div>
                <div className="hmi-synergy-row">
                  <span>Era 6 基因作物 → Era 2 牧场</span>
                  <strong className="tabular" style={{ color: era6Unlocked ? "var(--sage-600)" : "var(--ink-muted)" }}>
                    {era6Unlocked ? "×5" : "未解锁"}
                  </strong>
                </div>
                <div className="hmi-synergy-row">
                  <span>博物院软实力 · 传家宝共鸣</span>
                  <strong className="tabular" style={{ color: "var(--amber-600)" }}>
                    {era5Unlocked ? `${hud.era5_soft_power_display ?? "0"}` : "待启"} ·{" "}
                    {heirloomPanel ? `${heirloomPanel.active_resonance_count}组 (+${heirloomPanel.warm_bonus_pct}%)` : "已封存共鸣"}
                  </strong>
                </div>
              </div>
            </div>
          )}
        </div>

        {/* Sandglass */}
        <button
          type="button"
          className="hmi-top-trigger sandglass pressable tabular"
          disabled={drawer.offline_flux_secs < 60}
          onClick={(e) => {
            void onCommand({ cmd: "consume_offline_flux", secs: 300 }, "沙漏 +5m", e);
          }}
        >
          <HourglassIcon size={13} />
          <span>5m ({sandglassMins}m)</span>
        </button>

        {/* Theme Toggle */}
        <button
          type="button"
          className="hmi-top-trigger pressable"
          title="切换日间宣纸 / 护眼暗灰主题"
          onClick={onToggleTheme}
        >
          {themeDim ? <SunIcon size={13} /> : <MoonIcon size={13} />}
          <span>{themeDim ? "宣纸" : "暗灰"}</span>
        </button>
      </div>
    </header>
  );
}
