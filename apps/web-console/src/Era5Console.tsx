import { useState } from "react";
import type {
  Era5CabinetPolicyPanelDto,
  Era5CompendiumPanelDto,
  Era5DiplomacyMuseumPanelDto,
  Era5FrontierPanelDto,
  Era5FuturesWarehousePanelDto,
  Era5HeavyIndustryPanelDto,
  Era5OceanVoyagePanelDto,
  Era5OverviewPanelDto,
  Era5ProvincesPanelDto,
  Era5RailwaysGovernorsPanelDto,
  Era5TechPanelDto,
  Era5WondersPanelDto,
  HeirloomChroniclePanelDto,
} from "./tauriBridge";
import { HelpTip } from "./components/hmi/HelpTip";
import { InPlaceWorkforceBar } from "./components/hmi/InPlaceWorkforceBar";
import { MicroGuideStrip } from "./components/hmi/MicroGuideStrip";
import { ConfirmButton } from "./components/hmi/ConfirmButton";
import { CompendiumShell } from "./components/hmi/CompendiumShell";
import { UnifiedTechFilterBar } from "./components/hmi/UnifiedTechFilterBar";

export type Era5TabId =
  | "provinces"
  | "heavy_industry"
  | "railways_governors"
  | "wonders"
  | "imperial_warehouse"
  | "cabinet_policy"
  | "frontier"
  | "diplomacy_museum"
  | "ocean_voyage"
  | "e5_tech"
  | "e5_compendium";

interface Era5ConsoleProps {
  activeTab: Era5TabId;
  overview: Era5OverviewPanelDto | null;
  provinces: Era5ProvincesPanelDto | null;
  futuresWarehouse: Era5FuturesWarehousePanelDto | null;
  heavyIndustry: Era5HeavyIndustryPanelDto | null;
  railwaysGovernors: Era5RailwaysGovernorsPanelDto | null;
  cabinetPolicy: Era5CabinetPolicyPanelDto | null;
  diplomacyMuseum: Era5DiplomacyMuseumPanelDto | null;
  oceanVoyage: Era5OceanVoyagePanelDto | null;
  frontier: Era5FrontierPanelDto | null;
  wonders: Era5WondersPanelDto | null;
  tech: Era5TechPanelDto | null;
  compendium: Era5CompendiumPanelDto | null;
  heirloomPanel: HeirloomChroniclePanelDto | null;
  onRefreshHeirloom: () => void;
  onCommand: (
    cmd: Record<string, unknown>,
    floatText?: string,
    evt?: React.MouseEvent,
  ) => Promise<unknown> | void;
}

