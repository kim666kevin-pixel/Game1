use super::super::prelude::*;

impl GameEngine {
    pub fn era2_overview_panel(&self) -> Era2OverviewPanelDto {
        Era2OverviewPanelDto {
            unlocked: self.era2.unlocked,
            silver_display: self.era2.silver_coins.format_short(),
            silver_raw: self.era2.silver_coins.to_f64_clamped(),
            reputation: self.era2.reputation,
            nobility_title: nobility_title_for_rep(self.era2.reputation).to_string(),
            craftsmanship_energy: self.era2.craftsmanship_energy.floor() as u32,
            craftsmanship_energy_max: MAX_CRAFTSMANSHIP_ENERGY as u32,
            workshop_overdrive_secs: self.era2.workshop_overdrive_secs.ceil() as u32,
            breeding_shiny_catalyst_active: self.era2.breeding_shiny_catalyst_active,
            craft_engrave_charges: self.era2.craft_engrave_charges,
            cellar_warp_count: self.era2.cellar_warp_count,
            workforce: self.era2.workforce_overview(),
            unlocked_tabs: self
                .era2
                .unlocked_tabs_with_compendium(self.era2_compendium_counts().0),
        }
    }

    pub fn era2_trusteeship_panel(&self) -> TrusteeshipPanelDto {
        let t = &self.era2.trusteeship;
        let countdown = (MANURE_INTERVAL_SECS - t.manure_accum_secs).max(0.0).ceil() as u32;
        TrusteeshipPanelDto {
            feed_ratio_pct: t.feed_ratio_pct,
            cellar_kitchen_ratio_pct: t.cellar_kitchen_ratio_pct,
            market_sell_ratio_pct: t.market_sell_ratio_pct,
            safety_stock_floor: t.safety_stock_floor,
            raw_feed_supply_pool: t.raw_feed_supply_pool.floor() as u64,
            raw_craft_supply_pool: t.raw_craft_supply_pool.floor() as u64,
            manure_buff_active: t.manure_buff_active,
            manure_countdown_secs: countdown,
            total_manure_cycles: t.total_manure_cycles,
            era1_plots_count: self.plots.len(),
            silver_from_trusteeship_rate: t.silver_from_trusteeship_rate,
            farm_manager_zero_cost: true,
        }
    }

    pub fn era2_livestock_panel(&self) -> LivestockPanelDto {
        let ls = &self.era2.livestock;
        let species_catalog = default_livestock_species();
        let feed_catalog = default_feeds();
        let tiers = barn_tiers();
        let tend_capacity = if ls.master_aniu_enabled {
            MAX_BARNS
        } else {
            (self.era2.workforce.allocated_on("pasture") as usize) * BARNS_PER_WORKER
        };

        let mut tended_barns_count = 0;
        let barns: Vec<BarnSlotViewDto> = ls
            .barns
            .iter()
            .enumerate()
            .map(|(idx, b)| {
                let tended = idx < tend_capacity;
                if tended {
                    tended_barns_count += 1;
                }
                let tier_def = find_barn_tier(b.tier);
                let sp = find_species(&b.species_id);
                let feed = find_feed(&b.feed_id);
                let cycle_secs = sp.as_ref().map(|s| s.cycle_secs).unwrap_or(60.0);
                let next_tier = tiers.iter().find(|t| t.tier == b.tier + 1);
                BarnSlotViewDto {
                    barn_id: b.barn_id,
                    tier: b.tier,
                    tier_name: tier_def.name,
                    species_id: b.species_id.clone(),
                    species_name: sp.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| b.species_id.clone()),
                    feed_id: b.feed_id.clone(),
                    feed_name: feed.name,
                    product_name: sp.as_ref().map(|s| s.product_name.clone()).unwrap_or_default(),
                    progress_pct: ((b.progress_secs / cycle_secs) * 100.0).clamp(0.0, 100.0) as u8,
                    ready_count: b.ready_count,
                    tended,
                    pureblood: ls.pureblood_certified.contains(&b.species_id),
                    next_tier_cost: next_tier.map(|t| t.silver_cost),
                    next_tier_name: next_tier.map(|t| t.name.clone()),
                }
            })
            .collect();

        let (active_build_desc, active_build_pct) = match &ls.active_build {
            Some(ab) => {
                let pct = ((ab.progress_secs / ab.duration_secs) * 100.0).clamp(0.0, 100.0) as u8;
                (Some(format!("牧舍 #{} 扩建 {} 阶", ab.barn_id, ab.target_tier)), pct)
            }
            None => (None, 0),
        };

        let (active_breeding_species, active_breeding_pct) = match &ls.active_breeding {
            Some(br) => {
                let pct = ((br.progress_secs / br.duration_secs) * 100.0).clamp(0.0, 100.0) as u8;
                (Some(br.species_id.clone()), pct)
            }
            None => (None, 0),
        };

        let ws_recipes = default_workshop_recipes();
        let mut goods: Vec<Era2GoodStockDto> = self
            .era2
            .goods
            .iter()
            .filter(|(_, q)| **q > 0)
            .map(|(gid, qty)| {
                let sp = species_catalog.iter().find(|s| &s.product_id == gid);
                let ws = ws_recipes.iter().find(|r| &r.id == gid);
                let sold = self.era2.market_sales_count.get(gid).copied().unwrap_or(0);
                let sat = market_saturation_multiplier(sold);
                Era2GoodStockDto {
                    good_id: gid.clone(),
                    name: sp
                        .map(|s| s.product_name.clone())
                        .or_else(|| ws.map(|r| r.name.clone()))
                        .unwrap_or_else(|| gid.clone()),
                    quantity: *qty,
                    unit_silver_price: sp
                        .map(|s| s.base_silver_price)
                        .or_else(|| ws.map(|r| r.base_silver_price))
                        .unwrap_or(10),
                    saturation_pct: (sat * 100.0).round() as u8,
                }
            })
            .collect();
        goods.sort_by(|a, b| b.quantity.cmp(&a.quantity));

