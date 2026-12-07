use super::super::prelude::*;

impl GameEngine {
    pub fn farming_panel(&self) -> FarmingPanelDto {
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let tend_cap = self.farm_tend_capacity();
        let plots: Vec<PlotViewDto> = self
            .plots
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                let crop = find_crop(&self.crops, &p.crop_id);
                let (crop_name, category, grow_secs) = crop
                    .map(|c| (c.name.clone(), c.category, c.grow_secs))
                    .unwrap_or_else(|| (p.crop_id.clone(), CropCategory::Grain, 30.0));
                let progress_pct = ((p.progress_secs / grow_secs) * 100.0).clamp(0.0, 100.0) as u8;
                PlotViewDto {
                    plot_id: p.plot_id,
                    crop_id: p.crop_id.clone(),
                    crop_name,
                    category,
                    progress_pct,
                    ready_count: p.ready_count,
                    fertility_pct: p.fertility.round() as u8,
                    moisture_pct: p.moisture.round() as u8,
                    ph: (p.ph * 10.0).round() / 10.0,
                    microbe_pct: p.microbe.round() as u8,
                    rotation_streak: p.rotation_streak,
                    terrain: p.terrain,
                    terrain_label: p.terrain.label().to_string(),
                    terrain_desc: p.terrain.desc().to_string(),
                    land_tier: p.land_tier,
                    land_tier_label: land_tier_label(p.land_tier).to_string(),
                    upgrade_cost: land_tier_upgrade_cost(p.land_tier),
                    intercrop: p.intercrop,
                    intercrop_label: p.intercrop.label().to_string(),
                    tended: idx < tend_cap,
                }
            })
            .collect();
        let catalog = self
            .crops
            .iter()
            .map(|c| CropCatalogItemDto {
                id: c.id.clone(),
                name: c.name.clone(),
                category: c.category,
                category_label: c.category.label().to_string(),
                grow_secs: c.grow_secs,
                base_yield: c.base_yield,
                base_price: c.base_price,
                asset_key: c.asset_key.clone(),
            })
            .collect();

        let next_irr = irrigation_upgrade_spec(self.irrigation_tier);
        let next_plot_id = (self.plots.len() + 1) as u32;
        let can_more = self.plots.len() < MAX_PLOTS;
        let reclaim_gate = self.reclaim_gate_for(next_plot_id);
        let reclaim_gate_met = self.is_gate_met(&reclaim_gate);
        let reclaim_active = self.reclaim_queue.active.as_ref().map(|r| {
            let pct = ((r.elapsed_secs / r.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8;
            let rem = (r.duration_secs - r.elapsed_secs).max(0.0).ceil() as u32;
            ReclaimViewDto {
                target_plot_id: r.target_plot_id,
                progress_pct: pct,
                remaining_secs: rem,
            }
        });

        FarmingPanelDto {
            solar_term: term.name.clone(),
            season: term.season.clone(),
            solar_effect: term.effect_desc.clone(),
            unlock_cost: next_plot_unlock_cost(self.plots.len()),
            can_unlock_more: can_more,
            max_plots: MAX_PLOTS,
            irrigation_tier: self.irrigation_tier,
            irrigation_label: irrigation_tier_label(self.irrigation_tier).to_string(),
            next_irrigation_cost: next_irr.map(|(c, _, _)| c),
            next_irrigation_desc: next_irr.map(|(_, _, d)| d.to_string()),
            reclaim_active,
            reclaim_next_duration_secs: can_more
                .then(|| reclaim_plot_spec(next_plot_id).1.round() as u32),
            reclaim_gate_desc: can_more.then(|| reclaim_gate.describe()),
            reclaim_gate_met,
            weather: self.weather.to_view(),
            tended_plots_count: tend_cap.min(plots.len()),
            tend_capacity: tend_cap,
            auto_harvest_secs_per_plot: (self.auto_harvest_secs_per_plot() * 100.0).round() / 100.0,
            plots,
            catalog,
        }
    }

    pub fn ecology_panel(&self) -> EcologyPanelDto {
        let insects = self
            .insects
            .iter()
            .map(|ins| InsectViewDto {
                id: ins.id.clone(),
                name: ins.name.clone(),
                rarity_label: ins.rarity.label().to_string(),
                desc: ins.desc.clone(),
                discovered: self.ecology.discovered_insects.contains(&ins.id),
            })
            .collect();

        EcologyPanelDto {
            discovered_count: self.ecology.discovered_insects.len(),
            total_count: self.insects.len(),
            total_found: self.ecology.total_insects_found,
            bonus_mult_pct: (self.ecology.bonus_multiplier() * 100.0).round() as u32,
            rice_fish_harvests: self.ecology.rice_fish_harvests,
            understory_mushroom_harvests: self.ecology.understory_mushroom_harvests,
            trap_lamp_built: self.ecology.trap_lamp_built,
            trap_cost: INSECT_TRAP_COST,
            aura_slots: self.ecology.aura_slots.to_vec(),
            aura_bonus_pct: (self.ecology.aura_bonus_multiplier() * 100.0).round() as u32,
            insects,
        }
    }

    pub fn fishing_panel(&self) -> FishingPanelDto {
        let active_cast_secs = self
            .spots
            .iter()
            .find(|s| s.id == self.fishing.active_spot_id)
            .map(|s| s.cast_secs)
            .unwrap_or(25.0);
        let cast_progress_pct =
            ((self.fishing.cast_progress_secs / active_cast_secs) * 100.0).clamp(0.0, 100.0) as u8;
        let spots = self
            .spots
            .iter()
            .map(|s| FishingSpotViewDto {
                id: s.id.clone(),
                name: s.name.clone(),
                unlock_cost: s.unlock_cost,
                cast_secs: s.cast_secs,
                unlocked: self.fishing.unlocked_spots.contains(&s.id),
                active: self.fishing.active_spot_id == s.id,
            })
            .collect();

        let active_bait_name = self
            .fishing
            .active_bait_id
            .as_ref()
            .and_then(|bid| self.baits.iter().find(|b| &b.id == bid))
            .map(|b| b.name.clone());
        let baits = self
            .baits
            .iter()
            .map(|b| BaitViewDto {
                id: b.id.clone(),
                name: b.name.clone(),
                cost: b.cost,
                desc: b.desc.clone(),
                active: self.fishing.active_bait_id.as_deref() == Some(b.id.as_str())
                    && self.fishing.bait_remaining_secs > 0.0,
            })
            .collect();

        FishingPanelDto {
            active_spot_id: self.fishing.active_spot_id.clone(),
            cast_progress_pct,
            bottle_count: self.fishing.bottle_count,
            total_catches: self.fishing.total_catches,
            discovered_count: self.fishing.discovered_fish.len(),
            total_fish_count: self.fish.len(),
            active_bait_name,
            bait_remaining_secs: self.fishing.bait_remaining_secs.max(0.0).ceil() as u32,
            journal_fragments: self.fishing.journal_fragments,
            journal_chapters: self.fishing.journal_chapters(),
            journal_mult_pct: (self.fishing.journal_multiplier() * 100.0).round() as u32,
            spots,
            baits,
        }
    }

    pub fn foraging_panel(&self) -> ForagingPanelDto {
        let active_secs = self
            .forage_zones
            .iter()
            .find(|z| z.id == self.foraging.active_zone_id)
            .map(|z| z.forage_secs)
            .unwrap_or(35.0);
        let progress_pct =
            ((self.foraging.progress_secs / active_secs) * 100.0).clamp(0.0, 100.0) as u8;
        let zones = self
            .forage_zones
            .iter()
            .map(|z| ForageZoneViewDto {
                id: z.id.clone(),
                name: z.name.clone(),
                unlock_cost: z.unlock_cost,
                forage_secs: z.forage_secs,
                desc: z.desc.clone(),
                unlocked: self.foraging.unlocked_zones.contains(&z.id),
                active: self.foraging.active_zone_id == z.id,
            })
            .collect();

        ForagingPanelDto {
            active_zone_id: self.foraging.active_zone_id.clone(),
            progress_pct,
            total_forages: self.foraging.total_forages,
            discovered_count: self.foraging.discovered_items.len(),
            total_item_count: self.forage_items.len(),
            zones,
        }
    }

    pub fn companions_panel(&self) -> CompanionsPanelDto {
        let companions = self
            .companion_defs
            .iter()
            .map(|def| {
                let prog = self
                    .companions_state
                    .companions
                    .iter()
                    .find(|c| c.id == def.id);
                let (unlocked, level, fetch_progress_secs, total_fetches) = prog
                    .map(|p| (p.unlocked, p.level, p.fetch_progress_secs, p.total_fetches))
                    .unwrap_or((false, 1, 0.0, 0));
                let pct = ((fetch_progress_secs / def.fetch_interval_secs) * 100.0)
                    .clamp(0.0, 100.0) as u8;
                CompanionViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    role: def.role.clone(),
                    desc: def.desc.clone(),
                    unlocked,
                    unlock_cost: def.unlock_cost,
                    level,
                    max_level: MAX_COMPANION_LEVEL,
                    feed_cost: companion_feed_cost(level),
                    fetch_progress_pct: pct,
                    total_fetches,
                }
            })
            .collect();

        let weather_forecast = if self.companions_state.is_pigeon_unlocked() {
            Some(format!(
                "黑羽预报：下一轮气象预计为「{}」",
                self.events_state.guess.hint_weather.name()
            ))
        } else {
            None
        };

        CompanionsPanelDto {
            farming_bonus_pct: (self.companions_state.farming_multiplier() * 100.0).round() as u32,
            fishing_bonus_pct: (self.companions_state.fishing_multiplier() * 100.0).round() as u32,
            foraging_bonus_pct: (self.companions_state.foraging_multiplier() * 100.0).round() as u32,
            weather_forecast,
            companions,
        }
    }

    pub fn craft_panel(&self) -> CraftPanelDto {
        let tools_list = self
            .tool_defs
            .iter()
            .map(|def| {
                let prog = self.tools.tools.iter().find(|t| t.id == def.id);
                let (tier, sharpness, affix_ids, locked_affixes) = prog
                    .map(|p| {
                        (
                            p.tier,
                            p.sharpness,
                            p.affixes.clone(),
                            p.locked_affixes.clone(),
                        )
                    })
                    .unwrap_or((0, 80.0, Vec::new(), Vec::new()));
                let affix_names = affix_ids
                    .iter()
                    .filter_map(|aid| self.affixes.iter().find(|a| &a.id == aid))
                    .map(|a| format!("{} ({})", a.name, a.desc))
                    .collect();
                let forge_dur = tool_upgrade_cost(tier)
                    .map(|_| tool_forge_duration_secs(tier).round() as u32);
                ToolViewDto {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    desc: def.desc.clone(),
                    tier,
                    tier_label: tool_tier_label(tier).to_string(),
                    upgrade_cost: tool_upgrade_cost(tier),
                    forge_duration_secs: forge_dur,
                    reforge_cost: tool_reforge_cost(tier),
                    sharpness_pct: sharpness.round() as u8,
                    affix_ids,
                    affix_names,
                    locked_affixes,
                    affix_slots: tool_affix_slots(tier),
                }
            })
            .collect();

        let active_forge = self.tools.active_forge.as_ref().map(|f| {
            let tool_name = self
                .tool_defs
                .iter()
                .find(|d| d.id == f.tool_id)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| f.tool_id.clone());
            let pct = ((f.elapsed_secs / f.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8;
            let rem = (f.duration_secs - f.elapsed_secs).max(0.0).ceil() as u32;
            ForgeViewDto {
                tool_id: f.tool_id.clone(),
                tool_name,
                target_tier: f.target_tier,
                progress_pct: pct,
                remaining_secs: rem,
            }
        });

        let tools_dto = ToolsPanelDto {
            farming_bonus_pct: (self.tools.farming_multiplier(&self.affixes) * 100.0).round()
                as u32,
            fishing_bonus_pct: (self.tools.fishing_multiplier(&self.affixes) * 100.0).round()
                as u32,
            foraging_bonus_pct: (self.tools.foraging_multiplier(&self.affixes) * 100.0).round()
                as u32,
            active_forge,
            tools: tools_list,
        };

        let grid_bonus = evaluate_grid(&self.totem_grid, &self.totem_defs);
        let totems = self
            .totem_defs
            .iter()
            .map(|t| TotemDefViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                unlock_cost: t.unlock_cost,
                desc: t.desc.clone(),
                unlocked: self.totem_grid.unlocked_totems.contains(&t.id),
            })
            .collect();
        let slots = (0..9usize)
            .map(|idx| {
                let tid = self.totem_grid.grid[idx].clone();
                let tname = tid
                    .as_ref()
                    .and_then(|id| self.totem_defs.iter().find(|d| &d.id == id))
                    .map(|d| d.name.clone());
                TotemSlotViewDto {
                    slot: idx as u8,
                    totem_id: tid,
                    totem_name: tname,
                }
            })
            .collect();
        let totem_grid_dto = TotemGridPanelDto {
            farming_bonus_pct: (grid_bonus.farming_mult * 100.0).round() as u32,
            synergy_pairs: grid_bonus.synergy_pairs,
            bagua_resonance: grid_bonus.bagua_resonance,
            totems,
            slots,
        };

        let active_tea_name = if self.tea.remaining_secs > 0.0 {
            self.tea
                .active_tea_id
                .as_ref()
                .and_then(|tid| self.tea_defs.iter().find(|t| &t.id == tid))
                .map(|t| t.name.clone())
        } else {
            None
        };
        let second_tea_name = if self.tea.second_remaining_secs > 0.0 {
            self.tea
                .second_tea_id
                .as_ref()
                .and_then(|tid| self.tea_defs.iter().find(|t| &t.id == tid))
                .map(|t| t.name.clone())
        } else {
            None
        };
        let (drying_tea_name, drying_progress_pct) = if let Some(dry) = &self.tea.drying {
            let name = self
                .tea_defs
                .iter()
                .find(|t| t.id == dry.tea_id)
                .map(|t| t.name.clone());
            let pct = ((dry.elapsed_secs / dry.duration_secs.max(1.0)) * 100.0).clamp(0.0, 100.0) as u8;
            (name, pct)
        } else {
            (None, 0)
        };
        let teas = self
            .tea_defs
            .iter()
            .map(|t| TeaItemViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                cost: t.cost,
                duration_mins: (t.duration_secs / 60.0).round() as u32,
                desc: t.desc.clone(),
                active: (self.tea.active_tea_id.as_deref() == Some(t.id.as_str())
                    && self.tea.remaining_secs > 0.0)
                    || (self.tea.second_tea_id.as_deref() == Some(t.id.as_str())
                        && self.tea.second_remaining_secs > 0.0),
                discovered: self.tea.discovered_teas.contains(&t.id),
                dried_count: self.tea.dried_stock.get(&t.id).copied().unwrap_or(0),
            })
            .collect();
        let tea_dto = TeaPanelDto {
            active_tea_name,
            remaining_secs: self.tea.remaining_secs.max(0.0).ceil() as u32,
            second_tea_name,
            second_remaining_secs: self.tea.second_remaining_secs.max(0.0).ceil() as u32,
            auto_refill: self.tea.auto_refill,
            drying_tea_name,
            drying_progress_pct,
            total_brewed: self.tea.total_brewed,
            discovered_count: self.tea.discovered_teas.len(),
            total_count: self.tea_defs.len(),
            teas,
        };

        CraftPanelDto {
            tools: tools_dto,
            totem_grid: totem_grid_dto,
            tea: tea_dto,
        }
    }

    pub fn wonder_panel(&self) -> WonderPanelDto {
        let (active_parent_a, active_parent_b, progress_pct, ready_to_claim) =
            match &self.genetics.active {
                Some(a) => {
                    let pct = ((a.progress_secs / a.duration_secs) * 100.0).clamp(0.0, 100.0) as u8;
                    (
                        Some(a.parent_a.clone()),
                        Some(a.parent_b.clone()),
                        pct,
                        a.progress_secs >= a.duration_secs,
                    )
                }
                None => (None, None, 0, false),
            };
        let genes = self
            .genes
            .iter()
            .map(|g| GeneViewDto {
                id: g.id.clone(),
                name: g.name.clone(),
                desc: g.desc.clone(),
                unlocked: self.genetics.unlocked_genes.contains(&g.id),
            })
            .collect();
        let genetics_dto = GeneticsPanelDto {
            active_parent_a,
            active_parent_b,
            progress_pct,
            ready_to_claim,
            unlocked_count: self.genetics.unlocked_genes.len(),
            total_count: self.genes.len(),
            bonus_mult_pct: (self.genetics.bonus_multiplier() * 100.0).round() as u32,
            total_breeds: self.genetics.total_breeds,
            grafts: self.genetics.grafts.clone(),
            graft_cost: GRAFT_COST,
            max_grafts: MAX_GRAFTS,
            genes,
        };

        let events_dto = EventsPanelDto {
            pending_traveler: self.events_state.pending_traveler.clone(),
            travelers_hosted: self.events_state.travelers_hosted,
            next_traveler_secs: self.events_state.traveler_cooldown_secs.max(0.0).ceil() as u32,
            current_proverb: self.events_state.guess.current_proverb.clone(),
            guessed_weather_name: self
                .events_state
                .guess
                .guessed_weather
                .map(|w| w.name().to_string()),
            wins: self.events_state.guess.wins,
            streak: self.events_state.guess.streak,
            total_guesses: self.events_state.guess.total_guesses,
        };

        WonderPanelDto {
            genetics: genetics_dto,
            bonsai: self.bonsai.to_panel(),
            events: events_dto,
        }
    }

    pub fn progression_panel(&self) -> ProgressionPanelDto {
        let tasks = self
            .active_tasks
            .iter()
            .map(|t| TaskViewDto {
                task_id: t.task_id.clone(),
                title: t.title.clone(),
                progress: t.progress,
                target: t.target,
                reward_coins: t.reward_coins,
                claimable: t.progress >= t.target,
            })
            .collect();
        let techs = self
            .techs
            .iter()
            .map(|t| TechViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                branch: t.branch.clone(),
                cost: t.cost,
                desc: t.desc.clone(),
                unlocked: self.unlocked_techs.contains(&t.id),
                prereq_id: t.prereq_id.clone(),
                prereq_name: t.prereq_id.as_ref().and_then(|pid| {
                    self.techs.iter().find(|p| &p.id == pid).map(|p| p.name.clone())
                }),
            })
            .collect();

        ProgressionPanelDto {
            mastery_global_level: self.mastery.global_level(),
            mastery_global_mult_pct: (self.mastery.global_multiplier() * 100.0).round() as u32,
            unlocked_tech_count: self.unlocked_techs.len(),
            total_tech_count: self.techs.len(),
            tasks,
            techs,
        }
    }

    pub fn inventory_panel(&self) -> InventoryPanelDto {
        let mastery_mult = self.mastery.global_multiplier();
        let sat_active = self.market_saturation_active();
        let mut items: Vec<InventoryItemViewDto> = self
            .inventory
            .items
            .iter()
            .filter_map(|(item_id, entry)| {
                if entry.quantity == 0 && !entry.locked {
                    return None;
                }
                let (name, category, base_unit_price) = self.resolve_item_meta(item_id)?;
                let sat_mult = self.inventory.saturation_multiplier(item_id, sat_active);
                let unit_price = (base_unit_price * sat_mult * mastery_mult * 10.0).round() / 10.0;
                let total_value =
                    ((entry.quantity as f64) * base_unit_price * sat_mult * mastery_mult).round()
                        as u64;
                let price_mult_pct = (sat_mult * 100.0).round() as u32;
                Some(InventoryItemViewDto {
                    item_id: item_id.clone(),
                    name,
                    category,
                    category_label: category.label().to_string(),
                    quantity: entry.quantity,
                    unit_price,
                    total_value,
                    locked: entry.locked,
                    price_mult_pct,
                    sluggish: sat_mult < 0.50,
                })
            })
            .collect();
        items.sort_by(|a, b| b.total_value.cmp(&a.total_value).then(a.item_id.cmp(&b.item_id)));
        let (_, total_val) = self.warehouse_total_value();

        let seeds: Vec<SeedStockViewDto> = self
            .crops
            .iter()
            .map(|c| SeedStockViewDto {
                crop_id: c.id.clone(),
                name: c.name.clone(),
                count: self.inventory.seed_count(&c.id),
                buy_cost_per_seed: if c.id == "radish" {
                    0
                } else {
                    (c.base_price * 2.0).max(5.0).round() as u64
                },
                is_perennial: c.category == CropCategory::Perennial,
            })
            .collect();

        InventoryPanelDto {
            used_count: self.inventory.used_count(),
            capacity: self.inventory.capacity,
            upgrade_level: self.inventory.upgrade_level,
            upgrade_cost: self.inventory.upgrade_cost(),
            auto_sell: self.inventory.auto_sell,
            total_value_display: BigNumber::from_f64(total_val).format_short(),
            saturation_active: sat_active,
            sapling_stock: self.inventory.sapling_stock,
            sapling_restock_secs: self.inventory.sapling_restock_secs.ceil() as u32,
            seeds,
            items,
        }
    }

    pub fn tasks_panel(&self) -> TasksPanelDto {
        let tasks: Vec<TaskViewDto> = self
            .active_tasks
            .iter()
            .map(|t| TaskViewDto {
                task_id: t.task_id.clone(),
                title: t.title.clone(),
                progress: t.progress,
                target: t.target,
                reward_coins: t.reward_coins,
                claimable: t.progress >= t.target,
            })
            .collect();
        let claimable_count = tasks.iter().filter(|t| t.claimable).count();
        let mut seen_unclaimed_metrics: Vec<MilestoneMetric> = Vec::new();
        let milestones: Vec<MilestoneViewDto> = self
            .milestones
            .iter()
            .filter_map(|m| {
                let prog = self.milestone_progress(m.metric);
                let claimed = self.claimed_milestones.contains(&m.id);
                if !claimed {
                    if seen_unclaimed_metrics.contains(&m.metric) {
                        return None;
                    }
                    seen_unclaimed_metrics.push(m.metric);
                }
                Some(MilestoneViewDto {
                    id: m.id.clone(),
                    title: m.title.clone(),
                    progress: prog.min(m.target),
                    target: m.target,
                    reward_coins: m.reward_coins,
                    claimable: !claimed && prog >= m.target,
                    claimed,
                })
            })
            .collect();
        let claimable_milestones = milestones.iter().filter(|m| m.claimable).count();

        TasksPanelDto {
            tasks,
            completed_count: self.completed_tasks,
            claimable_count,
            mastery_global_level: self.mastery.global_level(),
            mastery_global_mult_pct: (self.mastery.global_multiplier() * 100.0).round() as u32,
            milestones,
            claimable_milestones,
            claimed_milestones_count: self.claimed_milestones.len(),
            total_milestones_count: self.milestones.len(),
        }
    }

    pub fn tech_panel(&self) -> TechPanelDto {
        let techs = self
            .techs
            .iter()
            .filter(|t| {
                self.unlocked_techs.contains(&t.id)
                    || t.prereq_id
                        .as_ref()
                        .map(|pid| self.unlocked_techs.contains(pid))
                        .unwrap_or(true)
            })
            .map(|t| TechViewDto {
                id: t.id.clone(),
                name: t.name.clone(),
                branch: t.branch.clone(),
                cost: t.cost,
                desc: t.desc.clone(),
                unlocked: self.unlocked_techs.contains(&t.id),
                prereq_id: t.prereq_id.clone(),
                prereq_name: t.prereq_id.as_ref().and_then(|pid| {
                    self.techs.iter().find(|p| &p.id == pid).map(|p| p.name.clone())
                }),
            })
            .collect();
        let inspirations = self
            .inspirations
            .iter()
            .map(|ins| InspirationViewDto {
                id: ins.id.clone(),
                name: ins.name.clone(),
                condition_desc: ins.condition_desc.clone(),
                effect_desc: ins.effect_desc.clone(),
                unlocked: self.unlocked_inspirations.contains(&ins.id),
            })
            .collect();

        TechPanelDto {
            unlocked_tech_count: self.unlocked_techs.len(),
            total_tech_count: self.techs.len(),
            mastery_global_level: self.mastery.global_level(),
            mastery_global_mult_pct: (self.mastery.global_multiplier() * 100.0).round() as u32,
            techs,
            inspirations,
            unlocked_inspirations_count: self.unlocked_inspirations.len(),
        }
    }

    pub fn compendium_endgame_panel(&self) -> CompendiumEndgamePanelDto {
        let categories = vec![
            CompendiumCategoryDto {
                id: "crops".into(),
                name: "作物与果树".into(),
                discovered: self.discovered_crops.len(),
                total: 42,
            },
            CompendiumCategoryDto {
                id: "fish".into(),
                name: "鱼类与水底奇物".into(),
                discovered: self.fishing.discovered_fish.len(),
                total: 64,
            },
            CompendiumCategoryDto {
                id: "forage".into(),
                name: "荒野山货与草药".into(),
                discovered: self.foraging.discovered_items.len(),
                total: 54,
            },
            CompendiumCategoryDto {
                id: "insects".into(),
                name: "田间昆虫".into(),
                discovered: self.ecology.discovered_insects.len(),
                total: 40,
            },
            CompendiumCategoryDto {
                id: "teas".into(),
                name: "田园茶饮".into(),
                discovered: self.tea.discovered_teas.len(),
                total: 16,
            },
            CompendiumCategoryDto {
                id: "genes".into(),
                name: "作物杂交基因".into(),
                discovered: self.genetics.unlocked_genes.len(),
                total: 24,
            },
            CompendiumCategoryDto {
                id: "journal".into(),
                name: "《荒野手记》残片".into(),
                discovered: self.fishing.journal_fragments as usize,
                total: 24,
            },
        ];
        let discovered_total: usize = categories.iter().map(|c| c.discovered).sum();
        let total_entries: usize = categories.iter().map(|c| c.total).sum();
        let discovered_set = self.compendium_discovered_set();
        let candidates = self.compendium_candidates();
        let mut hinted_total = 0usize;
        let entries: Vec<CompendiumEntryViewDto> = candidates
            .into_iter()
            .map(|(id, category, entry_name, hint_text)| {
                let category_label = match category.as_str() {
                    "crop" => "作物果树",
                    "fish" => "鱼类奇物",
                    "forage" => "山货草药",
                    "insect" => "田间昆虫",
                    _ => "田园茶饮",
                }
                .to_string();
                let state = if discovered_set.contains(&id) {
                    CompendiumEntryState::Discovered
                } else if self.compendium_state.hinted_entries.contains(&id) {
                    hinted_total += 1;
                    CompendiumEntryState::Hinted
                } else {
                    CompendiumEntryState::Fog
                };
                let display_name = match state {
                    CompendiumEntryState::Fog => "？？？".to_string(),
                    CompendiumEntryState::Hinted | CompendiumEntryState::Discovered => entry_name,
                };
                let visible_hint = match state {
                    CompendiumEntryState::Fog => "使用对应线索道具可揭示解锁条件".to_string(),
                    CompendiumEntryState::Hinted | CompendiumEntryState::Discovered => hint_text,
                };
                CompendiumEntryViewDto {
                    id,
                    category,
                    category_label,
                    state,
                    display_name,
                    hint_text: visible_hint,
                }
            })
            .collect();
        let clues = default_clue_defs()
            .into_iter()
            .map(|d| ClueItemViewDto {
                count: self.compendium_state.clue_count(&d.id),
                id: d.id,
                name: d.name,
                source_desc: d.source_desc,
            })
            .collect();
        let compendium = CompendiumPanelDto {
            discovered_total,
            hinted_total,
            total_entries,
            bonus_mult_pct: (compendium_bonus_multiplier(discovered_total) * 100.0).round() as u32,
            categories,
            clues,
            entries,
        };

        let coin_val = self
            .resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero)
            .to_f64_clamped() as usize;
        let requirements = vec![
            FestivalRequirementDto {
                label: "开垦地块数".into(),
                current: self.plots.len(),
                target: FESTIVAL_REQUIRED_PLOTS,
                met: self.plots.len() >= FESTIVAL_REQUIRED_PLOTS,
            },
            FestivalRequirementDto {
                label: "已研发科技数".into(),
                current: self.unlocked_techs.len(),
                target: FESTIVAL_REQUIRED_TECHS,
                met: self.unlocked_techs.len() >= FESTIVAL_REQUIRED_TECHS,
            },
            FestivalRequirementDto {
                label: "手账图鉴收集数".into(),
                current: discovered_total,
                target: FESTIVAL_REQUIRED_COMPENDIUM,
                met: discovered_total >= FESTIVAL_REQUIRED_COMPENDIUM,
            },
            FestivalRequirementDto {
                label: "庆典筹备铜钱".into(),
                current: coin_val,
                target: FESTIVAL_COIN_COST as usize,
                met: coin_val >= FESTIVAL_COIN_COST as usize,
            },
        ];
        let can_complete_festival =
            !self.endgame.festival_completed && requirements.iter().all(|r| r.met);

        let endgame = EndgamePanelDto {
            festival_completed: self.endgame.festival_completed,
            can_complete_festival,
            farm_manager_unlocked: self.endgame.farm_manager_unlocked,
            farm_manager_enabled: self.endgame.farm_manager_enabled,
            era2_ready: self.endgame.era2_ready,
            festival_bonus_pct: if self.endgame.festival_completed { 130 } else { 100 },
            festival_coin_cost: FESTIVAL_COIN_COST,
            requirements,
            era2_inheritance_notes: vec![
                "100% 永久继承：264 项全收集手账与精通等级".into(),
                "100% 永久继承：24 项杂交基因库与 16 种茶饮图鉴".into(),
                "100% 永久继承：精钢农具词条、12 图腾与案头盆景".into(),
                "时代 1 农田、垂钓与采集交由「农田管家」全托管，持续向时代 2 牧场/酒窖输血".into(),
            ],
        };

        CompendiumEndgamePanelDto {
            compendium,
            endgame,
        }
    }

    pub fn heirloom_chronicle_panel(&self) -> HeirloomChroniclePanelDto {
        let slots: Vec<HeirloomSlotViewDto> = heirloom_catalog()
            .iter()
            .map(|def| {
                if let Some(sealed) = self.heirlooms.iter().find(|h| h.slot_id == def.slot_id) {
                    HeirloomSlotViewDto {
                        slot_id: def.slot_id.to_string(),
                        era: def.era,
                        title: def.title.to_string(),
                        default_name: def.default_name.to_string(),
                        condition_desc: def.condition_desc.to_string(),
                        status: "sealed".to_string(),
                        custom_name: Some(sealed.custom_name.clone()),
                        sealed_at_ts: Some(sealed.sealed_at_ts),
                        metadata_summary: Some(sealed.metadata_summary.clone()),
                        resonance_tags: sealed.resonance_tags.clone(),
                    }
                } else {
                    let ready = self.is_heirloom_eligible(def.slot_id);
                    HeirloomSlotViewDto {
                        slot_id: def.slot_id.to_string(),
                        era: def.era,
                        title: def.title.to_string(),
                        default_name: def.default_name.to_string(),
                        condition_desc: def.condition_desc.to_string(),
                        status: if ready { "ready" } else { "locked" }.to_string(),
                        custom_name: None,
                        sealed_at_ts: None,
                        metadata_summary: None,
                        resonance_tags: def.resonance_tags.iter().map(|t| (*t).to_string()).collect(),
                    }
                }
            })
            .collect();
        let ready_to_seal_count = slots.iter().filter(|s| s.status == "ready").count();
        let resonances: Vec<HeirloomResonanceViewDto> = resonance_catalog()
            .iter()
            .map(|r| {
                let active = r
                    .required_slot_ids
                    .iter()
                    .all(|req| self.heirlooms.iter().any(|h| h.slot_id == *req));
                HeirloomResonanceViewDto {
                    id: r.id.to_string(),
                    name: r.name.to_string(),
                    inscription: r.inscription.to_string(),
                    effect_desc: r.effect_desc.to_string(),
                    required_slot_ids: r.required_slot_ids.iter().map(|s| (*s).to_string()).collect(),
                    active,
                }
            })
            .collect();
        let active_res = active_resonance_count(&self.heirlooms);
        let warm_bonus_pct = ((warm_multiplier(&self.heirlooms) - 1.0) * 100.0).round() as u32;
        HeirloomChroniclePanelDto {
            slots,
            resonances,
            active_resonance_count: active_res,
            warm_bonus_pct,
            manor_comfort_bonus: era1_manor_comfort_bonus(&self.heirlooms),
            ready_to_seal_count,
            lineages: self.companion_lineages.clone(),
            chronicles: self.chronicles.iter().rev().cloned().collect(),
        }
    }
}
