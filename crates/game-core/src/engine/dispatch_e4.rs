use super::prelude::*;

impl GameEngine {
    pub(crate) fn dispatch_e4(&mut self, cmd: GameCommand, ok_out: &mut bool) -> Result<String, GameCommand> {
        let mut ok = *ok_out;
        let message = match cmd {
            GameCommand::EnterEra4 => {
                if self.era4.unlocked {
                    ok = false;
                    "已进入时代 4：商业城镇".to_string()
                } else if !self.era3.unlock_metrics.town_charter_completed {
                    ok = false;
                    "需先完成时代 3【石砌市政厅与建镇特许】才可迈入时代 4".to_string()
                } else {
                    let town_coins = self.era3.town_coins.to_f64_clamped();
                    let converted = (town_coins / 1000.0)
                        .min(ERA4_STARTING_GUILD_GOLD_CAP)
                        .max(200.0);
                    self.era4.unlocked = true;
                    // 启动商埠金币绝不计入 era4_total_guild_gold_earned 解锁门槛
                    self.era4.add_starting_guild_gold(converted);
                    self.era4.trade.ensure_starter_cities();
                    self.era4.guilds.ensure_initialized();
                    self.era4.military_council.ensure_initialized();
                    self.era4.sync_grid_metrics();
                    self.era4.sync_m2_metrics();
                    self.era4.sync_m4_metrics();
                    self.era4.sync_m5_metrics();
                    let msg = format!(
                        "正式迈入时代 4【商业城镇】！按 1000:1 兑换启动商埠金币 {:.0}，初始 500 名城镇市民与 8×8 城区网格就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 4,
                            tag: "era_start".to_string(),
                            text: "时代 4·商业城镇：8×8 城区网格启用，500 名市民集结，蒸汽与商埠时代揭幕。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        4,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra4Workforce { node_id, delta } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.allocate_citizen(&node_id, delta) {
                        Ok(cnt) => format!("时代 4 工种「{node_id}」当前分配 {cnt} 名市民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra4Workforce { node_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.fill_citizen(&node_id) {
                        Ok(cnt) => format!("时代 4 工种「{node_id}」已满编至 {cnt} 名市民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra4IdleWorkforce => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let cleared = self.era4.reclaim_idle_citizens();
                    format!("已回收时代 4 全部 {cleared} 名市民至空闲人力池")
                }
            }
            GameCommand::ApplyEra4WorkforcePreset { preset_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.apply_citizen_preset(&preset_id) {
                        Ok(name) => format!("已切换时代 4 市民排班预设：{name}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::PlaceEra4Building { x, y, building_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.place_building(x, y, &building_id) {
                        Ok(name) => format!("已在城区 ({x}, {y}) 建成「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra4Building { x, y } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.upgrade_building(x, y) {
                        Ok((name, lv)) => format!("城区 ({x}, {y})「{name}」已升至 Lv.{lv}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DemolishEra4Building { x, y } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.demolish_building(x, y) {
                        Ok((name, refund)) => format!("已拆除城区 ({x}, {y})「{name}」，返还金币 {refund:.0}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ExpandEra4Grid => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.expand_grid() {
                        Ok(sz) => {
                            let msg = format!("城区网格成功扩建至 {sz}×{sz}！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SaveEra4GridPreset { slot, name } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.save_grid_preset(slot, name) {
                        Ok(saved) => format!("已保存城区布局预设「{saved}」至槽位 {}", slot + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ApplyEra4GridPreset { slot } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.apply_grid_preset(slot) {
                        Ok((name, cnt)) => format!("已应用城区布局预设「{name}」，恢复 {cnt} 座建筑"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra4SteamFactory { factory_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.build_steam_factory(&factory_id) {
                        Ok(name) => format!("已建成蒸汽工厂「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra4SteamFactoryQueues { factory_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.upgrade_steam_factory_queues(&factory_id) {
                        Ok((name, q)) => format!("蒸汽工厂「{name}」已扩建至 {q} 条并行队列"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra4SteamSafety { kind } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.build_steam_safety(&kind) {
                        Ok(name) => format!("已建成锅炉安全设施【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4BoilerTier { tier_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_boiler_tier(&tier_id) {
                        Ok(name) => format!("锅炉压力已切换至「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra4SteamOutputs => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let qty = self.era4.collect_steam_outputs();
                    format!("已收取蒸汽工厂成品 {qty} 件至商埠总仓")
                }
            }
            GameCommand::UnlockEra4CityState { city_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_city_state(&city_id) {
                        Ok(name) => format!("已开通城邦「{name}」商路"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuyEra4Caravan { caravan_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用城邦商队交易".to_string()
                } else {
                    match self.era4.buy_caravan(&caravan_id) {
                        Ok(name) => format!("已购置商队「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AssignEra4CaravanRoute {
                caravan_id,
                origin_city_id,
                target_city_id,
                insured,
            } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用城邦商队航线".to_string()
                } else {
                    match self.era4.assign_caravan_route(
                        &caravan_id,
                        &origin_city_id,
                        &target_city_id,
                        insured,
                    ) {
                        Ok(name) => format!("商队「{name}」已发车执行套利航线"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra4CityTech { tech_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_city_tech(&tech_id) {
                        Ok(name) => format!("已解锁城邦独门科技「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4WarehouseAutoLock { enabled } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.set_warehouse_auto_lock(enabled);
                    if enabled {
                        "已开启商埠总仓订单原料自动锁留".to_string()
                    } else {
                        "已关闭商埠总仓订单原料自动锁留".to_string()
                    }
                }
            }
            GameCommand::SellAllEra4Overflow => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let (qty, gold) = self.era4.sell_all_warehouse_overflow();
                    let msg = format!("商埠总仓一键售出 {qty} 件非滞销溢出品，结算 +{gold:.0} 金币");
                    if qty > 0 {
                        self.push_event(msg.clone(), Some("fx_sell"));
                    }
                    msg
                }
            }
            GameCommand::CollectEra4CaravanProfits => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let gold = self.era4.collect_caravan_profits();
                    format!("已结算城邦商队套利利润 +{gold:.0} 金币")
                }
            }
            GameCommand::Era4BankDepositDemand { amount } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用商会银行存款".to_string()
                } else {
                    match self.era4.bank_deposit_demand(amount) {
                        Ok(()) => format!("已存入商会银行活期金库 {amount:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankWithdrawDemand { amount } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_withdraw_demand(amount) {
                        Ok((p, i)) => format!("已支取活期本金 {p:.0} 与复利利息 {i:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankOpenTermDeposit { tier_id, amount } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用商会银行定期存单".to_string()
                } else {
                    match self.era4.bank_open_term_deposit(&tier_id, amount) {
                        Ok(id) => format!("已开立 #{id} 定期复利存单，本金 {amount:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankClaimMatured => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let (p, i, settled) = self.era4.bank_claim_matured_and_dividends();
                    format!("已结算 {settled} 笔到期定存：返还本金 {p:.0}，实得利息分红 +{i:.0} 金币")
                }
            }
            GameCommand::Era4BankBuyCityBond { city_id, units } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_buy_city_bond(&city_id, units) {
                        Ok((name, cost)) => format!("已认购 {units} 份「{name}」基建债券（{cost:.0} 金币）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankTakeLoan => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_take_leverage_loan() {
                        Ok(p) => format!("已借入 3 倍信用低息杠杆贷款 {p:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4BankRepayLoan => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.bank_repay_loan() {
                        Ok((paid, cleared)) => {
                            if cleared {
                                format!("已偿还 {paid:.0} 金币，信用贷款全部结清")
                            } else {
                                format!("已部分偿还贷款 {paid:.0} 金币")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusSteamOverclock => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_steam_overclock() {
                        Ok(()) => "消耗 35 超频商机，开启 15 分钟全城蒸汽安全超频（2.0x 免过压）！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusCaravanWarp => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_caravan_warp() {
                        Ok((cnt, gained)) => format!("消耗 30 超频商机，{cnt} 支商队瞬移套利结算 +{gained:.0} 金币！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusBankTimeWarp => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let eff_focus = self
                        .era6
                        .prestige_timelines
                        .active_modifiers()
                        .effective_focus(self.focus_energy);
                    match self.era4.focus_bank_time_warp(eff_focus) {
                        Ok(()) => "消耗 35 超频商机，商会银行复利与城邦债券推进 4 小时！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ExecuteEra4Reincarnation { terrain_id } => {
                match self.execute_era4_reincarnation(&terrain_id) {
                    Ok(msg) => msg,
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UnlockEra4BlueprintNode { node_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_blueprint_node(&node_id) {
                        Ok(name) => format!("已点亮薪火传承蓝图节点「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra4ScriptingMaster { enabled } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.scripting.master_enabled = enabled;
                    if enabled {
                        "已开启 IF-THEN 极客脚本总开关".to_string()
                    } else {
                        "已暂停 IF-THEN 极客脚本总开关".to_string()
                    }
                }
            }
            GameCommand::ExpandEra4ScriptSlot => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.expand_script_slot() {
                        Ok(max_s) => format!("极客脚本并发槽位已扩至 {max_s} 槽"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4ScriptRule {
                slot_idx,
                name,
                enabled,
                cond_a_id,
                cond_a_threshold,
                logic_op,
                cond_b_id,
                cond_b_threshold,
                action_id,
            } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let parsed_op = match logic_op.as_deref() {
                        Some("AND") | Some("and") | Some("And") => Some(LogicOp::And),
                        Some("OR") | Some("or") | Some("Or") => Some(LogicOp::Or),
                        _ => None,
                    };
                    match self.era4.scripting.set_rule(
                        slot_idx,
                        name,
                        enabled,
                        cond_a_id,
                        cond_a_threshold,
                        parsed_op,
                        cond_b_id,
                        cond_b_threshold,
                        action_id,
                    ) {
                        Ok(rule_name) => format!("已保存极客脚本槽位 {}「{rule_name}」", slot_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ImportEra4ScriptCode { code } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.scripting.import_text_code(&code) {
                        Ok(cnt) => format!("成功导入 {cnt} 条极客自动化脚本规则"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FulfillEra4GuildOrder { order_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.fulfill_guild_order(&order_id) {
                        Ok((gold, rep, lv)) => {
                            format!("已交付行会委托，获得 +{gold:.0} 金币、+{rep} 声望（当前 {lv} 级）")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RefreshEra4GuildOrders => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.guilds.refresh_orders();
                    "已刷新六大行业行会滚动委托".to_string()
                }
            }
            GameCommand::UnlockEra4MasterRecipe { recipe_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_master_recipe(&recipe_id) {
                        Ok(name) => format!("已兑换跨时代大师秘方「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CraftEra4MasterRecipe { recipe_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let has_vintage = self.era2.cellar.total_uncorked > 0;
                    match self.era4.craft_master_recipe(&recipe_id, has_vintage) {
                        Ok((name, val)) => format!("已制成大师秘方「{name}」（估值 {val:.0} 金币）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::HireEra4Notable { notable_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.hire_notable(&notable_id) {
                        Ok(name) => format!("已礼聘历史名士「{name}」入驻（不占市民人口）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StationEra4Notable { notable_id, stationed } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.station_notable(&notable_id, stationed) {
                        Ok(name) => {
                            if stationed {
                                format!("名士「{name}」已上岗驻扎")
                            } else {
                                format!("名士「{name}」已暂时离岗休整")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EquipEra4NotableItem {
                notable_id,
                slot,
                item_name,
            } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.equip_notable_item(&notable_id, slot, item_name) {
                        Ok(name) => format!("已为名士「{name}」配置专属装备"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::PublishEra4Edition { pub_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.publish_edition(&pub_id) {
                        Ok(name) => format!("已出版主题报刊典籍《{name}》！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4PublicOpinion { opinion_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_public_opinion(&opinion_id) {
                        Ok(name) => format!("城镇日报头版舆论已切换为【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4LuxuryQueue { queue_idx, recipe_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_luxury_queue(queue_idx, &recipe_id) {
                        Ok(name) => format!("精密奢品 #{} 队列已切换配方「{name}」", queue_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra4LuxuryOutputs => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let qty = self.era4.collect_luxury_outputs();
                    format!("已收取精密奢品成品 {qty} 件至商埠总仓")
                }
            }
            GameCommand::SupplyEra4Tier4Luxury => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.supply_tier4_luxury() {
                        Ok(_) => "已向高端市民投放 4 级奢侈品，全城士气上限突破！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusNotableEpiphany { notable_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_notable_epiphany(&notable_id) {
                        Ok((name, lv)) => {
                            format!("消耗 25 超频商机，名士「{name}」顿悟升至 Lv.{lv} 并刷新行会委托！")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RecruitEra4ArmyUnit { unit_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.recruit_army_unit(&unit_id) {
                        Ok(name) => format!("已招募正规军团兵种「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4FormationSlot { slot, unit_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_formation_slot(slot, unit_id) {
                        Ok(()) => format!("已更新九宫格阵型第 {} 号位", slot + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra4AutoExpedition { enabled } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.toggle_auto_expedition(enabled);
                    if enabled {
                        "已开启外围 60 关离线自动远征".to_string()
                    } else {
                        "已暂停外围远征推进".to_string()
                    }
                }
            }
            GameCommand::SetEra4ExpeditionStage { stage } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    self.era4.set_expedition_stage(stage);
                    format!("外围远征目标关卡已设为第 {} 关", stage.clamp(1, 60))
                }
            }
            GameCommand::ClaimEra4BattleLoot => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    let gold = self.era4.claim_battle_loot();
                    format!("已领取外围远征战利品 +{gold:.0} 金币")
                }
            }
            GameCommand::BuildEra4CivicFacility { facility_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.build_civic_facility(&facility_id) {
                        Ok(name) => format!("已建成市政公共设施「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra4CouncilLaw { slot, law_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.set_council_law(slot, law_id) {
                        Ok(name) => format!("城镇议会第 {} 槽位法案更新：{name}", slot + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era4FocusExpeditionVolley => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.focus_expedition_volley() {
                        Ok(()) => "消耗 25 超频商机，开启 20 分钟正规军团火力齐射（攻防 +50%）！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra4Tech { tech_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.unlock_tech(&tech_id, &mut self.era3.science_points) {
                        Ok(name) => format!("已研发城镇科技「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra4Milestone { milestone_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.claim_milestone(&milestone_id) {
                        Ok((name, gold)) => format!("已领取时代 4 里程碑「{name}」奖励 +{gold:.0} 金币"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UseEra4Clue { clue_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.use_clue(&clue_id) {
                        Ok((Some(name), _, _)) => format!("研读线索道具，揭示了时代 4 未知图鉴「{name}」！"),
                        Ok((None, gold, cul)) => {
                            format!("时代 4 图鉴已全部揭示，线索溢出转化为 +{gold:.0} 金币、+{cul:.0} 文化")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra4Trial { trial_id } => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.complete_trial(&trial_id) {
                        Ok(title) => {
                            let msg = format!("通关时代 4 专属试炼！获颁永久光环【{title}】");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra4FoundingExpo => {
                if !self.era4.unlocked {
                    ok = false;
                    "尚未解锁时代 4".to_string()
                } else {
                    match self.era4.complete_founding_expo() {
                        Ok(()) => {
                            let msg = "万商云集博览会圆满落成！立国玉玺铸就，时代 5【铁血邦国】大门正式敞开！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 4,
                                    tag: "endgame".to_string(),
                                    text: "时代 4·商业城镇：万商云集博览会与立国玉玺落成，获颁【实业兴邦 +150%】光环。".to_string(),
                                },
                            );
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            other => return Err(other),
        };
        *ok_out = ok;
        Ok(message)
    }
}