        LivestockPanelDto {
            barns,
            max_barns: MAX_BARNS,
            can_build_new_barn: ls.barns.len() < MAX_BARNS && ls.active_build.is_none(),
            new_barn_cost: 50,
            active_build_desc,
            active_build_pct,
            tended_barns_count,
            tend_capacity: tend_capacity.min(MAX_BARNS),
            species_catalog,
            feed_catalog,
            species_mastery: ls.species_mastery.clone(),
            traits_discovered_count: ls.discovered_traits.len(),
            traits_total: default_pedigree_traits().len(),
            shinies_discovered_count: ls.discovered_shinies.len(),
            shinies_total: default_shiny_subspecies().len(),
            pureblood_certified: ls.pureblood_certified.clone(),
            active_breeding_species,
            active_breeding_pct,
            master_aniu_unlocked: ls.master_aniu_unlocked,
            master_aniu_enabled: ls.master_aniu_enabled,
            master_aniu_cost: MASTER_ANIU_UNLOCK_COST,
            goods,
            total_animal_harvests: ls.total_animal_harvests,
        }
    }

    pub fn era2_workshops_panel(&self) -> WorkshopsPanelDto {
        let recipes = default_workshop_recipes();
        let mut ws = self.era2.workshops.clone();
        ws.ensure_buildings();
        let workers = self.era2.workforce.allocated_on("workshops") as usize;
        let mut rem = workers;
        let mut total_unlocked_queues = 0;
        let mut active_powered_queues = 0;

        let buildings = ws
            .buildings
            .iter()
            .map(|b| {
                total_unlocked_queues += b.queues.len();
                let queues = b
                    .queues
                    .iter()
                    .map(|q| {
                        let powered = if rem > 0 && (q.loop_enabled || q.progress_secs > 0.0) {
                            rem -= 1;
                            active_powered_queues += 1;
                            true
                        } else {
                            false
                        };
                        let recipe = recipes.iter().find(|r| r.id == q.recipe_id);
                        let cycle = recipe.map(|r| r.cycle_secs).unwrap_or(60.0);
                        WorkshopQueueViewDto {
                            queue_idx: q.queue_idx,
                            recipe_id: q.recipe_id.clone(),
                            recipe_name: recipe.map(|r| r.name.clone()).unwrap_or_else(|| q.recipe_id.clone()),
                            progress_pct: ((q.progress_secs / cycle) * 100.0).clamp(0.0, 100.0) as u8,
                            loop_enabled: q.loop_enabled,
                            powered,
                        }
                    })
                    .collect();
                WorkshopBuildingViewDto {
                    workshop_id: b.kind.id().to_string(),
                    name: b.kind.label().to_string(),
                    unlocked_queues: b.unlocked_queues,
                    max_queues: MAX_QUEUES_PER_WORKSHOP,
                    next_queue_cost: workshop_queue_upgrade_cost(b.unlocked_queues),
                    mastery_level: b.mastery_level,
                    queues,
                }
            })
            .collect();

        WorkshopsPanelDto {
            buildings,
            recipes,
            total_batches: ws.total_batches,
            fine_batches: ws.fine_batches,
            perfect_batches: ws.perfect_batches,
            total_oil_cake_returned: ws.total_oil_cake_returned.floor() as u64,
            overdrive_crit_ready: ws.overdrive_crit_ready,
            active_powered_queues,
            total_unlocked_queues,
        }
    }

    pub fn era2_cellar_panel(&self) -> CellarPanelDto {
        let mut cl = self.era2.cellar.clone();
        cl.ensure_slots();
        let workers = self.era2.workforce.allocated_on("cellar") as usize;
        let powered_slots_cap = if cl.master_brewer_enabled {
            cl.slot_capacity
        } else {
            workers * CELLAR_SLOTS_PER_WORKER
        };
        let recipes = default_cellar_recipes();
        let barrels = default_barrel_types();
        let next_exp = cellar_expand_spec(cl.slot_capacity);

        let slots = cl
            .slots
            .iter()
            .enumerate()
            .map(|(idx, s)| {
                let barrel = find_barrel(&s.barrel_id);
                let recipe = s
                    .recipe_id
                    .as_ref()
                    .and_then(|rid| recipes.iter().find(|r| &r.id == rid));
                let (tier, tier_name, tier_mult, _) = aging_tier_for_secs(s.elapsed_secs);
                let estimated_silver = recipe
                    .map(|r| ((r.base_silver_value as f64) * tier_mult * barrel.value_mult).round() as u64)
                    .unwrap_or(0);
                CellarSlotViewDto {
                    slot_id: s.slot_id,
                    recipe_id: s.recipe_id.clone(),
                    recipe_name: recipe.map(|r| r.name.clone()),
                    barrel_id: barrel.id,
                    barrel_name: barrel.name,
                    elapsed_hours: (s.elapsed_secs / 3600.0 * 10.0).round() / 10.0,
                    current_tier: tier,
                    current_tier_name: tier_name.to_string(),
                    value_mult: tier_mult,
                    target_tier: s.target_tier,
                    estimated_silver,
                    powered: idx < powered_slots_cap,
                    ready_to_uncork: s.recipe_id.is_some() && tier >= s.target_tier,
                }
            })
            .collect();

        CellarPanelDto {
            slot_capacity: cl.slot_capacity,
            max_slots: MAX_CELLAR_SLOTS,
            next_expand_cost: next_exp.map(|e| e.1),
            next_expand_rep: next_exp.map(|e| e.2),
            slots,
            recipes,
            barrels,
            unlocked_barrels: cl.unlocked_barrels,
            master_brewer_unlocked: cl.master_brewer_unlocked,
            master_brewer_enabled: cl.master_brewer_enabled,
            master_brewer_target_tier: cl.master_brewer_target_tier,
            master_brewer_cost: MASTER_BREWER_UNLOCK_COST,
            powered_slots_cap: powered_slots_cap.min(MAX_CELLAR_SLOTS),
            total_uncorked: cl.total_uncorked,
            tier2_plus_uncorked: cl.tier2_plus_uncorked,
            legendary_uncorked: cl.legendary_uncorked,
        }
    }

    pub fn era2_kitchen_panel(&self) -> KitchenPanelDto {
        let kt = &self.era2.kitchen;
        let dishes = default_dishes();
        let selected_secs = dishes
            .iter()
            .find(|d| d.id == kt.selected_recipe_id)
            .map(|d| d.cook_secs)
            .unwrap_or(60.0);
        let (speed_mult, silver_mult, combo_name, combo_mult) =
            kitchen_active_multipliers(kt, self.tea.remaining_secs > 0.0);

        let mut active_buffs = Vec::new();
        if let Some(b1) = &kt.active_slot_1 {
            if b1.remaining_secs > 0.0 {
                let name = dishes
                    .iter()
                    .find(|d| d.id == b1.dish_id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| b1.dish_id.clone());
                active_buffs.push(ActiveBuffViewDto {
                    slot: 1,
                    dish_id: b1.dish_id.clone(),
                    dish_name: name,
                    remaining_secs: b1.remaining_secs.ceil() as u32,
                });
            }
        }
        if let Some(b2) = &kt.active_slot_2 {
            if b2.remaining_secs > 0.0 {
                let name = dishes
                    .iter()
                    .find(|d| d.id == b2.dish_id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| b2.dish_id.clone());
                active_buffs.push(ActiveBuffViewDto {
                    slot: 2,
                    dish_id: b2.dish_id.clone(),
                    dish_name: name,
                    remaining_secs: b2.remaining_secs.ceil() as u32,
                });
            }
        }

        let mut cooked_stock: Vec<DishStockDto> = kt
            .cooked_stock
            .iter()
            .filter(|(_, q)| **q > 0)
            .map(|(did, q)| DishStockDto {
                dish_id: did.clone(),
                name: dishes
                    .iter()
                    .find(|d| &d.id == did)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| did.clone()),
                quantity: *q,
            })
            .collect();
        cooked_stock.sort_by(|a, b| b.quantity.cmp(&a.quantity));

        KitchenPanelDto {
            selected_recipe_id: kt.selected_recipe_id.clone(),
            cook_progress_pct: ((kt.cook_progress_secs / selected_secs) * 100.0).clamp(0.0, 100.0) as u8,
            loop_cook: kt.loop_cook,
            dishes,
            combo_sets: default_combo_sets(),
            discovered_count: kt.discovered_dishes.len(),
            active_buffs,
            active_combo_name: combo_name,
            active_combo_mult: combo_mult,
            combined_speed_mult: (speed_mult * 100.0).round() / 100.0,
            combined_silver_mult: (silver_mult * 100.0).round() / 100.0,
            cooked_stock,
            master_chef_unlocked: kt.master_chef_unlocked,
            master_chef_enabled: kt.master_chef_enabled,
            master_chef_cost: MASTER_CHEF_UNLOCK_COST,
            total_cooked: kt.total_cooked,
        }
    }

    pub fn era2_crafts_panel(&self) -> CraftsPanelDto {
        let mut cr = self.era2.crafts.clone();
        cr.ensure_queues();
        let recipes = default_craft_recipes();
        let dyes = default_natural_dyes();
        let workers = self.era2.workforce.allocated_on("crafts") as usize;
        let powered_cap = if cr.master_embroiderer_enabled {
            cr.queues.len()
        } else {
            workers
        };

        let queues = cr
            .queues
            .iter()
            .enumerate()
            .map(|(idx, q)| {
                let rec = recipes.iter().find(|r| r.id == q.recipe_id);
                let secs = rec.map(|r| r.craft_secs).unwrap_or(120.0);
                CraftQueueViewDto {
                    line_id: q.line.id().to_string(),
                    line_name: q.line.label().to_string(),
                    recipe_id: q.recipe_id.clone(),
                    recipe_name: rec.map(|r| r.name.clone()).unwrap_or_else(|| q.recipe_id.clone()),
                    progress_pct: ((q.progress_secs / secs) * 100.0).clamp(0.0, 100.0) as u8,
                    loop_enabled: q.loop_enabled,
                    powered: idx < powered_cap,
                }
            })
            .collect();

        let stock = recipes
            .iter()
            .filter_map(|r| {
                let norm = cr.craft_stock.get(&r.id).copied().unwrap_or(0);
                let eng = cr.engraved_stock.get(&r.id).copied().unwrap_or(0);
                (norm + eng > 0).then(|| CraftStockViewDto {
                    item_id: r.id.clone(),
                    name: r.name.clone(),
                    normal_qty: norm,
                    engraved_qty: eng,
                    unit_silver_price: r.base_silver_price,
                })
            })
            .collect();

        CraftsPanelDto {
            queues,
            recipes,
            dyes,
            dye_bonus_pct: (cr.unlocked_dyes.len() as u32) * 8,
            unlocked_dyes: cr.unlocked_dyes,
            stock,
            master_embroiderer_unlocked: cr.master_embroiderer_unlocked,
            master_embroiderer_enabled: cr.master_embroiderer_enabled,
            master_embroiderer_cost: MASTER_EMBROIDERER_UNLOCK_COST,
            total_crafted: cr.total_crafted,
            total_engraved: cr.total_engraved,
            engrave_charges: self.era2.craft_engrave_charges,
        }
    }

    pub fn era2_warehouse_panel(&self) -> Era2WarehousePanelDto {
        let gh = &self.era2.greenhouse;
        let cold_tiers = cold_storage_tiers();
        let cur_tier = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier)
            .cloned()
            .unwrap_or_else(|| cold_tiers[0].clone());
        let next_tier = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier + 1)
            .cloned();
        let cold_mult = gh.cold_storage_price_multiplier();
        let has_aura_09 = gh.has_aura("aura_09");
        let auto_lock = self.era2.warehouse_auto_lock;

        let order_req_total: u64 = self
            .era2
            .commerce
            .active_orders
            .iter()
            .map(|o| o.req_qty)
            .sum();
        let raw_supply = self.era2.trusteeship.raw_craft_supply_pool.floor() as u64;
        let mut order_reserve_needed = if auto_lock {
            order_req_total.saturating_sub(raw_supply)
        } else {
            0
        };

        let ws_recipes = default_workshop_recipes();

        let mut items: Vec<Era2WarehouseItemDto> = Vec::new();
        let mut total_items = 0_u64;
        let mut overflow_sell_silver = 0.0_f64;

        // 1. 托管原料（只读原料池）
        let tr = &self.era2.trusteeship;
        for (id, name, qty) in [
            ("pool_feed", "牧草饲料原料池", tr.raw_feed_supply_pool.floor() as u64),
            ("pool_craft", "工坊订单原料池", tr.raw_craft_supply_pool.floor() as u64),
        ] {
            if qty > 0 {
                total_items += qty;
                items.push(Era2WarehouseItemDto {
                    item_id: id.to_string(),
                    name: name.to_string(),
                    category: "托管原料".to_string(),
                    quantity: qty,
                    unit_silver_price: 0,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: true,
                    recommend_tag: Some("供料底座".to_string()),
                    sell_kind: "readonly_pool".to_string(),
                });
            }
        }

        // 2. 牧场物产 & 四系加工
        let species = default_livestock_species();
        let mut good_keys: Vec<String> = self.era2.goods.keys().cloned().collect();
        good_keys.sort();
        for gid in good_keys {
            let qty = self.era2.goods.get(&gid).copied().unwrap_or(0);
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let sp = species.iter().find(|s| s.product_id == gid);
            let ws = ws_recipes.iter().find(|r| r.id == gid);
            let (name, cat, base_price, is_fresh) = if let Some(s) = sp {
                (s.product_name.clone(), "牧场物产".to_string(), s.base_silver_price, true)
            } else if let Some(r) = ws {
                (
                    r.name.clone(),
                    "四系加工".to_string(),
                    r.base_silver_price,
                    gid.starts_with("ws_dairy_"),
                )
            } else {
                (gid.clone(), "牧场物产".to_string(), 10, false)
            };
            let sold_prev = self.era2.market_sales_count.get(&gid).copied().unwrap_or(0);
            let sat_f = market_saturation_multiplier(sold_prev);
            let sat_pct = (sat_f * 100.0).round() as u32;
            let cold_applied = is_fresh && gh.cold_storage_tier > 0;
            let needed_for_order = auto_lock && order_reserve_needed > 0;
            if needed_for_order {
                order_reserve_needed = order_reserve_needed.saturating_sub(qty);
            }
            let locked = needed_for_order;
            let recommend = if sat_pct <= 50 {
                Some("滞销 · 建议转加工/待回暖".to_string())
            } else if locked {
                Some("锁留 · 供订单/加工队列".to_string())
            } else {
                None
            };
            if !locked && sat_pct > 50 {
                let is_dairy = gid.starts_with("ws_dairy_")
                    || matches!(
                        gid.as_str(),
                        "fresh_milk" | "goat_milk" | "rich_milk" | "buffalo_milk"
                    );
                let aura_09_mult = if is_dairy && has_aura_09 { 1.25 } else { 1.0 };
                let cold_factor = if cold_applied { cold_mult } else { 1.0 };
                overflow_sell_silver +=
                    (qty as f64) * (base_price as f64) * sat_f * aura_09_mult * cold_factor;
            }
            items.push(Era2WarehouseItemDto {
                item_id: gid,
                name,
                category: cat,
                quantity: qty,
                unit_silver_price: base_price,
                saturation_pct: sat_pct,
                cold_chain_applied: cold_applied,
                locked_for_orders: locked,
                recommend_tag: recommend,
                sell_kind: "era2_good".to_string(),
            });
        }

        // 3. 酒窖陈酿（在窖统计）
        let cellar_recipes = default_cellar_recipes();
        for slot in &self.era2.cellar.slots {
            if let Some(rid) = &slot.recipe_id {
                total_items += 1;
                let cname = cellar_recipes
                    .iter()
                    .find(|r| &r.id == rid)
                    .map(|r| r.name.clone())
                    .unwrap_or_else(|| rid.clone());
                let (tier, tier_name, mult, _) = aging_tier_for_secs(slot.elapsed_secs);
                items.push(Era2WarehouseItemDto {
                    item_id: format!("cellar_slot_{}", slot.slot_id),
                    name: format!("{cname} ({tier_name})"),
                    category: "酒窖陈酿".to_string(),
                    quantity: 1,
                    unit_silver_price: (120.0 * mult).round() as u64,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: true,
                    recommend_tag: Some(if tier >= slot.target_tier {
                        "可出窖".to_string()
                    } else {
                        "陈酿中".to_string()
                    }),
                    sell_kind: "readonly_pool".to_string(),
                });
            }
        }

        // 4. 工艺品（普通 + 铭刻）
        let craft_recipes = default_craft_recipes();
        for r in &craft_recipes {
            let norm = self.era2.crafts.craft_stock.get(&r.id).copied().unwrap_or(0);
            if norm > 0 {
                total_items += norm;
                overflow_sell_silver += (norm as f64) * (r.base_silver_price as f64);
                items.push(Era2WarehouseItemDto {
                    item_id: r.id.clone(),
                    name: r.name.clone(),
                    category: "工艺品".to_string(),
                    quantity: norm,
                    unit_silver_price: r.base_silver_price,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: false,
                    recommend_tag: Some("免降价工艺品".to_string()),
                    sell_kind: "craft_normal".to_string(),
                });
            }
            let eng = self.era2.crafts.engraved_stock.get(&r.id).copied().unwrap_or(0);
            if eng > 0 {
                total_items += eng;
                items.push(Era2WarehouseItemDto {
                    item_id: r.id.clone(),
                    name: format!("{}（铭刻孤品）", r.name),
                    category: "工艺品".to_string(),
                    quantity: eng,
                    unit_silver_price: ((r.base_silver_price as f64) * 1.8).round() as u64,
                    saturation_pct: 100,
                    cold_chain_applied: false,
                    locked_for_orders: true,
                    recommend_tag: Some("建议留拍卖 / 贵族单".to_string()),
                    sell_kind: "craft_engraved".to_string(),
                });
            }
        }

        // 5. 温室蜂香
        let crops = default_greenhouse_crops();
        for (id, &qty) in &gh.greenhouse_stock {
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let (name, price) = crops
                .iter()
                .find(|c| &c.id == id)
                .map(|c| (c.name.clone(), c.base_silver_price))
                .unwrap_or_else(|| (id.clone(), 100));
            overflow_sell_silver += (qty as f64) * (price as f64) * cold_mult;
            items.push(Era2WarehouseItemDto {
                item_id: id.clone(),
                name,
                category: "温室蜂香".to_string(),
                quantity: qty,
                unit_silver_price: price,
                saturation_pct: 100,
                cold_chain_applied: gh.cold_storage_tier > 0,
                locked_for_orders: false,
                recommend_tag: Some("温室珍品".to_string()),
                sell_kind: "greenhouse_crop".to_string(),
            });
        }
        let honeys = default_honey_products();
        for (id, &qty) in &gh.apiary_stock {
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let (name, price) = honeys
                .iter()
                .find(|h| &h.id == id)
                .map(|h| (h.name.clone(), h.base_silver_price))
                .unwrap_or_else(|| (id.clone(), 80));
            overflow_sell_silver += (qty as f64) * (price as f64) * cold_mult;
            items.push(Era2WarehouseItemDto {
                item_id: id.clone(),
                name,
                category: "温室蜂香".to_string(),
                quantity: qty,
                unit_silver_price: price,
                saturation_pct: 100,
                cold_chain_applied: gh.cold_storage_tier > 0,
                locked_for_orders: false,
                recommend_tag: Some("蜂场臻品".to_string()),
                sell_kind: "greenhouse_apiary".to_string(),
            });
        }
        let frags = default_fragrances();
        for (id, &qty) in &gh.fragrance_stock {
            if qty == 0 {
                continue;
            }
            total_items += qty;
            let (name, price) = frags
                .iter()
                .find(|f| &f.id == id)
                .map(|f| (f.name.clone(), f.base_silver_price))
                .unwrap_or_else(|| (id.clone(), 200));
            overflow_sell_silver += (qty as f64) * (price as f64) * cold_mult;
            items.push(Era2WarehouseItemDto {
                item_id: id.clone(),
                name,
                category: "温室蜂香".to_string(),
                quantity: qty,
                unit_silver_price: price,
                saturation_pct: 100,
                cold_chain_applied: gh.cold_storage_tier > 0,
                locked_for_orders: false,
                recommend_tag: Some("香氛精品".to_string()),
                sell_kind: "greenhouse_fragrance".to_string(),
            });
        }

        Era2WarehousePanelDto {
            auto_lock,
            cold_storage_level: cur_tier.tier,
            cold_storage_name: cur_tier.name,
            cold_storage_mult_pct: (cold_mult * 100.0).round() as u32,
            next_cold_storage_name: next_tier.as_ref().map(|t| t.name.clone()),
            next_cold_storage_cost: next_tier.as_ref().map(|t| t.silver_cost),
            total_items,
            overflow_sell_silver: overflow_sell_silver.round() as u64,
            items,
        }
    }

    pub fn era2_greenhouse_panel(&self) -> GreenhousePanelDto {
        let mut gh = self.era2.greenhouse.clone();
        gh.ensure_zones();
        let crops = default_greenhouse_crops();
        let fragrances = default_fragrances();
        let workers = self.era2.workforce.allocated_on("greenhouse") as usize;
        let powered_cap = if gh.master_florist_enabled {
            gh.zones.len() + 1
        } else {
            workers
        };
        let mut rem = powered_cap;

        let zones = gh
            .zones
            .iter()
            .map(|z| {
                let powered = if z.unlocked && rem > 0 {
                    rem -= 1;
                    true
                } else {
                    false
                };
                let (cost, req_rep) = z.zone.unlock_cost();
                let crop = crops.iter().find(|c| c.id == z.crop_id);
                let grow_secs = crop.map(|c| c.grow_secs).unwrap_or(1200.0);
                GreenhouseZoneViewDto {
                    zone_id: z.zone.id().to_string(),
                    zone_name: z.zone.label().to_string(),
                    unlocked: z.unlocked,
                    unlock_cost: cost,
                    unlock_rep: req_rep,
                    crop_id: z.crop_id.clone(),
                    crop_name: crop.map(|c| c.name.clone()).unwrap_or_else(|| z.crop_id.clone()),
                    progress_pct: ((z.progress_secs / grow_secs) * 100.0).clamp(0.0, 100.0) as u8,
                    powered,
                }
            })
            .collect();

        let distill_secs = fragrances
            .iter()
            .find(|f| f.id == gh.distill_recipe_id)
            .map(|f| f.distill_secs)
            .unwrap_or(300.0);
        let cold_tiers = cold_storage_tiers();
        let cur_cold = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier)
            .unwrap_or(&cold_tiers[0]);
        let next_cold = cold_tiers
            .iter()
            .find(|t| t.tier == gh.cold_storage_tier + 1);
        let honey_products = default_honey_products();
        let total_stock_count: u64 = gh.greenhouse_stock.values().sum::<u64>()
            + gh.apiary_stock.values().sum::<u64>()
            + gh.fragrance_stock.values().sum::<u64>();
        let coffee_bean_count = gh.greenhouse_stock.get("gh_coffee").copied().unwrap_or(0);
        let mut stock_items = Vec::new();
        for c in &crops {
            let qty = gh.greenhouse_stock.get(&c.id).copied().unwrap_or(0);
            if qty > 0 {
                stock_items.push(GreenhouseStockItemDto {
                    id: c.id.clone(),
                    category: "温室珍品".into(),
                    name: c.name.clone(),
                    quantity: qty,
                    unit_silver_price: c.base_silver_price,
                });
            }
        }
        for h in &honey_products {
            let qty = gh.apiary_stock.get(&h.id).copied().unwrap_or(0);
            if qty > 0 {
                stock_items.push(GreenhouseStockItemDto {
                    id: h.id.clone(),
                    category: "蜂场蜜品".into(),
                    name: h.name.clone(),
                    quantity: qty,
                    unit_silver_price: h.base_silver_price,
                });
            }
        }
        for f in &fragrances {
            let qty = gh.fragrance_stock.get(&f.id).copied().unwrap_or(0);
            if qty > 0 {
                stock_items.push(GreenhouseStockItemDto {
                    id: f.id.clone(),
                    category: "香氛蒸馏".into(),
                    name: f.name.clone(),
                    quantity: qty,
                    unit_silver_price: f.base_silver_price,
                });
            }
        }

        GreenhousePanelDto {
            zones,
            crops,
            honey_products,
            fragrances,
            auras: default_manor_auras(),
            logistics_speed_pct: (gh.unlocked_logistics.len() as u32) * 6,
            active_auras: gh.active_auras,
            max_active_auras: MAX_ACTIVE_AURAS,
            distill_recipe_id: gh.distill_recipe_id,
            distill_progress_pct: ((gh.distill_progress_secs / distill_secs) * 100.0).clamp(0.0, 100.0) as u8,
            distill_loop: gh.distill_loop,
            cold_storage_tier: gh.cold_storage_tier,
            cold_storage_name: cur_cold.name.clone(),
            cold_storage_mult_pct: (cur_cold.price_mult * 100.0).round() as u32,
            next_cold_storage_cost: next_cold.map(|t| t.silver_cost),
            next_cold_storage_name: next_cold.map(|t| t.name.clone()),
            logistics: default_logistics_facilities(),
            unlocked_logistics: gh.unlocked_logistics,
            total_stock_count,
            stock_items,
            coffee_bean_count,
            master_florist_unlocked: gh.master_florist_unlocked,
            master_florist_enabled: gh.master_florist_enabled,
            master_florist_cost: MASTER_FLORIST_UNLOCK_COST,
            total_greenhouse_harvests: gh.total_greenhouse_harvests,
            total_fragrances_distilled: gh.total_fragrances_distilled,
            continuous_fuel_secs: gh.continuous_fuel_secs.floor() as u64,
        }
    }

    pub fn era2_commerce_panel(&self) -> CommercePanelDto {
        let cm = &self.era2.commerce;
        let vips = default_vips()
            .into_iter()
            .map(|v| {
                let aff = cm.vip_affinity.get(&v.id).copied().unwrap_or(0);
                let bonus_pct = if aff >= 10 { 50 } else { (aff as u32) * 3 };
                VipStatusDto {
                    id: v.id,
                    name: v.name,
                    role: v.role,
                    affinity: aff,
                    bonus_pct,
                }
            })
            .collect::<Vec<_>>();
        let vip_maxed_count = vips.iter().filter(|v| v.affinity >= 10).count();
        let salon_themes = default_salon_themes();
        let auction_themes = default_auction_themes();

        CommercePanelDto {
            active_orders: cm.active_orders.clone(),
            active_noble_orders: cm.active_noble_orders.clone(),
            vips,
            vip_maxed_count,
            salon_ready: cm.salon_ready,
            salon_theme_name: salon_themes[cm.salon_theme_idx % salon_themes.len()].to_string(),
            salon_countdown_secs: if cm.salon_ready {
                0
            } else {
                (SALON_COOLDOWN_SECS - cm.salon_accum_secs).max(0.0).ceil() as u32
            },
            fame_buff_secs: cm.fame_buff_secs.ceil() as u32,
            salons_completed: cm.salons_completed,
            last_salon_result: cm.last_salon_result.clone(),
            auction_ready: cm.auction_ready,
            auction_theme_name: auction_themes[cm.auction_theme_idx % auction_themes.len()].to_string(),
            auction_countdown_secs: if cm.auction_ready {
                0
            } else {
                (AUCTION_COOLDOWN_SECS - cm.auction_accum_secs).max(0.0).ceil() as u32
            },
            auctions_completed: cm.auctions_completed,
            last_auction_log: cm.last_auction_log.clone(),
            master_accountant_unlocked: cm.master_accountant_unlocked,
            master_accountant_enabled: cm.master_accountant_enabled,
            master_accountant_cost: MASTER_ACCOUNTANT_UNLOCK_COST,
            total_orders_completed: cm.total_orders_completed,
            total_noble_orders_completed: cm.total_noble_orders_completed,
        }
    }

    pub(crate) fn era2_active_synergies_count(&self) -> usize {
        let unlocked_map: [(&str, bool); 6] = [
            ("aniu", self.era2.livestock.master_aniu_unlocked),
            ("brewer", self.era2.cellar.master_brewer_unlocked),
            ("chef", self.era2.kitchen.master_chef_unlocked),
            ("embroiderer", self.era2.crafts.master_embroiderer_unlocked),
            ("florist", self.era2.greenhouse.master_florist_unlocked),
            ("accountant", self.era2.commerce.master_accountant_unlocked),
        ];
        default_partner_synergies()
            .iter()
            .filter(|s| {
                unlocked_map.iter().any(|(id, u)| *id == s.master_a && *u)
                    && unlocked_map.iter().any(|(id, u)| *id == s.master_b && *u)
            })
            .count()
    }

    pub fn era2_manor_panel(&self) -> ManorPanelDto {
        let mn = &self.era2.manor;
        let comfort = mn.comfort_total_with_aura(self.era2.greenhouse.has_aura("aura_10"))
            + era1_manor_comfort_bonus(&self.heirlooms);
        let unlocked_map: [(&str, &str, bool); 6] = [
            ("aniu", "牧童阿牛", self.era2.livestock.master_aniu_unlocked),
            ("brewer", "老酿酒师", self.era2.cellar.master_brewer_unlocked),
            ("chef", "灶台大厨", self.era2.kitchen.master_chef_unlocked),
            ("embroiderer", "巧手绣娘", self.era2.crafts.master_embroiderer_unlocked),
            ("florist", "温室花匠", self.era2.greenhouse.master_florist_unlocked),
            ("accountant", "账房先生", self.era2.commerce.master_accountant_unlocked),
        ];
        let masters = unlocked_map
            .iter()
            .map(|(id, name, _)| {
                let r = mn.master_rank(id);
                MasterRankViewDto {
                    master_id: (*id).to_string(),
                    name: (*name).to_string(),
                    rank: r,
                    rank_label: master_rank_label(r).to_string(),
                    next_promote_cost: master_promote_cost(r),
                }
            })
            .collect();
        let partner_synergies = default_partner_synergies();
        let active_synergies = partner_synergies
            .iter()
            .filter(|s| {
                let a_ok = unlocked_map.iter().any(|(id, _, u)| *id == s.master_a && *u);
                let b_ok = unlocked_map.iter().any(|(id, _, u)| *id == s.master_b && *u);
                a_ok && b_ok
            })
            .map(|s| s.id.clone())
            .collect();

        ManorPanelDto {
            rooms: default_rooms(),
            unlocked_rooms: mn.unlocked_rooms.clone(),
            style_sets: default_style_sets(),
            active_style_sets: mn.active_style_sets(),
            furniture: default_furniture(),
            owned_furniture: mn.owned_furniture.clone(),
            comfort_total: comfort,
            worker_bonus_pct: (comfort / 100) * 5,
            flux_bonus_pct: (comfort / 100) * 8,
            masters,
            rules: default_automation_rules(),
            enabled_rules: mn.enabled_rules.clone(),
            partner_synergies,
            active_synergies,
        }
    }

    pub(crate) fn era2_compendium_categories(&self) -> Vec<Era2CompendiumCategoryDto> {
        vec![
            Era2CompendiumCategoryDto { id: "species".into(), name: "家畜物种".into(), discovered: self.era2.livestock.species_mastery.len().min(24), total: 24 },
            Era2CompendiumCategoryDto { id: "traits".into(), name: "血统词条".into(), discovered: self.era2.livestock.discovered_traits.len().min(48), total: 48 },
            Era2CompendiumCategoryDto { id: "shinies".into(), name: "闪光亚种".into(), discovered: self.era2.livestock.discovered_shinies.len().min(48), total: 48 },
            Era2CompendiumCategoryDto { id: "workshops".into(), name: "四系加工".into(), discovered: (self.era2.workshops.total_batches as usize).min(84), total: 84 },
            Era2CompendiumCategoryDto { id: "cellar".into(), name: "地下陈酿".into(), discovered: (self.era2.cellar.total_uncorked as usize).min(42), total: 42 },
            Era2CompendiumCategoryDto { id: "kitchen".into(), name: "庄园料理".into(), discovered: self.era2.kitchen.discovered_dishes.len().min(68), total: 68 },
            Era2CompendiumCategoryDto { id: "crafts".into(), name: "手工艺品".into(), discovered: (self.era2.crafts.total_crafted as usize).min(48), total: 48 },
            Era2CompendiumCategoryDto { id: "dyes".into(), name: "天然染料".into(), discovered: self.era2.crafts.unlocked_dyes.len().min(16), total: 16 },
            Era2CompendiumCategoryDto { id: "greenhouse".into(), name: "温室珍品".into(), discovered: (self.era2.greenhouse.total_greenhouse_harvests as usize).min(38), total: 38 },
            Era2CompendiumCategoryDto { id: "apiary".into(), name: "蜂场蜜品".into(), discovered: self.era2.greenhouse.apiary_stock.len().min(14), total: 14 },
            Era2CompendiumCategoryDto { id: "fragrance".into(), name: "香氛蒸馏".into(), discovered: (self.era2.greenhouse.total_fragrances_distilled as usize).min(26), total: 26 },
            Era2CompendiumCategoryDto { id: "furniture".into(), name: "宅院家具".into(), discovered: self.era2.manor.owned_furniture.len().min(52), total: 52 },
        ]
    }

    pub(crate) fn era2_compendium_counts(&self) -> (usize, usize) {
        let cats = self.era2_compendium_categories();
        let disc: usize = cats.iter().map(|c| c.discovered).sum();
        let total: usize = cats.iter().map(|c| c.total).sum();
        (disc.min(total), total)
    }

    pub(crate) fn era2_milestone_progress(&self, metric: &str) -> u64 {
        match metric {
            "animal_harvests" => self.era2.livestock.total_animal_harvests,
            "workshop_batches" => self.era2.workshops.total_batches,
            "cellar_uncorked" => self.era2.cellar.total_uncorked,
            "dishes_cooked" => self.era2.kitchen.total_cooked,
            "items_crafted" => self.era2.crafts.total_crafted,
            "orders_completed" => {
                self.era2.commerce.total_orders_completed
                    + self.era2.commerce.total_noble_orders_completed
            }
            "reputation" => self.era2.reputation,
            "techs" => self.era2.progression.unlocked_techs.len() as u64,
            _ => 0,
        }
    }

    pub(crate) fn check_era2_inspirations(&mut self) {
        let all_masters_unlocked = self.era2.livestock.master_aniu_unlocked
            && self.era2.cellar.master_brewer_unlocked
            && self.era2.kitchen.master_chef_unlocked
            && self.era2.crafts.master_embroiderer_unlocked
            && self.era2.greenhouse.master_florist_unlocked
            && self.era2.commerce.master_accountant_unlocked;
        let (_, _, combo_name, _) =
            kitchen_active_multipliers(&self.era2.kitchen, self.tea.remaining_secs > 0.0);
        let max_barn_tier = self.era2.livestock.barns.iter().map(|b| b.tier).max().unwrap_or(1);
        let unlocked_zones = self.era2.greenhouse.zones.iter().filter(|z| z.unlocked).count();
        let has_engraved = self.era2.crafts.engraved_stock.values().any(|&v| v > 0);
        let checks: [(&str, bool); 40] = [
            ("e2i_01", self.era2.trusteeship.total_manure_cycles >= 3),
            ("e2i_02", self.era2.livestock.total_animal_harvests >= 10),
            ("e2i_03", self.era2.livestock.discovered_shinies.len() >= 2),
            ("e2i_04", !self.era2.livestock.pureblood_certified.is_empty()),
            ("e2i_05", self.era2.livestock.barns.len() >= 2),
            ("e2i_06", self.era2.livestock.discovered_traits.len() >= 4),
            ("e2i_07", max_barn_tier >= 2),
            ("e2i_08", max_barn_tier >= 4),
            ("e2i_09", self.era2.livestock.discovered_traits.len() >= 12),
            ("e2i_10", self.era2.livestock.species_mastery.len() >= 12),
            ("e2i_11", self.era2.cellar.legendary_uncorked >= 1),
            ("e2i_12", self.era2.cellar.unlocked_barrels.len() >= 6),
            ("e2i_13", self.era2.cellar_warp_count >= 1),
            ("e2i_14", self.era2.cellar.total_uncorked >= 10),
            ("e2i_15", self.era2.kitchen.discovered_dishes.len() >= 10),
            ("e2i_16", self.era2.greenhouse.last_coffee_day > 0),
            ("e2i_17", self.era2.kitchen.total_cooked >= 15),
            ("e2i_18", self.era2.kitchen.discovered_dishes.len() >= 30),
            ("e2i_19", combo_name.is_some()),
            ("e2i_20", self.era2.workshops.total_batches >= 20),
            ("e2i_21", self.era2.workshops.total_oil_cake_returned >= 50.0),
            ("e2i_22", self.era2.workshops.perfect_batches >= 3),
            ("e2i_23", self.era2.crafts.total_crafted >= 20),
            ("e2i_24", self.era2.crafts.unlocked_dyes.len() >= 16),
            ("e2i_25", has_engraved),
            ("e2i_26", self.era2.greenhouse.apiary_stock.len() >= 6),
            ("e2i_27", self.era2.greenhouse.total_fragrances_distilled >= 10),
            ("e2i_28", unlocked_zones >= 1),
            ("e2i_29", unlocked_zones >= 3),
            ("e2i_30", self.era2.greenhouse.total_greenhouse_harvests >= 20),
            ("e2i_31", self.era2.greenhouse.cold_storage_tier >= 3),
            ("e2i_32", self.era2.greenhouse.unlocked_logistics.len() >= 8),
            ("e2i_33", self.era2.workshop_overdrive_secs > 0.0),
            ("e2i_34", self.era2.commerce.max_auction_mult >= 5),
            ("e2i_35", self.era2.workforce.total_capacity >= 20),
            ("e2i_36", self.era2.manor.unlocked_rooms.len() >= 4 && !self.era2.manor.active_style_sets().is_empty()),
            ("e2i_37", self.era2.manor.all_masters_grandmaster()),
            ("e2i_38", self.era2_active_synergies_count() >= 3),
            ("e2i_39", self.era2.progression.completed_trials.iter().any(|t| t == "trial_winter")),
            ("e2i_40", all_masters_unlocked),
        ];
        for (id, cond) in checks {
            if cond && !self.era2.progression.unlocked_inspirations.iter().any(|x| x == id) {
                self.era2.progression.unlocked_inspirations.push(id.to_string());
                if let Some(def) = default_era2_inspirations().into_iter().find(|i| i.id == id) {
                    self.push_event(format!("触发时代 2 隐藏灵感【{}】！", def.name), Some("fx_tech"));
                }
            }
        }
    }

    pub(crate) fn era2_trials(&self) -> Vec<Era2TrialDef> {
        let done = &self.era2.progression.completed_trials;
        vec![
            Era2TrialDef {
                id: "trial_winter".into(),
                name: "试炼 1：严冬断供演习".into(),
                desc: "维持温室燃料连续运转 ≥ 3600s".into(),
                reward_desc: "全庄园产出效率永久 +25%".into(),
                completed: done.contains(&"trial_winter".to_string()),
                can_complete: self.era2.greenhouse.continuous_fuel_secs >= 3_600.0,
            },
            Era2TrialDef {
                id: "trial_noble".into(),
                name: "试炼 2：贵族大采购大考".into(),
                desc: "累计交付贵族大单 ≥ 12 且口碑 ≥ 3000".into(),
                reward_desc: "全订单银币收益永久 +20%".into(),
                completed: done.contains(&"trial_noble".to_string()),
                can_complete: self.era2.commerce.total_noble_orders_completed >= 12
                    && self.era2.reputation >= 3_000,
            },
            Era2TrialDef {
                id: "trial_pureblood".into(),
                name: "试炼 3：百兽纯血大比拼".into(),
                desc: "闪光亚种 ≥ 3 且（纯血认证 ≥ 1 或血统词条 ≥ 12）".into(),
                reward_desc: "全牧场突变与产出永久 +30%".into(),
                completed: done.contains(&"trial_pureblood".to_string()),
                can_complete: self.era2.livestock.discovered_shinies.len() >= 3
                    && (!self.era2.livestock.pureblood_certified.is_empty()
                        || self.era2.livestock.discovered_traits.len() >= 12),
            },
        ]
    }

    pub fn era2_tech_panel(&self) -> Era2TechPanelDto {
        let all_techs = default_era2_techs();
        let total_tech_count = all_techs.len();
        let unlocked_tech_count = self.era2.progression.unlocked_techs.len();
        let mut seen_unclaimed_branches: Vec<String> = Vec::new();
        let techs = all_techs
            .into_iter()
            .filter_map(|t| {
                let unlocked = self.era2.progression.unlocked_techs.contains(&t.id);
                if !unlocked {
                    if seen_unclaimed_branches.iter().any(|b| b == &t.branch) {
                        return None;
                    }
                    seen_unclaimed_branches.push(t.branch.clone());
                }
                Some(Era2TechViewDto {
                    id: t.id,
                    name: t.name,
                    branch: t.branch,
                    branch_label: t.branch_label,
                    silver_cost: t.silver_cost,
                    speed_bonus_pct: t.speed_bonus_pct,
                    unlocked,
                })
            })
            .collect::<Vec<_>>();

        let all_milestones = default_era2_milestones();
        let total_milestone_count = all_milestones.len();
        let claimed_milestone_count = self.era2.progression.claimed_milestones.len();
        let mut seen_unclaimed_metrics: Vec<String> = Vec::new();
        let milestones = all_milestones
            .into_iter()
            .filter_map(|m| {
                let prog = self.era2_milestone_progress(&m.metric);
                let claimed = self.era2.progression.claimed_milestones.contains(&m.id);
                if !claimed {
                    if seen_unclaimed_metrics.iter().any(|k| k == &m.metric) {
                        return None;
                    }
                    seen_unclaimed_metrics.push(m.metric.clone());
                }
                Some(Era2MilestoneViewDto {
                    id: m.id,
                    title: m.title,
                    progress: prog.min(m.target),
                    target: m.target,
                    reward_silver: m.reward_silver,
                    reward_rep: m.reward_rep,
                    claimed,
                    claimable: !claimed && prog >= m.target,
                })
            })
            .collect::<Vec<_>>();

        Era2TechPanelDto {
            techs,
            unlocked_tech_count,
            total_tech_count,
            inspirations: default_era2_inspirations(),
            unlocked_inspirations: self.era2.progression.unlocked_inspirations.clone(),
            milestones,
            claimed_milestone_count,
            total_milestone_count,
            tech_speed_mult_pct: (self.era2.progression.tech_multiplier() * 100.0).round() as u32,
        }
    }

    pub fn era2_compendium_panel(&self) -> Era2CompendiumPanelDto {
        let (discovered_total, total_entries) = self.era2_compendium_counts();
        let hinted_total = self.era2.progression.hinted_entries.len();
        let clues = default_era2_clues()
            .into_iter()
            .map(|(id, name)| Era2ClueDef {
                id: id.to_string(),
                name: name.to_string(),
                count: self.era2.progression.clue_counts.get(id).copied().unwrap_or(0),
            })
            .collect();
        let trials = self.era2_trials();
        let trials_done = trials.iter().filter(|t| t.completed).count();
        let rep = self.era2.reputation as usize;
        let techs = self.era2.progression.unlocked_techs.len();
        let silver_ok = self.era2.silver_coins.to_f64_clamped() >= EXPO_SILVER_COST as f64;

        let requirements = vec![
            ExpoRequirementDto {
                label: "庄园口碑".into(),
                current: rep,
                target: EXPO_REQUIRED_REP as usize,
                met: rep >= EXPO_REQUIRED_REP as usize,
            },
            ExpoRequirementDto {
                label: "时代 2 工艺科技".into(),
                current: techs,
                target: EXPO_REQUIRED_TECHS,
                met: techs >= EXPO_REQUIRED_TECHS,
            },
            ExpoRequirementDto {
                label: "时代 2 手账图鉴".into(),
                current: discovered_total,
                target: EXPO_REQUIRED_COMPENDIUM,
                met: discovered_total >= EXPO_REQUIRED_COMPENDIUM,
            },
            ExpoRequirementDto {
                label: "时代专属试炼".into(),
                current: trials_done,
                target: EXPO_REQUIRED_TRIALS,
                met: trials_done >= EXPO_REQUIRED_TRIALS,
            },
        ];
        let can_complete_expo = !self.era2.progression.expo_completed
            && requirements.iter().all(|r| r.met)
            && silver_ok;

        Era2CompendiumPanelDto {
            discovered_total,
            hinted_total,
            total_entries,
            bonus_pct: (crate::era2::progression::Era2ProgressionState::compendium_multiplier(
                discovered_total,
            ) * 100.0)
                .round() as u32,
            categories: self.era2_compendium_categories(),
            clues,
            trials,
            expo_completed: self.era2.progression.expo_completed,
            can_complete_expo,
            expo_silver_cost: EXPO_SILVER_COST,
            era3_ready: self.era2.progression.era3_ready,
            requirements,
        }
    }

    pub(crate) fn active_era_label(&self) -> &'static str {
        if self.era6.unlocked {
            "时代 6·人类文明"
        } else if self.era5.unlocked {
            "时代 5·铁血邦国"
        } else if self.era4.unlocked {
            "时代 4·商业城镇"
        } else if self.era3.unlocked {
            "时代 3·繁荣村庄"
        } else if self.era2.unlocked {
            "时代 2·自给家园"
        } else {
            "时代 1·荒野农耕"
        }
    }

    pub(crate) fn active_currency_label(&self) -> &'static str {
        if self.era6.unlocked {
            "全球信用点"
        } else if self.era5.unlocked {
            "国库金镑"
        } else if self.era4.unlocked {
            "商埠金币"
        } else if self.era3.unlocked {
            "村镇通宝"
        } else if self.era2.unlocked {
            "庄园银币"
        } else {
            "铜钱"
        }
    }

    pub fn is_heirloom_eligible(&self, slot_id: &str) -> bool {
        match slot_id {
            "e1_bonsai" => self.bonsai.stage >= 4,
            "e1_companion" => self.companions_state.companions.iter().any(|c| c.unlocked),
            "e1_fish_king" => self.fishing.discovered_fish.len() >= 10,
            "e1_dual_gold_crop" => self.genetics.total_breeds >= 1,
            "e2_vintage_168h" => self.era2.cellar.legendary_uncorked >= 1,
            "e2_pure_mutant" => !self.era2.livestock.discovered_shinies.is_empty(),
            "e2_gold_craft" => !self.era2.crafts.engraved_stock.is_empty(),
            "e2_grand_lord" => self.era2.progression.expo_completed,
            "e3_relic_set" => self.era3.research.repaired_relics.len() >= 6,
            "e3_steel_gear" => self.era3.metallurgy.gold_gear_count >= 1,
            "e3_pleasure_boat" => {
                self.era3.shipping.owned_ships.iter().any(|s| s == "ship_10")
                    || self.era3.shipping.owned_ships.len() >= 6
            }
            "e3_town_medal" => self.era3.militia.max_stage_cleared >= 40,
            "e4_guild_box" => self.era4.unlocked && self.era4.guilds.total_master_crafts >= 1,
            "e4_script_stele" => self.era4.unlocked && self.era4.scripting.total_triggers >= 1,
            "e4_capital_seal" => self.era4.unlocked && self.era4.prestige.reincarnation_count >= 1,
            "e4_jade_seal" => self.era4.unlocked && self.era4.progression.founding_expo_completed,
            "e5_peace_treaty" => {
                self.era5.unlocked
                    && self
                        .era5
                        .cabinet_diplomacy
                        .neighbors
                        .values()
                        .any(|n| n.assimilated)
            }
            "e5_gold_compass" => {
                self.era5.unlocked && !self.era5.voyage_frontier.discovered_islands.is_empty()
            }
            "e5_wonder_stone" => {
                self.era5.unlocked && self.era5.wonders.completed_wonders_count() >= 1
            }
            "e5_empire_badge" => {
                self.era5.unlocked && self.era5.voyage_frontier.has_unification_emblem
            }
            "e6_future_crop" => {
                self.era6.unlocked && !self.era6.farm_university.fused_super_crops.is_empty()
            }
            "e6_zero_carbon" => {
                self.era6.unlocked && self.era6.grid_compute.zero_carbon_utopia_active
            }
            "e6_spark_tower" => {
                self.era6.unlocked && self.era6.wonders_spark.spark_tower_completed()
            }
            "e6_multiverse_dial" => {
                self.era6.unlocked && self.era6.council_forces.has_multiverse_full_coords
            }
            _ => false,
        }
    }

    pub(crate) fn ready_heirloom_slots(&self) -> Vec<&'static crate::heirloom::HeirloomDef> {
        heirloom_catalog()
            .iter()
            .filter(|def| {
                !self.heirlooms.iter().any(|h| h.slot_id == def.slot_id)
                    && self.is_heirloom_eligible(def.slot_id)
            })
            .collect()
    }

    pub(crate) fn heirloom_metadata_summary(&self, slot_id: &str) -> String {
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let weather = self.weather.current.name();
        match slot_id {
            "e1_bonsai" => format!(
                "节气 {}·{} · 盆景 {} 阶",
                term.name, weather, self.bonsai.stage
            ),
            "e1_companion" => format!(
                "节气 {}·{} · 已领养 {} 位伴侣",
                term.name,
                weather,
                self.companions_state.companions.iter().filter(|c| c.unlocked).count()
            ),
            "e1_fish_king" => format!(
                "节气 {}·{} · 鱼类图鉴 {}/64",
                term.name,
                weather,
                self.fishing.discovered_fish.len()
            ),
            "e1_dual_gold_crop" => format!(
                "节气 {}·{} · 育种完成 {} 次",
                term.name, weather, self.genetics.total_breeds
            ),
            "e2_vintage_168h" => format!(
                "7阶传世孤品出窖 {} 桶 · 庄园口碑 {}",
                self.era2.cellar.legendary_uncorked, self.era2.reputation
            ),
            "e2_pure_mutant" => format!(
                "闪光异色亚种 {} 种 · 牧舍 {} 座",
                self.era2.livestock.discovered_shinies.len(),
                self.era2.livestock.barns.len()
            ),
            "e2_gold_craft" => format!(
                "工艺品累计制作 {} 件 · 双词条铭刻",
                self.era2.crafts.total_crafted
            ),
            "e2_grand_lord" => format!(
                "金秋庄园博览会通关 · 庄园口碑 {}",
                self.era2.reputation
            ),
            "e3_relic_set" => format!(
                "远古圣物修复 {} 件 · 学堂 Lv.{}",
                self.era3.research.repaired_relics.len(),
                self.era3.research.academy_level
            ),
            "e3_steel_gear" => format!(
                "锻造金词条装备 {} 件 · 最高 {} 阶",
                self.era3.metallurgy.gold_gear_count, self.era3.metallurgy.highest_equip_tier
            ),
            "e3_pleasure_boat" => format!(
                "内河船队 {}/10 艘 · 民心 {}%",
                self.era3.shipping.owned_ships.len(),
                self.era3.civic.morale_pct.round() as u32
            ),
            "e3_town_medal" => format!(
                "民兵清剿通关 {}/40 关 · 村镇人口 {}",
                self.era3.militia.max_stage_cleared, self.era3.workforce.total_capacity
            ),
            "e4_guild_box" => format!(
                "大师秘方制作 {} 件 · 六大行会均级 {:.1}",
                self.era4.guilds.total_master_crafts,
                self.era4.guilds.average_guild_level()
            ),
            "e4_script_stele" => format!(
                "极客脚本触发 {} 次 · 并发槽 {}/14",
                self.era4.scripting.total_triggers,
                self.era4.scripting.max_slots()
            ),
            "e4_capital_seal" => format!(
                "薪火传承 {} 轮 · 地形徽章 {}/6",
                self.era4.prestige.reincarnation_count,
                self.era4.prestige.completed_terrain_badges.len()
            ),
            "e4_jade_seal" => format!(
                "立国大考通关 · 城镇市民 {}",
                self.era4.workforce.total_capacity
            ),
            "e5_peace_treaty" => format!(
                "和平同化 {} 个邻国 · 软实力 {:.0}",
                self.era5
                    .cabinet_diplomacy
                    .neighbors
                    .values()
                    .filter(|n| n.assimilated)
                    .count(),
                self.era5.total_soft_power_earned
            ),
            "e5_gold_compass" => format!(
                "远洋探索 {}/40 座奇遇岛 · 远洋航次 {}",
                self.era5.voyage_frontier.discovered_islands.len(),
                self.era5.voyage_frontier.completed_voyages
            ),
            "e5_wonder_stone" => format!(
                "世界奇观落成 {}/2 · 大工程 {}/6",
                self.era5.wonders.completed_wonders_count(),
                self.era5.wonders.completed_megaprojects_count()
            ),
            "e5_empire_badge" => format!(
                "铁血边疆首通 {}/100 关 · 帝国编制 {}",
                self.era5.voyage_frontier.max_stage_cleared,
                self.era5.workforce.total_capacity
            ),
            "e6_future_crop" => format!(
                "超级基因作物 {}/30 种 · 垂直农场 {} 层",
                self.era6.farm_university.fused_super_crops.len(),
                self.era6.farm_university.vertical_farm_layers
            ),
            "e6_zero_carbon" => format!(
                "零碳乌托邦达成 · 碳捕捉塔 {} 座",
                self.era6.grid_compute.carbon_capture_towers
            ),
            "e6_spark_tower" => format!(
                "文明火种塔 {}/12 阶封顶 · 奇点冲榜 {:.0}",
                self.era6.wonders_spark.spark_tower.completed_stages,
                self.era6.wonders_spark.singularity_rank_score
            ),
            "e6_multiverse_dial" => format!(
                "150 关禁区全通 · 已破译异界坐标 {}/4",
                self.era6.wonders_spark.decoded_coordinates.len()
            ),
            _ => format!("节气 {}·{}", term.name, weather),
        }
    }

    pub fn seal_heirloom(&mut self, slot_id: &str, custom_name: &str) -> Result<String, String> {
        let Some(def) = find_heirloom_def(slot_id) else {
            return Err(format!("未知传家宝席位：{slot_id}"));
        };
        if self.heirlooms.iter().any(|h| h.slot_id == slot_id) {
            return Err(format!("【{}】已封存为传家宝", def.title));
        }
        if self.heirlooms.len() >= MAX_HEIRLOOMS {
            return Err(format!("传家宝席位已达上限 {MAX_HEIRLOOMS}/24"));
        }
        if !self.is_heirloom_eligible(slot_id) {
            return Err(format!("尚未达成【{}】封存条件：{}", def.title, def.condition_desc));
        }
        let trimmed = custom_name.trim();
        let final_name = if trimmed.is_empty() {
            def.default_name.to_string()
        } else {
            trimmed.chars().take(24).collect()
        };
        let summary = self.heirloom_metadata_summary(slot_id);
        let slot = HeirloomSlot {
            slot_id: def.slot_id.to_string(),
            era: def.era,
            custom_name: final_name.clone(),
            sealed_at_ts: self.last_tick_ms,
            metadata_summary: summary.clone(),
            resonance_tags: def.resonance_tags.iter().map(|t| (*t).to_string()).collect(),
        };
        self.heirlooms.push(slot);
        let msg = format!("✨ 永久封存时代 {} 传家宝「{}」（{}）", def.era, final_name, def.title);
        push_chronicle(
            &mut self.chronicles,
            ChronicleEntry {
                ts_ms: self.last_tick_ms,
                era: def.era,
                tag: "heirloom".to_string(),
                text: format!("{msg} · {summary}"),
            },
        );
        self.push_event(msg.clone(), Some("fx_unlock"));
        Ok(msg)
    }

}
