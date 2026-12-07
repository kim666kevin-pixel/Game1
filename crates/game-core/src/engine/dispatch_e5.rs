use super::prelude::*;

impl GameEngine {
    pub(crate) fn dispatch_e5(&mut self, cmd: GameCommand, ok_out: &mut bool) -> Result<String, GameCommand> {
        let mut ok = *ok_out;
        let message = match cmd {
            GameCommand::EnterEra5 => {
        if self.era5.unlocked {
                    ok = false;
                    "已进入时代 5：铁血邦国".to_string()
                } else if !self.era4.progression.founding_expo_completed {
                    ok = false;
                    "需先完成时代 4【万商云集博览会与立国玉玺】才可迈入时代 5".to_string()
                } else {
                    let guild_gold = self.era4.guild_gold.to_f64_clamped();
                    let converted = (guild_gold / 1000.0)
                        .min(ERA5_STARTING_POUNDS_CAP)
                        .max(200.0);
                    self.era5.unlocked = true;
                    // 启动国库金镑绝不计入 era5_total_pounds_earned 解锁门槛
                    self.era5.add_starting_pounds(converted);
                    self.era5.sync_province_metrics();
                    let msg = format!(
                        "正式迈入时代 5【铁血邦国】！按 1000:1 兑换启动国库金镑 {:.0}，50 标准帝国编制与大平原/赤道雨林双行省就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 5,
                            tag: "era_start".to_string(),
                            text: "时代 5·铁血邦国：六大生态行省画卷展开，50 标准帝国编制集结，重工与大航海时代揭幕。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        5,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra5Workforce { node_id, delta } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.allocate_workforce(&node_id, delta) {
                        Ok(cnt) => format!("时代 5 编制「{node_id}」当前分配 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra5Workforce { node_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.fill_workforce(&node_id) {
                        Ok(cnt) => format!("时代 5 编制「{node_id}」已满编至 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra5IdleWorkforce => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let cleared = self.era5.reclaim_idle_workforce();
                    format!("已回收时代 5 全部 {cleared} 单位帝国编制")
                }
            }
            GameCommand::ApplyEra5WorkforcePreset { preset_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.apply_workforce_preset(&preset_id) {
                        Ok(name) => format!("已切换时代 5 国家排班预设：{name}"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::OpenEra5Province { province_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.open_province(&province_id) {
                        Ok(name) => {
                            let msg = format!("成功开拓新行省【{name}】！帝国编制上限同步扩充");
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
            GameCommand::UpgradeEra5Province { province_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.upgrade_province(&province_id) {
                        Ok((name, tier)) => format!("行省【{name}】建设升至第 {tier} 阶"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra5ProvinceFacility { province_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.build_province_counter_facility(&province_id) {
                        Ok(name) => format!("行省防灾与配套设施【{name}】竣工，环境减产已破解"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::HarvestEra5Provinces => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let (pounds, goods_cnt) = self.era5.harvest_provinces();
                    format!(
                        "收取六大行省产出：{pounds:.0} 国库金镑，{goods_cnt} 份行省特产入大仓"
                    )
                }
            }
            GameCommand::SetEra5WarehouseAutoLock { enabled } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    self.era5.futures_warehouse.auto_lock_materials = enabled;
                    format!(
                        "帝国大仓原料自动锁留：{}",
                        if enabled { "开启" } else { "关闭" }
                    )
                }
            }
            GameCommand::SellAllEra5Overflow => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let (units, pounds) = self.era5.sell_all_overflow();
                    format!("帝国大仓一键清仓非滞销溢出品 {units} 件，入账 {pounds:.0} 国库金镑")
                }
            }
            GameCommand::OpenEra5Futures {
                contract_id,
                is_long,
                leverage,
                margin_pounds,
                take_profit_pct,
                stop_loss_pct,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用期货合约交易".to_string()
                } else {
                    match self.era5.open_futures_position(
                        &contract_id,
                        is_long,
                        leverage,
                        margin_pounds,
                        take_profit_pct,
                        stop_loss_pct,
                    ) {
                        Ok((pos_id, debit)) => format!(
                            "期货持仓 #{pos_id} 已开仓（{} · {}x），扣除保证金与手续费 {debit:.0} 金镑",
                            if is_long { "做多" } else { "做空" },
                            leverage
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CloseEra5Futures { position_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.close_futures_position(position_id) {
                        Ok((principal, profit, is_prof)) => {
                            if is_prof {
                                format!("期货 #{position_id} 盈利平仓！返还保证金 {principal:.0}，净赚 {profit:.0} 金镑")
                            } else {
                                format!("期货 #{position_id} 已平仓，返还剩余保证金 {principal:.0} 金镑")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra5QuantGrid {
                enabled,
                contract_id,
                buy_below_pct,
                sell_above_pct,
                margin_per_trade,
                leverage,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用期货网格量化".to_string()
                } else {
                    self.era5.futures_warehouse.quant_rule =
                        crate::era5::futures_warehouse::QuantGridRule {
                            enabled,
                            contract_id,
                            buy_below_pct,
                            sell_above_pct,
                            margin_per_trade,
                            leverage: leverage.clamp(1, 5),
                        };
                    format!(
                        "期货网格量化脚本已{}",
                        if enabled { "启用" } else { "暂停" }
                    )
                }
            }
            GameCommand::Era5FocusFuturesInsiderLock => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_futures_insider_lock() {
                        Ok(()) => {
                            let msg = "消耗 35 点行政执行力启动【期货内幕精准锁盘】10 分钟：免手续费且免疫爆仓！".to_string();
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
            GameCommand::SetEra5IndustryRecipe {
                line_id,
                queue_idx,
                recipe_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self
                        .era5
                        .industry_railway
                        .set_line_recipe(&line_id, queue_idx, &recipe_id)
                    {
                        Ok(name) => format!("重工产线「{line_id}」队列 #{} 切换配方【{name}】", queue_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra5IndustryQueues { line_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.upgrade_heavy_industry_queues(&line_id) {
                        Ok((name, q)) => format!("{name}并行队列扩建至 {q} 条"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra5Railway { railway_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.build_railway(&railway_id) {
                        Ok(name) => {
                            let msg = format!("跨省铁路干线【{name}】贯通！帝国编制上限同步提升");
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
            GameCommand::BuyEra5Train { train_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.buy_train(&train_id) {
                        Ok(name) => format!("专列编组【{name}】投入运营"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AssignEra5Governor {
                province_id,
                template_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.assign_governor(&province_id, &template_id) {
                        Ok(name) => format!("已为行省「{province_id}」委任总督 AI【{name}】（0 编制占用）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SwitchEra5Regime { regime_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.switch_regime(&regime_id) {
                        Ok(name) => format!("国家政体已切换为【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra5Policy { policy_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.unlock_policy(&policy_id) {
                        Ok(name) => format!("已解锁国策【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EquipEra5Policy { policy_id, equip } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.equip_policy(&policy_id, equip) {
                        Ok(msg) => {
                            self.era5.sync_province_metrics();
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SaveEra5RegimePreset { slot, name } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.save_regime_preset(slot, name) {
                        Ok(cname) => format!("已保存昼夜政体预设【{cname}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ApplyEra5RegimePreset { slot } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.cabinet_diplomacy.apply_regime_preset(slot) {
                        Ok(cname) => {
                            self.era5.sync_province_metrics();
                            format!("已切换至昼夜政体预设【{cname}】")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::HireEra5Notable { notable_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.hire_notable(&notable_id) {
                        Ok(name) => format!("国家栋梁名士【{name}】已应召入幕（0 编制占用）"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AppointEra5Minister {
                ministry,
                notable_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self
                        .era5
                        .cabinet_diplomacy
                        .appoint_minister(&ministry, &notable_id)
                    {
                        Ok(name) => format!("已委任【{name}】出任 {ministry} 部大臣"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era5DiplomacyAction {
                neighbor_id,
                action,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else if self.era6.prestige_timelines.has_active_rule("no_commerce") {
                    ok = false;
                    "【无商孤岛】挑战生效中：已禁用外交贸易".to_string()
                } else {
                    match self.era5.diplomacy_action(&neighbor_id, &action) {
                        Ok(msg) => {
                            if action == "assimilate" {
                                self.push_event(msg.clone(), Some("fx_unlock"));
                            }
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra5SpyMission {
                mission_id,
                neighbor_id,
            } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.start_spy_mission(&mission_id, &neighbor_id) {
                        Ok(name) => format!("已派遣潜伏特工执行【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era5FocusSpyLightning => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_spy_lightning() {
                        Ok(names) => {
                            let msg = format!(
                                "消耗 30 点行政执行力完成特工零暴露闪电行动：{}",
                                names.join("、")
                            );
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
            GameCommand::DisplayEra5MuseumWing { wing_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let counts = self.era5_museum_counts();
                    match self.era5.display_museum_wing(&wing_id, counts) {
                        Ok((name, burst)) => {
                            let msg = format!("国家博物院【{name}】正式策展开放！文化软实力 +{burst:.0}");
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
            GameCommand::BuildEra5Ship { ship_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.build_ship(&ship_id) {
                        Ok(name) => format!("皇家船厂下水新舰【{name}】"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DispatchEra5Fleet { ship_id, sea_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.dispatch_fleet(&ship_id, &sea_id) {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CollectEra5VoyageRewards => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let pounds = self.era5.collect_voyage_rewards();
                    format!("领取大航海远洋舰队宝藏与贸易收益 {pounds:.0} 国库金镑")
                }
            }
            GameCommand::Era5FocusFleetSurge => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_fleet_surge() {
                        Ok(cnt) => {
                            let msg = format!("消耗 35 点行政执行力启动【远洋急航】，{cnt} 支在航舰队剩余航程瞬间减半！");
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
            GameCommand::RecruitEra5ArmyUnit { unit_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.recruit_army_unit(&unit_id) {
                        Ok(name) => format!("现代化军团整编【{name}】+1 团"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra5FrontierPush { enabled } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    self.era5.voyage_frontier.frontier_auto_push = enabled;
                    format!(
                        "铁血边疆军团自动推关：{}",
                        if enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::CollectEra5FrontierRewards => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    let pounds = self.era5.collect_frontier_rewards();
                    format!("领取铁血边疆战区战利品 {pounds:.0} 国库金镑")
                }
            }
            GameCommand::Era5FocusArmyBarrage => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_army_barrage() {
                        Ok(()) => {
                            let msg = "消耗 35 点行政执行力启动【军团饱和炮击】20 分钟：全攻防 +60%！".to_string();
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
            GameCommand::StartEra5MegaprojectStage { project_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.start_megaproject_stage(&project_id) {
                        Ok((name, st)) => format!("国家大工程《{name}》第 {st} 阶段正式动工"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra5WonderStage { wonder_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.start_wonder_stage(&wonder_id) {
                        Ok((name, st)) => format!("世界奇观《{name}》第 {st} 阶段宏伟动工！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era5FocusWonderRush => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.activate_wonder_rush() {
                        Ok(cnt) => {
                            let msg = format!("消耗 40 点行政执行力启动【奇观与大工程紧急督办】，{cnt} 项在建工程推进 2 小时并开启 15m ×2 提速！");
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
            GameCommand::UnlockEra5Tech { tech_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.unlock_tech(&tech_id) {
                        Ok(name) => format!("邦国科技【{name}】研发完成"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra5Milestone { milestone_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.claim_milestone(&milestone_id) {
                        Ok((name, reward)) => format!("领取里程碑【{name}】奖励 {reward:.0} 国库金镑"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UseEra5Clue { clue_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.use_clue(&clue_id) {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra5Trial { trial_id } => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.complete_trial(&trial_id) {
                        Ok((name, title)) => {
                            let msg = format!("通过时代 5 专属试炼【{name}】，获得永久称号：{title}");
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
            GameCommand::CompleteEra5ElectrificationExpo => {
                if !self.era5.unlocked {
                    ok = false;
                    "尚未解锁时代 5".to_string()
                } else {
                    match self.era5.complete_electrification_charter() {
                        Ok(()) => {
                            let msg = "万国工业博览会圆满落幕！【全球电气化宪章】签署，时代 6【人类文明】正式启幕！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 5,
                                    tag: "endgame".to_string(),
                                    text: "时代 5·铁血邦国：奇观落成并签署【全球电气化宪章】，迈向人类文明时代。".to_string(),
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
            // Era 6 (M1)
            other => return Err(other),
        };
        *ok_out = ok;
        Ok(message)
    }
}