export function Era5Console({
  activeTab,
  overview,
  provinces,
  futuresWarehouse,
  heavyIndustry,
  railwaysGovernors,
  cabinetPolicy,
  diplomacyMuseum,
  oceanVoyage,
  frontier,
  wonders,
  tech,
  compendium,
  heirloomPanel,
  onRefreshHeirloom,
  onCommand,
}: Era5ConsoleProps) {
  const [futuresLeverage, setFuturesLeverage] = useState(2);
  const [futuresMargin, setFuturesMargin] = useState("500");
  const [quantContract, setQuantContract] = useState("fut_wheat");
  const [quantBuyPct, setQuantBuyPct] = useState("95");
  const [quantSellPct, setQuantSellPct] = useState("108");
  const [policyCategory, setPolicyCategory] = useState("all");
  const [compCategory, setCompCategory] = useState("all");
  const [selectedSpyMission, setSelectedSpyMission] = useState("spy_steal_blueprint");
  const [selectedSpyTarget, setSelectedSpyTarget] = useState("nei_maritime");
  const [selectedSeaId, setSelectedSeaId] = useState("sea_emerald");
  const [techBranch, setTechBranch] = useState("all");
  const [techHideUnlocked, setTechHideUnlocked] = useState(false);
  const [compSubView, setCompSubView] = useState<"compendium" | "heirloom">("compendium");

  if (!overview?.unlocked) {
    return (
      <div className="panel-card">
        <h3>时代 5：铁血邦国（未解锁）</h3>
        <p className="muted">
          需先完成时代 4【万商云集博览会与立国玉玺】，即可按 1000:1 兑换启动国库金镑迈入时代 5。
        </p>
      </div>
    );
  }

  const wfIdle = overview.workforce.idle_count;

  return (
    <div className="era-console-stack">
      {activeTab === "provinces" && provinces && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="era5_provinces"
            steps={[
              {
                label: "在下方行省卡片分配「帝国编制」",
                done: overview.workforce.allocated_total > 0,
              },
              {
                label: "升级丰饶大平原或赤道雨林至 2 阶",
                done: provinces.provinces.some((p) => p.unlocked && p.tier >= 2),
              },
              {
                label: "点击「一键收获六省产出」",
                done: overview.era5_earned_display !== "0",
              },
            ]}
          />
          <div className="panel-header-row">
            <h3>
              六大生态行省（{provinces.opened_count}/{provinces.total_count}）
              <HelpTip text="开局默认开拓丰饶大平原与赤道雨林，后四省校验非消耗性能力锁。建成行省配套防灾设施可永久消除环境减产 Debuff。" />
            </h3>
            <div className="row-actions">
              <span className="pill">
                极光科研加成 +{provinces.active_research_bonus_pct}%
              </span>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "harvest_era5_provinces" }, "+金镑", e)}
              >
                一键收获（待领 {provinces.total_pending_pounds.toFixed(0)}）
              </button>
            </div>
          </div>

          <div className="grid-2">
            {provinces.provinces.map((p) => (
              <div key={p.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {p.name} {p.unlocked ? `· ${p.tier}/${p.max_tier}阶` : "· 未开拓"}
                  </strong>
                  <span className="muted">{p.climate}</span>
                </div>
                {p.unlocked ? (
                  <>
                    <div className="muted">
                      待收金镑 {p.accumulated_pounds.toFixed(0)} · 环境：
                      {p.debuff_active
                        ? `${p.debuff_name} (-${p.debuff_penalty_pct}%)`
                        : "已防灾 / 无减产"}
                      {p.research_bonus_pct > 0 ? ` · 科研 +${p.research_bonus_pct}%` : ""}
                    </div>
                    <InPlaceWorkforceBar
                      nodeId={p.profession_id}
                      label="行省编制"
                      era="era5"
                      workforce={overview.workforce}
                      onCommand={onCommand}
                    />
                    <div className="row-actions">
                      {p.next_upgrade_cost != null && (
                        <button className="btn-secondary"
                          onClick={(e) =>
                            onCommand(
                              { cmd: "upgrade_era5_province", province_id: p.id },
                              "升阶",
                              e,
                            )
                          }
                        >
                          升至 {p.tier + 1} 阶（{p.next_upgrade_cost.toLocaleString()} 金镑）
                        </button>
                      )}
                      {!p.counter_facility_built && (
                        <button className="btn-secondary"
                          onClick={(e) =>
                            onCommand(
                              { cmd: "build_era5_province_facility", province_id: p.id },
                              "防灾竣工",
                              e,
                            )
                          }
                        >
                          建{p.counter_facility_name}（{p.counter_facility_cost.toLocaleString()}）
                        </button>
                      )}
                    </div>
                  </>
                ) : (
                  <div className="row-actions">
                    <span className="muted">能力锁：{p.unlock_gate_desc}</span>
                    <button className="btn-secondary"
                      disabled={!p.can_open}
                      title={!p.can_open ? `未解锁：${p.unlock_gate_desc}` : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "open_era5_province", province_id: p.id }, "开拓", e)
                      }
                    >
                      开拓行省（{p.open_cost_pounds.toLocaleString()} 金镑）
                    </button>
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "imperial_warehouse" && futuresWarehouse && (
        <div className="era-console-stack">
          <div className="panel-card">
            <div className="panel-header-row">
              <h3>
                帝国大仓一页统管（共 {futuresWarehouse.total_warehouse_items} 件）
                <HelpTip text="统一聚合六省特产与重工成品。勾选自动锁留会保留 5 件原料；饱和度低于 60% 标红滞销时暂不卖出，等待行情周期自动回升。" />
              </h3>
              <div className="row-actions">
                <label className="checkbox-inline">
                  <input
                    type="checkbox"
                    checked={futuresWarehouse.auto_lock_materials}
                    onChange={(e) =>
                      onCommand({
                        cmd: "set_era5_warehouse_auto_lock",
                        enabled: e.target.checked,
                      })
                    }
                  />
                  自动锁留 5 件原料
                </label>
                <button
                  className="btn-primary"
                  onClick={(e) => onCommand({ cmd: "sell_all_era5_overflow" }, "+金镑", e)}
                >
                  一键卖溢出品（约 {futuresWarehouse.overflow_sell_pounds.toFixed(0)} 金镑）
                </button>
              </div>
            </div>
            <div className="table-scroll">
              <table className="compact-table">
                <thead>
                  <tr>
                    <th>物资</th>
                    <th>库存</th>
                    <th>单价</th>
                    <th>饱和度</th>
                    <th>可售</th>
                  </tr>
                </thead>
                <tbody>
                  {futuresWarehouse.warehouse_items.map((it) => (
                    <tr key={it.item_id}>
                      <td>{it.name}</td>
                      <td>{it.quantity}</td>
                      <td>{it.unit_price_pounds}</td>
                      <td className={it.sluggish ? "text-danger" : ""}>
                        {it.saturation_pct}%{it.sluggish ? " (滞销)" : ""}
                      </td>
                      <td>{it.sellable_qty}</td>
                    </tr>
                  ))}
                  {futuresWarehouse.warehouse_items.length === 0 && (
                    <tr>
                      <td colSpan={5} className="muted">
                        暂无行省特产或重工成品入库
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
          </div>

          <div className="panel-card">
            <div className="panel-header-row">
              <h3>
                大宗商品期货终端（第 {futuresWarehouse.quote_epoch} 期 · {futuresWarehouse.next_quote_in_secs}s 后刷新）
                <HelpTip text="保证金返还不计入时代 5 新增收入，仅净盈利计入。消耗 35 点行政执行力可开启 10 分钟内幕精准锁盘（免手续费且免疫爆仓）。" />
              </h3>
              <div className="row-actions">
                <button className="btn-secondary"
                  onClick={(e) =>
                    onCommand({ cmd: "era5_focus_futures_insider_lock" }, "锁盘10m", e)
                  }
                >
                  内幕锁盘（35 执行力 · 剩 {futuresWarehouse.insider_lock_secs}s）
                </button>
                <label className="inline-input">
                  杠杆
                  <select
                    value={futuresLeverage}
                    onChange={(e) => setFuturesLeverage(Number(e.target.value))}
                  >
                    {[1, 2, 3, 4, 5]
                      .filter((l) => l <= futuresWarehouse.max_allowed_leverage)
                      .map((l) => (
                        <option key={l} value={l}>
                          {l}x
                        </option>
                      ))}
                  </select>
                </label>
                <label className="inline-input">
                  保证金
                  <input
                    type="number"
                    value={futuresMargin}
                    onChange={(e) => setFuturesMargin(e.target.value)}
                    style={{ width: 88 }}
                  />
                </label>
              </div>
            </div>
            <div className="grid-2">
              {futuresWarehouse.contracts.map((c) => (
                <div key={c.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {c.name} (T{c.tier})
                    </strong>
                    <span>
                      现价 {c.current_price.toFixed(1)}
                      {c.direction_hint != null
                        ? c.direction_hint > 0
                          ? " 📈"
                          : " 📉"
                        : ""}
                    </span>
                  </div>
                  <div className="row-actions">
                    <button className="btn-secondary"
                      disabled={!c.unlocked}
                      title={!c.unlocked ? "需先开拓对应行省或解锁该合约" : undefined}
                      onClick={(e) =>
                        onCommand(
                          {
                            cmd: "open_era5_futures",
                            contract_id: c.id,
                            is_long: true,
                            leverage: futuresLeverage,
                            margin_pounds: Number(futuresMargin) || 500,
                            take_profit_pct: 30,
                            stop_loss_pct: 40,
                          },
                          "做多",
                          e,
                        )
                      }
                    >
                      做多
                    </button>
                    <button className="btn-secondary"
                      disabled={!c.unlocked}
                      title={!c.unlocked ? "需先开拓对应行省或解锁该合约" : undefined}
                      onClick={(e) =>
                        onCommand(
                          {
                            cmd: "open_era5_futures",
                            contract_id: c.id,
                            is_long: false,
                            leverage: futuresLeverage,
                            margin_pounds: Number(futuresMargin) || 500,
                            take_profit_pct: 30,
                            stop_loss_pct: 40,
                          },
                          "做空",
                          e,
                        )
                      }
                    >
                      做空
                    </button>
                  </div>
                </div>
              ))}
            </div>
            {futuresWarehouse.positions.length > 0 && (
              <div className="sub-card" style={{ marginTop: 10 }}>
                <strong>当前持仓（{futuresWarehouse.positions.length} 笔）</strong>
                <div className="row-actions" style={{ flexWrap: "wrap", marginTop: 6 }}>
                  {futuresWarehouse.positions.map((pos) => (
                    <ConfirmButton
                      className="btn-secondary"
                      key={pos.id}
                      confirmText={`确认平仓 #${pos.id}？`}
                      onConfirm={(e) =>
                        onCommand({ cmd: "close_era5_futures", position_id: pos.id }, "平仓", e)
                      }
                    >
                      平仓 #{pos.id} {pos.contract_name} ({pos.is_long ? "多" : "空"} {pos.leverage}x · 浮盈{" "}
                      {pos.unrealized_pnl.toFixed(0)})
                    </ConfirmButton>
                  ))}
                </div>
              </div>
            )}
            <div className="sub-card" style={{ marginTop: 10 }}>
              <div className="panel-header-row">
                <strong>
                  IF-THEN 期货网格量化脚本（{futuresWarehouse.quant_rule.enabled ? "运行中" : "已暂停"}）
                </strong>
                <div className="row-actions">
                  <select
                    value={quantContract}
                    onChange={(e) => setQuantContract(e.target.value)}
                  >
                    {futuresWarehouse.contracts.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name}
                      </option>
                    ))}
                  </select>
                  <label className="inline-input">
                    低吸%
                    <input
                      type="number"
                      value={quantBuyPct}
                      onChange={(e) => setQuantBuyPct(e.target.value)}
                      style={{ width: 64 }}
                    />
                  </label>
                  <label className="inline-input">
                    止盈%
                    <input
                      type="number"
                      value={quantSellPct}
                      onChange={(e) => setQuantSellPct(e.target.value)}
                      style={{ width: 64 }}
                    />
                  </label>
                  <button
                    className={futuresWarehouse.quant_rule.enabled ? "btn-secondary" : "btn-primary"}
                    onClick={() =>
                      onCommand({
                        cmd: "set_era5_quant_grid",
                        enabled: !futuresWarehouse.quant_rule.enabled,
                        contract_id: quantContract,
                        buy_below_pct: Number(quantBuyPct) || 95,
                        sell_above_pct: Number(quantSellPct) || 108,
                        margin_per_trade: Number(futuresMargin) || 500,
                        leverage: futuresLeverage,
                      })
                    }
                  >
                    {futuresWarehouse.quant_rule.enabled ? "暂停网格" : "启用网格"}
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      )}

      {activeTab === "heavy_industry" && heavyIndustry && (
        <div className="panel-card">
          <div className="panel-header-row">
            <h3>
              石化与稀金属重工（累计 {heavyIndustry.total_heavy_batches} 批 · 军工 {heavyIndustry.ordnance_sets_produced} 套）
              <HelpTip text="石化炼油生产《现代复合化肥合成》后，时代 1 农田产率自动再 ×20！每条产线可扩展至 3 条并行队列。" />
            </h3>
            <span className="pill">
              时代 1 农田化肥反哺：×{heavyIndustry.era1_farm_feedback_mult}
            </span>
          </div>
          <InPlaceWorkforceBar
            nodeId="prof_heavy_industry"
            label="重工编制"
            era="era5"
            workforce={overview.workforce}
            onCommand={onCommand}
          />
          <div className="era-console-stack" style={{ marginTop: 10 }}>
            {heavyIndustry.lines.map((line) => (
              <div key={line.line_id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {line.line_name}（队列 {line.queues}/{line.max_queues} · 累计 {line.total_batches} 批）
                  </strong>
                  {line.next_queue_cost != null && (
                    <button className="btn-secondary"
                      onClick={(e) =>
                        onCommand(
                          { cmd: "upgrade_era5_industry_queues", line_id: line.line_id },
                          "+队列",
                          e,
                        )
                      }
                    >
                      扩建第 {line.queues + 1} 队列（{line.next_queue_cost.toLocaleString()} 金镑）
                    </button>
                  )}
                </div>
                {line.active_recipe_ids.map((rid, qIdx) => (
                  <div key={qIdx} className="panel-header-row" style={{ marginTop: 6 }}>
                    <span>
                      槽位 #{qIdx + 1} ({(line.progress_pcts[qIdx] ?? 0).toFixed(0)}%)
                    </span>
                    <select
                      value={rid}
                      onChange={(e) =>
                        onCommand({
                          cmd: "set_era5_industry_recipe",
                          line_id: line.line_id,
                          queue_idx: qIdx,
                          recipe_id: e.target.value,
                        })
                      }
                    >
                      {line.recipes.map((r) => (
                        <option key={r.id} value={r.id}>
                          {r.name} ({r.duration_secs}s · 产值 {r.output_value_pounds})
                        </option>
                      ))}
                    </select>
                  </div>
                ))}
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "railways_governors" && railwaysGovernors && (
        <div className="era-console-stack">
          <div className="panel-card">
            <div className="panel-header-row">
              <h3>
                跨省蒸汽铁路网（{railwaysGovernors.built_railways_count}/{railwaysGovernors.total_railways_count}）
                <HelpTip text="每贯通一条铁路增加 +15 帝国编制上限；全 12 条贯通激活零损耗全国调拨 (+50%)。" />
              </h3>
              <span className="pill">
                物流总倍率 ×{railwaysGovernors.logistics_output_mult.toFixed(2)}
              </span>
            </div>
            <InPlaceWorkforceBar
              nodeId="prof_railways"
              label="铁路调度编制"
              era="era5"
              workforce={overview.workforce}
              onCommand={onCommand}
            />
            <div className="grid-2" style={{ marginTop: 10 }}>
              {railwaysGovernors.railways.map((r) => (
                <div key={r.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{r.name}</strong>
                    {r.built ? (
                      <span className="pill">已贯通 +{r.throughput_bonus_pct}%</span>
                    ) : (
                      <button className="btn-secondary"
                        onClick={(e) =>
                          onCommand({ cmd: "build_era5_railway", railway_id: r.id }, "贯通", e)
                        }
                      >
                        铺设（{r.cost_pounds.toLocaleString()}）
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
            <h4 style={{ marginTop: 12 }}>8 种专列编组（{railwaysGovernors.owned_trains_count}/8）</h4>
            <div className="row-actions" style={{ flexWrap: "wrap" }}>
              {railwaysGovernors.trains.map((t) => (
                <button className="btn-secondary"
                  key={t.id}
                  disabled={t.owned}
                  title={t.owned ? "已购置该专列" : undefined}
                  onClick={(e) => onCommand({ cmd: "buy_era5_train", train_id: t.id }, "购置专列", e)}
                >
                  {t.name} {t.owned ? "✓" : `(${t.cost_pounds.toLocaleString()})`}
                </button>
              ))}
            </div>
          </div>

          <div className="panel-card">
            <h3>行省总督 AI 托管（workforce_cost: 0）</h3>
            <div className="grid-2">
              {(provinces?.provinces ?? []).map((p) => (
                <div key={p.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{p.name}</strong>
                    <select
                      disabled={!p.unlocked}
                      value={railwaysGovernors.province_governors[p.id] ?? ""}
                      onChange={(e) => {
                        if (e.target.value) {
                          onCommand({
                            cmd: "assign_era5_governor",
                            province_id: p.id,
                            template_id: e.target.value,
                          });
                        }
                      }}
                    >
                      <option value="">-- 未委任总督 --</option>
                      {railwaysGovernors.governor_templates.map((g) => (
                        <option key={g.id} value={g.id}>
                          {g.name} (产出+{g.output_bonus_pct}%)
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {activeTab === "cabinet_policy" && cabinetPolicy && (
        <div className="era-console-stack">
          <div className="panel-card">
            <div className="panel-header-row">
              <h3>
                国家政体与国策（{cabinetPolicy.active_policy_count}/{cabinetPolicy.max_policy_slots} 槽 · 全局倍率 ×{cabinetPolicy.global_output_mult.toFixed(2)}）
              </h3>
              <div className="row-actions">
                {[0, 1, 2].map((slot) => (
                  <button className="btn-secondary"
                    key={slot}
                    onClick={() =>
                      onCommand({
                        cmd: "save_era5_regime_preset",
                        slot,
                        name: `方案${slot + 1}`,
                      })
                    }
                  >
                    存预设{slot + 1}
                  </button>
                ))}
                {cabinetPolicy.presets.map((pr) => (
                  <button
                    key={pr.slot}
                    className="btn-primary"
                    onClick={() => onCommand({ cmd: "apply_era5_regime_preset", slot: pr.slot })}
                  >
                    切:{pr.name}
                  </button>
                ))}
              </div>
            </div>
            <div className="grid-2">
              {cabinetPolicy.regimes.map((r) => (
                <div key={r.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{r.name}</strong>
                    <button className="btn-secondary"
                      disabled={r.active}
                      title={r.active ? "当前已处于该政体" : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "switch_era5_regime", regime_id: r.id }, r.name, e)
                      }
                    >
                      {r.active ? "执政中" : "切换政体"}
                    </button>
                  </div>
                  <div className="muted">{r.desc}</div>
                </div>
              ))}
            </div>
            <div className="panel-header-row" style={{ marginTop: 12 }}>
              <h4>48 项国家国策</h4>
              <select value={policyCategory} onChange={(e) => setPolicyCategory(e.target.value)}>
                <option value="all">全部分类 (48)</option>
                <option value="fiscal">财政税制</option>
                <option value="industry">重工补贴</option>
                <option value="colonial">远洋殖民</option>
                <option value="military">全民兵役</option>
                <option value="academy">学术自由</option>
                <option value="security">秘密警察</option>
                <option value="agri">农业机械化</option>
                <option value="culture">博物外交</option>
              </select>
            </div>
            <div className="row-actions" style={{ flexWrap: "wrap" }}>
              {cabinetPolicy.policies
                .filter((pol) => policyCategory === "all" || pol.category === policyCategory)
                .map((pol) => (
                <button className="btn-secondary"
                  key={pol.id}
                  onClick={(e) => {
                    if (!pol.unlocked) {
                      onCommand({ cmd: "unlock_era5_policy", policy_id: pol.id }, "解锁国策", e);
                    } else {
                      onCommand({
                        cmd: "equip_era5_policy",
                        policy_id: pol.id,
                        equip: !pol.equipped,
                      });
                    }
                  }}
                >
                  {pol.name} {pol.equipped ? "★" : pol.unlocked ? "(装配)" : `(${pol.soft_power_cost}软实力)`}
                </button>
              ))}
            </div>
          </div>

          <div className="panel-card">
            <h3>
              六部内阁 24 名士（0 编制 · 已激活羁绊 {cabinetPolicy.active_synergies_count}/20）
            </h3>
            <div className="grid-2">
              {cabinetPolicy.notables.map((n) => (
                <div key={n.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>
                      {n.name} ({n.ministry})
                    </strong>
                    {!n.hired ? (
                      <button className="btn-secondary"
                        onClick={(e) =>
                          onCommand({ cmd: "hire_era5_notable", notable_id: n.id }, "招募", e)
                        }
                      >
                        招募（{n.hire_cost_pounds.toLocaleString()}）
                      </button>
                    ) : (
                      <button className="btn-secondary"
                        disabled={n.appointed}
                        title={n.appointed ? "该名士已委任内阁职位" : undefined}
                        onClick={(e) =>
                          onCommand(
                            {
                              cmd: "appoint_era5_minister",
                              ministry: n.ministry,
                              notable_id: n.id,
                            },
                            "入阁",
                            e,
                          )
                        }
                      >
                        {n.appointed ? "在任大臣" : "委任入阁"}
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {activeTab === "diplomacy_museum" && diplomacyMuseum && (
        <div className="era-console-stack">
          <MicroGuideStrip
            guideKey="e5_diplomacy"
            steps={[
              { label: "派遣使节或签署关税/留学协议", done: diplomacyMuseum.neighbors.some((n) => n.tariff_pact || n.student_exchange) },
              { label: "完成至少 1 次暗战任务", done: diplomacyMuseum.completed_spy_missions > 0 },
              { label: "和平同化邻邦或策展博物院", done: diplomacyMuseum.assimilated_neighbors_count > 0 },
            ]}
          />
          <div className="panel-card">
            <div className="panel-header-row">
              <h3>
                六国地缘外交与和平同化（已同化 {diplomacyMuseum.assimilated_neighbors_count}/6）
              </h3>
              <span className="pill">
                已完成暗战 {diplomacyMuseum.completed_spy_missions} 次 · 内幕 {diplomacyMuseum.futures_insider_steals}
              </span>
            </div>
            <InPlaceWorkforceBar
              nodeId="prof_intelligence"
              label="外务与特工编制"
              era="era5"
              workforce={overview.workforce}
              onCommand={onCommand}
            />
            <div className="grid-2" style={{ marginTop: 10 }}>
              {diplomacyMuseum.neighbors.map((nei) => (
                <div key={nei.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{nei.name}</strong>
                    <span>
                      好感 {nei.affinity}/100 {nei.assimilated ? "· 已和平朝贡" : ""}
                    </span>
                  </div>
                  <div className="muted">
                    同化软实力门槛 {nei.assimilation_soft_power} · 朝贡 +{nei.tribute_pounds_per_sec}/s
                  </div>
                  <div className="row-actions">
                    <button className="btn-secondary"
                      onClick={(e) =>
                        onCommand({
                          cmd: "era5_diplomacy_action",
                          neighbor_id: nei.id,
                          action: "envoy",
                        }, "+好感", e)
                      }
                    >
                      派使节
                    </button>
                    <button className="btn-secondary"
                      disabled={nei.tariff_pact}
                      title={nei.tariff_pact ? "已签署关税互惠协议" : undefined}
                      onClick={() =>
                        onCommand({
                          cmd: "era5_diplomacy_action",
                          neighbor_id: nei.id,
                          action: "tariff",
                        })
                      }
                    >
                      {nei.tariff_pact ? "关税✓" : "关税同盟"}
                    </button>
                    <button className="btn-secondary"
                      disabled={nei.student_exchange}
                      title={nei.student_exchange ? "已派遣留学生" : undefined}
                      onClick={() =>
                        onCommand({
                          cmd: "era5_diplomacy_action",
                          neighbor_id: nei.id,
                          action: "students",
                        })
                      }
                    >
                      {nei.student_exchange ? "留学✓" : "留学互换"}
                    </button>
                    <button className="btn-secondary"
                      disabled={nei.assimilated}
                      title={nei.assimilated ? "该邻邦已完成文化同化" : undefined}
                      onClick={(e) =>
                        onCommand(
                          {
                            cmd: "era5_diplomacy_action",
                            neighbor_id: nei.id,
                            action: "assimilate",
                          },
                          "和平同化",
                          e,
                        )
                      }
                    >
                      和平同化
                    </button>
                  </div>
                </div>
              ))}
            </div>
            <div className="sub-card" style={{ marginTop: 10 }}>
              <div className="panel-header-row">
                <strong>情报间谍网（在潜 {diplomacyMuseum.active_spy_missions.length} 组）</strong>
                <button className="btn-secondary"
                  onClick={(e) => onCommand({ cmd: "era5_focus_spy_lightning" }, "闪电行动", e)}
                >
                  特工闪电行动（30 执行力 · 零暴露秒结）
                </button>
              </div>
              <div className="row-actions" style={{ marginTop: 6 }}>
                <select
                  value={selectedSpyMission}
                  onChange={(e) => setSelectedSpyMission(e.target.value)}
                >
                  {diplomacyMuseum.spy_missions.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name} ({m.cost_pounds}镑)
                    </option>
                  ))}
                </select>
                <select
                  value={selectedSpyTarget}
                  onChange={(e) => setSelectedSpyTarget(e.target.value)}
                >
                  {diplomacyMuseum.neighbors.map((n) => (
                    <option key={n.id} value={n.id}>
                      {n.name}
                    </option>
                  ))}
                </select>
                <button className="btn-secondary"
                  onClick={(e) =>
                    onCommand(
                      {
                        cmd: "start_era5_spy_mission",
                        mission_id: selectedSpyMission,
                        neighbor_id: selectedSpyTarget,
                      },
                      "派遣特工",
                      e,
                    )
                  }
                >
                  派遣潜伏
                </button>
              </div>
            </div>
          </div>

          <div className="panel-card">
            <h3>
              国家博物院 8 大展馆（已策展 {diplomacyMuseum.displayed_wings_count}/8）
            </h3>
            <div className="grid-2">
              {diplomacyMuseum.museum_wings.map((w) => (
                <div key={w.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{w.name}</strong>
                    <button className="btn-secondary"
                      disabled={w.displayed}
                      title={w.displayed ? "该展馆已策展陈列" : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "display_era5_museum_wing", wing_id: w.id }, "策展", e)
                      }
                    >
                      {w.displayed ? `开放中 (+${w.soft_power_per_sec.toFixed(1)}/s)` : "策展陈列"}
                    </button>
                  </div>
                  <div className="muted">
                    藏品来源 {w.source_era} · 当前陈列数 {w.item_count}
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {activeTab === "ocean_voyage" && oceanVoyage && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="e5_voyage"
            steps={[
              { label: "建造至少 1 艘远洋舰船", done: oceanVoyage.ships.some((s) => s.owned_count > 0) },
              { label: "派遣舰队远洋探索", done: oceanVoyage.active_fleets_count > 0 || oceanVoyage.discovered_islands_count > 0 },
              { label: "发现首座奇遇岛屿", done: oceanVoyage.discovered_islands_count > 0 },
            ]}
          />
          <div className="panel-header-row">
            <h3>
              大航海远洋舰队（奇遇岛 {oceanVoyage.discovered_islands_count}/{oceanVoyage.total_islands_count} · 在航 {oceanVoyage.active_fleets_count}/{oceanVoyage.max_fleets}）
            </h3>
            <div className="row-actions">
              <button className="btn-secondary" onClick={(e) => onCommand({ cmd: "era5_focus_fleet_surge" }, "急航减半", e)}>
                远洋急航（35 执行力）
              </button>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "collect_era5_voyage_rewards" }, "+金镑", e)}
              >
                领远洋收益（{oceanVoyage.pending_voyage_pounds.toFixed(0)}）
              </button>
            </div>
          </div>
          <InPlaceWorkforceBar
            nodeId="prof_ocean_fleet"
            label="远洋舰队编制"
            era="era5"
            workforce={overview.workforce}
            onCommand={onCommand}
          />
          <div className="row-actions" style={{ marginTop: 10 }}>
            <label className="inline-input">
              目标海域
              <select value={selectedSeaId} onChange={(e) => setSelectedSeaId(e.target.value)}>
                {oceanVoyage.seas.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name} (战力≥{s.min_power} · {s.discovered_islands_in_sea}/{s.total_islands_in_sea}岛)
                  </option>
                ))}
              </select>
            </label>
          </div>
          <div className="grid-2" style={{ marginTop: 10 }}>
            {oceanVoyage.ships.map((s) => (
              <div key={s.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {s.name} ×{s.owned_count}
                  </strong>
                  <span>战力 {s.power} · 航速 {s.speed}x</span>
                </div>
                <div className="row-actions">
                  <button className="btn-secondary"
                    onClick={(e) =>
                      onCommand({ cmd: "build_era5_ship", ship_id: s.id }, "下水", e)
                    }
                  >
                    建造（{s.cost_pounds.toLocaleString()}）
                  </button>
                  <button className="btn-secondary"
                    disabled={s.owned_count === 0}
                    title={s.owned_count === 0 ? "尚未建造该型舰船" : undefined}
                    onClick={(e) =>
                      onCommand(
                        { cmd: "dispatch_era5_fleet", ship_id: s.id, sea_id: selectedSeaId },
                        "启航",
                        e,
                      )
                    }
                  >
                    派遣启航
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "frontier" && frontier && (
        <div className="panel-card">
          <MicroGuideStrip
            guideKey="e5_frontier"
            steps={[
              { label: "编组边疆军团兵种", done: frontier.current_army_power > 0 },
              { label: "通关边疆第 1 关", done: frontier.max_stage_cleared >= 1 },
              { label: "冲刺百关获取统一徽章", done: frontier.max_stage_cleared >= 100 },
            ]}
          />
          <div className="panel-header-row">
            <h3>
              百关铁血边疆（第 {frontier.current_stage}/100 关 · 最高 {frontier.max_stage_cleared} 关）
              <HelpTip text="战败由野战医疗纵队无损瞬回，绝不损毁装备。第 100 关首通掉落【帝国统一徽章】。" />
            </h3>
            <div className="row-actions">
              <button className="btn-secondary"
                onClick={() =>
                  onCommand({
                    cmd: "toggle_era5_frontier_push",
                    enabled: !frontier.frontier_auto_push,
                  })
                }
              >
                {frontier.frontier_auto_push ? "暂停推关" : "开启自动推关"}
              </button>
              <button className="btn-secondary"
                onClick={(e) => onCommand({ cmd: "era5_focus_army_barrage" }, "饱和炮击", e)}
              >
                饱和炮击（35 执行力 · +60%）
              </button>
              <button
                className="btn-primary"
                onClick={(e) => onCommand({ cmd: "collect_era5_frontier_rewards" }, "+战利品", e)}
              >
                领战利品（{frontier.pending_frontier_pounds.toFixed(0)}）
              </button>
            </div>
          </div>
          <div className="muted" style={{ marginBottom: 8 }}>
            战区：{frontier.active_theater_name}（Boss：{frontier.active_boss_name}） · 我方战力{" "}
            {frontier.current_army_power.toFixed(0)} / 需求 {frontier.required_stage_power.toFixed(0)}{" "}
            {frontier.boss_hp_debuff_active ? "· 特工已削血30%" : ""}{" "}
            {frontier.has_unification_emblem ? "· 🏅已获帝国统一徽章" : ""}
          </div>
          <InPlaceWorkforceBar
            nodeId="prof_frontier_army"
            label="边疆野战编制"
            era="era5"
            workforce={overview.workforce}
            onCommand={onCommand}
          />
          <div className="grid-2" style={{ marginTop: 10 }}>
            {frontier.units.map((u) => (
              <div key={u.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {u.name} ×{u.owned_count}
                  </strong>
                  <button className="btn-secondary"
                    onClick={(e) =>
                      onCommand({ cmd: "recruit_era5_army_unit", unit_id: u.id }, "+1团", e)
                    }
                  >
                    招募（{u.cost_pounds.toLocaleString()}）
                  </button>
                </div>
                <div className="muted">
                  攻 {u.attack} · 防 {u.defense}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "wonders" && wonders && (
        <div className="panel-card">
          <div className="panel-header-row">
            <h3>
              跨省大工程（{wonders.completed_megaprojects_count}/6）与世界奇观（{wonders.completed_wonders_count}/2）
            </h3>
            <button className="btn-secondary" onClick={(e) => onCommand({ cmd: "era5_focus_wonder_rush" }, "紧急督办", e)}>
              紧急督办（40 执行力 · 推2h + 15m ×2）
            </button>
          </div>
          <InPlaceWorkforceBar
            nodeId="prof_wonders_eng"
            label="奇观工程编制"
            era="era5"
            workforce={overview.workforce}
            onCommand={onCommand}
          />
          <h4 style={{ marginTop: 12 }}>6 座跨省国家大工程（每座 5 阶段）</h4>
          <div className="grid-2">
            {wonders.megaprojects.map((m) => (
              <div key={m.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {m.name} ({m.completed_stages}/{m.total_stages})
                  </strong>
                  {m.in_progress ? (
                    <span className="pill">施工中 {m.stage_progress_pct.toFixed(0)}%</span>
                  ) : m.next_stage_cost != null ? (
                    <button className="btn-secondary"
                      onClick={(e) =>
                        onCommand(
                          { cmd: "start_era5_megaproject_stage", project_id: m.id },
                          "动工",
                          e,
                        )
                      }
                    >
                      开启第 {m.completed_stages + 1} 阶（{m.next_stage_cost.toLocaleString()}）
                    </button>
                  ) : (
                    <span className="pill">已竣工 ✓</span>
                  )}
                </div>
                <div className="muted">{m.effect_desc}</div>
              </div>
            ))}
          </div>
          <h4 style={{ marginTop: 12 }}>首批 2 座世界奇观（每座 10 阶段）</h4>
          <div className="grid-2">
            {wonders.wonders.map((w) => (
              <div key={w.id} className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    {w.name} ({w.completed_stages}/{w.total_stages})
                  </strong>
                  {w.in_progress ? (
                    <span className="pill">施工中 {w.stage_progress_pct.toFixed(0)}%</span>
                  ) : w.next_stage_cost != null ? (
                    <button className="btn-secondary"
                      disabled={!wonders.world_wonders_ready}
                      title={!wonders.world_wonders_ready ? "需先完成前置跨省大工程后开启世界奇观" : undefined}
                      onClick={(e) =>
                        onCommand(
                          { cmd: "start_era5_wonder_stage", wonder_id: w.id },
                          "奇观动工",
                          e,
                        )
                      }
                    >
                      动工第 {w.completed_stages + 1} 阶（{w.next_stage_cost.toLocaleString()}）
                    </button>
                  ) : (
                    <span className="pill">已落成 ✓</span>
                  )}
                </div>
                <div className="muted">{w.effect_desc}</div>
              </div>
            ))}
          </div>
        </div>
      )}

      {activeTab === "e5_tech" && tech && (
        <div className="era-console-stack">
          <div className="panel-card">
            <div className="panel-header-row">
              <h3>
                邦国科技（{tech.unlocked_techs_count}/{tech.total_techs_count} · 倍率 ×{tech.tech_output_mult.toFixed(2)}）
                <HelpTip text="同分支按前序阶梯逐步解锁（同一产率乘区内按加法叠加）；研发前序后自动揭示下一阶。" />
              </h3>
              <div className="row-actions">
                <span className="pill">科研 {tech.research_points.toFixed(0)}</span>
                <span className="pill">文化 {tech.culture_points.toFixed(0)}</span>
              </div>
            </div>
            <UnifiedTechFilterBar
              branches={[
                { key: "all", label: "全部分支" },
                { key: "provinces_rail", label: "多省治理与铁路" },
                { key: "petro_metallurgy", label: "石油化工与稀金属" },
                { key: "futures_diplomacy", label: "期货金融与谍战外交" },
                { key: "voyage_frontier", label: "大航海与现代军团" },
                { key: "cabinet_wonders", label: "内阁国策与奇观工程" },
              ]}
              activeBranch={techBranch}
              onChangeBranch={setTechBranch}
              hideUnlocked={techHideUnlocked}
              onToggleHideUnlocked={setTechHideUnlocked}
            />
            <div className="grid-2" style={{ marginTop: 8 }}>
              {tech.techs
                .filter((t) => (techBranch === "all" || t.branch === techBranch) && (!techHideUnlocked || !t.unlocked))
                .map((t) => (
                  <div key={t.id} className="sub-card">
                    <div className="panel-header-row">
                      <strong>
                        {t.name} (T{t.tier})
                      </strong>
                      {t.unlocked ? (
                        <span className="pill">已研发 ✓</span>
                      ) : (
                        <button className="btn-secondary"
                          onClick={(e) =>
                            onCommand({ cmd: "unlock_era5_tech", tech_id: t.id }, "研发", e)
                          }
                        >
                          研发 ({t.cost_pounds.toLocaleString()}镑)
                        </button>
                      )}
                    </div>
                  </div>
                ))}
            </div>
          </div>

          <div className="panel-card">
            <h3>
              邦国阶段里程碑（{tech.claimed_milestones_count}/{tech.total_milestones_count} · 渐进揭示）
            </h3>
            <div className="grid-2">
              {tech.milestones.map((m) => (
                <div key={m.id} className="sub-card">
                  <div className="panel-header-row">
                    <strong>{m.name}</strong>
                    {m.claimed ? (
                      <span className="pill">已领 ✓</span>
                    ) : (
                      <button className="btn-secondary"
                        disabled={!m.claimable}
                        title={!m.claimable ? `尚未达成条件（${m.current_value.toFixed(0)}/${m.target_value.toFixed(0)}）` : undefined}
                        onClick={(e) =>
                          onCommand(
                            { cmd: "claim_era5_milestone", milestone_id: m.id },
                            `+${m.reward_pounds}`,
                            e,
                          )
                        }
                      >
                        {m.claimable
                          ? `领取 (+${m.reward_pounds.toLocaleString()}镑)`
                          : `${m.current_value.toFixed(0)}/${m.target_value}`}
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          </div>
        </div>
      )}

      {activeTab === "e5_compendium" && compendium && (
        <div className="panel-card">
          <div className="panel-header-row">
            <h3>
              时代 5 线索图鉴与电气化大考（{compendium.discovered_count}/{compendium.total_count} · ×{compendium.compendium_mult.toFixed(2)}）
            </h3>
          </div>

          <CompendiumShell
            subView={compSubView}
            onChangeSubView={setCompSubView}
            heirloomPanel={heirloomPanel}
            onRefreshHeirloom={onRefreshHeirloom}
            onCommand={onCommand}
            compendiumLabel="图鉴与大考"
          >
            <div className="era-console-stack">
              <div className="sub-card">
                <strong>5 类线索道具（优先揭示未知条目）</strong>
                <div className="row-actions" style={{ marginTop: 6 }}>
                  {compendium.clues.map((c) => (
                    <button className="btn-secondary"
                      key={c.id}
                      disabled={c.qty === 0}
                      title={c.qty === 0 ? "线索库存为 0" : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "use_era5_clue", clue_id: c.id }, "揭示线索", e)
                      }
                    >
                      {c.name} ×{c.qty}
                    </button>
                  ))}
                </div>
              </div>

              <div className="sub-card">
                <strong>3 大时代 5 专属试炼</strong>
                <div className="row-actions" style={{ marginTop: 6 }}>
                  {compendium.trials.map((tr) => (
                    <button className="btn-secondary"
                      key={tr.id}
                      disabled={tr.completed}
                      title={tr.completed ? "该试炼已通关" : undefined}
                      onClick={(e) =>
                        onCommand({ cmd: "complete_era5_trial", trial_id: tr.id }, "试炼通关", e)
                      }
                    >
                      {tr.name} {tr.completed ? "✓" : `(${tr.reward_title})`}
                    </button>
                  ))}
                </div>
              </div>

              <div className="sub-card">
                <div className="panel-header-row">
                  <strong>终局大考：万国工业博览会与电气化跃迁</strong>
                  <button
                    className="btn-primary"
                    disabled={compendium.electrification_charter_completed}
                    title={compendium.electrification_charter_completed ? "已完成万国工业博览会与电气化跃迁" : undefined}
                    onClick={(e) =>
                      onCommand({ cmd: "complete_era5_electrification_expo" }, "电气化跃迁", e)
                    }
                  >
                    {compendium.electrification_charter_completed
                      ? "已通关 · 时代 6 就绪 ✓"
                      : "签署电气化宪章（5,000,000 金镑）"}
                  </button>
                </div>
                <ul style={{ marginTop: 8, paddingLeft: 0, listStyle: "none", display: "flex", flexDirection: "column", gap: 4 }}>
                  {compendium.electrification_requirements.map((req, idx) => {
                    const ratioMatch = req.match(/(\d+)\s*\/\s*(\d+)/);
                    const met =
                      compendium.electrification_charter_completed ||
                      req.includes("✓") ||
                      (ratioMatch ? Number(ratioMatch[1]) >= Number(ratioMatch[2]) : false) ||
                      (req.includes("金镑") && (overview?.treasury_pounds_raw ?? 0) >= 5_000_000);
                    return (
                      <li
                        key={idx}
                        style={{
                          fontSize: 12,
                          color: met ? "var(--sage-600)" : "var(--ink-muted)",
                          fontWeight: met ? 600 : 400,
                        }}
                      >
                        {met ? "✓" : "○"} {req.replace(/\s*[✓✗]$/, "")}
                      </li>
                    );
                  })}
                </ul>
              </div>

              <div className="sub-card">
                <div className="panel-header-row">
                  <strong>
                    图鉴概览（已点亮 {compendium.discovered_count} · 线索提示 {compendium.hinted_count} · 总计 {compendium.total_count}）
                  </strong>
                  <select value={compCategory} onChange={(e) => setCompCategory(e.target.value)}>
                    <option value="all">全部分类 ({compendium.total_count})</option>
                    <option value="provinces_specialty">行省特产</option>
                    <option value="futures_contract">期货合约</option>
                    <option value="heavy_industry">重工配方</option>
                    <option value="railway_line">铁路干线</option>
                    <option value="train_type">专列编组</option>
                    <option value="notable">栋梁名士</option>
                    <option value="policy">国家国策</option>
                    <option value="island">奇遇岛屿</option>
                    <option value="imperial_tech">邦国科技</option>
                    <option value="imperial_curio">万国珍品</option>
                  </select>
                </div>
                <div className="row-actions" style={{ flexWrap: "wrap", marginTop: 6 }}>
                  {compendium.entries
                    .filter((e) => compCategory === "all" || e.category === compCategory)
                    .map((e) => (
                    <span
                      key={e.id}
                      className={`pill ${e.state === "discovered" ? "pill-gold" : ""}`}
                    >
                      {e.state === "fog" ? "？？？" : e.name}
                    </span>
                  ))}
                </div>
              </div>
            </div>
          </CompendiumShell>
        </div>
      )}
    </div>
  );
}
