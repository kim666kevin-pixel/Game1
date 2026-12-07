use super::prelude::*;

impl GameEngine {
    pub(crate) fn dispatch_e3(&mut self, cmd: GameCommand, ok_out: &mut bool) -> Result<String, GameCommand> {
        let mut ok = *ok_out;
        let message = match cmd {
            GameCommand::EnterEra3 => {
                if self.era3.unlocked {
                    ok = false;
                    "已进入时代 3：繁荣村庄".to_string()
                } else if !self.era2.progression.expo_completed {
                    ok = false;
                    "需先通关时代 2【金秋庄园博览会】才可迈入时代 3".to_string()
                } else {
                    let silver = self.era2.silver_coins.to_f64_clamped();
                    let converted = (silver / 1000.0)
                        .min(ERA3_STARTING_TOWN_COINS_CAP)
                        .max(50.0);
                    self.era3.unlocked = true;
                    // 启动通宝绝不计入 era3_total_town_coins_earned 解锁门槛
                    self.era3.add_starting_town_coins(converted);
                    self.era3.workforce.total_capacity = 30;
                    self.era3.workforce.enforce_invariant();
                    self.era3.wilderness.ensure_starter_maps();
                    self.era3.metallurgy.ensure_default_workshops();
                    let msg = format!(
                        "正式迈入时代 3【繁荣村庄】！兑换启动村镇通宝 {:.0}，初始 30 名定居村民就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 3,
                            tag: "era_start".to_string(),
                            text: "时代 3·繁荣村庄：30 名定居村民集结完毕，水力电网与内河航运启航。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        3,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra3Workforce { node_id, delta } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.allocate_profession(&node_id, delta) {
                        Ok(cnt) => format!("时代 3 职业「{node_id}」当前分配 {cnt} 名村民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra3Workforce { node_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.fill_profession(&node_id) {
                        Ok(cnt) => format!("时代 3 职业「{node_id}」已满编至 {cnt} 名村民"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra3IdleWorkforce => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let cleared = self.era3.reclaim_idle_villagers();
                    format!("已回收时代 3 全村 {cleared} 名村民至空闲池")
                }
            }
            GameCommand::ApplyEra3WorkforcePreset { preset_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.apply_profession_preset(&preset_id) {
                        Ok(name) => format!("已切换时代 3 职业配比预设「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra3Housing => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_housing() {
                        Ok((name, cap)) => {
                            let msg = format!("民居升级至「{name}」，村民上限提升至 {cap} 人");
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
            GameCommand::StationEra3Elder { elder_id, stationed } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.station_elder(&elder_id, stationed) {
                        Ok(name) => {
                            if stationed {
                                format!("乡贤「{name}」已就地驻扎（0 普通村民占用）")
                            } else {
                                format!("乡贤「{name}」已暂时离岗")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::PromoteEra3Elder { elder_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.promote_elder(&elder_id) {
                        Ok((name, rank)) => format!("乡贤「{name}」晋升至 {rank} 阶！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusOverdrive => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.activate_overdrive() {
                        Ok(()) => "集体干劲注入：开启 15 分钟【全村大干快上】！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusScienceBurst => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.trigger_science_burst() {
                        Ok(burst) => format!("格物灵感暴击：立即结算 +{burst:.0} 科研点数！"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusRelicAccelerate => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.accelerate_relic_repair() {
                        Ok(()) => "集体干劲注入考古修复室，已储备 1 次圣物加速修复！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusMilitiaInspire => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.activate_militia_inspire() {
                        Ok(()) => "战前鼓舞激活：全军民兵 20 分钟攻防 +40%！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era3FocusGoldForge => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.charge_gold_forge() {
                        Ok(()) => "百炼暴击就绪：下次铁匠铺锻造必定产出金色词条装备！".to_string(),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::OpenEra3Map { map_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.open_map(&map_id) {
                        Ok(cost) => {
                            let msg = format!("已开启野外地图「{map_id}」（-{cost:.0} 通宝）");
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
            GameCommand::CollectEra3AllOutputs => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let total = self.era3.collect_all_outputs();
                    if total == 0 {
                        ok = false;
                        "暂无可收取的矿木、作坊或渔获产出".to_string()
                    } else {
                        let msg = format!("一键收矿/作坊/渔获共 {total} 件入村落大仓");
                        self.push_event(msg.clone(), Some("fx_harvest"));
                        msg
                    }
                }
            }
            GameCommand::SetEra3WorkshopRecipe {
                workshop_id,
                queue_idx,
                recipe_id,
            } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.metallurgy.set_recipe(&workshop_id, queue_idx, &recipe_id) {
                        Ok(()) => format!("重作坊「{workshop_id}」队列 #{} 已排产「{recipe_id}」", queue_idx + 1),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra3WorkshopQueues { workshop_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_workshop_queues(&workshop_id) {
                        Ok(q) => format!("重作坊「{workshop_id}」已扩建至 {q} 条并行队列"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra3WorkshopLoop {
                workshop_id,
                queue_idx,
            } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.metallurgy.toggle_loop(&workshop_id, queue_idx) {
                        Ok(looping) => format!(
                            "重作坊「{workshop_id}」队列 #{} 自动循环：{}",
                            queue_idx + 1,
                            if looping { "开启" } else { "关闭" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra3Ship { ship_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.build_ship(&ship_id) {
                        Ok(cost) => {
                            let msg = format!("内河船只「{ship_id}」下水（-{cost:.0} 通宝）");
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
            GameCommand::ToggleEra3Route { route_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.toggle_route(&route_id) {
                        Ok(active) => format!(
                            "内河航线「{route_id}」{}",
                            if active { "已开通（跨图损耗 -70%）" } else { "已停航" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra3WarehouseAutoLock { enabled } => {
                self.era3.market.warehouse_auto_lock = enabled;
                if enabled {
                    "村落大仓已开启「自动锁留原料」".to_string()
                } else {
                    "村落大仓已关闭自动锁留".to_string()
                }
            }
            GameCommand::SellAllEra3Overflow => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let (qty, coins) = self.era3.sell_all_overflow();
                    if qty == 0 {
                        ok = false;
                        "暂无可出售的非滞销溢出品（已跳过滞销与锁留原料）".to_string()
                    } else {
                        let msg = format!("村落大仓一键售出 {qty} 件溢出品，结算 +{coins:.0} 通宝");
                        self.push_event(msg.clone(), Some("fx_sell"));
                        msg
                    }
                }
            }
            GameCommand::OpenEra3MysteryBox { box_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.open_mystery_box(&box_id) {
                        Ok((item_id, qty)) => {
                            let msg = format!("开启奇货盲盒「{box_id}」，获得 {item_id} ×{qty} 与游商线索");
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
            GameCommand::SetEra3AutoBuyThreshold { pct } => {
                self.era3.market.auto_buy_threshold_pct = pct.clamp(30, 100);
                format!(
                    "乡村大集市自动抄底阈值已设为 {}%",
                    self.era3.market.auto_buy_threshold_pct
                )
            }
            GameCommand::BuildEra3Hydro { facility_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.build_hydro_facility(&facility_id) {
                        Ok(cost) => {
                            let msg = format!("水力设施「{facility_id}」落成并网（-{cost:.0} 通宝）");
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
            GameCommand::SetEra3HydroPriority {
                facility_id,
                priority,
            } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.set_hydro_priority(&facility_id, priority) {
                        Ok(()) => format!(
                            "水力设施「{facility_id}」供电优先级已设为 {} 级",
                            priority.clamp(1, 5)
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra3TavernEvent { event_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let available_vintages: u64 = self
                        .era2
                        .goods
                        .iter()
                        .filter(|(k, _)| k.starts_with("cellar_") || k.starts_with("wine_"))
                        .map(|(_, v)| *v)
                        .sum();
                    match self
                        .era3
                        .civic
                        .validate_tavern_event(&event_id, available_vintages)
                    {
                        Ok((name, coin_cost, vintage_cost, dur, bonus)) => {
                            if !self.era3.spend_town_coins(coin_cost) {
                                ok = false;
                                format!("村镇通宝不足，举办「{name}」需要 {coin_cost:.0} 通宝")
                            } else {
                                // Deduct Era 2 vintages
                                let mut rem = vintage_cost;
                                let mut keys: Vec<String> = self
                                    .era2
                                    .goods
                                    .keys()
                                    .filter(|k| k.starts_with("cellar_") || k.starts_with("wine_"))
                                    .cloned()
                                    .collect();
                                keys.sort();
                                for k in keys {
                                    if rem == 0 {
                                        break;
                                    }
                                    if let Some(q) = self.era2.goods.get_mut(&k) {
                                        let take = (*q).min(rem);
                                        *q -= take;
                                        rem -= take;
                                    }
                                }
                                let trait_id = self.era3.civic.activate_tavern_event(
                                    &event_id,
                                    name.clone(),
                                    vintage_cost,
                                    dur,
                                    bonus,
                                );
                                self.era3.add_villager_trait(&trait_id, 1);
                                if let Some(idx) = crate::era3::catalog::market_tavern_clinic_catalog()
                                    .tavern_events
                                    .iter()
                                    .position(|e| e.id == event_id)
                                {
                                    self.era3
                                        .progression
                                        .discover_by_category_index("market_tonic", idx);
                                }
                                let msg = format!(
                                    "乡村酒馆举办「{name}」（消耗时代 2 陈酿 {vintage_cost} 瓶），全村士气大涨并吸引高词条流浪者！"
                                );
                                self.push_event(msg.clone(), Some("fx_unlock"));
                                msg
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SelectEra3Tonic { tonic_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.civic.select_tonic(&tonic_id) {
                        Ok(name) => format!("草药医馆已切换熬制「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra3Academy => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_academy() {
                        Ok((lvl, name)) => {
                            let msg = format!("村塾学堂升阶至 {lvl} 阶「{name}」");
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
            GameCommand::SelectEra3ResearchTopic { topic_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.research.select_topic(&topic_id) {
                        Ok(name) => format!("村塾学堂已立项格物课题「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra3RelicRepair { relic_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.start_relic_repair(&relic_id) {
                        Ok(name) => format!("文物修复室已开始拼合远古圣物「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra3AutoBattle { enabled } => {
                self.era3.militia.auto_battle_enabled = enabled;
                if enabled {
                    "民兵野外清剿自动推进已开启".to_string()
                } else {
                    "民兵野外清剿已暂休".to_string()
                }
            }
            GameCommand::SetEra3CombatStage { stage } => {
                let cap = (self.era3.militia.max_stage_cleared + 1).min(40);
                self.era3.militia.current_stage = stage.clamp(1, cap);
                format!("民兵清剿目标关卡已设为第 {} 关", self.era3.militia.current_stage)
            }
            GameCommand::ClaimEra3BattleLoot => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let (coins, frags) = self.era3.claim_battle_loot();
                    if coins <= 0.0 && frags == 0 {
                        ok = false;
                        "暂无可领取的清剿战利品".to_string()
                    } else {
                        let msg = format!("领取民兵清剿战利品：+{coins:.0} 通宝、+{frags} 文明残片");
                        self.push_event(msg.clone(), Some("fx_harvest"));
                        msg
                    }
                }
            }
            GameCommand::UpgradeEra3Defense => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.upgrade_defense() {
                        Ok((lvl, name)) => {
                            let msg = format!("村落城防升级至 {lvl} 阶「{name}」");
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
            GameCommand::SetEra3PolicySlot { slot, policy_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.militia.set_policy_slot(slot, policy_id) {
                        Ok(()) => {
                            self.era3.sync_m2_metrics();
                            format!("村规法典槽位 #{} 已更新", slot + 1)
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SaveEra3PolicyPreset { name } => {
                self.era3.militia.save_policy_preset(name.clone());
                format!("已保存村规法典预设「{name}」")
            }
            GameCommand::ApplyEra3PolicyPreset { name } => {
                match self.era3.militia.apply_policy_preset(&name) {
                    Ok(()) => {
                        self.era3.sync_m2_metrics();
                        format!("已切换村规法典预设「{name}」")
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::StartEra3Festival { festival_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.start_festival(&festival_id) {
                        Ok(name) => {
                            let msg = format!("全村盛大举办「{name}」，所有产线进入超级狂欢增益！");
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
            GameCommand::ToggleEra3GovernanceMaster { enabled } => {
                self.era3.governance.master_enabled = enabled;
                if enabled {
                    "村长政务台自动化 3.0 总开关已开启".to_string()
                } else {
                    "村长政务台自动化 3.0 总开关已暂停".to_string()
                }
            }
            GameCommand::ToggleEra3GovernanceRule { rule_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.governance.toggle_rule(&rule_id) {
                        Ok(enabled) => format!(
                            "政务台规则「{rule_id}」已{}",
                            if enabled { "启用" } else { "停用" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra3Tech { tech_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.unlock_tech(&tech_id) {
                        Ok(name) => {
                            let msg = format!("研发村落科技「{name}」成功！");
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
            GameCommand::ClaimEra3Milestone { milestone_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.claim_milestone(&milestone_id) {
                        Ok(reward) => format!("领取里程碑「{milestone_id}」奖励：+{reward:.0} 通宝"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimAllEra3Milestones => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    let (cnt, reward) = self.era3.claim_all_milestones();
                    if cnt == 0 {
                        ok = false;
                        "暂无可领取的时代 3 里程碑".to_string()
                    } else {
                        format!("一键领取 {cnt} 项里程碑奖励：+{reward:.0} 通宝")
                    }
                }
            }
            GameCommand::UseEra3Clue { clue_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.use_clue(&clue_id) {
                        Ok(Some(entry_id)) => {
                            format!("使用线索道具「{clue_id}」，优先揭示图鉴条目「{entry_id}」！")
                        }
                        Ok(None) => {
                            format!("使用线索道具「{clue_id}」：图鉴已全部揭示，溢出转化为 +2500 通宝与 +150 科研点！")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra3Trial { trial_id } => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.complete_trial(&trial_id) {
                        Ok((name, title)) => {
                            let msg = format!("通关时代 3 试炼【{name}】，永久解锁「{title}」！");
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
            GameCommand::CompleteEra3TownCharter => {
                if !self.era3.unlocked {
                    ok = false;
                    "尚未解锁时代 3".to_string()
                } else {
                    match self.era3.complete_town_charter() {
                        Ok(_) => {
                            let msg = "石砌市政厅落成！获颁【建镇特许】与传家圣物【村落浑天仪】，时代 4 大门正式点亮！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 3,
                                    tag: "endgame".to_string(),
                                    text: "时代 3·繁荣村庄：石砌市政厅落成，获颁【建镇特许】与【村落浑天仪】。".to_string(),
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
            GameCommand::DismissOfflineDigest => {
                if let Some(rep) = &mut self.last_offline_report {
                    rep.show_digest = false;
                }
                "已收下离线收成日报".to_string()
            }
            GameCommand::SealHeirloom { slot_id, custom_name } => {
                match self.seal_heirloom(&slot_id, &custom_name) {
                    Ok(msg) => msg,
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::RenameCompanionLineage { companion_id, family_name } => {
                let trimmed = family_name.trim();
                if trimmed.is_empty() || trimmed.chars().count() > 16 {
                    ok = false;
                    "世家姓氏需为 1–16 个字符".to_string()
                } else if let Some(l) = self.companion_lineages.iter_mut().find(|l| l.companion_id == companion_id) {
                    let old_name = l.family_name.clone();
                    l.family_name = trimmed.to_string();
                    let msg = format!("伴侣世家「{old_name}」已更名为「{trimmed}」");
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: if self.era3.unlocked { 3 } else if self.era2.unlocked { 2 } else { 1 },
                            tag: "lineage".to_string(),
                            text: format!("伴侣世家铭牌更新：{old_name} → {trimmed}。"),
                        },
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("未找到伴侣世家：{companion_id}")
                }
            }
            other => return Err(other),
        };
        *ok_out = ok;
        Ok(message)
    }
}
