use super::prelude::*;

impl GameEngine {
    pub(crate) fn dispatch_e1(&mut self, cmd: GameCommand, ok_out: &mut bool) -> Result<String, GameCommand> {
        let mut ok = *ok_out;
        let message = match cmd {
            GameCommand::HarvestAll { node_group } => {
                let (h_ok, msg) = self.harvest_plots(None, &node_group);
                ok = h_ok;
                msg
            }
            GameCommand::HarvestPlot { plot_id } => {
                let (h_ok, msg) = self.harvest_plots(Some(plot_id), &format!("地块#{plot_id}"));
                ok = h_ok;
                msg
            }
            GameCommand::PlantCrop { plot_id, crop_id } => {
                if let Some(crop) = find_crop(&self.crops, &crop_id).cloned() {
                    let has_plot = self.plots.iter().any(|p| p.plot_id == plot_id);
                    if !has_plot {
                        ok = false;
                        format!("未找到地块 #{plot_id}")
                    } else {
                        let mut can_plant = self.inventory.consume_seed(&crop.id);
                        if !can_plant {
                            let seed_price = (crop.base_price * 2.0).max(5.0);
                            let coin = self
                                .resources
                                .get("coin")
                                .copied()
                                .unwrap_or_else(BigNumber::zero);
                            if coin.gte(BigNumber::from_f64(seed_price)) {
                                self.resources.insert(
                                    "coin".to_string(),
                                    coin.sub_clamped(BigNumber::from_f64(seed_price)),
                                );
                                can_plant = true;
                            } else {
                                *ok_out = false;
                                return Ok(format!(
                                    "{} 种子不足（直购需 {:.0} 铜钱，或改种免费小萝卜）",
                                    crop.name, seed_price
                                ));
                            }
                        }
                        if can_plant {
                            if !self.discovered_crops.contains(&crop.id) {
                                self.discovered_crops.push(crop.id.clone());
                            }
                            if let Some(plot) = self.plots.iter_mut().find(|p| p.plot_id == plot_id) {
                                switch_plot_crop(plot, &crop);
                                let msg = format!(
                                    "地块 #{plot_id} 改种 {} (轮作连击 x{})",
                                    crop.name, plot.rotation_streak
                                );
                                self.push_event(msg.clone(), None);
                                msg
                            } else {
                                ok = false;
                                format!("未找到地块 #{plot_id}")
                            }
                        } else {
                            ok = false;
                            "种子不足".to_string()
                        }
                    }
                } else {
                    ok = false;
                    format!("未知作物 {crop_id}")
                }
            }
            GameCommand::IrrigateAll => {
                for plot in &mut self.plots {
                    plot.moisture = (plot.moisture + 40.0).min(100.0);
                }
                self.advance_task_progress(MiniTaskKind::IrrigateCount, 1);
                let msg = "手动提水灌溉：全地块湿度 +40%".to_string();
                self.push_event(msg.clone(), Some("fx_irrigate"));
                msg
            }
            GameCommand::UpgradeIrrigation => {
                if let Some((cost_u64, min_plots, desc)) =
                    irrigation_upgrade_spec(self.irrigation_tier)
                {
                    if self.plots.len() < min_plots {
                        ok = false;
                        format!("升级灌溉设施需先拥有至少 {min_plots} 块农田")
                    } else {
                        let cost = BigNumber::from_f64(cost_u64 as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.irrigation_tier += 1;
                            for p in &mut self.plots {
                                apply_irrigation_tier_to_plot(p, self.irrigation_tier);
                            }
                            let msg = format!("水利升级：{desc}");
                            self.push_event(msg.clone(), Some("fx_irrigate"));
                            msg
                        } else {
                            ok = false;
                            format!("升级灌溉需要 {cost_u64} 铜钱")
                        }
                    }
                } else {
                    ok = false;
                    "已达最高阶灌溉设施（木制水车）".to_string()
                }
            }
            GameCommand::UnlockPlot => {
                if self.plots.len() >= MAX_PLOTS {
                    ok = false;
                    format!("已达到时代 1 最大地块数 ({MAX_PLOTS} 块)")
                } else if self.reclaim_queue.active.is_some() {
                    ok = false;
                    "当前已有地块正在开垦中".to_string()
                } else {
                    let target_plot_id = (self.plots.len() + 1) as u32;
                    let gate = self.reclaim_gate_for(target_plot_id);
                    if !self.is_gate_met(&gate) {
                        ok = false;
                        format!("开垦地块 #{target_plot_id} 未满足条件：{}", gate.describe())
                    } else {
                        let (cost_u64, duration_secs, _) = reclaim_plot_spec(target_plot_id);
                        let cost = BigNumber::from_f64(cost_u64 as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.reclaim_queue.active = Some(ActiveReclaim {
                                target_plot_id,
                                elapsed_secs: 0.0,
                                duration_secs,
                            });
                            if self.workforce.allocated_on("reclaim") == 0
                                && self.workforce.idle_count() > 0
                            {
                                let _ = self.workforce.allocate_delta("reclaim", 1, 2);
                            }
                            let workers = self.workforce.allocated_on("reclaim");
                            let msg = if workers > 0 {
                                format!(
                                    "开启开垦地块 #{target_plot_id}（{workers} 人作业，基础耗时 {:.0}s）",
                                    duration_secs
                                )
                            } else {
                                format!(
                                    "已立项开垦地块 #{target_plot_id}，请先在「土地开垦」分配至少 1 名人力以推进进度"
                                )
                            };
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("铜钱不足，需要 {}", cost.format_short())
                        }
                    }
                }
            }
            GameCommand::BuySeed { crop_id, qty } => {
                let buy_qty = qty.max(1);
                if let Some(crop) = find_crop(&self.crops, &crop_id).cloned() {
                    if crop.id == "radish" {
                        self.inventory.add_seed("radish", buy_qty);
                        format!("免费领取小萝卜种子 x{buy_qty}")
                    } else if crop.category == CropCategory::Perennial
                        && (self.inventory.sapling_stock as u64) < buy_qty
                    {
                        ok = false;
                        format!(
                            "稀有果苗当前补货余量仅剩 {} 株（每 30m 补货）",
                            self.inventory.sapling_stock
                        )
                    } else {
                        let unit = (crop.base_price * 2.0).max(5.0);
                        let total = unit * (buy_qty as f64);
                        let cost = BigNumber::from_f64(total);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            if crop.category == CropCategory::Perennial {
                                self.inventory.sapling_stock =
                                    self.inventory.sapling_stock.saturating_sub(buy_qty as u32);
                            }
                            self.inventory.add_seed(&crop.id, buy_qty);
                            format!("集市购入 {} 种子 x{buy_qty} (-{:.0} 铜钱)", crop.name, total)
                        } else {
                            ok = false;
                            format!("购买 {} 种子 x{buy_qty} 需要 {:.0} 铜钱", crop.name, total)
                        }
                    }
                } else {
                    ok = false;
                    format!("未知作物 {crop_id}")
                }
            }
            GameCommand::SelectFishingSpot { spot_id } => {
                if let Some(spot) = self.spots.iter().find(|s| s.id == spot_id).cloned() {
                    if self.fishing.unlocked_spots.contains(&spot.id) {
                        self.fishing.active_spot_id = spot.id.clone();
                        self.fishing.cast_progress_secs = 0.0;
                        let msg = format!("已切换钓点至 {}", spot.name);
                        self.push_event(msg.clone(), None);
                        msg
                    } else {
                        let cost = BigNumber::from_f64(spot.unlock_cost as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.fishing.unlocked_spots.push(spot.id.clone());
                            self.fishing.active_spot_id = spot.id.clone();
                            self.fishing.cast_progress_secs = 0.0;
                            let msg = format!("解锁并切换钓点: {}", spot.name);
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("解锁 {} 需要 {} 铜钱", spot.name, spot.unlock_cost)
                        }
                    }
                } else {
                    ok = false;
                    format!("未知钓点 {spot_id}")
                }
            }
            GameCommand::OpenBottle => {
                if self.fishing.bottle_count == 0 {
                    ok = false;
                    "暂无待拆漂流瓶".to_string()
                } else {
                    self.fishing.bottle_count -= 1;
                    let coin_bonus = 60.0 + (self.rng.next_u32() % 60) as f64;
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(coin_bonus));
                    self.offline_flux_secs =
                        (self.offline_flux_secs + 120.0).min(MAX_OFFLINE_FLUX_SECS);
                    self.advance_task_progress(MiniTaskKind::OpenBottleCount, 1);
                    let mut frag_note = String::new();
                    if self.fishing.journal_fragments < JOURNAL_TOTAL_FRAGMENTS {
                        self.fishing.journal_fragments += 1;
                        let frags = self.fishing.journal_fragments;
                        if frags % 4 == 0 {
                            frag_note = format!(
                                "，拼齐《荒野手记》第{}章 (全局+8%)",
                                frags / 4
                            );
                        } else {
                            frag_note = format!("，得《荒野手记》残片 ({frags}/{JOURNAL_TOTAL_FRAGMENTS})");
                        }
                    }
                    if (self.rng.next_u32() % 100) < 35 {
                        self.compendium_state.add_clue("clue_fish", 1);
                    }
                    let msg = format!("拆开漂流瓶: +{coin_bonus:.0} 铜钱, +120s 沙漏{frag_note}");
                    self.push_event(msg.clone(), Some("fx_bottle"));
                    msg
                }
            }
            GameCommand::UnlockTech { tech_id } => {
                if self.unlocked_techs.contains(&tech_id) {
                    ok = false;
                    "该科技已解锁".to_string()
                } else if let Some(tech) = self.techs.iter().find(|t| t.id == tech_id).cloned() {
                    if let Some(ref pre_id) = tech.prereq_id {
                        if !self.unlocked_techs.contains(pre_id) {
                            let pre_name = self
                                .techs
                                .iter()
                                .find(|t| &t.id == pre_id)
                                .map(|t| t.name.as_str())
                                .unwrap_or(pre_id.as_str());
                            ok = false;
                            *ok_out = ok; return Ok(format!("需先研发前置科技「{pre_name}」"));
                        }
                    }
                    let cost = BigNumber::from_f64(tech.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.unlocked_techs.push(tech.id.clone());
                        self.stats.upsert_modifier(tech_to_modifier(&tech));
                        self.advance_task_progress(MiniTaskKind::UnlockTechCount, 1);
                        let msg = format!("研发成功: {} ({})", tech.name, tech.desc);
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    } else {
                        ok = false;
                        format!("研发 {} 需要 {} 铜钱", tech.name, tech.cost)
                    }
                } else {
                    ok = false;
                    format!("未知科技 {tech_id}")
                }
            }
            GameCommand::ClaimTask { task_id } => {
                if let Some(pos) = self
                    .active_tasks
                    .iter()
                    .position(|t| t.task_id == task_id && t.progress >= t.target)
                {
                    let claimed = self.active_tasks.remove(pos);
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(claimed.reward_coins as f64));
                    self.mastery.add_xp("tasks", claimed.reward_xp);
                    self.completed_tasks += 1;
                    let can_fish = self.is_era1_tab_unlocked("fishing");
                    let can_tech = self.is_era1_tab_unlocked("tech");
                    let next = roll_task_filtered(self.task_seq, can_fish, can_tech, &mut self.rng);
                    self.task_seq += 1;
                    self.active_tasks.push(next);
                    let msg = format!(
                        "完成任务 [{}]: +{} 铜钱",
                        claimed.title, claimed.reward_coins
                    );
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                } else {
                    ok = false;
                    "任务未达成或不存在".to_string()
                }
            }
            GameCommand::ClaimAllTasks => {
                let mut claimed_count = 0u32;
                let mut total_coins = 0u64;
                let mut idx = 0;
                while idx < self.active_tasks.len() {
                    if self.active_tasks[idx].progress >= self.active_tasks[idx].target {
                        let claimed = self.active_tasks.remove(idx);
                        total_coins += claimed.reward_coins;
                        self.mastery.add_xp("tasks", claimed.reward_xp);
                        claimed_count += 1;
                        self.completed_tasks += 1;
                    } else {
                        idx += 1;
                    }
                }
                let can_fish = self.is_era1_tab_unlocked("fishing");
                let can_tech = self.is_era1_tab_unlocked("tech");
                while self.active_tasks.len() < 3 {
                    let next = roll_task_filtered(self.task_seq, can_fish, can_tech, &mut self.rng);
                    self.task_seq += 1;
                    self.active_tasks.push(next);
                }
                if claimed_count == 0 {
                    ok = false;
                    "暂无可领取的任务".to_string()
                } else {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(total_coins as f64));
                    let msg = format!("一键领取 {claimed_count} 个任务: +{total_coins} 铜钱");
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                }
            }
            GameCommand::SellItem { item_id, amount } => {
                let Some((name, _, unit_price)) = self.resolve_item_meta(&item_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知物品 {item_id}"));
                };
                let mastery_mult = self.mastery.global_multiplier();
                let (sold_qty, locked) = match self.inventory.items.get_mut(&item_id) {
                    Some(entry) if entry.locked => (0, true),
                    Some(entry) if entry.quantity > 0 => {
                        let q = if amount == 0 {
                            entry.quantity
                        } else {
                            amount.min(entry.quantity)
                        };
                        entry.quantity -= q;
                        (q, false)
                    }
                    _ => (0, false),
                };
                if locked {
                    ok = false;
                    format!("{name} 已锁定，请先解锁后再出售")
                } else if sold_qty == 0 {
                    ok = false;
                    format!("仓库中暂无可出售的 {name}")
                } else {
                    if self
                        .inventory
                        .items
                        .get(&item_id)
                        .is_some_and(|e| e.quantity == 0 && !e.locked)
                    {
                        self.inventory.items.remove(&item_id);
                    }
                    self.inventory.total_sold_count += sold_qty;
                    let sat_active = self.market_saturation_active();
                    let sat_mult = self.inventory.saturation_multiplier(&item_id, sat_active);
                    self.inventory.record_sale(&item_id, sold_qty, sat_active);
                    let gain = (sold_qty as f64) * unit_price * sat_mult * mastery_mult;
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(gain));
                    let msg = format!(
                        "出售 {name} x{sold_qty}: +{} 铜钱",
                        BigNumber::from_f64(gain).format_short()
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::SellAll { category } => {
                let filter = category.as_deref().unwrap_or("all");
                let mastery_mult = self.mastery.global_multiplier();
                let sat_active = self.market_saturation_active();
                let is_auto = self.inventory.auto_sell && category.is_none();
                let mut total_gain = 0.0f64;
                let mut total_qty = 0u64;
                let mut sold_records: Vec<(String, u64)> = Vec::new();
                let keys: Vec<String> = self.inventory.items.keys().cloned().collect();
                for k in keys {
                    let Some((_, cat, unit_price)) = self.resolve_item_meta(&k) else {
                        continue;
                    };
                    if !cat.matches_filter(filter) {
                        continue;
                    }
                    let sat_mult = self.inventory.saturation_multiplier(&k, sat_active);
                    if is_auto && sat_mult < 0.50 {
                        continue;
                    }
                    if let Some(entry) = self.inventory.items.get_mut(&k) {
                        if !entry.locked && entry.quantity > 0 {
                            let q = entry.quantity;
                            entry.quantity = 0;
                            total_qty += q;
                            total_gain += (q as f64) * unit_price * sat_mult * mastery_mult;
                            sold_records.push((k.clone(), q));
                        }
                    }
                    if self
                        .inventory
                        .items
                        .get(&k)
                        .is_some_and(|e| e.quantity == 0 && !e.locked)
                    {
                        self.inventory.items.remove(&k);
                    }
                }
                for (k, q) in sold_records {
                    self.inventory.record_sale(&k, q, sat_active);
                }
                if total_qty == 0 {
                    ok = false;
                    "仓库暂无可出售的非锁定物品".to_string()
                } else {
                    self.inventory.total_sold_count += total_qty;
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(total_gain));
                    let msg = format!(
                        "仓库出售 {total_qty} 件物品: +{} 铜钱",
                        BigNumber::from_f64(total_gain).format_short()
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::ToggleItemLock { item_id } => {
                if let Some(entry) = self.inventory.items.get_mut(&item_id) {
                    entry.locked = !entry.locked;
                    let label = if entry.locked { "已锁定" } else { "已解锁" };
                    format!("{item_id} {label}")
                } else {
                    ok = false;
                    "仓库中未找到该物品".to_string()
                }
            }
            GameCommand::UpgradeWarehouse => {
                let cost_u64 = self.inventory.upgrade_cost();
                let cost = BigNumber::from_f64(cost_u64 as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    self.inventory.upgrade_level += 1;
                    self.inventory.capacity += WAREHOUSE_UPGRADE_STEP;
                    let msg = format!(
                        "仓库扩容成功 (Lv.{}): 容量提升至 {}",
                        self.inventory.upgrade_level, self.inventory.capacity
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("仓库扩容需要 {} 铜钱", cost.format_short())
                }
            }
            GameCommand::ToggleAutoSell => {
                self.inventory.auto_sell = !self.inventory.auto_sell;
                let msg = format!(
                    "入库自动直卖: {}",
                    if self.inventory.auto_sell { "开启" } else { "关闭" }
                );
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::UpgradePlotTier { plot_id } => {
                let Some(idx) = self.plots.iter().position(|p| p.plot_id == plot_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未找到地块 #{plot_id}"));
                };
                let cur_tier = self.plots[idx].land_tier;
                let Some(cost_u64) = land_tier_upgrade_cost(cur_tier) else {
                    ok = false;
                    *ok_out = ok; return Ok("该地块已达最高品阶（贡田）".to_string());
                };
                let cost = BigNumber::from_f64(cost_u64 as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    self.plots[idx].land_tier += 1;
                    let next_label = land_tier_label(self.plots[idx].land_tier);
                    let msg = format!("地块 #{plot_id} 改造为「{next_label}」");
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("改造需要 {} 铜钱", cost.format_short())
                }
            }
            GameCommand::ApplyGreenManure { plot_id } => {
                if let Some(plot) = self.plots.iter_mut().find(|p| p.plot_id == plot_id) {
                    apply_green_manure(plot);
                    let msg = format!(
                        "地块 #{plot_id} 绿肥翻压完成（pH {:.1} / 微生物 {:.0}%）",
                        plot.ph, plot.microbe
                    );
                    self.push_event(msg.clone(), Some("fx_irrigate"));
                    msg
                } else {
                    ok = false;
                    format!("未找到地块 #{plot_id}")
                }
            }
            GameCommand::SetIntercrop { plot_id, intercrop } => {
                let Some(kind) = IntercropKind::from_str_id(&intercrop) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知套种类型 {intercrop}"));
                };
                let Some(plot) = self.plots.iter_mut().find(|p| p.plot_id == plot_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未找到地块 #{plot_id}"));
                };
                let req_tier = match kind {
                    IntercropKind::None => 0,
                    IntercropKind::RiceFish | IntercropKind::UnderstoryMushroom => 1,
                    IntercropKind::FireflyAura => 2,
                };
                if plot.land_tier < req_tier {
                    ok = false;
                    format!("「{}」需将地块改造至「{}」以上", kind.label(), land_tier_label(req_tier))
                } else {
                    plot.intercrop = kind;
                    let msg = format!("地块 #{plot_id} 套种切换为「{}」", kind.label());
                    self.push_event(msg.clone(), None);
                    msg
                }
            }
            GameCommand::BuildWeatherDefense { defense_id } => {
                let (cost_u64, label, already) = match defense_id.as_str() {
                    "reservoir" => (
                        RESERVOIR_COST,
                        "蓄水池",
                        self.weather.defenses.reservoir_built,
                    ),
                    "frost_shed" => (
                        FROST_SHED_COST,
                        "防寒草棚",
                        self.weather.defenses.frost_shed_built,
                    ),
                    "windbreak" => (
                        WINDBREAK_COST,
                        "防风林带",
                        self.weather.defenses.windbreak_built,
                    ),
                    _ => {
                        ok = false;
                        *ok_out = ok; return Ok(format!("未知防灾设施 {defense_id}"));
                    }
                };
                if already {
                    ok = false;
                    format!("{label} 已建成")
                } else {
                    let cost = BigNumber::from_f64(cost_u64 as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        match defense_id.as_str() {
                            "reservoir" => self.weather.defenses.reservoir_built = true,
                            "frost_shed" => self.weather.defenses.frost_shed_built = true,
                            "windbreak" => self.weather.defenses.windbreak_built = true,
                            _ => {}
                        }
                        let msg = format!("防灾设施「{label}」建成！");
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("建造 {label} 需要 {cost_u64} 铜钱")
                    }
                }
            }
            GameCommand::ApplyBait { bait_id } => {
                if let Some(bait) = self.baits.iter().find(|b| b.id == bait_id).cloned() {
                    let cost = BigNumber::from_f64(bait.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.fishing.active_bait_id = Some(bait.id.clone());
                        self.fishing.bait_remaining_secs = BAIT_DURATION_SECS;
                        let msg = format!("投放窝料「{}」（持续 30 分钟）", bait.name);
                        self.push_event(msg.clone(), Some("fx_fish"));
                        msg
                    } else {
                        ok = false;
                        format!("投放 {} 需要 {} 铜钱", bait.name, bait.cost)
                    }
                } else {
                    ok = false;
                    format!("未知窝料 {bait_id}")
                }
            }
            GameCommand::SelectForageZone { zone_id } => {
                if let Some(zone) = self.forage_zones.iter().find(|z| z.id == zone_id).cloned() {
                    if self.foraging.unlocked_zones.contains(&zone.id) {
                        self.foraging.active_zone_id = zone.id.clone();
                        self.foraging.progress_secs = 0.0;
                        let msg = format!("切换采集区至「{}」", zone.name);
                        self.push_event(msg.clone(), None);
                        msg
                    } else {
                        let cost = BigNumber::from_f64(zone.unlock_cost as f64);
                        let coin = self
                            .resources
                            .get("coin")
                            .copied()
                            .unwrap_or_else(BigNumber::zero);
                        if coin.gte(cost) {
                            self.resources
                                .insert("coin".to_string(), coin.sub_clamped(cost));
                            self.foraging.unlocked_zones.push(zone.id.clone());
                            self.foraging.active_zone_id = zone.id.clone();
                            self.foraging.progress_secs = 0.0;
                            let msg = format!("解锁并前往采集区「{}」", zone.name);
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("解锁 {} 需要 {} 铜钱", zone.name, zone.unlock_cost)
                        }
                    }
                } else {
                    ok = false;
                    format!("未知采集区 {zone_id}")
                }
            }
            GameCommand::UnlockCompanion { companion_id } => {
                let norm_id = if companion_id == "crane" {
                    "pigeon_heiyu".to_string()
                } else {
                    companion_id
                };
                let Some(def) = self
                    .companion_defs
                    .iter()
                    .find(|d| d.id == norm_id)
                    .cloned()
                else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知伴侣 {norm_id}"));
                };
                let already = self
                    .companions_state
                    .companions
                    .iter()
                    .any(|c| c.id == norm_id && c.unlocked);
                if already {
                    ok = false;
                    format!("{} 已入驻", def.name)
                } else {
                    let cost = BigNumber::from_f64(def.unlock_cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        if let Some(prog) = self
                            .companions_state
                            .companions
                            .iter_mut()
                            .find(|c| c.id == norm_id)
                        {
                            prog.unlocked = true;
                        }
                        let msg = format!("结识田园伴侣「{}」!", def.name);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("结识 {} 需要 {} 铜钱", def.name, def.unlock_cost)
                    }
                }
            }
            GameCommand::FeedCompanion { companion_id } => {
                let Some(def) = self
                    .companion_defs
                    .iter()
                    .find(|d| d.id == companion_id)
                    .cloned()
                else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知伴侣 {companion_id}"));
                };
                let Some((unlocked, level)) = self
                    .companions_state
                    .companions
                    .iter()
                    .find(|c| c.id == companion_id)
                    .map(|c| (c.unlocked, c.level))
                else {
                    ok = false;
                    *ok_out = ok; return Ok("伴侣状态异常".to_string());
                };
                if !unlocked {
                    ok = false;
                    format!("请先结识 {}", def.name)
                } else if level >= MAX_COMPANION_LEVEL {
                    ok = false;
                    format!("{} 已达最高好感 Lv.{}", def.name, MAX_COMPANION_LEVEL)
                } else {
                    let cost_u64 = companion_feed_cost(level);
                    let cost = BigNumber::from_f64(cost_u64 as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        if let Some(prog) = self
                            .companions_state
                            .companions
                            .iter_mut()
                            .find(|c| c.id == companion_id)
                        {
                            prog.level += 1;
                        }
                        let msg = format!("喂养 {} 升至 Lv.{}", def.name, level + 1);
                        self.push_event(msg.clone(), Some("fx_companion"));
                        msg
                    } else {
                        ok = false;
                        format!("喂养升级需要 {cost_u64} 铜钱")
                    }
                }
            }
            GameCommand::UpgradeTool { tool_id } => {
                let Some(def) = self.tool_defs.iter().find(|t| t.id == tool_id).cloned() else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知农具 {tool_id}"));
                };
                if self.tools.active_forge.is_some() {
                    ok = false;
                    "当前已有农具正在锻造中".to_string()
                } else {
                    let cur_tier = self
                        .tools
                        .tools
                        .iter()
                        .find(|t| t.id == tool_id)
                        .map(|t| t.tier)
                        .unwrap_or(0);
                    let Some(cost_u64) = tool_upgrade_cost(cur_tier) else {
                        ok = false;
                        *ok_out = ok; return Ok(format!("{} 已达精钢满阶", def.name));
                    };
                    let cost = BigNumber::from_f64(cost_u64 as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        let duration_secs = tool_forge_duration_secs(cur_tier);
                        self.tools.active_forge = Some(ActiveForge {
                            tool_id: tool_id.clone(),
                            target_tier: cur_tier + 1,
                            elapsed_secs: 0.0,
                            duration_secs,
                        });
                        if self.workforce.allocated_on("forging") == 0
                            && self.workforce.idle_count() > 0
                        {
                            let _ = self.workforce.allocate_delta("forging", 1, 2);
                        }
                        let workers = self.workforce.allocated_on("forging");
                        let msg = if workers > 0 {
                            format!(
                                "开始锻造 {} → {}（{}人作业，基础 {:.0}s）",
                                def.name,
                                tool_tier_label(cur_tier + 1),
                                workers,
                                duration_secs
                            )
                        } else {
                            format!(
                                "已立项锻造 {}，请在工坊「锻造人力」分配至少 1 人以推进",
                                def.name
                            )
                        };
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("升阶 {} 需要 {cost_u64} 铜钱", def.name)
                    }
                }
            }
            GameCommand::ToggleLockAffix { tool_id, affix_id } => {
                match self.tools.toggle_lock_affix(&tool_id, &affix_id) {
                    Ok(locked) => {
                        if locked {
                            "已锁定该词条，洗练时将保留".to_string()
                        } else {
                            "已解锁该词条".to_string()
                        }
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::ReforgeTool { tool_id } => {
                let Some(def) = self.tool_defs.iter().find(|t| t.id == tool_id).cloned() else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知农具 {tool_id}"));
                };
                let cur_tier = self
                    .tools
                    .tools
                    .iter()
                    .find(|t| t.id == tool_id)
                    .map(|t| t.tier)
                    .unwrap_or(0);
                let cost_u64 = tool_reforge_cost(cur_tier);
                let cost = BigNumber::from_f64(cost_u64 as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    if let Some(names) =
                        self.tools.reforge_tool(&tool_id, &self.affixes, &mut self.rng)
                    {
                        let msg = format!("{} 洗练词条: [{}]", def.name, names.join(" / "));
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    } else {
                        ok = false;
                        "洗练失败".to_string()
                    }
                } else {
                    ok = false;
                    format!("洗练 {} 需要 {cost_u64} 铜钱", def.name)
                }
            }
            GameCommand::UnlockTotem { totem_id } => {
                if self.totem_grid.unlocked_totems.contains(&totem_id) {
                    ok = false;
                    "该图腾已解锁".to_string()
                } else if let Some(def) = self.totem_defs.iter().find(|d| d.id == totem_id).cloned()
                {
                    let cost = BigNumber::from_f64(def.unlock_cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.totem_grid.unlocked_totems.push(def.id.clone());
                        let msg = format!("解锁田间图腾「{}」", def.name);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("解锁 {} 需要 {} 铜钱", def.name, def.unlock_cost)
                    }
                } else {
                    ok = false;
                    format!("未知图腾 {totem_id}")
                }
            }
            GameCommand::PlaceTotem { slot, totem_id } => {
                if (slot as usize) >= 9 {
                    ok = false;
                    "九宫格槽位超出范围 (0..8)".to_string()
                } else if let Some(tid) = totem_id {
                    if !self.totem_grid.unlocked_totems.contains(&tid) {
                        ok = false;
                        "请先解锁该图腾".to_string()
                    } else {
                        for s in &mut self.totem_grid.grid {
                            if s.as_deref() == Some(tid.as_str()) {
                                *s = None;
                            }
                        }
                        self.totem_grid.grid[slot as usize] = Some(tid);
                        let bonus = evaluate_grid(&self.totem_grid, &self.totem_defs);
                        let msg = if bonus.bagua_resonance {
                            "图腾落位成功，触发《九宫八卦田》共鸣 (+25%)!".to_string()
                        } else {
                            format!("图腾已落位于 #{}（相邻共鸣 {} 对）", slot + 1, bonus.synergy_pairs)
                        };
                        self.push_event(msg.clone(), None);
                        msg
                    }
                } else {
                    self.totem_grid.grid[slot as usize] = None;
                    format!("已清空九宫格槽位 #{}", slot + 1)
                }
            }
            GameCommand::BrewTea { tea_id } => {
                let target_id = if tea_id.is_empty() {
                    self.tea
                        .last_brewed_tea_id
                        .clone()
                        .unwrap_or_else(|| "green_tea".to_string())
                } else {
                    tea_id
                };
                let Some(def) = self.tea_defs.iter().find(|t| t.id == target_id).cloned() else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知茶饮 {target_id}"));
                };
                let used_dried = if let Some(cnt) = self.tea.dried_stock.get_mut(&def.id) {
                    if *cnt > 0 {
                        *cnt -= 1;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                let paid = if used_dried {
                    true
                } else {
                    let cost = BigNumber::from_f64(def.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        true
                    } else {
                        false
                    }
                };
                if paid {
                    if self.tea.active_tea_id.is_none() || self.tea.remaining_secs <= 0.0 {
                        self.tea.active_tea_id = Some(def.id.clone());
                        self.tea.remaining_secs = def.duration_secs;
                    } else {
                        self.tea.second_tea_id = Some(def.id.clone());
                        self.tea.second_remaining_secs = def.duration_secs;
                    }
                    self.tea.last_brewed_tea_id = Some(def.id.clone());
                    self.tea.total_brewed += 1;
                    if !self.tea.discovered_teas.contains(&def.id) {
                        self.tea.discovered_teas.push(def.id.clone());
                    }
                    let src = if used_dried { "（消耗晒茶库存）" } else { "" };
                    let msg = format!("冲泡「{}」{src}: {}", def.name, def.desc);
                    self.push_event(msg.clone(), Some("fx_tea"));
                    msg
                } else {
                    ok = false;
                    format!("冲泡 {} 需要 {} 铜钱", def.name, def.cost)
                }
            }
            GameCommand::DryTea { tea_id } => {
                if self.tea.drying.is_some() {
                    ok = false;
                    "晒架当前已有茶饮正在晾晒中".to_string()
                } else if let Some(def) = self.tea_defs.iter().find(|t| t.id == tea_id).cloned() {
                    let dry_cost = (def.cost / 2).max(20);
                    let cost = BigNumber::from_f64(dry_cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.tea.drying = Some(ActiveTeaDrying {
                            tea_id: def.id.clone(),
                            elapsed_secs: 0.0,
                            duration_secs: TEA_DRY_DURATION_SECS,
                        });
                        let msg = format!("田边晒架开始晾晒「{}」（5m，成本减半）", def.name);
                        self.push_event(msg.clone(), Some("fx_tea"));
                        msg
                    } else {
                        ok = false;
                        format!("晾晒 {} 需要 {dry_cost} 铜钱", def.name)
                    }
                } else {
                    ok = false;
                    format!("未知茶饮 {tea_id}")
                }
            }
            GameCommand::ToggleTeaAutoRefill => {
                self.tea.auto_refill = !self.tea.auto_refill;
                let msg = format!(
                    "茶饮自动续杯: {}",
                    if self.tea.auto_refill { "开启" } else { "关闭" }
                );
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::BuildInsectTrap => {
                if self.ecology.trap_lamp_built {
                    ok = false;
                    "诱虫灯与虫屋已建成".to_string()
                } else {
                    let cost = BigNumber::from_f64(INSECT_TRAP_COST as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.ecology.trap_lamp_built = true;
                        let msg = "建成田间诱虫灯/虫屋（每 2m 自动挂机捕虫）".to_string();
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("建造诱虫灯需要 {INSECT_TRAP_COST} 铜钱")
                    }
                }
            }
            GameCommand::EquipInsectAura { slot, insect_id } => {
                if (slot as usize) >= 4 {
                    ok = false;
                    "光环槽位编号必须为 0~3".to_string()
                } else if let Some(iid) = insect_id {
                    if !self.ecology.discovered_insects.contains(&iid) {
                        ok = false;
                        "尚未捕获该昆虫，无法装配".to_string()
                    } else {
                        for s in &mut self.ecology.aura_slots {
                            if s.as_deref() == Some(iid.as_str()) {
                                *s = None;
                            }
                        }
                        self.ecology.aura_slots[slot as usize] = Some(iid.clone());
                        format!("昆虫光环槽 #{} 已装配 {iid}", slot + 1)
                    }
                } else {
                    self.ecology.aura_slots[slot as usize] = None;
                    format!("已清空昆虫光环槽 #{}", slot + 1)
                }
            }
            GameCommand::StartBreeding { parent_a, parent_b } => {
                if self.genetics.active.is_some() {
                    ok = false;
                    "当前已有正在进行的杂交队列".to_string()
                } else {
                    self.genetics.active = Some(ActiveBreeding {
                        parent_a: parent_a.clone(),
                        parent_b: parent_b.clone(),
                        progress_secs: 0.0,
                        duration_secs: BREEDING_DURATION_SECS,
                    });
                    let msg = format!("开启双亲杂交授粉: {parent_a} × {parent_b}");
                    self.push_event(msg.clone(), Some("fx_genetics"));
                    msg
                }
            }
            GameCommand::ClaimBreeding => {
                if let Some((mut gene, mut newly)) =
                    claim_breeding(&mut self.genetics, &self.genes, &mut self.rng)
                {
                    let was_catalyzed = self.breeding_catalyst_active;
                    self.breeding_catalyst_active = false;
                    if was_catalyzed && !newly {
                        if let Some(unowned) = self
                            .genes
                            .iter()
                            .find(|g| !self.genetics.unlocked_genes.contains(&g.id))
                            .cloned()
                        {
                            self.genetics.unlocked_genes.push(unowned.id.clone());
                            gene = unowned;
                            newly = true;
                        }
                    }
                    let msg = if was_catalyzed && newly {
                        format!("催化杂交培育出新基因「{}」({}): {}", gene.name, gene.id, gene.desc)
                    } else if newly {
                        format!("杂交培育出新基因「{}」({}): {}", gene.name, gene.id, gene.desc)
                    } else {
                        format!("杂交收获稳态良种「{}」", gene.name)
                    };
                    self.push_event(msg.clone(), Some("fx_genetics"));
                    msg
                } else {
                    ok = false;
                    "暂无可收获的杂交队列".to_string()
                }
            }
            GameCommand::GraftTrees { tree_a, tree_b } => {
                if self.genetics.grafts.len() >= MAX_GRAFTS {
                    ok = false;
                    format!("最多同时培育 {MAX_GRAFTS} 株双树嫁接果树")
                } else if tree_a == tree_b {
                    ok = false;
                    "请选择两种不同的多年生果树进行嫁接".to_string()
                } else {
                    let a_def = find_crop(&self.crops, &tree_a)
                        .filter(|c| c.category == CropCategory::Perennial)
                        .cloned();
                    let b_def = find_crop(&self.crops, &tree_b)
                        .filter(|c| c.category == CropCategory::Perennial)
                        .cloned();
                    match (a_def, b_def) {
                        (Some(a), Some(b)) => {
                            let cost = BigNumber::from_f64(GRAFT_COST as f64);
                            let coin = self
                                .resources
                                .get("coin")
                                .copied()
                                .unwrap_or_else(BigNumber::zero);
                            if coin.gte(cost) {
                                self.resources
                                    .insert("coin".to_string(), coin.sub_clamped(cost));
                                let g_id = format!("graft_{}_{}", a.id, b.id);
                                let name = format!("{}×{}嫁接株", a.name, b.name);
                                self.genetics.grafts.push(GraftedTree {
                                    id: g_id,
                                    tree_a: a.id,
                                    tree_b: b.id,
                                    name: name.clone(),
                                    bonus_pct: 12,
                                });
                                let msg = format!("双树嫁接成功：「{name}」（全产率 +12%）");
                                self.push_event(msg.clone(), Some("fx_genetics"));
                                msg
                            } else {
                                ok = false;
                                format!("双树嫁接需要 {GRAFT_COST} 铜钱")
                            }
                        }
                        _ => {
                            ok = false;
                            "嫁接仅支持多年生果树品种".to_string()
                        }
                    }
                }
            }
            GameCommand::NurtureBonsai => {
                if self.bonsai.stage >= MAX_BONSAI_STAGE {
                    ok = false;
                    "案头盆景已达最高境界（传世古盆）".to_string()
                } else {
                    let term = current_solar_term(self.world_time_secs, &self.solar_terms);
                    let up = nurture_bonsai(&mut self.bonsai, term.season == "冬");
                    let msg = if up {
                        format!("拂尘赏景，案头盆景自然晋升至 Lv.{}!", self.bonsai.stage)
                    } else {
                        "已免费拂尘赏景，三槽盆景随真实挂机与专注持续成长".to_string()
                    };
                    self.push_event(msg.clone(), Some("fx_bonsai"));
                    msg
                }
            }
            GameCommand::UseClue { clue_id } => {
                let candidates = self.compendium_candidates();
                let discovered = self.compendium_discovered_set();
                match self
                    .compendium_state
                    .use_clue_reveal(&clue_id, &candidates, &discovered)
                {
                    Ok(ClueRevealOutcome::Revealed {
                        entry_name,
                        hint_text,
                        ..
                    }) => {
                        let msg = format!("线索揭示「{entry_name}」：{hint_text}");
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    }
                    Ok(ClueRevealOutcome::OverflowConverted { coins }) => {
                        let coin = self
                            .resources
                            .entry("coin".to_string())
                            .or_insert_with(BigNumber::zero);
                        *coin = coin.add(BigNumber::from_f64(coins as f64));
                        self.mastery.add_xp("compendium", 50.0);
                        let msg = format!("图鉴提示已全揭示，线索自动转化为 +{coins} 铜钱与精通经验");
                        self.push_event(msg.clone(), Some("fx_sell"));
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::ResolveTraveler { choice } => {
                if let Some(tr) = self.events_state.pending_traveler.take() {
                    self.events_state.travelers_hosted += 1;
                    if (self.rng.next_u32() % 100) < 40 {
                        self.compendium_state.add_clue("clue_traveler", 1);
                    }
                    let msg = if choice == 0 {
                        let coin = self
                            .resources
                            .entry("coin".to_string())
                            .or_insert_with(BigNumber::zero);
                        *coin = coin.add(BigNumber::from_f64(160.0));
                        format!("接待 {}（{}）: +160 铜钱", tr.name, tr.choice_a_label)
                    } else {
                        self.offline_flux_secs =
                            (self.offline_flux_secs + 160.0).min(MAX_OFFLINE_FLUX_SECS);
                        format!("接待 {}（{}）: +160s 沙漏", tr.name, tr.choice_b_label)
                    };
                    self.push_event(msg.clone(), Some("fx_traveler"));
                    msg
                } else {
                    ok = false;
                    "当前暂无过路旅人来访".to_string()
                }
            }
            GameCommand::PlaceWeatherGuess { weather_kind } => {
                let target = if weather_kind == "hint" {
                    Some(self.events_state.guess.hint_weather)
                } else {
                    weather_from_str(&weather_kind)
                };
                if let Some(w) = target {
                    self.events_state.guess.guessed_weather = Some(w);
                    let msg = format!("已下注农谚气象竞猜: {}", w.name());
                    self.push_event(msg.clone(), None);
                    msg
                } else {
                    ok = false;
                    format!("未知气象类型 {weather_kind}")
                }
            }
            GameCommand::ClaimMilestone { milestone_id } => {
                if self.claimed_milestones.contains(&milestone_id) {
                    ok = false;
                    "该里程碑奖励已领取".to_string()
                } else if let Some(m) = self.milestones.iter().find(|m| m.id == milestone_id).cloned() {
                    let prog = self.milestone_progress(m.metric);
                    if prog >= m.target {
                        self.claimed_milestones.push(m.id.clone());
                        let coin = self
                            .resources
                            .entry("coin".to_string())
                            .or_insert_with(BigNumber::zero);
                        *coin = coin.add(BigNumber::from_f64(m.reward_coins as f64));
                        self.mastery.add_xp("milestones", m.reward_xp);
                        let msg = format!("达成里程碑 [{}]: +{} 铜钱", m.title, m.reward_coins);
                        self.push_event(msg.clone(), Some("fx_task"));
                        msg
                    } else {
                        ok = false;
                        format!("尚未达成 {} ({prog}/{})", m.title, m.target)
                    }
                } else {
                    ok = false;
                    format!("未知里程碑 {milestone_id}")
                }
            }
            GameCommand::ClaimAllMilestones => {
                let mut count = 0u32;
                let mut total_coins = 0u64;
                let to_claim: Vec<MilestoneDef> = self
                    .milestones
                    .iter()
                    .filter(|m| {
                        !self.claimed_milestones.contains(&m.id)
                            && self.milestone_progress(m.metric) >= m.target
                    })
                    .cloned()
                    .collect();
                for m in to_claim {
                    self.claimed_milestones.push(m.id);
                    total_coins += m.reward_coins;
                    self.mastery.add_xp("milestones", m.reward_xp);
                    count += 1;
                }
                if count == 0 {
                    ok = false;
                    "暂无可领取的里程碑奖励".to_string()
                } else {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(total_coins as f64));
                    let msg = format!("一键领取 {count} 项里程碑: +{total_coins} 铜钱");
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                }
            }
            GameCommand::CompleteHarvestFestival => {
                if self.endgame.festival_completed {
                    ok = false;
                    "【十里丰收祭】已举办完成".to_string()
                } else {
                    let reqs_met = self.plots.len() >= FESTIVAL_REQUIRED_PLOTS
                        && self.unlocked_techs.len() >= FESTIVAL_REQUIRED_TECHS
                        && self.compendium_discovered_total() >= FESTIVAL_REQUIRED_COMPENDIUM;
                    let cost = BigNumber::from_f64(FESTIVAL_COIN_COST as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if !reqs_met {
                        ok = false;
                        format!(
                            "尚未满足【十里丰收祭】前置条件（{FESTIVAL_REQUIRED_PLOTS}块地 / {FESTIVAL_REQUIRED_TECHS}项科技 / {FESTIVAL_REQUIRED_COMPENDIUM}项手账）"
                        )
                    } else if !coin.gte(cost) {
                        ok = false;
                        format!("举办【十里丰收祭】需要 {} 铜钱", cost.format_short())
                    } else {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.endgame.festival_completed = true;
                        self.endgame.farm_manager_unlocked = true;
                        self.endgame.farm_manager_enabled = true;
                        self.endgame.era2_ready = true;
                        let msg = "🎉 举办【十里丰收祭】成功! 解锁「农田管家」全托管与时代 2 跃迁资格 (+30% 永久产率)";
                        self.push_event(msg.to_string(), Some("fx_festival"));
                        push_chronicle(
                            &mut self.chronicles,
                            ChronicleEntry {
                                ts_ms: self.last_tick_ms,
                                era: 1,
                                tag: "endgame".to_string(),
                                text: "时代 1·荒野农耕：圆满举办【十里丰收祭】，农田管家正式接管旧产线。".to_string(),
                            },
                        );
                        msg.to_string()
                    }
                }
            }
            GameCommand::ToggleFarmManager => {
                if !self.endgame.farm_manager_unlocked {
                    ok = false;
                    "需先完成 Day 14【十里丰收祭】解锁农田管家".to_string()
                } else {
                    self.endgame.farm_manager_enabled = !self.endgame.farm_manager_enabled;
                    let msg = format!(
                        "农田管家全托管: {}",
                        if self.endgame.farm_manager_enabled { "开启" } else { "暂停" }
                    );
                    self.push_event(msg.clone(), None);
                    msg
                }
            }
            GameCommand::AllocateWorkforce { node_id, delta } => {
                let cap = default_workforce_nodes()
                    .into_iter()
                    .find(|n| n.node_id == node_id)
                    .map(|n| n.default_cap)
                    .unwrap_or(16);
                match self.workforce.allocate_delta(&node_id, delta, cap) {
                    Ok(count) => format!("岗位「{node_id}」当前分配 {count} 人"),
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::FillWorkforce { node_id } => {
                let cap = default_workforce_nodes()
                    .into_iter()
                    .find(|n| n.node_id == node_id)
                    .map(|n| n.default_cap)
                    .unwrap_or(16);
                let count = self.workforce.fill_node(&node_id, cap);
                format!("已将「{node_id}」补满至 {count} 人")
            }
            GameCommand::ReclaimIdleWorkforce => {
                let released = self.workforce.reclaim_all();
                let msg = format!("已一键召回全部在岗人力 ({released} 人)");
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::UpgradeHousing => {
                if let Some(next_tier) = self.workforce.next_housing_tier() {
                    let cost = BigNumber::from_f64(next_tier.cost as f64);
                    let coin = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero);
                    if coin.gte(cost) {
                        self.resources
                            .insert("coin".to_string(), coin.sub_clamped(cost));
                        self.workforce.apply_housing_upgrade(&next_tier);
                        let msg = format!(
                            "居所扩建为「{}」，人口上限提升至 {} 人!",
                            next_tier.name, self.workforce.total_capacity
                        );
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("扩建「{}」需要 {} 铜钱", next_tier.name, next_tier.cost)
                    }
                } else {
                    ok = false;
                    "居所已达时代 1 最高阶（12 人满编）".to_string()
                }
            }
            GameCommand::ToggleMoraleRation => {
                self.workforce.morale_ration_enabled = !self.workforce.morale_ration_enabled;
                let active = self.workforce.morale_ration_enabled && self.has_morale_supply();
                let msg = if self.workforce.morale_ration_enabled {
                    if active {
                        "已开启口粮/茶饮补给，全员【干劲十足 +25%】生效中".to_string()
                    } else {
                        "已开启口粮/茶饮补给（待泡茶或仓库备主粮后生效 +25%）".to_string()
                    }
                } else {
                    "已关闭口粮/茶饮补给".to_string()
                };
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::FocusReforgeTool { tool_id } => {
                let Some(def) = self.tool_defs.iter().find(|t| t.id == tool_id).cloned() else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知工具 {tool_id}"));
                };
                if self.workflow_energy < 10.0 {
                    ok = false;
                    "专注磨刀石免费洗练需要 10 点农忙精力".to_string()
                } else if let Some(names) =
                    self.tools.reforge_tool(&tool_id, &self.affixes, &mut self.rng)
                {
                    self.workflow_energy -= 10.0;
                    let msg = format!("【农忙精力 -10】{} 免费洗练词条: [{}]", def.name, names.join(" / "));
                    self.push_event(msg.clone(), Some("fx_tech"));
                    msg
                } else {
                    ok = false;
                    "洗练失败".to_string()
                }
            }
            GameCommand::FocusEnchantTools => {
                if self.workflow_energy < 15.0 {
                    ok = false;
                    "全套工具锋利附魔需要 15 点农忙精力".to_string()
                } else {
                    self.workflow_energy -= 15.0;
                    self.tool_enchant_secs = TOOL_ENCHANT_DURATION_SECS;
                    for t in &mut self.tools.tools {
                        t.sharpness = 100.0;
                    }
                    let msg = "【农忙精力 -15】全套 6 件农具已附魔（1h 锋利度 +25%）".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::CatalyzeBreeding => {
                if self.genetics.active.is_none() {
                    ok = false;
                    "当前暂无进行中的杂交队列".to_string()
                } else if self.breeding_catalyst_active {
                    ok = false;
                    "本轮杂交已注入过农忙精力催化".to_string()
                } else if self.workflow_energy < 30.0 {
                    ok = false;
                    "育种变异催化需要 30 点农忙精力".to_string()
                } else {
                    self.workflow_energy -= 30.0;
                    self.breeding_catalyst_active = true;
                    let msg = "【农忙精力 -30】已注入育种变异催化，本轮稀有基因概率大幅提升!".to_string();
                    self.push_event(msg.clone(), Some("fx_genetics"));
                    msg
                }
            }
            GameCommand::PulseFocus { active_secs } => {
                self.focus_energy =
                    (self.focus_energy + active_secs.max(0.0) * FOCUS_GAIN_PER_ACTIVE_SEC)
                        .min(100.0);
                self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                self.focus_idle_secs = 0.0;
                "专注能量已充能（1m 缓冲已刷新）".to_string()
            }
            GameCommand::ConsumeOfflineFlux { secs } => {
                let used = secs.clamp(0.0, self.offline_flux_secs);
                if used <= 0.0 {
                    ok = false;
                    "离线时间沙漏不足".to_string()
                } else {
                    self.offline_flux_secs -= used;
                    let steps = (used / MACRO_STEP_SECS).floor() as u64;
                    let rem = used - (steps as f64 * MACRO_STEP_SECS);
                    for _ in 0..steps {
                        self.step(MACRO_STEP_SECS);
                    }
                    if rem > 0.0 {
                        self.step(rem);
                    }
                    let msg = format!("已消耗沙漏加速 {:.0} 秒", used);
                    self.push_event(msg.clone(), Some("fx_flux"));
                    msg
                }
            }
            GameCommand::ToggleAutoReplant => {
                self.auto_replant = !self.auto_replant;
                let msg = format!(
                    "自动补种队列: {}",
                    if self.auto_replant { "开启" } else { "暂停" }
                );
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::ActivateFocusOverdrive => {
                self.focus_energy = 100.0;
                self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                self.focus_idle_secs = 0.0;
                if self.workflow_energy >= 20.0 {
                    self.workflow_energy -= 20.0;
                    self.overdrive_secs = OVERDRIVE_DURATION_SECS;
                    if let Some(mut reclaim) = self.reclaim_queue.active.take() {
                        reclaim.elapsed_secs += 900.0;
                        if reclaim.elapsed_secs >= reclaim.duration_secs {
                            self.complete_reclaim_plot(reclaim.target_plot_id);
                        } else {
                            self.reclaim_queue.active = Some(reclaim);
                        }
                    }
                    if let Some(forge) = &mut self.tools.active_forge {
                        forge.elapsed_secs =
                            (forge.elapsed_secs + 900.0).min(forge.duration_secs);
                    }
                    if let Some(active) = &mut self.genetics.active {
                        active.progress_secs =
                            (active.progress_secs + 900.0).min(active.duration_secs);
                    }
                    let msg = "【农忙精力 -20】开启 10m 农忙狂风（全产速 x2，开垦/锻造/育种推进 15m）".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                } else {
                    let msg = "已拉满专注能量 (100%)，凝结 ≥20 点农忙精力可开启农忙狂风".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::ToggleDisguiseSkin { skin_id } => {
                self.skin_id = skin_id;
                let msg = format!("已切换伪装皮肤: {}", self.skin_id);
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::SetBossHidden { hidden } => {
                self.boss_hidden = hidden;
                if hidden {
                    "已进入老板键隐身态".to_string()
                } else {
                    "已恢复浮条显示".to_string()
                }
            }
            other => return Err(other),
        };
        *ok_out = ok;
        Ok(message)
    }
}
