use super::super::prelude::*;

impl GameEngine {
    pub fn hud_summary(&mut self) -> HudSummaryDto {
        let rate = BigNumber::from_f64(self.current_rate_f64());
        let coin = self
            .resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero);
        let pending_count: u32 = self.plots.iter().map(|p| p.ready_count).sum();
        let term = current_solar_term(self.world_time_secs, &self.solar_terms);
        let term_elapsed = self.world_time_secs % SOLAR_TERM_DURATION_SECS;
        let solar_remaining_secs = (SOLAR_TERM_DURATION_SECS - term_elapsed).max(0.0).ceil() as u32;
        let (_, wh_val) = self.warehouse_total_value();
        let active_spot = self
            .spots
            .iter()
            .find(|s| s.id == self.fishing.active_spot_id);
        let fishing_spot_name = active_spot
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "浅滩小溪".to_string());
        let active_cast_secs = active_spot.map(|s| s.cast_secs).unwrap_or(45.0);
        let fishing_progress_pct =
            ((self.fishing.cast_progress_secs / active_cast_secs) * 100.0).clamp(0.0, 100.0) as u8;
        let claimable_tasks = self
            .active_tasks
            .iter()
            .filter(|t| t.progress >= t.target)
            .count() as u32;

        let active_zone = self
            .forage_zones
            .iter()
            .find(|z| z.id == self.foraging.active_zone_id);
        let forage_zone_name = active_zone
            .map(|z| z.name.clone())
            .unwrap_or_else(|| "灌木林".to_string());
        let active_forage_secs = active_zone.map(|z| z.forage_secs).unwrap_or(35.0);
        let forage_progress_pct =
            ((self.foraging.progress_secs / active_forage_secs) * 100.0).clamp(0.0, 100.0) as u8;

        let active_tea_name = if self.tea.remaining_secs > 0.0 {
            self.tea
                .active_tea_id
                .as_ref()
                .and_then(|tid| self.tea_defs.iter().find(|t| &t.id == tid))
                .map(|t| t.name.clone())
        } else {
            None
        };

        let era2_highlight_hint = if self.era2.unlocked {
            let ready_cellar = self
                .era2
                .cellar
                .slots
                .iter()
                .filter(|s| {
                    s.recipe_id.is_some()
                        && aging_tier_for_secs(s.elapsed_secs).0 >= s.target_tier
                })
                .count();
            if self.era2.commerce.salon_ready {
                Some("品鉴沙龙可开!".to_string())
            } else if self.era2.commerce.auction_ready {
                Some("私密拍卖可拍!".to_string())
            } else if ready_cellar > 0 {
                Some(format!("酒窖可出窖({ready_cellar})"))
            } else if self.era2.workforce.idle_count() > 0 {
                Some(format!("空闲雇工({})", self.era2.workforce.idle_count()))
            } else if let Some(b1) = self.era2.kitchen.active_slot_1.as_ref().filter(|b| b.remaining_secs > 0.0) {
                let dname = find_dish(&b1.dish_id).map(|d| d.name).unwrap_or_else(|| "庄园料理".into());
                Some(format!("{dname} {}m", (b1.remaining_secs / 60.0).ceil() as u64))
            } else {
                None
            }
        } else {
            None
        };

        HudSummaryDto {
            skin_id: self.skin_id.clone(),
            season_label: term.name.clone(),
            rate_display: format!("{}/s", rate.format_short()),
            focus_pct: self.focus_energy.round() as u8,
            pending_count,
            coin_display: coin.format_short(),
            solar_remaining_secs,
            warehouse_used: self.inventory.used_count(),
            warehouse_capacity: if self
                .era6
                .prestige_timelines
                .has_active_rule("storage_minus_85")
            {
                ((self.inventory.capacity as f64) * 0.15).round().max(10.0) as u64
            } else {
                self.inventory.capacity
            },
            warehouse_value_display: BigNumber::from_f64(wh_val).format_short(),
            fishing_spot_name,
            fishing_progress_pct,
            bottle_count: self.fishing.bottle_count,
            claimable_tasks,
            plots_count: self.plots.len() as u32,
            weather_label: self.weather.current.name().to_string(),
            insects_discovered: self.ecology.discovered_insects.len() as u32,
            forage_zone_name,
            forage_progress_pct,
            active_tea_name,
            tea_remaining_secs: self.tea.remaining_secs.max(0.0).ceil() as u32,
            has_traveler: self.events_state.pending_traveler.is_some(),
            bonsai_stage: self.bonsai.stage,
            workforce_allocated: self.workforce.allocated_total(),
            workforce_capacity: self.workforce.total_capacity,
            workforce_idle: self.workforce.idle_count(),
            workforce_label: self.workforce.display_name.clone(),
            workflow_energy: self.workflow_energy.floor() as u32,
            workflow_energy_max: MAX_WORKFLOW_ENERGY as u32,
            overdrive_secs: self.overdrive_secs.ceil() as u32,
            focus_tier_label: self.focus_tier_label().to_string(),
            era2_unlocked: self.era2.unlocked,
            silver_display: self.era2.silver_coins.format_short(),
            era2_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era2.trusteeship.silver_from_trusteeship_rate).format_short()
            ),
            era2_pending_count: self
                .era2
                .livestock
                .barns
                .iter()
                .map(|b| b.ready_count as u32)
                .sum(),
            craftsmanship_energy: self.era2.craftsmanship_energy.floor() as u32,
            craftsmanship_energy_max: MAX_CRAFTSMANSHIP_ENERGY as u32,
            era2_workforce_allocated: self.era2.workforce.allocated_total(),
            era2_workforce_capacity: self.era2.workforce.total_capacity,
            era2_workforce_idle: self.era2.workforce.idle_count(),
            era2_reputation: self.era2.reputation,
            era2_nobility_title: nobility_title_for_rep(self.era2.reputation).to_string(),
            era2_highlight_hint,
            era3_unlocked: self.era3.unlocked,
            town_coins_display: self.era3.town_coins.format_short(),
            era3_science_display: BigNumber::from_f64(self.era3.science_points).format_short(),
            era3_workforce_allocated: self.era3.workforce.allocated_total(),
            era3_workforce_capacity: self.era3.workforce.total_capacity,
            era3_workforce_idle: self.era3.workforce.idle_count(),
            collective_flow_energy: self.era3.collective_flow_energy.floor() as u32,
            collective_flow_energy_max: MAX_COLLECTIVE_FLOW_ENERGY as u32,
            era3_morale_pct: self.era3.civic.morale_pct.round() as u32,
            era3_hydro_kw: self.era3.hydro.effective_output_kw,
            era3_combat_stage: self.era3.militia.max_stage_cleared,
            era3_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era3.estimated_town_coins_per_sec()).format_short()
            ),
            offline_digest_pending_label: self.last_offline_report.as_ref().and_then(|r| {
                if !r.show_digest {
                    return None;
                }
                let mins = (r.elapsed_secs / 60.0).floor() as u64;
                if mins >= 60 {
                    Some(format!("离线 {}h 日报待看", mins / 60))
                } else {
                    Some(format!("离线 {mins}m 日报待看"))
                }
            }),
            ready_heirloom_count: self.ready_heirloom_slots().len(),
            era4_unlocked: self.era4.unlocked,
            guild_gold_display: self.era4.guild_gold.format_short(),
            era4_culture_display: BigNumber::from_f64(self.era4.culture_points).format_short(),
            era4_workforce_allocated: self.era4.workforce.allocated_total(),
            era4_workforce_capacity: self.era4.workforce.total_capacity,
            era4_workforce_idle: self.era4.workforce.idle_count(),
            overclock_energy: self.era4.overclock_energy.floor() as u32,
            overclock_energy_max: MAX_OVERCLOCK_ENERGY as u32,
            era4_morale_pct: {
                let eval = self.era4.grid.evaluate();
                let civic_met = eval.net_pollution <= 0
                    && self.era4.unlock_metrics.has_waterworks
                    && self.era4.unlock_metrics.has_police_station;
                self.era4
                    .print_luxury
                    .effective_morale_pct(eval.morale_penalty_pct, civic_met)
                    .round() as u32
            },
            era4_expedition_stage: self.era4.military_council.max_stage_cleared,
            era4_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era4.estimated_guild_gold_per_sec()).format_short()
            ),
            era4_preview_legacy_points: self.era4.preview_legacy_points().floor() as u32,
            era5_unlocked: self.era5.unlocked,
            treasury_pounds_display: self.era5.treasury_pounds.format_short(),
            era5_soft_power_display: BigNumber::from_f64(self.era5.soft_power).format_short(),
            era5_workforce_allocated: self.era5.workforce.allocated_total(),
            era5_workforce_capacity: self.era5.workforce.total_capacity,
            era5_workforce_idle: self.era5.workforce.idle_count(),
            executive_energy: self.era5.executive_energy.floor() as u32,
            executive_energy_max: MAX_EXECUTIVE_ENERGY as u32,
            era5_frontier_stage: self.era5.unlock_metrics.frontier_stage_cleared,
            era5_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era5.last_pounds_rate_per_sec).format_short()
            ),
            era6_unlocked: self.era6.unlocked,
            global_credits_display: self.era6.global_credits.format_short(),
            era6_flops_display: BigNumber::from_f64(self.era6.grid_compute.flops_reserve)
                .format_short(),
            era6_workforce_allocated: self.era6.workforce.allocated_total(),
            era6_workforce_capacity: self.era6.workforce.total_capacity,
            era6_workforce_idle: self.era6.workforce.idle_count(),
            singularity_pulse: self.era6.singularity_pulse.floor() as u32,
            singularity_pulse_max: MAX_SINGULARITY_PULSE as u32,
            era6_rate_display: format!(
                "{}/s",
                BigNumber::from_f64(self.era6.last_credits_rate_per_sec).format_short()
            ),
            focus_inertia_phase: if self.focus_sensor_mode == FocusSensorMode::Pomodoro {
                "pomodoro".to_string()
            } else if self.focus_idle_secs <= FOCUS_DECAY_BUFFER_SECS {
                "buffer".to_string()
            } else if self.focus_idle_secs <= FOCUS_GENTLE_DECAY_END_SECS {
                "gentle_decay".to_string()
            } else {
                "fast_decay".to_string()
            },
        }
    }

    pub fn drawer_quick(&mut self) -> DrawerQuickDto {
        let hud = self.hud_summary();
        let (sellable_count, wh_val) = self.warehouse_total_value();
        let mut quick_actions = vec![
            QuickActionItemDto {
                id: "harvest_all".to_string(),
                label: "一键收获".to_string(),
                badge: (hud.pending_count > 0).then(|| hud.pending_count.to_string()),
                enabled: hud.pending_count > 0,
                priority: Some(if hud.pending_count > 0 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{} 轮待收", hud.pending_count)),
            },
            QuickActionItemDto {
                id: "irrigate_all".to_string(),
                label: "一键灌溉".to_string(),
                badge: None,
                enabled: true,
                priority: Some("normal".to_string()),
                sub_label: Some("免费免人".to_string()),
            },
            QuickActionItemDto {
                id: "sell_warehouse".to_string(),
                label: "出售仓库".to_string(),
                badge: (sellable_count > 0)
                    .then(|| BigNumber::from_f64(wh_val).format_short()),
                enabled: sellable_count > 0,
                priority: Some(if sellable_count >= 100 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{sellable_count} 件")),
            },
        ];

        let mut next_unlock_hint: Option<String> = None;

        if self.total_harvests >= 1
            || self.completed_tasks >= 1
            || !self.unlocked_techs.is_empty()
            || hud.claimable_tasks > 0
        {
            quick_actions.push(QuickActionItemDto {
                id: "claim_all_tasks".to_string(),
                label: "领取任务".to_string(),
                badge: (hud.claimable_tasks > 0).then(|| hud.claimable_tasks.to_string()),
                enabled: hud.claimable_tasks > 0,
                priority: Some(if hud.claimable_tasks > 0 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{} 个可领", hud.claimable_tasks)),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("完成首次收获解锁「领取任务」".to_string());
        }

        if self.fishing.total_catches >= 1 || self.fishing.bottle_count >= 1 {
            quick_actions.push(QuickActionItemDto {
                id: "open_bottle".to_string(),
                label: "拆漂流瓶".to_string(),
                badge: (self.fishing.bottle_count > 0)
                    .then(|| self.fishing.bottle_count.to_string()),
                enabled: self.fishing.bottle_count > 0,
                priority: Some(if self.fishing.bottle_count > 0 { "primary" } else { "normal" }.to_string()),
                sub_label: Some(format!("{} 只可拆", self.fishing.bottle_count)),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("钓到首条渔获解锁「拆漂流瓶」".to_string());
        }

        if self.plots.len() >= 4 || self.unlocked_techs.len() >= 2 || self.focus_energy >= 20.0 {
            quick_actions.push(QuickActionItemDto {
                id: "focus_overdrive".to_string(),
                label: "专注过载".to_string(),
                badge: Some(format!("{}%", hud.focus_pct)),
                enabled: self.workflow_energy >= 20.0,
                priority: Some("normal".to_string()),
                sub_label: Some("-20 精力".to_string()),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("专注达 20% 或开垦第 4 块地解锁「专注过载」".to_string());
        }

        if self.offline_flux_secs >= 60.0 {
            let mins = (self.offline_flux_secs / 60.0).floor() as u64;
            quick_actions.push(QuickActionItemDto {
                id: "consume_flux".to_string(),
                label: "沙漏加速".to_string(),
                badge: Some(format!("{mins}m")),
                enabled: true,
                priority: Some("normal".to_string()),
                sub_label: Some(format!("推进 5m ({mins}m)")),
            });
        } else if next_unlock_hint.is_none() {
            next_unlock_hint = Some("离线积攒满 60s 沙漏解锁「沙漏加速」".to_string());
        }

        if !self.unlocked_techs.is_empty() || self.tea.total_brewed >= 1 {
            let tea_badge = if self.tea.remaining_secs > 0.0 {
                Some(format!("{}m", (self.tea.remaining_secs / 60.0).ceil() as u64))
            } else {
                Some("可泡".to_string())
            };
            quick_actions.push(QuickActionItemDto {
                id: "brew_tea".to_string(),
                label: "泡茶".to_string(),
                badge: tea_badge.clone(),
                enabled: true,
                priority: Some("normal".to_string()),
                sub_label: tea_badge,
            });
        }

        let tasks_tab_unlocked = self.is_era1_tab_unlocked("tasks");
        if tasks_tab_unlocked {
            if let Some(tr) = &self.events_state.pending_traveler {
                quick_actions.push(QuickActionItemDto {
                    id: "resolve_traveler".to_string(),
                    label: "接待旅人".to_string(),
                    badge: Some(tr.name.clone()),
                    enabled: true,
                    priority: Some("primary".to_string()),
                    sub_label: Some(tr.name.clone()),
                });
            }

            if self.total_harvests >= 2 && self.events_state.guess.guessed_weather.is_none() {
                quick_actions.push(QuickActionItemDto {
                    id: "weather_guess".to_string(),
                    label: "气象竞猜".to_string(),
                    badge: Some(self.events_state.guess.hint_weather.name().to_string()),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some(self.events_state.guess.hint_weather.name().to_string()),
                });
            }
        }

        let e2_comp_cnt = self.era2_compendium_counts().0;
        let e2_tabs = self.era2.unlocked_tabs_with_compendium(e2_comp_cnt);
        let e2_next_hint = self.era2.next_unlock_hint(e2_comp_cnt);
        let e3_tabs = self.era3.unlocked_tabs();
        let e3_next_hint = self.era3.next_unlock_hint();

        let e5_tabs = self.era5.unlocked_tabs();
        if self.era6.unlocked {
            let bw_panel = self.era6_bank_warehouse_panel(None);
            let e6_tabs = self.era6.unlocked_tabs();
            quick_actions = vec![QuickActionItemDto {
                id: "e6_sell_overflow".to_string(),
                label: "卖溢出品".to_string(),
                badge: (bw_panel.total_overflow_value_credits > 0.0).then(|| {
                    BigNumber::from_f64(bw_panel.total_overflow_value_credits).format_short()
                }),
                enabled: bw_panel.total_overflow_value_credits > 0.0
                    && !bw_panel.commerce_blocked_by_challenge,
                priority: Some(
                    if bw_panel.total_overflow_value_credits > 0.0 {
                        "primary"
                    } else {
                        "normal"
                    }
                    .to_string(),
                ),
                sub_label: Some("跳过滞销/锁留".to_string()),
            }];
            if e6_tabs.iter().any(|t| t == "compute_scripts") {
                quick_actions.push(QuickActionItemDto {
                    id: "e6_quantum_overclock".to_string(),
                    label: "量子超频".to_string(),
                    badge: Some("×3".to_string()),
                    enabled: self.era6.singularity_pulse >= 45.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-45 奇点脉冲".to_string()),
                });
            }
            if e6_tabs.iter().any(|t| t == "vertical_farm_genetics") {
                quick_actions.push(QuickActionItemDto {
                    id: "e6_gene_lossless_fusion".to_string(),
                    label: "基因无损融合".to_string(),
                    badge: Some("100%".to_string()),
                    enabled: self.era6.singularity_pulse >= 40.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-40 奇点脉冲".to_string()),
                });
            }
            if e6_tabs.iter().any(|t| t == "council_expedition") {
                let pending_exp = self.era6.council_forces.pending_reward_credits;
                quick_actions.push(QuickActionItemDto {
                    id: "e6_claim_expedition".to_string(),
                    label: "领禁区战利".to_string(),
                    badge: (pending_exp > 0.0)
                        .then(|| BigNumber::from_f64(pending_exp).format_short()),
                    enabled: pending_exp > 0.0,
                    priority: Some(if pending_exp > 0.0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("已通 {}/150 关", self.era6.council_forces.max_stage_cleared)),
                });
                quick_actions.push(QuickActionItemDto {
                    id: "e6_orbital_strike".to_string(),
                    label: "轨道打击".to_string(),
                    badge: Some("+75%".to_string()),
                    enabled: self.era6.singularity_pulse >= 40.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-40 奇点脉冲".to_string()),
                });
            }
            if e6_tabs
                .iter()
                .any(|t| t == "wonders_spark" || t == "timelines_multiverse")
            {
                quick_actions.push(QuickActionItemDto {
                    id: "e6_synchronous_warp".to_string(),
                    label: "奇点跃迁".to_string(),
                    badge: Some("+3h".to_string()),
                    enabled: self.era6.singularity_pulse >= 50.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-50 奇点脉冲".to_string()),
                });
            }
        } else if self.era5.unlocked {
            let fw_panel = self.era5_futures_warehouse_panel();
            let pending_goods: u64 = self
                .era5
                .provinces
                .provinces
                .iter()
                .map(|p| p.accumulated_goods.values().sum::<u64>())
                .sum();
            quick_actions = vec![
                QuickActionItemDto {
                    id: "e5_harvest_provinces".to_string(),
                    label: "收行省特产".to_string(),
                    badge: (pending_goods > 0).then(|| pending_goods.to_string()),
                    enabled: pending_goods > 0,
                    priority: Some(if pending_goods > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_goods} 件待入仓")),
                },
                QuickActionItemDto {
                    id: "e5_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (fw_panel.overflow_sell_pounds > 0.0)
                        .then(|| BigNumber::from_f64(fw_panel.overflow_sell_pounds).format_short()),
                    enabled: fw_panel.overflow_sell_pounds > 0.0,
                    priority: Some(
                        if fw_panel.overflow_sell_pounds > 0.0 && pending_goods == 0 {
                            "primary"
                        } else {
                            "normal"
                        }
                        .to_string(),
                    ),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
                QuickActionItemDto {
                    id: "e5_futures_lock".to_string(),
                    label: "期货锁盘".to_string(),
                    badge: (self.era5.futures_warehouse.insider_lock_secs > 0.0).then(|| {
                        format!(
                            "{}m",
                            (self.era5.futures_warehouse.insider_lock_secs / 60.0).ceil() as u64
                        )
                    }),
                    enabled: self.era5.executive_energy >= 35.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-35 执行力".to_string()),
                },
            ];
            if e5_tabs.iter().any(|t| t == "diplomacy_museum") {
                quick_actions.push(QuickActionItemDto {
                    id: "e5_spy_lightning".to_string(),
                    label: "特工闪电".to_string(),
                    badge: (!self.era5.cabinet_diplomacy.active_spy_missions.is_empty())
                        .then(|| self.era5.cabinet_diplomacy.active_spy_missions.len().to_string()),
                    enabled: self.era5.executive_energy >= 30.0
                        && !self.era5.cabinet_diplomacy.active_spy_missions.is_empty(),
                    priority: Some("normal".to_string()),
                    sub_label: Some("-30 执行力".to_string()),
                });
            }
            if e5_tabs.iter().any(|t| t == "frontier") {
                let fp = self.era5.voyage_frontier.pending_frontier_pounds;
                quick_actions.push(QuickActionItemDto {
                    id: "e5_collect_frontier".to_string(),
                    label: "领边疆战利".to_string(),
                    badge: (fp > 0.0).then(|| BigNumber::from_f64(fp).format_short()),
                    enabled: fp > 0.0,
                    priority: Some(if fp > 0.0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("第 {} 关", self.era5.voyage_frontier.max_stage_cleared)),
                });
            }
            if e5_tabs.iter().any(|t| t == "wonders") {
                quick_actions.push(QuickActionItemDto {
                    id: "e5_wonder_rush".to_string(),
                    label: "奇观督办".to_string(),
                    badge: (self.era5.wonders.rush_buff_secs > 0.0).then(|| {
                        format!("{}m", (self.era5.wonders.rush_buff_secs / 60.0).ceil() as u64)
                    }),
                    enabled: self.era5.executive_energy >= 40.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-40 执行力".to_string()),
                });
            }
        } else if self.era4.unlocked {
            let e4_tabs = self.era4.unlocked_tabs();
            let steam_panel = self.era4_steam_panel();
            let pending_steam: u64 = steam_panel.factories.iter().map(|f| f.pending_output).sum();
            let trade_panel = self.era4_trade_panel();
            let pending_caravan_gold = trade_panel.pending_caravan_gold;
            let overflow_gold = trade_panel.overflow_sell_preview_gold;
            let loot_gold = self.era4.military_council.pending_loot_gold;

            quick_actions = vec![
                QuickActionItemDto {
                    id: "e4_collect_steam".to_string(),
                    label: "收蒸汽产出".to_string(),
                    badge: (pending_steam > 0).then(|| pending_steam.to_string()),
                    enabled: pending_steam > 0,
                    priority: Some(if pending_steam > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_steam} 件待收")),
                },
                QuickActionItemDto {
                    id: "e4_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (overflow_gold > 0.0)
                        .then(|| BigNumber::from_f64(overflow_gold).format_short()),
                    enabled: overflow_gold > 0.0,
                    priority: Some(
                        if overflow_gold > 0.0 && pending_steam == 0 {
                            "primary"
                        } else {
                            "normal"
                        }
                        .to_string(),
                    ),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
                QuickActionItemDto {
                    id: "e4_collect_caravans".to_string(),
                    label: "结算商队利润".to_string(),
                    badge: (pending_caravan_gold > 0.0)
                        .then(|| BigNumber::from_f64(pending_caravan_gold).format_short()),
                    enabled: pending_caravan_gold > 0.0,
                    priority: Some(
                        if pending_caravan_gold > 0.0 {
                            "primary"
                        } else {
                            "normal"
                        }
                        .to_string(),
                    ),
                    sub_label: Some("商队套利结算".to_string()),
                },
            ];
            if e4_tabs.iter().any(|t| t == "steam_factories") {
                quick_actions.push(QuickActionItemDto {
                    id: "e4_steam_overclock".to_string(),
                    label: "蒸汽超频".to_string(),
                    badge: (self.era4.steam_overclock_secs > 0.0).then(|| {
                        format!(
                            "{}m",
                            (self.era4.steam_overclock_secs / 60.0).ceil() as u64
                        )
                    }),
                    enabled: self.era4.overclock_energy >= 35.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-35 超频能".to_string()),
                });
            }
            if e4_tabs.iter().any(|t| t == "army_council") {
                quick_actions.push(QuickActionItemDto {
                    id: "e4_collect_expedition".to_string(),
                    label: "领远征战利".to_string(),
                    badge: (loot_gold > 0.0)
                        .then(|| BigNumber::from_f64(loot_gold).format_short()),
                    enabled: loot_gold > 0.0,
                    priority: Some(if loot_gold > 0.0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("第 {} 关", self.era4.military_council.max_stage_cleared)),
                });
            }
            if self.offline_flux_secs >= 60.0 {
                let mins = (self.offline_flux_secs / 60.0).floor() as u64;
                quick_actions.push(QuickActionItemDto {
                    id: "e4_flux_boost".to_string(),
                    label: "沙漏加速".to_string(),
                    badge: Some(format!("{mins}m")),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some(format!("推进 5m ({mins}m)")),
                });
            }
        } else if self.era3.unlocked {
            let w_panel = self.era3_wilderness_panel();
            let m_panel = self.era3_metallurgy_panel();
            let s_panel = self.era3_shipping_panel();
            let pending_outputs = w_panel.total_pending_goods
                + m_panel.pending_goods_count
                + s_panel.pending_fish_count;
            let mkt_panel = self.era3_market_panel();
            let loot_coins = self.era3.militia.pending_loot_coins.round() as u64;
            quick_actions = vec![
                QuickActionItemDto {
                    id: "e3_collect_all".to_string(),
                    label: "一键收矿/作坊".to_string(),
                    badge: (pending_outputs > 0).then(|| pending_outputs.to_string()),
                    enabled: pending_outputs > 0,
                    priority: Some(if pending_outputs > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_outputs} 件待收")),
                },
                QuickActionItemDto {
                    id: "e3_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (mkt_panel.overflow_sell_town_coins > 0.0)
                        .then(|| BigNumber::from_f64(mkt_panel.overflow_sell_town_coins).format_short()),
                    enabled: mkt_panel.overflow_sell_town_coins > 0.0,
                    priority: Some(if mkt_panel.overflow_sell_town_coins > 0.0 && pending_outputs == 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
            ];
            if e3_tabs.iter().any(|t| t == "metallurgy") {
                quick_actions.push(QuickActionItemDto {
                    id: "e3_overdrive".to_string(),
                    label: "全村大干".to_string(),
                    badge: (self.era3.village_overdrive_secs > 0.0)
                        .then(|| format!("{}m", (self.era3.village_overdrive_secs / 60.0).ceil() as u64)),
                    enabled: self.era3.collective_flow_energy >= 30.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-30 干劲".to_string()),
                });
            }
            if e3_tabs.iter().any(|t| t == "shipping") {
                quick_actions.push(QuickActionItemDto {
                    id: "e3_open_box".to_string(),
                    label: "开游商盲盒".to_string(),
                    badge: None,
                    enabled: self.era3.secondary_gates().merchant_tier >= 1
                        && self.era3.town_coins.to_f64_clamped() >= 500.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("500 通宝".to_string()),
                });
            }
            if e3_tabs.iter().any(|t| t == "militia") {
                quick_actions.push(QuickActionItemDto {
                    id: "e3_claim_loot".to_string(),
                    label: "领清剿战利".to_string(),
                    badge: (loot_coins > 0).then(|| BigNumber::from_f64(loot_coins as f64).format_short()),
                    enabled: loot_coins > 0 || self.era3.militia.pending_loot_fragments > 0,
                    priority: Some(if loot_coins > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("第 {} 关", self.era3.militia.max_stage_cleared)),
                });
            }
            if self.offline_flux_secs >= 60.0 {
                let mins = (self.offline_flux_secs / 60.0).floor() as u64;
                quick_actions.push(QuickActionItemDto {
                    id: "consume_flux".to_string(),
                    label: "沙漏加速".to_string(),
                    badge: Some(format!("{mins}m")),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some("推进 5m".to_string()),
                });
            }
        } else if self.era2.unlocked {
            let wh_panel = self.era2_warehouse_panel();
            let pending_barns: u64 = self
                .era2
                .livestock
                .barns
                .iter()
                .map(|b| b.ready_count)
                .sum();
            let ready_cellar = self
                .era2
                .cellar
                .slots
                .iter()
                .filter(|s| {
                    s.recipe_id.is_some()
                        && aging_tier_for_secs(s.elapsed_secs).0 >= s.target_tier
                })
                .count();
            quick_actions = vec![
                QuickActionItemDto {
                    id: "e2_harvest_barns".to_string(),
                    label: "收牧/工坊".to_string(),
                    badge: (pending_barns > 0).then(|| pending_barns.to_string()),
                    enabled: pending_barns > 0,
                    priority: Some(if pending_barns > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{pending_barns} 轮待收")),
                },
                QuickActionItemDto {
                    id: "e2_sell_overflow".to_string(),
                    label: "卖溢出品".to_string(),
                    badge: (wh_panel.overflow_sell_silver > 0)
                        .then(|| BigNumber::from_f64(wh_panel.overflow_sell_silver as f64).format_short()),
                    enabled: wh_panel.overflow_sell_silver > 0,
                    priority: Some(if wh_panel.overflow_sell_silver > 0 && pending_barns == 0 && ready_cellar == 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some("跳过滞销/锁留".to_string()),
                },
            ];
            if e2_tabs.iter().any(|t| t == "workshops") {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_overdrive".to_string(),
                    label: "工坊超频".to_string(),
                    badge: (self.era2.workshop_overdrive_secs > 0.0)
                        .then(|| format!("{}m", (self.era2.workshop_overdrive_secs / 60.0).ceil() as u64)),
                    enabled: self.era2.craftsmanship_energy >= 25.0,
                    priority: Some("normal".to_string()),
                    sub_label: Some("-25 匠心".to_string()),
                });
            }
            if e2_tabs.iter().any(|t| t == "cellar") {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_uncork_cellar".to_string(),
                    label: "酒窖出窖".to_string(),
                    badge: (ready_cellar > 0).then(|| ready_cellar.to_string()),
                    enabled: ready_cellar > 0,
                    priority: Some(if ready_cellar > 0 { "primary" } else { "normal" }.to_string()),
                    sub_label: Some(format!("{ready_cellar} 桶就绪")),
                });
            }
            if e2_tabs.iter().any(|t| t == "commerce") && self.era2.commerce.salon_ready {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_salon".to_string(),
                    label: "品鉴沙龙".to_string(),
                    badge: Some("可开".to_string()),
                    enabled: true,
                    priority: Some("primary".to_string()),
                    sub_label: Some("沙龙就绪".to_string()),
                });
            }
            if e2_tabs.iter().any(|t| t == "commerce") && self.era2.commerce.auction_ready {
                quick_actions.push(QuickActionItemDto {
                    id: "e2_auction".to_string(),
                    label: "私密拍卖".to_string(),
                    badge: Some("可拍".to_string()),
                    enabled: true,
                    priority: Some("primary".to_string()),
                    sub_label: Some("可开拍".to_string()),
                });
            }
            if self.offline_flux_secs >= 60.0 {
                let mins = (self.offline_flux_secs / 60.0).floor() as u64;
                quick_actions.push(QuickActionItemDto {
                    id: "consume_flux".to_string(),
                    label: "沙漏加速".to_string(),
                    badge: Some(format!("{mins}m")),
                    enabled: true,
                    priority: Some("normal".to_string()),
                    sub_label: Some(format!("推进 5m ({mins}m)")),
                });
            }
        }

        let unlocked_tabs = self.era1_unlocked_tabs();
        let era1_unlock_roadmap = self.era1_unlock_roadmap();
        let tab_unlock_hint = era1_unlock_roadmap
            .iter()
            .find(|item| !item.unlocked)
            .map(|item| {
                let conds: Vec<String> = item
                    .conditions
                    .iter()
                    .map(|c| {
                        let mark = if c.met { "✓" } else { "✗" };
                        format!("{} {}", c.label, mark)
                    })
                    .collect();
                format!("需{} 解锁「{}」", conds.join(" · "), item.tab_name)
            });
        let next_unlock_hint = tab_unlock_hint.or(next_unlock_hint);

        let has_supply = self.has_morale_supply();
        DrawerQuickDto {
            hud,
            recent_events: self.events.iter().take(5).cloned().collect(),
            auto_replant: self.auto_replant,
            boss_hidden: self.boss_hidden,
            offline_flux_secs: self.offline_flux_secs.round() as u64,
            last_offline_report: self.last_offline_report.clone(),
            quick_actions,
            next_unlock_hint,
            unlocked_tabs,
            workforce: self.workforce.to_overview(has_supply),
            tool_enchant_secs: self.tool_enchant_secs.ceil() as u32,
            breeding_catalyst_active: self.breeding_catalyst_active,
            era1_unlock_roadmap,
            era2_unlocked_tabs: e2_tabs,
            era2_next_unlock_hint: e2_next_hint,
            era2_unlock_roadmap: self.era2.unlock_roadmap(),
            era3_unlocked_tabs: e3_tabs,
            era3_next_unlock_hint: e3_next_hint,
            era3_unlock_roadmap: self.era3.unlock_roadmap(),
            era4_unlocked_tabs: self.era4.unlocked_tabs(),
            era4_next_unlock_hint: self.era4.next_unlock_hint(),
            era4_unlock_roadmap: self.era4.unlock_roadmap(),
            era5_unlocked_tabs: self.era5.unlocked_tabs(),
            era5_next_unlock_hint: self.era5.next_unlock_hint(),
            era5_unlock_roadmap: self.era5.unlock_roadmap(),
            era6_unlocked_tabs: self.era6.unlocked_tabs(),
            era6_next_unlock_hint: self.era6.next_unlock_hint(),
            era6_unlock_roadmap: self.era6.unlock_roadmap(),
        }
    }

}
