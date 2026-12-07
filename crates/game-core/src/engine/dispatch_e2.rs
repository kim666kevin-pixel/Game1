use super::prelude::*;

impl GameEngine {
    pub(crate) fn dispatch_e2(&mut self, cmd: GameCommand, ok_out: &mut bool) -> Result<String, GameCommand> {
        let mut ok = *ok_out;
        let message = match cmd {
            GameCommand::EnterEra2 => {
                if self.era2.unlocked {
                    ok = false;
                    "已进入时代 2：自给家园".to_string()
                } else if !self.endgame.festival_completed {
                    ok = false;
                    "需先通关【十里丰收祭】才可迈入时代 2".to_string()
                } else {
                    let copper = self
                        .resources
                        .get("coin")
                        .copied()
                        .unwrap_or_else(BigNumber::zero)
                        .to_f64_clamped();
                    let converted = (copper / 1000.0).min(ERA2_STARTING_SILVER_CAP).max(100.0);
                    self.era2.unlocked = true;
                    // 启动银币不计入时代 2 新增累计赚取银币（total_silver_earned），避免污染后续板块解锁门槛
                    self.era2.silver_coins = BigNumber::from_f64(
                        self.era2.silver_coins.to_f64_clamped() + converted,
                    );
                    let released = self.workforce.total_capacity.clamp(4, 12);
                    self.era2.workforce.total_capacity = released;
                    self.era2.workforce.enforce_invariant();
                    self.endgame.farm_manager_unlocked = true;
                    self.endgame.farm_manager_enabled = true;
                    let msg = format!(
                        "正式迈入时代 2【自给家园】！兑换启动银币 {:.0}，农田管家 0 占用接管旧产线，释放 {released} 名庄园雇工！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 2,
                            tag: "era_start".to_string(),
                            text: "时代 2·自给家园：迈入庄园时代，开启畜牧、加工坊与地下陈酿酒窖。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        2,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra2Workforce { node_id, delta } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let cap = era2_workforce_nodes()
                        .into_iter()
                        .find(|n| n.node_id == node_id)
                        .map(|n| n.default_cap)
                        .unwrap_or(12);
                    match self.era2.workforce.allocate_delta(&node_id, delta, cap) {
                        Ok(cnt) => format!("时代 2 岗位「{node_id}」当前分配 {cnt} 名雇工"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra2Workforce { node_id } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let cap = era2_workforce_nodes()
                        .into_iter()
                        .find(|n| n.node_id == node_id)
                        .map(|n| n.default_cap)
                        .unwrap_or(12);
                    let cnt = self.era2.workforce.fill_node(&node_id, cap);
                    format!("已将时代 2「{node_id}」补满至 {cnt} 名雇工")
                }
            }
            GameCommand::ReclaimEra2IdleWorkforce => {
                let released = self.era2.workforce.reclaim_all();
                let msg = format!("已召回全部时代 2 在岗雇工 ({released} 人)");
                self.push_event(msg.clone(), None);
                msg
            }
            GameCommand::UpgradeEra2Dorm => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let tiers = era2_dorm_tiers();
                    if let Some(next) = tiers
                        .into_iter()
                        .find(|t| t.level == self.era2.workforce.housing_level + 1)
                    {
                        if self.era2.spend_silver(next.cost as f64) {
                            self.era2.workforce.housing_level = next.level;
                            self.era2.workforce.total_capacity =
                                self.era2.workforce.total_capacity.max(next.capacity);
                            let msg = format!(
                                "雇工宿舍扩建为「{}」，庄园雇工上限提升至 {} 人！",
                                next.name, self.era2.workforce.total_capacity
                            );
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("扩建「{}」需要 {} 银币", next.name, next.cost)
                        }
                    } else {
                        ok = false;
                        "雇工宿舍已达时代 2 最高阶（36 人满编）".to_string()
                    }
                }
            }
            GameCommand::SetTrusteeshipRatios {
                feed_pct,
                cellar_pct,
                market_pct,
            } => match self
                .era2
                .trusteeship
                .set_ratios(feed_pct, cellar_pct, market_pct)
            {
                Ok(()) => format!(
                    "托管流向已调整：饲料 {feed_pct}% / 酒窖灶台 {cellar_pct}% / 集市 {market_pct}%"
                ),
                Err(err) => {
                    ok = false;
                    err
                }
            },
            GameCommand::SetTrusteeshipSafetyFloor { floor } => {
                self.era2.trusteeship.set_safety_floor(floor);
                format!(
                    "时代 1 原料安全库存底线已设为 {}",
                    self.era2.trusteeship.safety_stock_floor
                )
            }
            GameCommand::BuildOrUpgradeBarn {
                barn_id,
                target_tier,
            } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else {
                    let mut silver_f64 = self.era2.silver_coins.to_f64_clamped();
                    match build_or_upgrade_barn(
                        &mut self.era2.livestock,
                        &mut silver_f64,
                        self.era2.reputation,
                        barn_id,
                        target_tier,
                    ) {
                        Ok(msg) => {
                            self.era2.silver_coins = BigNumber::from_f64(silver_f64.max(0.0));
                            self.push_event(msg.clone(), Some("fx_era2"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::AssignBarnSpecies {
                barn_id,
                species_id,
            } => {
                let Some(sp) = find_species(&species_id) else {
                    *ok_out = false;
                    return Ok(format!("未知家畜物种 {species_id}"));
                };
                if let Some(barn) = self
                    .era2
                    .livestock
                    .barns
                    .iter_mut()
                    .find(|b| b.barn_id == barn_id)
                {
                    if barn.tier < sp.tier {
                        ok = false;
                        format!("{} 需 {} 阶及以上牧舍才可饲养", sp.name, sp.tier)
                    } else {
                        barn.species_id = sp.id;
                        barn.progress_secs = 0.0;
                        barn.ready_count = 0;
                        format!("牧舍 #{barn_id} 已改养「{}」", sp.name)
                    }
                } else {
                    ok = false;
                    format!("未找到牧舍 #{barn_id}")
                }
            }
            GameCommand::AssignBarnFeed { barn_id, feed_id } => {
                let feed = find_feed(&feed_id);
                if let Some(barn) = self
                    .era2
                    .livestock
                    .barns
                    .iter_mut()
                    .find(|b| b.barn_id == barn_id)
                {
                    barn.feed_id = feed.id;
                    format!("牧舍 #{barn_id} 已挂载精饲料「{}」", feed.name)
                } else {
                    ok = false;
                    format!("未找到牧舍 #{barn_id}")
                }
            }
            GameCommand::HarvestBarn { barn_id } => {
                if let Some(barn) = self
                    .era2
                    .livestock
                    .barns
                    .iter_mut()
                    .find(|b| b.barn_id == barn_id)
                {
                    if barn.ready_count == 0 {
                        ok = false;
                        format!("牧舍 #{barn_id} 暂无待收产出")
                    } else if let Some(sp) = find_species(&barn.species_id) {
                        let qty = barn.ready_count.saturating_mul(sp.base_yield);
                        barn.ready_count = 0;
                        *self.era2.goods.entry(sp.product_id).or_insert(0) += qty;
                        let entry = self
                            .era2
                            .livestock
                            .species_mastery
                            .entry(sp.id)
                            .or_insert(0);
                        *entry = (*entry).saturating_add(1);
                        self.era2.livestock.total_animal_harvests += qty;
                        format!("手动收取牧舍 #{barn_id}：{} ×{qty}", sp.product_name)
                    } else {
                        ok = false;
                        "未知物种".to_string()
                    }
                } else {
                    ok = false;
                    format!("未找到牧舍 #{barn_id}")
                }
            }
            GameCommand::HarvestAllBarns => {
                let mut total_qty = 0_u64;
                let mut barns_cnt = 0_u32;
                let trial_pure = self
                    .era2
                    .progression
                    .completed_trials
                    .iter()
                    .any(|t| t == "trial_pureblood");
                for barn in &mut self.era2.livestock.barns {
                    if barn.ready_count == 0 {
                        continue;
                    }
                    if let Some(sp) = find_species(&barn.species_id) {
                        let pure_mult = if self
                            .era2
                            .livestock
                            .pureblood_certified
                            .contains(&barn.species_id)
                        {
                            2
                        } else {
                            1
                        };
                        let trial_mult = if trial_pure { 1.3 } else { 1.0 };
                        let qty = ((barn.ready_count.saturating_mul(sp.base_yield) * pure_mult)
                            as f64
                            * trial_mult)
                            .round() as u64;
                        barn.ready_count = 0;
                        *self.era2.goods.entry(sp.product_id).or_insert(0) += qty.max(1);
                        self.era2.livestock.total_animal_harvests += 1;
                        let cur_xp = self
                            .era2
                            .livestock
                            .species_mastery
                            .get(&barn.species_id)
                            .copied()
                            .unwrap_or(0);
                        self.era2
                            .livestock
                            .species_mastery
                            .insert(barn.species_id.clone(), (cur_xp + 1).min(99));
                        total_qty += qty.max(1);
                        barns_cnt += 1;
                    }
                }
                if barns_cnt == 0 {
                    ok = false;
                    "暂无可收获的牧舍产出".to_string()
                } else {
                    let msg = format!("一键收牧 {barns_cnt} 座牧舍，获得 {total_qty} 件牧场物产");
                    self.push_event(msg.clone(), Some("fx_harvest"));
                    msg
                }
            }
            GameCommand::SellEra2Good { good_id, amount } => {
                let owned = self.era2.goods.get(&good_id).copied().unwrap_or(0);
                let qty = amount.min(owned);
                if qty == 0 {
                    ok = false;
                    "可出售库存不足".to_string()
                } else {
                    let price = default_livestock_species()
                        .into_iter()
                        .find(|s| s.product_id == good_id)
                        .map(|s| s.base_silver_price)
                        .or_else(|| find_workshop_recipe(&good_id).map(|r| r.base_silver_price))
                        .unwrap_or(10);
                    let sold_prev = self.era2.market_sales_count.get(&good_id).copied().unwrap_or(0);
                    let sat = market_saturation_multiplier(sold_prev);
                    let is_dairy = good_id.starts_with("ws_dairy_")
                        || matches!(
                            good_id.as_str(),
                            "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                        );
                    let aura_09_mult = if is_dairy && self.era2.greenhouse.has_aura("aura_09") {
                        1.25
                    } else {
                        1.0
                    };
                    let silver = (qty as f64) * (price as f64) * sat * aura_09_mult;
                    *self.era2.goods.entry(good_id.clone()).or_insert(0) -= qty;
                    let cur_sold = self.era2.market_sales_count.entry(good_id).or_insert(0);
                    *cur_sold = cur_sold.saturating_add(qty.min(u32::MAX as u64) as u32);
                    self.era2.add_silver(silver);
                    format!("集市售出 ×{qty}，获得 {silver:.0} 银币（市场系数 {:.0}%）", sat * 100.0)
                }
            }
            GameCommand::SellAllEra2Goods => {
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;
                let species = default_livestock_species();
                let ws_recipes = default_workshop_recipes();
                let has_aura_09 = self.era2.greenhouse.has_aura("aura_09");
                let keys: Vec<String> = self.era2.goods.keys().cloned().collect();
                for gid in keys {
                    let qty = self.era2.goods.get(&gid).copied().unwrap_or(0);
                    if qty == 0 {
                        continue;
                    }
                    let price = species
                        .iter()
                        .find(|s| s.product_id == gid)
                        .map(|s| s.base_silver_price)
                        .or_else(|| {
                            ws_recipes
                                .iter()
                                .find(|r| r.id == gid)
                                .map(|r| r.base_silver_price)
                        })
                        .unwrap_or(10);
                    let sold_prev = self.era2.market_sales_count.get(&gid).copied().unwrap_or(0);
                    let sat = market_saturation_multiplier(sold_prev);
                    let is_dairy = gid.starts_with("ws_dairy_")
                        || matches!(
                            gid.as_str(),
                            "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                        );
                    let aura_09_mult = if is_dairy && has_aura_09 { 1.25 } else { 1.0 };
                    total_silver += (qty as f64) * (price as f64) * sat * aura_09_mult;
                    total_qty += qty;
                    self.era2.goods.insert(gid.clone(), 0);
                    let cur_sold = self.era2.market_sales_count.entry(gid).or_insert(0);
                    *cur_sold = cur_sold.saturating_add(qty.min(u32::MAX as u64) as u32);
                }
                if total_qty == 0 {
                    ok = false;
                    "时代 2 暂无可出售的牧场产出".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!("集市一键售出 {total_qty} 件产出，获得 {total_silver:.0} 银币");
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::StartAnimalBreeding {
                species_id,
                use_catalyst,
            } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.livestock.active_breeding.is_some() {
                    ok = false;
                    "《百兽血统谱》已有配种队列进行中".to_string()
                } else if find_species(&species_id).is_none() {
                    ok = false;
                    "未知物种".to_string()
                } else {
                    let lv = self
                        .era2
                        .livestock
                        .species_mastery
                        .get(&species_id)
                        .copied()
                        .unwrap_or(0);
                    if lv < 10 {
                        ok = false;
                        format!("双亲育种需该物种熟练度达到 Lv.10（当前 Lv.{lv}）")
                    } else if use_catalyst && self.era2.craftsmanship_energy < 30.0 {
                        ok = false;
                        "注入异色催化需要 30 点匠心催化".to_string()
                    } else if !self.era2.spend_silver(ANIMAL_BREEDING_SILVER_COST as f64) {
                        ok = false;
                        format!("育种需要 {} 银币", ANIMAL_BREEDING_SILVER_COST)
                    } else {
                        if use_catalyst {
                            self.era2.craftsmanship_energy -= 30.0;
                        }
                        self.era2.livestock.active_breeding = Some(ActiveAnimalBreeding {
                            species_id: species_id.clone(),
                            progress_secs: 0.0,
                            duration_secs: ANIMAL_BREEDING_DURATION_SECS,
                            catalyst_used: use_catalyst,
                        });
                        format!(
                            "已开启【{species_id}】双亲育种{}",
                            if use_catalyst { "（已注异色催化）" } else { "" }
                        )
                    }
                }
            }
            GameCommand::ClaimAnimalBreeding => {
                let aura_02 = if self.era2.greenhouse.has_aura("aura_02") {
                    1.25
                } else {
                    1.0
                };
                let trial_03 = if self
                    .era2
                    .progression
                    .completed_trials
                    .iter()
                    .any(|t| t == "trial_pureblood")
                {
                    1.30
                } else {
                    1.0
                };
                let style_07 = if self.era2.manor.has_style_set("style_07") {
                    1.12
                } else {
                    1.0
                };
                match claim_animal_breeding_with_bonus(
                    &mut self.era2.livestock,
                    &mut self.rng,
                    aura_02 * trial_03 * style_07,
                ) {
                    Ok(msg) => {
                        self.era2.reputation += 25;
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UnlockMasterAniu => {
                if self.era2.livestock.master_aniu_unlocked {
                    ok = false;
                    "大师【牧童阿牛】已驻扎牧场".to_string()
                } else if self.era2.livestock.barns.len() < 2 {
                    ok = false;
                    format!("聘请【牧童阿牛】需拥有牧舍 ≥ 2 座（当前 {}/2）", self.era2.livestock.barns.len())
                } else if self.era2.spend_silver(MASTER_ANIU_UNLOCK_COST as f64) {
                    self.era2.livestock.master_aniu_unlocked = true;
                    self.era2.livestock.master_aniu_enabled = true;
                    let msg = "已聘请大师帮工【牧童阿牛】驻扎牧场（0 雇工占用，全牧舍托管）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【牧童阿牛】需要 {} 银币", MASTER_ANIU_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterAniu => {
                if !self.era2.livestock.master_aniu_unlocked {
                    ok = false;
                    "尚未聘请【牧童阿牛】".to_string()
                } else {
                    self.era2.livestock.master_aniu_enabled = !self.era2.livestock.master_aniu_enabled;
                    format!(
                        "【牧童阿牛】牧场托管：{}",
                        if self.era2.livestock.master_aniu_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::Era2FocusOverdrive => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 25.0 {
                    ok = false;
                    "工坊超频爆发需要 25 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 25.0;
                    self.era2.workshop_overdrive_secs = ERA2_OVERDRIVE_DURATION_SECS;
                    self.era2.workshops.overdrive_crit_ready = true;
                    let msg = "【匠心催化 -25】开启 15 分钟全庄园匠心超频（牧场/工坊产速 x2，工坊必触发 1 次完美 ×3 暴击）".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::Era2FocusCellarWarp => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 30.0 {
                    ok = false;
                    "酒窖时间折跃需要 30 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 30.0;
                    self.era2.cellar_warp_count += 1;
                    let warped = warp_all_barrels(&mut self.era2.cellar, CELLAR_WARP_SECS);
                    if let Some(b) = &mut self.era2.livestock.active_build {
                        b.progress_secs = (b.progress_secs + 1800.0).min(b.duration_secs);
                    }
                    if let Some(br) = &mut self.era2.livestock.active_breeding {
                        br.progress_secs = (br.progress_secs + 1800.0).min(br.duration_secs);
                    }
                    let msg = format!("【匠心催化 -30】酒窖时间折跃：{warped} 个在窖酒桶真实陈酿进度向前推进 3 小时！");
                    self.push_event(msg.clone(), Some("fx_flux"));
                    msg
                }
            }
            GameCommand::Era2FocusShinyCatalyst => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 30.0 {
                    ok = false;
                    "血统异色催化需要 30 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 30.0;
                    self.era2.breeding_shiny_catalyst_active = true;
                    if let Some(br) = &mut self.era2.livestock.active_breeding {
                        br.catalyst_used = true;
                    }
                    let msg = "【匠心催化 -30】血统异色催化已激活，紫/金词条与闪光亚种概率翻倍".to_string();
                    self.push_event(msg.clone(), Some("fx_era2"));
                    msg
                }
            }
            GameCommand::Era2FocusCraftEngrave => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if self.era2.craftsmanship_energy < 20.0 {
                    ok = false;
                    "手工艺双词条铭刻需要 20 点匠心催化".to_string()
                } else {
                    self.era2.craftsmanship_energy -= 20.0;
                    self.era2.craft_engrave_charges += 1;
                    let msg = "【匠心催化 -20】已储备 1 次手工艺稀有词条铭刻次数".to_string();
                    self.push_event(msg.clone(), Some("fx_tech"));
                    msg
                }
            }
            GameCommand::SetWorkshopRecipe {
                workshop_id,
                queue_idx,
                recipe_id,
            } => {
                let Some(kind) = WorkshopKind::parse(&workshop_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知作坊 {workshop_id}"));
                };
                let Some(recipe) = find_workshop_recipe(&recipe_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知配方 {recipe_id}"));
                };
                if recipe.workshop != kind {
                    ok = false;
                    "配方与作坊类型不匹配".to_string()
                } else {
                    self.era2.workshops.ensure_buildings();
                    if let Some(b) = self
                        .era2
                        .workshops
                        .buildings
                        .iter_mut()
                        .find(|b| b.kind == kind)
                    {
                        if let Some(q) = b.queues.iter_mut().find(|q| q.queue_idx == queue_idx) {
                            q.recipe_id = recipe.id;
                            q.progress_secs = 0.0;
                            format!("{} 队列 #{} 已切换为【{}】", kind.label(), queue_idx, recipe.name)
                        } else {
                            ok = false;
                            format!("未找到队列 #{queue_idx}")
                        }
                    } else {
                        ok = false;
                        "作坊未初始化".to_string()
                    }
                }
            }
            GameCommand::UpgradeWorkshopQueues { workshop_id } => {
                let Some(kind) = WorkshopKind::parse(&workshop_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知作坊 {workshop_id}"));
                };
                self.era2.workshops.ensure_buildings();
                let cur_q = self
                    .era2
                    .workshops
                    .buildings
                    .iter()
                    .find(|b| b.kind == kind)
                    .map(|b| b.unlocked_queues)
                    .unwrap_or(1);
                if let Some(cost) = workshop_queue_upgrade_cost(cur_q) {
                    if self.era2.spend_silver(cost as f64) {
                        if let Some(b) = self
                            .era2
                            .workshops
                            .buildings
                            .iter_mut()
                            .find(|b| b.kind == kind)
                        {
                            b.unlocked_queues = (b.unlocked_queues + 1).min(MAX_QUEUES_PER_WORKSHOP);
                            let next_idx = b.unlocked_queues;
                            let default_rid = default_workshop_recipes()
                                .into_iter()
                                .find(|r| r.workshop == kind)
                                .map(|r| r.id)
                                .unwrap_or_default();
                            b.queues.push(WorkshopQueueState {
                                queue_idx: next_idx,
                                recipe_id: default_rid,
                                progress_secs: 0.0,
                                loop_enabled: true,
                            });
                            let msg = format!("{} 已扩建至 {} 条并行队列！", kind.label(), next_idx);
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            "作坊不存在".to_string()
                        }
                    } else {
                        ok = false;
                        format!("扩建并行队列需要 {} 银币", cost)
                    }
                } else {
                    ok = false;
                    format!("{} 已达最大并行队列 (3 条)", kind.label())
                }
            }
            GameCommand::ToggleWorkshopLoop {
                workshop_id,
                queue_idx,
            } => {
                let Some(kind) = WorkshopKind::parse(&workshop_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知作坊 {workshop_id}"));
                };
                self.era2.workshops.ensure_buildings();
                if let Some(q) = self
                    .era2
                    .workshops
                    .buildings
                    .iter_mut()
                    .find(|b| b.kind == kind)
                    .and_then(|b| b.queues.iter_mut().find(|q| q.queue_idx == queue_idx))
                {
                    q.loop_enabled = !q.loop_enabled;
                    format!(
                        "{} 队列 #{queue_idx} 循环加工：{}",
                        kind.label(),
                        if q.loop_enabled { "开启" } else { "暂停" }
                    )
                } else {
                    ok = false;
                    "队列不存在".to_string()
                }
            }
            GameCommand::LoadCellarSlot {
                slot_id,
                recipe_id,
                barrel_id,
                target_tier,
            } => {
                if !self.era2.unlocked {
                    ok = false;
                    "尚未解锁时代 2".to_string()
                } else if let Some(recipe) = find_cellar_recipe(&recipe_id) {
                    self.era2.cellar.ensure_slots();
                    let chosen_barrel = barrel_id.unwrap_or_else(|| "oak".to_string());
                    if !self.era2.cellar.unlocked_barrels.contains(&chosen_barrel) {
                        ok = false;
                        format!("尚未购置容器桶型 {chosen_barrel}")
                    } else {
                        let used_pool = if self.era2.trusteeship.raw_craft_supply_pool
                            >= recipe.raw_craft_cost
                        {
                            self.era2.trusteeship.raw_craft_supply_pool -= recipe.raw_craft_cost;
                            true
                        } else {
                            self.era2.spend_silver(recipe.raw_craft_cost * 3.0)
                        };
                        if !used_pool {
                            ok = false;
                            format!("装桶需要原料 {:.0} 或 {:.0} 银币", recipe.raw_craft_cost, recipe.raw_craft_cost * 3.0)
                        } else if let Some(slot) = self
                            .era2
                            .cellar
                            .slots
                            .iter_mut()
                            .find(|s| s.slot_id == slot_id)
                        {
                            slot.recipe_id = Some(recipe.id);
                            slot.barrel_id = chosen_barrel;
                            slot.elapsed_secs = 0.0;
                            if let Some(tt) = target_tier {
                                slot.target_tier = tt.clamp(1, 7);
                            }
                            format!("槽位 #{slot_id} 已装桶陈酿【{}】", recipe.name)
                        } else {
                            ok = false;
                            format!("未找到槽位 #{slot_id}")
                        }
                    }
                } else {
                    ok = false;
                    format!("未知酒窖配方 {recipe_id}")
                }
            }
            GameCommand::UncorkCellarSlot { slot_id } => {
                let prev_leg = self.era2.cellar.legendary_uncorked;
                match uncork_cellar_slot(&mut self.era2.cellar, slot_id, &mut self.rng) {
                    Ok((sv, rep, msg, _)) => {
                        self.era2.add_silver(sv);
                        self.era2.reputation += rep;
                        self.push_event(msg.clone(), Some("fx_era2"));
                        if prev_leg == 0 && self.era2.cellar.legendary_uncorked >= 1 {
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 2,
                                    tag: "cellar".to_string(),
                                    text: format!("时代 2·自给家园：地下酒窖首次出窖 7 阶传世孤品（{msg}）。"),
                                },
                            );
                        }
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UncorkAllReadyCellar => {
                self.era2.cellar.ensure_slots();
                let ready_ids: Vec<u32> = self
                    .era2
                    .cellar
                    .slots
                    .iter()
                    .filter(|s| {
                        s.recipe_id.is_some()
                            && aging_tier_for_secs(s.elapsed_secs).0 >= s.target_tier
                    })
                    .map(|s| s.slot_id)
                    .collect();
                if ready_ids.is_empty() {
                    ok = false;
                    "当前暂无达到目标阶位的可出窖陈酿".to_string()
                } else {
                    let mut total_sv = 0.0;
                    let mut total_rep = 0_u64;
                    let mut count = 0_usize;
                    for sid in ready_ids {
                        if let Ok((sv, rep, _, _)) =
                            uncork_cellar_slot(&mut self.era2.cellar, sid, &mut self.rng)
                        {
                            total_sv += sv;
                            total_rep += rep;
                            count += 1;
                        }
                    }
                    self.era2.add_silver(total_sv);
                    self.era2.reputation += total_rep;
                    let msg = format!("批量出窖 {count} 桶陈酿 → +{total_sv:.0} 银币，口碑 +{total_rep}");
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::ExpandCellarSlots => {
                self.era2.cellar.ensure_slots();
                if let Some((next_cap, cost, req_rep)) =
                    cellar_expand_spec(self.era2.cellar.slot_capacity)
                {
                    if self.era2.reputation < req_rep {
                        ok = false;
                        format!("扩建至 {next_cap} 槽需要庄园口碑达到 {req_rep}")
                    } else if self.era2.spend_silver(cost as f64) {
                        self.era2.cellar.slot_capacity = next_cap.min(MAX_CELLAR_SLOTS);
                        self.era2.cellar.ensure_slots();
                        let msg = format!("地下酒窖已扩建至 {} 槽！", self.era2.cellar.slot_capacity);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("扩建酒窖需要 {cost} 银币")
                    }
                } else {
                    ok = false;
                    "酒窖已达最大容量 (36 槽)".to_string()
                }
            }
            GameCommand::UnlockBarrelType { barrel_id } => {
                let barrel = find_barrel(&barrel_id);
                if self.era2.cellar.unlocked_barrels.contains(&barrel.id) {
                    ok = false;
                    format!("{} 已解锁", barrel.name)
                } else if self.era2.spend_silver(barrel.silver_cost as f64) {
                    self.era2.cellar.unlocked_barrels.push(barrel.id.clone());
                    let msg = format!("永久购置酒桶材质【{}】（{}）", barrel.name, barrel.desc);
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("购置【{}】需要 {} 银币", barrel.name, barrel.silver_cost)
                }
            }
            GameCommand::UnlockMasterBrewer => {
                if self.era2.cellar.master_brewer_unlocked {
                    ok = false;
                    "大师【老酿酒师】已驻扎酒窖".to_string()
                } else if self.era2.cellar.total_uncorked < 5 {
                    ok = false;
                    format!("聘请【老酿酒师】需累计出窖 ≥ 5 桶（当前 {}/5）", self.era2.cellar.total_uncorked)
                } else if self.era2.spend_silver(MASTER_BREWER_UNLOCK_COST as f64) {
                    self.era2.cellar.master_brewer_unlocked = true;
                    self.era2.cellar.master_brewer_enabled = true;
                    let msg = "已聘请大师帮工【老酿酒师】驻扎酒窖（0 雇工占用，按目标阶位自动出窖续酿）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【老酿酒师】需要 {} 银币", MASTER_BREWER_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterBrewer => {
                if !self.era2.cellar.master_brewer_unlocked {
                    ok = false;
                    "尚未聘请【老酿酒师】".to_string()
                } else {
                    self.era2.cellar.master_brewer_enabled = !self.era2.cellar.master_brewer_enabled;
                    format!(
                        "【老酿酒师】自动分轨出窖：{}",
                        if self.era2.cellar.master_brewer_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::SetMasterBrewerTargetTier { target_tier } => {
                self.era2.cellar.master_brewer_target_tier = target_tier.clamp(1, 7);
                format!(
                    "老酿酒师默认自动出窖目标阶位已设为 {} 阶",
                    self.era2.cellar.master_brewer_target_tier
                )
            }
            GameCommand::SelectKitchenDish { dish_id } => {
                if let Some(d) = find_dish(&dish_id) {
                    self.era2.kitchen.selected_recipe_id = d.id;
                    self.era2.kitchen.cook_progress_secs = 0.0;
                    format!("灶台已切换烹饪【{}】", d.name)
                } else {
                    ok = false;
                    format!("未知料理 {dish_id}")
                }
            }
            GameCommand::ToggleKitchenLoop => {
                self.era2.kitchen.loop_cook = !self.era2.kitchen.loop_cook;
                format!(
                    "灶台自动烹饪：{}",
                    if self.era2.kitchen.loop_cook { "开启" } else { "暂停" }
                )
            }
            GameCommand::EatKitchenDish { slot, dish_id } => {
                let aura_05 = if self.era2.greenhouse.has_aura("aura_05") {
                    1.30
                } else {
                    1.0
                };
                let style_03 = if self.era2.manor.has_style_set("style_03") {
                    1.12
                } else {
                    1.0
                };
                match eat_dish_with_duration_mult(
                    &mut self.era2.kitchen,
                    slot,
                    &dish_id,
                    aura_05 * style_03,
                ) {
                    Ok(msg) => {
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    }
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::UnlockMasterChef => {
                if self.era2.kitchen.master_chef_unlocked {
                    ok = false;
                    "大师【灶台大厨】已驻扎厨房".to_string()
                } else if self.era2.kitchen.total_cooked < 15 {
                    ok = false;
                    format!("聘请【灶台大厨】需累计烹饪 ≥ 15 道（当前 {}/15）", self.era2.kitchen.total_cooked)
                } else if self.era2.spend_silver(MASTER_CHEF_UNLOCK_COST as f64) {
                    self.era2.kitchen.master_chef_unlocked = true;
                    self.era2.kitchen.master_chef_enabled = true;
                    let msg = "已聘请大师帮工【灶台大厨】（0 雇工占用，自动烹饪与续餐）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【灶台大厨】需要 {} 银币", MASTER_CHEF_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterChef => {
                if !self.era2.kitchen.master_chef_unlocked {
                    ok = false;
                    "尚未聘请【灶台大厨】".to_string()
                } else {
                    self.era2.kitchen.master_chef_enabled = !self.era2.kitchen.master_chef_enabled;
                    format!(
                        "【灶台大厨】托管：{}",
                        if self.era2.kitchen.master_chef_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::SetCraftRecipe { line, recipe_id } => {
                let Some(cl) = CraftLine::parse(&line) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知工艺线 {line}"));
                };
                let Some(recipe) = find_craft_recipe(&recipe_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知工艺配方 {recipe_id}"));
                };
                if recipe.line != cl {
                    ok = false;
                    "配方与工艺线不匹配".to_string()
                } else {
                    self.era2.crafts.ensure_queues();
                    if let Some(q) = self.era2.crafts.queues.iter_mut().find(|q| q.line == cl) {
                        q.recipe_id = recipe.id;
                        q.progress_secs = 0.0;
                    }
                    format!("{} 已切换制作【{}】", cl.label(), recipe.name)
                }
            }
            GameCommand::ToggleCraftLoop { line } => {
                let Some(cl) = CraftLine::parse(&line) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知工艺线 {line}"));
                };
                self.era2.crafts.ensure_queues();
                if let Some(q) = self.era2.crafts.queues.iter_mut().find(|q| q.line == cl) {
                    q.loop_enabled = !q.loop_enabled;
                    format!(
                        "{} 循环制作：{}",
                        cl.label(),
                        if q.loop_enabled { "开启" } else { "暂停" }
                    )
                } else {
                    ok = false;
                    "队列不存在".to_string()
                }
            }
            GameCommand::UnlockNaturalDye { dye_id } => {
                if self.era2.crafts.unlocked_dyes.contains(&dye_id) {
                    ok = false;
                    "该天然染料已解锁".to_string()
                } else if let Some(dye) = default_natural_dyes().into_iter().find(|d| d.id == dye_id)
                {
                    if self.era2.spend_silver(dye.silver_cost as f64) {
                        self.era2.crafts.unlocked_dyes.push(dye.id);
                        let msg = format!("解锁天然染料【{}】（纺织品售价 +{}%）", dye.name, dye.textile_bonus_pct);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("解锁【{}】需要 {} 银币", dye.name, dye.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知染料 {dye_id}")
                }
            }
            GameCommand::EngraveCraftGood { item_id } => {
                if self.era2.craft_engrave_charges == 0 {
                    ok = false;
                    "匠心铭刻次数不足，请先点击「工艺铭刻 (-20)」储备".to_string()
                } else {
                    let owned = self.era2.crafts.craft_stock.get(&item_id).copied().unwrap_or(0);
                    if owned == 0 {
                        ok = false;
                        "暂无可铭刻的普通工艺品".to_string()
                    } else {
                        *self.era2.crafts.craft_stock.entry(item_id.clone()).or_insert(0) -= 1;
                        *self.era2.crafts.engraved_stock.entry(item_id.clone()).or_insert(0) += 1;
                        self.era2.craft_engrave_charges -= 1;
                        self.era2.crafts.total_engraved += 1;
                        let name = find_craft_recipe(&item_id).map(|r| r.name).unwrap_or(item_id);
                        let msg = format!("【双词条铭刻】{} 升级为传世铭刻品（售价 ×1.8）！", name);
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    }
                }
            }
            GameCommand::SellCraftGood { item_id, amount } => {
                let norm = self.era2.crafts.craft_stock.get(&item_id).copied().unwrap_or(0);
                let eng = self.era2.crafts.engraved_stock.get(&item_id).copied().unwrap_or(0);
                if norm + eng == 0 {
                    ok = false;
                    "暂无该工艺品库存".to_string()
                } else {
                    let recipe = find_craft_recipe(&item_id);
                    let base = recipe.as_ref().map(|r| r.base_silver_price).unwrap_or(100) as f64;
                    let dye_bonus = if recipe.as_ref().is_some_and(|r| r.line == CraftLine::Textile) {
                        1.0 + (self.era2.crafts.unlocked_dyes.len() as f64) * 0.08
                    } else {
                        1.0
                    };
                    let aura_08_mult = if self.era2.greenhouse.has_aura("aura_08") {
                        1.20
                    } else {
                        1.0
                    };
                    let sell_eng = amount.min(eng);
                    let sell_norm = (amount.saturating_sub(sell_eng)).min(norm);
                    *self.era2.crafts.engraved_stock.entry(item_id.clone()).or_insert(0) -= sell_eng;
                    *self.era2.crafts.craft_stock.entry(item_id).or_insert(0) -= sell_norm;
                    let silver = ((sell_norm as f64) + (sell_eng as f64) * ENGRAVE_SILVER_MULTIPLIER)
                        * base
                        * dye_bonus
                        * aura_08_mult;
                    self.era2.add_silver(silver);
                    format!("非食品工艺品售出 ×{}（含铭刻 {}），获得 {silver:.0} 银币", sell_norm + sell_eng, sell_eng)
                }
            }
            GameCommand::SellAllCraftGoods => {
                let recipes = default_craft_recipes();
                let dye_bonus_textile = 1.0 + (self.era2.crafts.unlocked_dyes.len() as f64) * 0.08;
                let aura_08_mult = if self.era2.greenhouse.has_aura("aura_08") {
                    1.20
                } else {
                    1.0
                };
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;
                for r in &recipes {
                    let norm = self.era2.crafts.craft_stock.remove(&r.id).unwrap_or(0);
                    let eng = self.era2.crafts.engraved_stock.remove(&r.id).unwrap_or(0);
                    if norm + eng > 0 {
                        let mult = if r.line == CraftLine::Textile { dye_bonus_textile } else { 1.0 };
                        total_silver += ((norm as f64) + (eng as f64) * ENGRAVE_SILVER_MULTIPLIER)
                            * (r.base_silver_price as f64)
                            * mult
                            * aura_08_mult;
                        total_qty += norm + eng;
                    }
                }
                if total_qty == 0 {
                    ok = false;
                    "暂无可出售的工艺品".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!("售出全部 {total_qty} 件工艺品（免受食品市场降价），获得 {total_silver:.0} 银币");
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::UnlockMasterEmbroiderer => {
                if self.era2.crafts.master_embroiderer_unlocked {
                    ok = false;
                    "大师【巧手绣娘】已驻扎工坊".to_string()
                } else if self.era2.crafts.total_crafted < 12 {
                    ok = false;
                    format!("聘请【巧手绣娘】需制作工艺品 ≥ 12 件（当前 {}/12）", self.era2.crafts.total_crafted)
                } else if self.era2.spend_silver(MASTER_EMBROIDERER_UNLOCK_COST as f64) {
                    self.era2.crafts.master_embroiderer_unlocked = true;
                    self.era2.crafts.master_embroiderer_enabled = true;
                    let msg = "已聘请大师帮工【巧手绣娘】（0 雇工占用，托管全部 3 条工艺产线）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【巧手绣娘】需要 {} 银币", MASTER_EMBROIDERER_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterEmbroiderer => {
                if !self.era2.crafts.master_embroiderer_unlocked {
                    ok = false;
                    "尚未聘请【巧手绣娘】".to_string()
                } else {
                    self.era2.crafts.master_embroiderer_enabled =
                        !self.era2.crafts.master_embroiderer_enabled;
                    format!(
                        "【巧手绣娘】托管：{}",
                        if self.era2.crafts.master_embroiderer_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::UnlockGreenhouseZone { zone_id } => {
                self.era2.greenhouse.ensure_zones();
                let zone_info = self
                    .era2
                    .greenhouse
                    .zones
                    .iter()
                    .find(|z| z.zone.id() == zone_id)
                    .map(|z| (z.unlocked, z.zone));
                if let Some((unlocked, zone)) = zone_info {
                    if unlocked {
                        ok = false;
                        format!("{} 已解锁", zone.label())
                    } else {
                        let (cost, req_rep) = zone.unlock_cost();
                        if self.era2.reputation < req_rep {
                            ok = false;
                            format!("解锁{}需要庄园口碑达到 {req_rep}", zone.label())
                        } else if self.era2.spend_silver(cost as f64) {
                            if let Some(z) = self
                                .era2
                                .greenhouse
                                .zones
                                .iter_mut()
                                .find(|z| z.zone.id() == zone_id)
                            {
                                z.unlocked = true;
                            }
                            let msg = format!("已建成恒温温室【{}】！", zone.label());
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        } else {
                            ok = false;
                            format!("建造{}需要 {cost} 银币", zone.label())
                        }
                    }
                } else {
                    ok = false;
                    format!("未知温室分区 {zone_id}")
                }
            }
            GameCommand::SelectGreenhouseCrop { zone_id, crop_id } => {
                let crops = default_greenhouse_crops();
                let Some(crop) = crops.into_iter().find(|c| c.id == crop_id) else {
                    ok = false;
                    *ok_out = ok; return Ok(format!("未知温室珍品 {crop_id}"));
                };
                self.era2.greenhouse.ensure_zones();
                if let Some(z) = self
                    .era2
                    .greenhouse
                    .zones
                    .iter_mut()
                    .find(|z| z.zone.id() == zone_id)
                {
                    if z.zone != crop.zone {
                        ok = false;
                        format!("{} 需在{}种植", crop.name, crop.zone.label())
                    } else {
                        z.crop_id = crop.id;
                        z.progress_secs = 0.0;
                        format!("{} 已改种【{}】", z.zone.label(), crop.name)
                    }
                } else {
                    ok = false;
                    format!("未知温室分区 {zone_id}")
                }
            }
            GameCommand::SelectFragranceRecipe { recipe_id } => {
                if let Some(f) = default_fragrances().into_iter().find(|f| f.id == recipe_id) {
                    self.era2.greenhouse.distill_recipe_id = f.id;
                    self.era2.greenhouse.distill_progress_secs = 0.0;
                    format!("香氛蒸馏坊已切换为【{}】", f.name)
                } else {
                    ok = false;
                    format!("未知香氛配方 {recipe_id}")
                }
            }
            GameCommand::ToggleFragranceLoop => {
                self.era2.greenhouse.distill_loop = !self.era2.greenhouse.distill_loop;
                format!(
                    "香氛循环蒸馏：{}",
                    if self.era2.greenhouse.distill_loop { "开启" } else { "暂停" }
                )
            }
            GameCommand::ToggleManorAura { aura_id } => {
                if let Some(pos) = self
                    .era2
                    .greenhouse
                    .active_auras
                    .iter()
                    .position(|a| a == &aura_id)
                {
                    self.era2.greenhouse.active_auras.remove(pos);
                    format!("已关闭庄园相邻光环 {aura_id}")
                } else if self.era2.greenhouse.active_auras.len() >= MAX_ACTIVE_AURAS {
                    ok = false;
                    format!("同时最多激活 {MAX_ACTIVE_AURAS} 个庄园相邻光环")
                } else if let Some(def) = default_manor_auras().into_iter().find(|a| a.id == aura_id)
                {
                    self.era2.greenhouse.active_auras.push(def.id);
                    format!("已激活光环【{}】（{}）", def.name, def.desc)
                } else {
                    ok = false;
                    format!("未知光环 {aura_id}")
                }
            }
            GameCommand::UpgradeColdStorage => {
                let next_tier = self.era2.greenhouse.cold_storage_tier + 1;
                let nob_lv = nobility_level_for_rep(self.era2.reputation);
                let tech_cnt = self.era2.progression.unlocked_techs.len();
                let gh_unlocked = self
                    .era2
                    .unlocked_tabs_with_compendium(self.era2_compendium_counts().0)
                    .iter()
                    .any(|t| t == "greenhouse");
                if next_tier == 2 && !gh_unlocked && !self.era2.greenhouse.zones.iter().any(|z| z.unlocked) {
                    ok = false;
                    "升级【恒温冰窖】需先解锁「温室蜂场与内部物流」".to_string()
                } else if next_tier == 3 && (nob_lv < 6 || tech_cnt < 50) {
                    ok = false;
                    format!("升级【真空珍品库】需爵位 ≥ 6 级（当前 {nob_lv}）且时代 2 科技 ≥ 50 项（当前 {tech_cnt}）")
                } else if let Some(t) = cold_storage_tiers().into_iter().find(|t| t.tier == next_tier) {
                    if self.era2.spend_silver(t.silver_cost as f64) {
                        self.era2.greenhouse.cold_storage_tier = t.tier;
                        let msg = format!(
                            "仓储冷链升级为【{}】（生鲜珍品溢价 {:.0}%）",
                            t.name,
                            t.price_mult * 100.0
                        );
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("升级【{}】需要 {} 银币", t.name, t.silver_cost)
                    }
                } else {
                    ok = false;
                    "仓储冷链已达最高阶（真空珍品库）".to_string()
                }
            }
            GameCommand::BuildLogisticsFacility { facility_id } => {
                if self
                    .era2
                    .greenhouse
                    .unlocked_logistics
                    .contains(&facility_id)
                {
                    ok = false;
                    "该内部物流设施已建成".to_string()
                } else if let Some(fac) = default_logistics_facilities()
                    .into_iter()
                    .find(|f| f.id == facility_id)
                {
                    if self.era2.spend_silver(fac.silver_cost as f64) {
                        self.era2.greenhouse.unlocked_logistics.push(fac.id);
                        let msg = format!("建成内部物流【{}】（全庄园产速 +{}%）", fac.name, fac.speed_bonus_pct);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("建造【{}】需要 {} 银币", fac.name, fac.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知物流设施 {facility_id}")
                }
            }
            GameCommand::SellAllGreenhouseGoods => {
                let mult = self.era2.greenhouse.cold_storage_price_multiplier();
                let crops = default_greenhouse_crops();
                let honeys = default_honey_products();
                let frags = default_fragrances();
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;

                for (id, qty) in self.era2.greenhouse.greenhouse_stock.drain() {
                    if qty > 0 {
                        let p = crops
                            .iter()
                            .find(|c| c.id == id)
                            .map(|c| c.base_silver_price)
                            .unwrap_or(100);
                        total_silver += (qty as f64) * (p as f64) * mult;
                        total_qty += qty;
                    }
                }
                for (id, qty) in self.era2.greenhouse.apiary_stock.drain() {
                    if qty > 0 {
                        let p = honeys
                            .iter()
                            .find(|h| h.id == id)
                            .map(|h| h.base_silver_price)
                            .unwrap_or(80);
                        total_silver += (qty as f64) * (p as f64) * mult;
                        total_qty += qty;
                    }
                }
                for (id, qty) in self.era2.greenhouse.fragrance_stock.drain() {
                    if qty > 0 {
                        let p = frags
                            .iter()
                            .find(|f| f.id == id)
                            .map(|f| f.base_silver_price)
                            .unwrap_or(200);
                        total_silver += (qty as f64) * (p as f64) * mult;
                        total_qty += qty;
                    }
                }

                if total_qty == 0 {
                    ok = false;
                    "温室、蜂场与香氛暂无可出售库存".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!(
                        "冷链直售 {total_qty} 件珍品/蜂品/香氛（冷链倍率 {:.0}%），获得 {total_silver:.0} 银币",
                        mult * 100.0
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            GameCommand::DrinkGreenhouseCoffee => {
                let day = ((self.world_time_secs / 86_400.0).floor() as u64) + 1;
                let coffee_qty = self
                    .era2
                    .greenhouse
                    .greenhouse_stock
                    .get("gh_coffee")
                    .copied()
                    .unwrap_or(0);
                if coffee_qty == 0 {
                    ok = false;
                    "阿拉比卡咖啡豆库存不足".to_string()
                } else if self.era2.greenhouse.last_coffee_day >= day {
                    ok = false;
                    "今日已饮用过手冲咖啡（每日限 1 次）".to_string()
                } else {
                    *self
                        .era2
                        .greenhouse
                        .greenhouse_stock
                        .entry("gh_coffee".to_string())
                        .or_insert(0) -= 1;
                    self.era2.greenhouse.last_coffee_day = day;
                    self.focus_energy = 100.0;
                    self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                    self.focus_idle_secs = 0.0;
                    let msg = "【打工人续命水】饮用温室手冲咖啡，专注槽瞬间回满 100%！".to_string();
                    self.push_event(msg.clone(), Some("fx_overdrive"));
                    msg
                }
            }
            GameCommand::UnlockMasterFlorist => {
                let unlocked_zones = self.era2.greenhouse.zones.iter().filter(|z| z.unlocked).count();
                if self.era2.greenhouse.master_florist_unlocked {
                    ok = false;
                    "大师【温室花匠】已驻扎温室".to_string()
                } else if unlocked_zones < 2 {
                    ok = false;
                    format!("聘请【温室花匠】需解锁温室分区 ≥ 2 个（当前 {unlocked_zones}/2）")
                } else if self.era2.spend_silver(MASTER_FLORIST_UNLOCK_COST as f64) {
                    self.era2.greenhouse.master_florist_unlocked = true;
                    self.era2.greenhouse.master_florist_enabled = true;
                    let msg = "已聘请大师帮工【温室花匠】（0 雇工占用，托管 3 大温控区与香氛坊）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【温室花匠】需要 {} 银币", MASTER_FLORIST_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterFlorist => {
                if !self.era2.greenhouse.master_florist_unlocked {
                    ok = false;
                    "尚未聘请【温室花匠】".to_string()
                } else {
                    self.era2.greenhouse.master_florist_enabled =
                        !self.era2.greenhouse.master_florist_enabled;
                    format!(
                        "【温室花匠】托管：{}",
                        if self.era2.greenhouse.master_florist_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::CompleteEra2Order { order_id } => {
                if let Some(pos) = self
                    .era2
                    .commerce
                    .active_orders
                    .iter()
                    .position(|o| o.order_id == order_id)
                {
                    let ord = self.era2.commerce.active_orders[pos].clone();
                    if self.era2.trusteeship.raw_craft_supply_pool >= ord.req_qty as f64
                        || self.era2.goods.values().sum::<u64>() >= ord.req_qty
                    {
                        if self.era2.trusteeship.raw_craft_supply_pool >= ord.req_qty as f64 {
                            self.era2.trusteeship.raw_craft_supply_pool -= ord.req_qty as f64;
                        } else {
                            let mut rem = ord.req_qty;
                            for qty in self.era2.goods.values_mut() {
                                let take = (*qty).min(rem);
                                *qty -= take;
                                rem -= take;
                                if rem == 0 {
                                    break;
                                }
                            }
                        }
                        self.era2.commerce.active_orders.remove(pos);
                        let fame_mult = if self.era2.commerce.fame_buff_secs > 0.0 {
                            2.0
                        } else {
                            1.0
                        };
                        let trial_02_mult = if self
                            .era2
                            .progression
                            .completed_trials
                            .iter()
                            .any(|t| t == "trial_noble")
                        {
                            1.20
                        } else {
                            1.0
                        };
                        let silver = (ord.silver_reward as f64) * fame_mult * trial_02_mult;
                        self.era2.add_silver(silver);
                        self.era2.reputation += ord.rep_reward;
                        self.era2.commerce.total_orders_completed += 1;
                        let msg = format!(
                            "交付【{}】→ +{silver:.0} 银币，口碑 +{}",
                            ord.title, ord.rep_reward
                        );
                        self.push_event(msg.clone(), Some("fx_sell"));
                        msg
                    } else {
                        ok = false;
                        format!("交付【{}】需原料或牧场物产共 {} 份", ord.title, ord.req_qty)
                    }
                } else {
                    ok = false;
                    "订单不存在或已过期".to_string()
                }
            }
            GameCommand::CompleteNobleOrder { order_id } => {
                if let Some(pos) = self
                    .era2
                    .commerce
                    .active_noble_orders
                    .iter()
                    .position(|o| o.order_id == order_id)
                {
                    let ord = self.era2.commerce.active_noble_orders.remove(pos);
                    let aff = self
                        .era2
                        .commerce
                        .vip_affinity
                        .entry(ord.vip_id.clone())
                        .or_insert(0);
                    *aff = (*aff + 1).min(10);
                    let aff_lv = *aff;
                    let vip_mult = if aff_lv >= 10 { 1.5 } else { 1.0 + (aff_lv as f64) * 0.03 };
                    let fame_mult = if self.era2.commerce.fame_buff_secs > 0.0 {
                        2.0
                    } else {
                        1.0
                    };
                    let trial_02_mult = if self
                        .era2
                        .progression
                        .completed_trials
                        .iter()
                        .any(|t| t == "trial_noble")
                    {
                        1.20
                    } else {
                        1.0
                    };
                    let style_05_mult = if self.era2.manor.has_style_set("style_05") {
                        1.12
                    } else {
                        1.0
                    };
                    let silver = (ord.silver_reward as f64)
                        * vip_mult
                        * fame_mult
                        * trial_02_mult
                        * style_05_mult;
                    self.era2.add_silver(silver);
                    self.era2.reputation += ord.rep_reward;
                    self.era2.commerce.total_noble_orders_completed += 1;
                    let msg = format!(
                        "交付贵族大单【{}】→ +{silver:.0} 银币，口碑 +{}，VIP 好感 Lv.{}",
                        ord.title, ord.rep_reward, aff_lv
                    );
                    self.push_event(msg.clone(), Some("fx_era2"));
                    msg
                } else {
                    ok = false;
                    "贵族大单不存在".to_string()
                }
            }
            GameCommand::StartTastingSalon => {
                if self.era2.commerce.salons_completed == 0
                    && (self.era2.commerce.total_orders_completed < 6 || self.era2.reputation < 40)
                {
                    ok = false;
                    format!(
                        "开启品鉴沙龙需完成日常订单 ≥ 6 单（当前 {}/6）且口碑 ≥ 40（当前 {}）",
                        self.era2.commerce.total_orders_completed, self.era2.reputation
                    )
                } else {
                    match run_tasting_salon(
                        &mut self.era2.commerce,
                        &mut self.era2.reputation,
                        &mut self.rng,
                    ) {
                        Ok((sv, msg)) => {
                            self.era2.add_silver(sv);
                            self.push_event(msg.clone(), Some("fx_era2"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartPrivateAuction => {
                if self.era2.commerce.auctions_completed == 0
                    && self.era2.commerce.total_noble_orders_completed < 1
                {
                    ok = false;
                    "开启私密拍卖需先交付至少 1 套贵族定制大单".to_string()
                } else {
                    let style_05_mult = if self.era2.manor.has_style_set("style_05") {
                        1.12
                    } else {
                        1.0
                    };
                    match run_private_auction_with_mult(
                        &mut self.era2.commerce,
                        &mut self.era2.reputation,
                        &mut self.rng,
                        style_05_mult,
                    ) {
                        Ok((sv, msg)) => {
                            self.era2.add_silver(sv);
                            self.push_event(msg.clone(), Some("fx_era2"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockMasterAccountant => {
                if self.era2.commerce.master_accountant_unlocked {
                    ok = false;
                    "大师【账房先生】已驻扎账房".to_string()
                } else if self.era2.commerce.total_noble_orders_completed < 5 {
                    ok = false;
                    format!(
                        "聘请【账房先生】需交付贵族大单 ≥ 5 套（当前 {}/5）",
                        self.era2.commerce.total_noble_orders_completed
                    )
                } else if self.era2.spend_silver(MASTER_ACCOUNTANT_UNLOCK_COST as f64) {
                    self.era2.commerce.master_accountant_unlocked = true;
                    self.era2.commerce.master_accountant_enabled = true;
                    let msg = "已聘请大师帮工【账房先生】（0 雇工占用，自动核算并交付日常订单）".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    msg
                } else {
                    ok = false;
                    format!("聘请【账房先生】需要 {} 银币", MASTER_ACCOUNTANT_UNLOCK_COST)
                }
            }
            GameCommand::ToggleMasterAccountant => {
                if !self.era2.commerce.master_accountant_unlocked {
                    ok = false;
                    "尚未聘请【账房先生】".to_string()
                } else {
                    self.era2.commerce.master_accountant_enabled =
                        !self.era2.commerce.master_accountant_enabled;
                    format!(
                        "【账房先生】托管：{}",
                        if self.era2.commerce.master_accountant_enabled { "开启" } else { "暂停" }
                    )
                }
            }
            GameCommand::UnlockManorRoom { room_id } => {
                if self.era2.manor.unlocked_rooms.contains(&room_id) {
                    ok = false;
                    "该房间已解锁".to_string()
                } else if let Some(room) = default_rooms().into_iter().find(|r| r.id == room_id) {
                    if self.era2.spend_silver(room.silver_cost as f64) {
                        self.era2.manor.unlocked_rooms.push(room.id);
                        let msg = format!("已解锁宅院房间【{}】", room.name);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("解锁【{}】需要 {} 银币", room.name, room.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知房间 {room_id}")
                }
            }
            GameCommand::BuyFurniture { furniture_id } => {
                if self.era2.manor.owned_furniture.contains(&furniture_id) {
                    ok = false;
                    "该家具已拥有".to_string()
                } else if let Some(f) = default_furniture().into_iter().find(|f| f.id == furniture_id)
                {
                    if !self.era2.manor.unlocked_rooms.contains(&f.room_id) {
                        ok = false;
                        "需先解锁该家具所属房间".to_string()
                    } else if self.era2.spend_silver(f.silver_cost as f64) {
                        self.era2.manor.owned_furniture.push(f.id);
                        let msg = format!("购置【{}】（居家舒适度 +{}）", f.name, f.comfort_points);
                        self.push_event(msg.clone(), Some("fx_era2"));
                        msg
                    } else {
                        ok = false;
                        format!("购置【{}】需要 {} 银币", f.name, f.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知家具 {furniture_id}")
                }
            }
            GameCommand::PromoteMaster { master_id } => {
                let rank = self.era2.manor.master_rank(&master_id);
                if let Some(cost) = master_promote_cost(rank) {
                    if self.era2.spend_silver(cost as f64) {
                        let next_rank = rank + 1;
                        self.era2.manor.master_ranks.insert(master_id.clone(), next_rank);
                        let msg = format!(
                            "大师【{master_id}】晋升为「{}」！",
                            master_rank_label(next_rank)
                        );
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("晋升需要 {cost} 银币")
                    }
                } else {
                    ok = false;
                    "该大师已达最高阶「大师总管」".to_string()
                }
            }
            GameCommand::ToggleMasterRule { rule_id } => {
                if let Some(pos) = self
                    .era2
                    .manor
                    .enabled_rules
                    .iter()
                    .position(|r| r == &rule_id)
                {
                    self.era2.manor.enabled_rules.remove(pos);
                    format!("已停用自动化规则 {rule_id}")
                } else {
                    self.era2.manor.enabled_rules.push(rule_id.clone());
                    format!("已启用自动化规则 {rule_id}")
                }
            }
            GameCommand::UnlockEra2Tech { tech_id } => {
                let all_techs = default_era2_techs();
                if self.era2.progression.unlocked_techs.contains(&tech_id) {
                    ok = false;
                    "该工艺科技已研发".to_string()
                } else if let Some(idx) = all_techs.iter().position(|t| t.id == tech_id) {
                    let t = &all_techs[idx];
                    if let Some(prev) = all_techs[..idx].iter().rfind(|p| p.branch == t.branch) {
                        if !self.era2.progression.unlocked_techs.contains(&prev.id) {
                            ok = false;
                            *ok_out = ok; return Ok(format!("需先研发前置科技「{}」", prev.name));
                        }
                    }
                    if self.era2.spend_silver(t.silver_cost as f64) {
                        self.era2.progression.unlocked_techs.push(t.id.clone());
                        self.era2.reputation += 15;
                        let msg = format!("研发工艺科技【{}】（全庄园效率 +{}%）", t.name, t.speed_bonus_pct);
                        self.push_event(msg.clone(), Some("fx_tech"));
                        msg
                    } else {
                        ok = false;
                        format!("研发【{}】需要 {} 银币", t.name, t.silver_cost)
                    }
                } else {
                    ok = false;
                    format!("未知工艺科技 {tech_id}")
                }
            }
            GameCommand::ClaimEra2Milestone { milestone_id } => {
                if self
                    .era2
                    .progression
                    .claimed_milestones
                    .contains(&milestone_id)
                {
                    ok = false;
                    "该时代 2 里程碑已领取".to_string()
                } else if let Some(m) = default_era2_milestones()
                    .into_iter()
                    .find(|m| m.id == milestone_id)
                {
                    let prog = self.era2_milestone_progress(&m.metric);
                    if prog >= m.target {
                        self.era2.progression.claimed_milestones.push(m.id);
                        self.era2.add_silver(m.reward_silver as f64);
                        self.era2.reputation += m.reward_rep;
                        format!(
                            "达成【{}】→ +{} 银币，口碑 +{}",
                            m.title, m.reward_silver, m.reward_rep
                        )
                    } else {
                        ok = false;
                        format!("尚未达成【{}】({prog}/{})", m.title, m.target)
                    }
                } else {
                    ok = false;
                    format!("未知里程碑 {milestone_id}")
                }
            }
            GameCommand::ClaimAllEra2Milestones => {
                let mut cnt = 0_u32;
                let mut total_sv = 0_u64;
                let mut total_rep = 0_u64;
                let all = default_era2_milestones();
                for m in all {
                    if !self.era2.progression.claimed_milestones.contains(&m.id)
                        && self.era2_milestone_progress(&m.metric) >= m.target
                    {
                        self.era2.progression.claimed_milestones.push(m.id);
                        total_sv += m.reward_silver;
                        total_rep += m.reward_rep;
                        cnt += 1;
                    }
                }
                if cnt == 0 {
                    ok = false;
                    "暂无可领取的时代 2 里程碑".to_string()
                } else {
                    self.era2.add_silver(total_sv as f64);
                    self.era2.reputation += total_rep;
                    let msg = format!("一键领取 {cnt} 项里程碑 → +{total_sv} 银币，口碑 +{total_rep}");
                    self.push_event(msg.clone(), Some("fx_task"));
                    msg
                }
            }
            GameCommand::UseEra2Clue { clue_id } => {
                let cnt = self
                    .era2
                    .progression
                    .clue_counts
                    .get(&clue_id)
                    .copied()
                    .unwrap_or(0);
                if cnt == 0 {
                    ok = false;
                    "该线索道具数量不足".to_string()
                } else {
                    *self
                        .era2
                        .progression
                        .clue_counts
                        .entry(clue_id.clone())
                        .or_insert(0) -= 1;
                    let (disc, total) = self.era2_compendium_counts();
                    let hinted = self.era2.progression.hinted_entries.len();
                    if disc + hinted < total {
                        let key = format!("e2_hint_{}", hinted + 1);
                        self.era2.progression.hinted_entries.push(key.clone());
                        format!("线索揭示未知图鉴条目【{key}】（提示态）！")
                    } else {
                        self.era2.add_silver(250.0);
                        self.era2.reputation += 15;
                        "时代 2 图鉴已全揭示，线索转化为 +250 银币与 +15 口碑".to_string()
                    }
                }
            }
            GameCommand::CompleteEra2Trial { trial_id } => {
                if self.era2.progression.completed_trials.contains(&trial_id) {
                    ok = false;
                    "该时代试炼已通关".to_string()
                } else if let Some(tr) = self.era2_trials().into_iter().find(|t| t.id == trial_id)
                {
                    if tr.can_complete {
                        self.era2.progression.completed_trials.push(tr.id);
                        self.era2.reputation += 500;
                        let msg = format!("通关时代试炼【{}】！（{}）", tr.name, tr.reward_desc);
                        self.push_event(msg.clone(), Some("fx_unlock"));
                        msg
                    } else {
                        ok = false;
                        format!("尚未满足试炼条件：{}", tr.desc)
                    }
                } else {
                    ok = false;
                    format!("未知试炼 {trial_id}")
                }
            }
            GameCommand::CompleteManorExpo => {
                let panel = self.era2_compendium_panel();
                if panel.expo_completed {
                    ok = false;
                    "【金秋庄园博览会】已圆满收官".to_string()
                } else if !panel.can_complete_expo {
                    ok = false;
                    "尚未满足【金秋庄园博览会】全部考核条件或银币不足".to_string()
                } else if self.era2.spend_silver(EXPO_SILVER_COST as f64) {
                    self.era2.progression.expo_completed = true;
                    self.era2.progression.era3_ready = true;
                    let msg = "🎉 通关时代 2 终局大考【金秋庄园博览会】！获颁「大领主」头衔与【百年橡木酒桶】，时代 3【繁荣村庄】已就绪！".to_string();
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 2,
                            tag: "endgame".to_string(),
                            text: "时代 2·自给家园：通关【金秋庄园博览会】，获颁大领主头衔与百年橡木酒桶。".to_string(),
                        },
                    );
                    msg
                } else {
                    ok = false;
                    format!("博览会筹备需 {} 银币", EXPO_SILVER_COST)
                }
            }
            GameCommand::SetEra2WarehouseAutoLock { enabled } => {
                self.era2.warehouse_auto_lock = enabled;
                if enabled {
                    "已开启：自动锁留订单与队列所需原料".to_string()
                } else {
                    "已关闭：允许出售全部非滞销库存".to_string()
                }
            }
            GameCommand::SellAllEra2Overflow => {
                let panel = self.era2_warehouse_panel();
                let mut total_silver = 0.0;
                let mut total_qty = 0_u64;
                let cold_mult = self.era2.greenhouse.cold_storage_price_multiplier();
                let has_aura_09 = self.era2.greenhouse.has_aura("aura_09");
                for item in &panel.items {
                    if item.quantity == 0
                        || item.locked_for_orders
                        || item.saturation_pct <= 50
                        || item.sell_kind == "craft_engraved"
                        || item.sell_kind == "readonly_pool"
                    {
                        continue;
                    }
                    match item.sell_kind.as_str() {
                        "era2_good" => {
                            if let Some(q) = self.era2.goods.get_mut(&item.item_id) {
                                let qty = *q;
                                if qty > 0 {
                                    let is_dairy = item.item_id.starts_with("ws_dairy_")
                                        || matches!(
                                            item.item_id.as_str(),
                                            "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                                        );
                                    let aura_09_mult =
                                        if is_dairy && has_aura_09 { 1.25 } else { 1.0 };
                                    let cold_factor = if item.cold_chain_applied {
                                        cold_mult
                                    } else {
                                        1.0
                                    };
                                    let sat = item.saturation_pct as f64 / 100.0;
                                    total_silver += (qty as f64)
                                        * (item.unit_silver_price as f64)
                                        * sat
                                        * aura_09_mult
                                        * cold_factor;
                                    total_qty += qty;
                                    *q = 0;
                                    let cur_sold = self
                                        .era2
                                        .market_sales_count
                                        .entry(item.item_id.clone())
                                        .or_insert(0);
                                    *cur_sold =
                                        cur_sold.saturating_add(qty.min(u32::MAX as u64) as u32);
                                }
                            }
                        }
                        "craft_normal" => {
                            if let Some(q) = self.era2.crafts.craft_stock.get_mut(&item.item_id) {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64);
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        "greenhouse_crop" => {
                            if let Some(q) =
                                self.era2.greenhouse.greenhouse_stock.get_mut(&item.item_id)
                            {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64) * cold_mult;
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        "greenhouse_apiary" => {
                            if let Some(q) =
                                self.era2.greenhouse.apiary_stock.get_mut(&item.item_id)
                            {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64) * cold_mult;
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        "greenhouse_fragrance" => {
                            if let Some(q) =
                                self.era2.greenhouse.fragrance_stock.get_mut(&item.item_id)
                            {
                                let qty = *q;
                                if qty > 0 {
                                    total_silver +=
                                        (qty as f64) * (item.unit_silver_price as f64) * cold_mult;
                                    total_qty += qty;
                                    *q = 0;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if total_qty == 0 {
                    ok = false;
                    "暂无可出售的非滞销溢出品（已自动跳过滞销品与锁留原料）".to_string()
                } else {
                    self.era2.add_silver(total_silver);
                    let msg = format!(
                        "庄园总仓一键售出 {total_qty} 件溢出品，结算 +{total_silver:.0} 银币"
                    );
                    self.push_event(msg.clone(), Some("fx_sell"));
                    msg
                }
            }
            other => return Err(other),
        };
        *ok_out = ok;
        Ok(message)
    }
}
