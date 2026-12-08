use super::prelude::*;

impl GameEngine {
    /// Advances simulation using explicit caller-provided timestamp (clamps negative clock skew to 0).
    pub fn tick(&mut self, now_ms: i64) -> Option<OfflineReportDto> {
        if now_ms < self.last_tick_ms {
            self.push_event("检测到系统时间回拨，已钳制增量保护存档".to_string(), None);
            let report = OfflineReportDto {
                elapsed_secs: 0.0,
                flux_gained_secs: 0.0,
                wheat_gained_display: "0".to_string(),
                steps_executed: 0,
                clock_skew_detected: true,
                era_label: self.active_era_label().to_string(),
                currency_label: self.active_currency_label().to_string(),
                currency_gained_display: "0".to_string(),
                highlights: Vec::new(),
                show_digest: false,
            };
            self.last_offline_report = Some(report.clone());
            return Some(report);
        }

        let raw_delta_secs = (now_ms - self.last_tick_ms) as f64 / 1000.0;
        let delta_secs = raw_delta_secs.clamp(0.0, MAX_OFFLINE_SECS);
        self.last_tick_ms = now_ms;
        if delta_secs <= 0.0 {
            return None;
        }

        if delta_secs >= MACRO_STEP_SECS {
            let wheat_before = self
                .resources
                .get("wheat")
                .copied()
                .unwrap_or_else(BigNumber::zero);
            let e1_earned_before = self.lifetime_coins_earned;
            let e2_earned_before = self.era2.total_silver_earned.to_f64_clamped();
            let e3_earned_before = self.era3.era3_total_town_coins_earned.to_f64_clamped();
            let e4_earned_before = self.era4.era4_total_guild_gold_earned.to_f64_clamped();
            let e5_earned_before = self.era5.era5_total_pounds_earned.to_f64_clamped();
            let e4_exp_before = self.era4.military_council.max_stage_cleared;
            let e4_trips_before = self.era4.trade.total_arbitrage_trips;
            let bottles_before = self.fishing.bottle_count;
            let comp1_before = self.compendium_discovered_total();
            let cellar_tier2_before: usize = self
                .era2
                .cellar
                .slots
                .iter()
                .filter(|s| s.recipe_id.is_some() && crate::era2::cellar::aging_tier_for_secs(s.elapsed_secs).0 >= 2)
                .count();
            let mutants_before = self.era2.livestock.discovered_shinies.len();
            let stage_before = self.era3.militia.max_stage_cleared;
            let relics_before = self.era3.research.repaired_relics.len();

            let flux_before = self.offline_flux_secs;
            let (_, _, _, tea_flux_mult) = active_tea_multipliers(&self.tea, &self.tea_defs);
            let manor_flux_mult = if self.era2.unlocked {
                self.era2.manor.comfort_flux_multiplier()
            } else {
                1.0
            };
            let heirloom_flux_mult = warm_multiplier(&self.heirlooms);
            let ch_flux_mult = self
                .era6
                .prestige_timelines
                .active_modifiers()
                .offline_flux_mult;
            self.offline_flux_secs = (self.offline_flux_secs
                + delta_secs
                    * 0.25
                    * tea_flux_mult
                    * manor_flux_mult
                    * heirloom_flux_mult
                    * ch_flux_mult)
                .min(MAX_OFFLINE_FLUX_SECS);
            let flux_gained_secs = self.offline_flux_secs - flux_before;
            self.perennial_age_secs += delta_secs;

            let macro_step = if delta_secs > 14_400.0 {
                600.0
            } else {
                MACRO_STEP_SECS
            };
            let steps = (delta_secs / macro_step).floor() as u64;
            let rem = delta_secs - (steps as f64 * macro_step);
            for _ in 0..steps {
                self.step(macro_step);
            }
            if rem > 0.0 {
                self.step(rem);
            }

            let wheat_after = self
                .resources
                .get("wheat")
                .copied()
                .unwrap_or_else(BigNumber::zero);
            let approx_gain =
                (wheat_after.to_f64_clamped() - wheat_before.to_f64_clamped()).max(0.0);

            let (era_label, currency_label, currency_gained_display) = if self.era5.unlocked {
                let g = (self.era5.era5_total_pounds_earned.to_f64_clamped() - e5_earned_before).max(0.0);
                ("时代 5·铁血邦国", "国库金镑", BigNumber::from_f64(g).format_short())
            } else if self.era4.unlocked {
                let g = (self.era4.era4_total_guild_gold_earned.to_f64_clamped() - e4_earned_before).max(0.0);
                ("时代 4·商业城镇", "商埠金币", BigNumber::from_f64(g).format_short())
            } else if self.era3.unlocked {
                let g = (self.era3.era3_total_town_coins_earned.to_f64_clamped() - e3_earned_before).max(0.0);
                ("时代 3·繁荣村庄", "村镇通宝", BigNumber::from_f64(g).format_short())
            } else if self.era2.unlocked {
                let g = (self.era2.total_silver_earned.to_f64_clamped() - e2_earned_before).max(0.0);
                ("时代 2·自给家园", "庄园银币", BigNumber::from_f64(g).format_short())
            } else {
                let g = (self.lifetime_coins_earned - e1_earned_before).max(0.0);
                ("时代 1·荒野农耕", "铜钱", BigNumber::from_f64(g).format_short())
            };

            let mut highlights: Vec<OfflineHighlightDto> = Vec::new();
            if let Some(first_ready) = self.ready_heirloom_slots().first() {
                let target_era = if self.era5.unlocked {
                    "era5"
                } else if self.era4.unlocked {
                    "era4"
                } else if self.era3.unlocked {
                    "era3"
                } else if self.era2.unlocked {
                    "era2"
                } else {
                    "era1"
                };
                let target_tab = if self.era5.unlocked {
                    "e5_compendium"
                } else if self.era4.unlocked {
                    "e4_compendium"
                } else if self.era3.unlocked {
                    "e3_compendium"
                } else if self.era2.unlocked {
                    "e2_compendium"
                } else {
                    "compendium"
                };
                highlights.push(OfflineHighlightDto {
                    text: format!("✨ 可封存传家宝：{}（点击直达）", first_ready.title),
                    target_era: target_era.to_string(),
                    target_tab: target_tab.to_string(),
                });
            }
            if self.era4.unlocked {
                let matured_cnt = self.era4.bank.term_deposits.iter().filter(|d| d.matured).count();
                if matured_cnt > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("商会银行 {matured_cnt} 笔定期复利金库已到期可领"),
                        target_era: "era4".to_string(),
                        target_tab: "bank_bonds".to_string(),
                    });
                }
                let trips_gain = self.era4.trade.total_arbitrage_trips.saturating_sub(e4_trips_before);
                if trips_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("八城商队完成 +{trips_gain} 趟三角套利航程"),
                        target_era: "era4".to_string(),
                        target_tab: "trade_warehouse".to_string(),
                    });
                }
                let exp_gain = self.era4.military_council.max_stage_cleared.saturating_sub(e4_exp_before);
                if exp_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("正规军团外围远征推进 +{exp_gain} 关（最高第 {} 关）", self.era4.military_council.max_stage_cleared),
                        target_era: "era4".to_string(),
                        target_tab: "army_council".to_string(),
                    });
                }
            } else if self.era3.unlocked {
                let stage_gain = self.era3.militia.max_stage_cleared.saturating_sub(stage_before);
                if stage_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("民兵野外清剿推进 +{stage_gain} 关（最高第 {} 关）", self.era3.militia.max_stage_cleared),
                        target_era: "era3".to_string(),
                        target_tab: "militia".to_string(),
                    });
                }
                let relic_gain = self.era3.research.repaired_relics.len().saturating_sub(relics_before);
                if relic_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("学堂考古完成 +{relic_gain} 件远古圣物修复"),
                        target_era: "era3".to_string(),
                        target_tab: "research".to_string(),
                    });
                }
                if !self.era3.market.active_merchant_ids.is_empty() {
                    highlights.push(OfflineHighlightDto {
                        text: "巡回游商携奇货到访，可前往大集市挑选".to_string(),
                        target_era: "era3".to_string(),
                        target_tab: "market_warehouse".to_string(),
                    });
                }
            } else if self.era2.unlocked {
                let cellar_tier2_after: usize = self
                    .era2
                    .cellar
                    .slots
                    .iter()
                    .filter(|s| s.recipe_id.is_some() && crate::era2::cellar::aging_tier_for_secs(s.elapsed_secs).0 >= 2)
                    .count();
                if cellar_tier2_after > cellar_tier2_before {
                    highlights.push(OfflineHighlightDto {
                        text: format!("地下酒窖新增 {} 桶迈入 2 阶及以上醇香陈酿", cellar_tier2_after - cellar_tier2_before),
                        target_era: "era2".to_string(),
                        target_tab: "cellar".to_string(),
                    });
                }
                let mutant_gain = self.era2.livestock.discovered_shinies.len().saturating_sub(mutants_before);
                if mutant_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("牧场育出 +{mutant_gain} 种闪光异色亚种"),
                        target_era: "era2".to_string(),
                        target_tab: "livestock".to_string(),
                    });
                }
                if !self.era2.commerce.active_noble_orders.is_empty() {
                    highlights.push(OfflineHighlightDto {
                        text: "庄园总仓已自动积累原料，可检视贵族大单与拍卖".to_string(),
                        target_era: "era2".to_string(),
                        target_tab: "commerce".to_string(),
                    });
                }
            } else {
                let bottle_gain = self.fishing.bottle_count.saturating_sub(bottles_before);
                if bottle_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("水岸新收获 +{bottle_gain} 只漂流瓶待拆封"),
                        target_era: "era1".to_string(),
                        target_tab: "fishing".to_string(),
                    });
                }
                let comp_gain = self.compendium_discovered_total().saturating_sub(comp1_before);
                if comp_gain > 0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("手账图鉴新点亮 +{comp_gain} 格条目"),
                        target_era: "era1".to_string(),
                        target_tab: "compendium".to_string(),
                    });
                }
                if approx_gain > 0.0 {
                    highlights.push(OfflineHighlightDto {
                        text: format!("农田稳产积累 +{} 作物，可前往背包集市变现", BigNumber::from_f64(approx_gain).format_short()),
                        target_era: "era1".to_string(),
                        target_tab: "inventory".to_string(),
                    });
                }
            }
            if highlights.is_empty() {
                let (te, tt) = if self.era3.unlocked {
                    ("era3", "market_warehouse")
                } else if self.era2.unlocked {
                    ("era2", "warehouse")
                } else {
                    ("era1", "farming")
                };
                highlights.push(OfflineHighlightDto {
                    text: format!("挂机稳步沉淀中，时间沙漏新增 +{:.0}s", flux_gained_secs),
                    target_era: te.to_string(),
                    target_tab: tt.to_string(),
                });
            }
            highlights.truncate(3);

            let report = OfflineReportDto {
                elapsed_secs: delta_secs,
                flux_gained_secs,
                wheat_gained_display: BigNumber::from_f64(approx_gain).format_short(),
                steps_executed: steps + u64::from(rem > 0.0),
                clock_skew_detected: false,
                era_label: era_label.to_string(),
                currency_label: currency_label.to_string(),
                currency_gained_display,
                highlights,
                show_digest: delta_secs >= 900.0,
            };
            self.push_event(
                format!(
                    "离线结算 {:.0}m: 沙漏+{:.0}s, 产出+{}",
                    delta_secs / 60.0,
                    flux_gained_secs,
                    report.wheat_gained_display
                ),
                Some("fx_offline"),
            );
            self.last_offline_report = Some(report.clone());
            Some(report)
        } else {
            self.perennial_age_secs += delta_secs;
            self.step(delta_secs);
            None
        }
    }

    pub(crate) fn perennial_multiplier(&self) -> f64 {
        let age_hours = self.perennial_age_secs / 3600.0;
        1.0 + 0.15 * (1.0 + age_hours).ln()
    }

    pub(crate) fn focus_tier_multiplier(&self) -> f64 {
        let eff_focus = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .effective_focus(self.focus_energy);
        if eff_focus >= 70.0 {
            2.5
        } else if eff_focus >= 30.0 {
            1.5
        } else {
            1.0
        }
    }

    pub(crate) fn focus_tier_label(&self) -> &'static str {
        let eff_focus = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .effective_focus(self.focus_energy);
        if self.overdrive_secs > 0.0 {
            "农忙狂风"
        } else if eff_focus >= 70.0 {
            "心流丰收 2.5x"
        } else if eff_focus >= 30.0 {
            "专注加速 1.5x"
        } else {
            "基础挂机 1.0x"
        }
    }

    pub(crate) fn has_morale_supply(&self) -> bool {
        if self.tea.remaining_secs > 0.0 {
            return true;
        }
        self.inventory.items.iter().any(|(id, e)| {
            e.quantity > 0
                && find_crop(&self.crops, id)
                    .map(|c| c.category == CropCategory::Grain)
                    .unwrap_or(false)
        })
    }

    pub(crate) fn focus_multiplier(&mut self) -> f64 {
        if self.era6.prestige_timelines.active_modifiers().no_focus_boost {
            return 1.0;
        }
        let base_tier = self.focus_tier_multiplier();
        let focus_tech = self.stats.evaluate("focus", 1.0);
        let tech_bonus = 1.0 + softcap((focus_tech - 1.0).max(0.0), 0.60, 0.55);
        let overdrive_mult = if self.overdrive_secs > 0.0 { 2.0 } else { 1.0 };
        base_tier * tech_bonus * overdrive_mult
    }

    pub fn current_rate_f64(&mut self) -> f64 {
        let base_rate = self.stats.evaluate("farming", 1.2) * (self.plots.len().max(1) as f64 / 3.0);
        let focus_mult = self.focus_multiplier();
        let mastery_mult = self.mastery.global_multiplier();
        let ecology_mult =
            self.ecology.bonus_multiplier() * self.ecology.aura_bonus_multiplier();
        let journal_mult = self.fishing.journal_multiplier();
        let companion_mult = self.companions_state.farming_multiplier();
        let tool_mult = self.tools.farming_multiplier(&self.affixes)
            * if self.tool_enchant_secs > 0.0 { 1.25 } else { 1.0 };
        let totem_mult = evaluate_grid(&self.totem_grid, &self.totem_defs).farming_mult;
        let (tea_farm_mult, _, _, _) = active_tea_multipliers(&self.tea, &self.tea_defs);
        let genetics_mult = self.genetics.bonus_multiplier();
        let bonsai_mult = self.bonsai.bonus_multiplier();
        let insp_mult = inspiration_multiplier(self.unlocked_inspirations.len());
        let comp_mult = compendium_bonus_multiplier(self.compendium_discovered_total());
        let festival_mult = if self.endgame.festival_completed {
            1.30
        } else {
            1.0
        };
        let labor_mult = 1.0 + 0.08 * (self.workforce.allocated_on("farming") as f64);
        let ch_mods = self.era6.prestige_timelines.active_modifiers();
        let morale_mult = {
            let base = self.workforce.morale_multiplier(self.has_morale_supply());
            if ch_mods.morale_cap_80 {
                base.min(1.0)
            } else {
                base
            }
        };
        let e6_winter_mult = if ch_mods.eternal_winter {
            0.3
        } else {
            let term = current_solar_term(self.world_time_secs, &self.solar_terms);
            if term.season == "冬" {
                1.0 + ch_mods.winter_boost_pct / 100.0
            } else {
                1.0
            }
        };
        base_rate
            * focus_mult
            * self.perennial_multiplier()
            * mastery_mult
            * ecology_mult
            * journal_mult
            * companion_mult
            * tool_mult
            * totem_mult
            * tea_farm_mult
            * genetics_mult
            * bonsai_mult
            * insp_mult
            * comp_mult
            * festival_mult
            * labor_mult
            * morale_mult
            * e6_winter_mult
    }

    pub(crate) fn market_saturation_active(&self) -> bool {
        self.plots.len() >= 4 || self.discovered_crops.len() >= 4
    }

    pub fn era1_unlocked_tabs(&self) -> Vec<String> {
        let lifetime_coins = self.lifetime_coins_earned.max(self.coin_f64());
        let plots_cnt = self.plots.len();
        let pop_cap = self.workforce.total_capacity;
        let tech_cnt = self.unlocked_techs.len();
        let has_stone_hoe = self.tools.tools.iter().any(|t| t.id == "hoe" && t.tier >= 1);
        let mastery_10_crops = self
            .crops
            .iter()
            .filter(|c| {
                mastery_level(self.mastery.item_xp.get(&c.id).copied().unwrap_or(0.0)) >= 10
            })
            .count();
        let legacy_unlocked = self.era2.unlocked || self.endgame.festival_completed;

        let mut unlocked_tabs = vec![
            "farming".to_string(),
            "inventory".to_string(),
            "compendium".to_string(),
        ];
        if legacy_unlocked || (plots_cnt >= 2 && self.total_harvests >= 15) {
            unlocked_tabs.push("tasks".to_string());
        }
        if legacy_unlocked
            || self.fishing.total_catches > 0
            || (pop_cap >= 2 && lifetime_coins >= 2_500.0)
        {
            unlocked_tabs.push("fishing".to_string());
        }
        if legacy_unlocked
            || !self.unlocked_techs.is_empty()
            || (plots_cnt >= 3 && self.completed_tasks >= 3 && lifetime_coins >= 12_000.0)
        {
            unlocked_tabs.push("tech".to_string());
        }
        if legacy_unlocked
            || self.tea.total_brewed > 0
            || (plots_cnt >= 4 && self.fishing.total_catches >= 25 && tech_cnt >= 4)
        {
            unlocked_tabs.push("craft".to_string());
        }
        if legacy_unlocked
            || self.foraging.total_forages > 0
            || (pop_cap >= 3 && has_stone_hoe && tech_cnt >= 8)
        {
            unlocked_tabs.push("foraging".to_string());
        }
        if legacy_unlocked
            || self.genetics.total_breeds > 0
            || (plots_cnt >= 8
                && mastery_10_crops >= 2
                && tech_cnt >= 20
                && lifetime_coins >= 500_000.0)
        {
            unlocked_tabs.push("wonder".to_string());
        }
        unlocked_tabs
    }

    pub fn is_era1_tab_unlocked(&self, tab: &str) -> bool {
        self.era1_unlocked_tabs().iter().any(|t| t == tab)
    }

    pub fn era1_unlock_roadmap(&self) -> Vec<UnlockRoadmapItemDto> {
        let lifetime_coins = self.lifetime_coins_earned.max(self.coin_f64());
        let coins_short = BigNumber::from_f64(lifetime_coins).format_short();
        let plots_cnt = self.plots.len();
        let pop_cap = self.workforce.total_capacity;
        let tech_cnt = self.unlocked_techs.len();
        let has_stone_hoe = self.tools.tools.iter().any(|t| t.id == "hoe" && t.tier >= 1);
        let mastery_10_crops = self
            .crops
            .iter()
            .filter(|c| {
                mastery_level(self.mastery.item_xp.get(&c.id).copied().unwrap_or(0.0)) >= 10
            })
            .count();
        let unlocked = self.era1_unlocked_tabs();
        let has = |id: &str| unlocked.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "tasks".to_string(),
                tab_name: "任务旅人与竞猜".to_string(),
                unlocked: has("tasks"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/2"),
                        met: plots_cnt >= 2,
                        source_hint: Some("在「农田与节气」开垦荒地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计收获 {}/15", self.total_harvests),
                        met: self.total_harvests >= 15,
                        source_hint: Some("收获成熟作物即可累计".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "fishing".to_string(),
                tab_name: "溪畔垂钓".to_string(),
                unlocked: has("fishing"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("人口上限 {pop_cap}/2"),
                        met: pop_cap >= 2,
                        source_hint: Some("点击顶部人口栏扩建居所".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计铜钱 {coins_short}/2.5k"),
                        met: lifetime_coins >= 2_500.0,
                        source_hint: Some("在集市出售作物换取铜钱".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "tech".to_string(),
                tab_name: "农学科技".to_string(),
                unlocked: has("tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/3"),
                        met: plots_cnt >= 3,
                        source_hint: Some("在「农田与节气」开垦第 3 块地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("完成任务 {}/3", self.completed_tasks),
                        met: self.completed_tasks >= 3,
                        source_hint: Some("在「任务旅人与竞猜」交付迷你任务".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计铜钱 {coins_short}/12k"),
                        met: lifetime_coins >= 12_000.0,
                        source_hint: Some("出售作物或鱼获累计铜钱".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "craft".to_string(),
                tab_name: "工具晒茶与生态".to_string(),
                unlocked: has("craft"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/4"),
                        met: plots_cnt >= 4,
                        source_hint: Some("在「农田与节气」开垦第 4 块地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计垂钓 {}/25", self.fishing.total_catches),
                        met: self.fishing.total_catches >= 25,
                        source_hint: Some("在「溪畔垂钓」派驻人力自动垂钓".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {tech_cnt}/4"),
                        met: tech_cnt >= 4,
                        source_hint: Some("在「农学科技」研发任意 4 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "foraging".to_string(),
                tab_name: "荒野采集与伴侣".to_string(),
                unlocked: has("foraging"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("人口上限 {pop_cap}/3"),
                        met: pop_cap >= 3,
                        source_hint: Some("点击顶部人口栏扩建居所".to_string()),
                    },
                    UnlockConditionDto {
                        label: "石制锄头".to_string(),
                        met: has_stone_hoe,
                        source_hint: Some("在「工具晒茶与生态」将锄头锻造至石制".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {tech_cnt}/8"),
                        met: tech_cnt >= 8,
                        source_hint: Some("在「农学科技」研发任意 8 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "wonder".to_string(),
                tab_name: "育种嫁接与盆景".to_string(),
                unlocked: has("wonder"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("农田 {plots_cnt}/8"),
                        met: plots_cnt >= 8,
                        source_hint: Some("在「农田与节气」开垦至 8 块地".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("Lv.10作物 {mastery_10_crops}/2"),
                        met: mastery_10_crops >= 2,
                        source_hint: Some("反复种植收获提升 2 种作物熟练度".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {tech_cnt}/20"),
                        met: tech_cnt >= 20,
                        source_hint: Some("在「农学科技」研发 20 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("累计铜钱 {coins_short}/500k"),
                        met: lifetime_coins >= 500_000.0,
                        source_hint: Some("多品类种植与垂钓采集累计铜钱".to_string()),
                    },
                ],
            },
        ]
    }

    pub(crate) fn reclaim_gate_for(&self, target_plot_id: u32) -> CapabilityGate {
        let (_, _, min_hoe_tier) = reclaim_plot_spec(target_plot_id);
        if min_hoe_tier == 0 {
            CapabilityGate::None
        } else {
            CapabilityGate::ToolTier {
                tool_id: "hoe".to_string(),
                min_tier: min_hoe_tier,
            }
        }
    }

    pub(crate) fn is_gate_met(&self, gate: &CapabilityGate) -> bool {
        let ctx = CapabilityContext {
            tools: &self.tools,
            unlocked_techs: &self.unlocked_techs,
            compendium_count: self.compendium_discovered_total(),
            plots_count: self.plots.len(),
            housing_level: self.workforce.housing_level,
        };
        gate.is_met(&ctx)
    }

    pub(crate) fn complete_reclaim_plot(&mut self, target_plot_id: u32) {
        if self.plots.len() >= MAX_PLOTS {
            return;
        }
        let next_id = target_plot_id.max((self.plots.len() + 1) as u32);
        let terrain = if next_id >= 11 && (self.rng.next_u32() % 10) < 6 {
            MicroTerrain::Chernozem
        } else {
            MicroTerrain::from_plot_id(next_id)
        };
        self.plots.push(PlotState {
            plot_id: next_id,
            crop_id: "wheat".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 90.0,
            moisture: 90.0,
            ph: 6.8,
            microbe: 80.0,
            last_category: Some(CropCategory::Grain),
            rotation_streak: 0,
            terrain,
            land_tier: 0,
            intercrop: IntercropKind::None,
        });
        let _ = self.workforce.allocations.remove("reclaim");
        let msg = format!("开垦竣工：新增地块 #{next_id}（{}）", terrain.label());
        self.push_event(msg, Some("fx_unlock"));
    }

    pub(crate) fn compendium_candidates(&self) -> Vec<(String, String, String, String)> {
        let mut out = Vec::with_capacity(264);
        for c in &self.crops {
            out.push((
                format!("crop:{}", c.id),
                "crop".to_string(),
                c.name.clone(),
                format!("属于「{}」分类，集市购种或播种收获即可收录", c.category.label()),
            ));
        }
        for f in &self.fish {
            out.push((
                format!("fish:{}", f.id),
                "fish".to_string(),
                f.name.clone(),
                format!("在「{}」钓点挂机垂钓有机会捕获", f.spot_id),
            ));
        }
        for it in &self.forage_items {
            out.push((
                format!("forage:{}", it.id),
                "forage".to_string(),
                it.name.clone(),
                format!("前往荒野「{}」采集带探索可发现", it.zone_id),
            ));
        }
        for ins in &self.insects {
            out.push((
                format!("insect:{}", ins.id),
                "insect".to_string(),
                ins.name.clone(),
                format!("{}；耕作收获或建诱虫灯可捕获", ins.rarity.label()),
            ));
        }
        for t in &self.tea_defs {
            out.push((
                format!("tea:{}", t.id),
                "tea".to_string(),
                t.name.clone(),
                format!("在工坊晒茶区冲泡「{}」即可点亮", t.name),
            ));
        }
        out
    }

    pub(crate) fn compendium_discovered_set(&self) -> Vec<String> {
        let mut set = Vec::new();
        for id in &self.discovered_crops {
            set.push(format!("crop:{id}"));
        }
        for id in &self.fishing.discovered_fish {
            set.push(format!("fish:{id}"));
        }
        for id in &self.foraging.discovered_items {
            set.push(format!("forage:{id}"));
        }
        for id in &self.ecology.discovered_insects {
            set.push(format!("insect:{id}"));
        }
        for id in &self.tea.discovered_teas {
            set.push(format!("tea:{id}"));
        }
        set
    }

    pub(crate) fn compendium_discovered_total(&self) -> usize {
        self.discovered_crops.len()
            + self.fishing.discovered_fish.len()
            + self.foraging.discovered_items.len()
            + self.ecology.discovered_insects.len()
            + self.tea.discovered_teas.len()
            + self.genetics.unlocked_genes.len()
            + (self.fishing.journal_fragments as usize)
    }

    pub(crate) fn milestone_progress(&self, metric: MilestoneMetric) -> u64 {
        match metric {
            MilestoneMetric::HarvestCount => self.total_harvests,
            MilestoneMetric::FishCatches => self.fishing.total_catches,
            MilestoneMetric::ForageCount => self.foraging.total_forages,
            MilestoneMetric::ItemsSold => self.inventory.total_sold_count,
            MilestoneMetric::TechsUnlocked => self.unlocked_techs.len() as u64,
            MilestoneMetric::TasksCompleted => self.completed_tasks,
            MilestoneMetric::CompendiumCount => self.compendium_discovered_total() as u64,
            MilestoneMetric::WonderActivity => {
                self.genetics.total_breeds
                    + self.events_state.travelers_hosted
                    + self.events_state.guess.wins
                    + self.tea.total_brewed
            }
        }
    }

    pub(crate) fn check_inspirations(&mut self) {
        let bagua = evaluate_grid(&self.totem_grid, &self.totem_defs).bagua_resonance;
        let has_steel_tool = self.tools.tools.iter().any(|t| t.tier >= 2);
        let comp_total = self.compendium_discovered_total();
        let mut newly_unlocked: Vec<(String, String)> = Vec::new();

        for insp in &self.inspirations {
            if self.unlocked_inspirations.contains(&insp.id) {
                continue;
            }
            let met = match insp.id.as_str() {
                "insp_first_harvest" => self.total_harvests >= 1,
                "insp_plots_9" => self.plots.len() >= 9,
                "insp_rice_fish" => self.ecology.rice_fish_harvests >= 1,
                "insp_mushroom" => self.ecology.understory_mushroom_harvests >= 1,
                "insp_bagua" => bagua,
                "insp_all_crops" => self.discovered_crops.len() >= 15,
                "insp_winter_bonsai" => self.bonsai.winter_immunity,
                "insp_travelers" => self.events_state.travelers_hosted >= 5,
                "insp_tasks" => self.completed_tasks >= 10,
                "insp_abyss_slate" => self.fishing.mystery_slates >= 1,
                "insp_fish_100" => self.fishing.total_catches >= 100,
                "insp_forage_50" => self.foraging.total_forages >= 50,
                "insp_tool_steel" => has_steel_tool,
                "insp_tea_5" => self.tea.total_brewed >= 3,
                "insp_gene_5" => self.genetics.unlocked_genes.len() >= 3,
                "insp_guess_3" => self.events_state.guess.wins >= 1,
                "insp_warehouse_up" => self.inventory.upgrade_level >= 1,
                "insp_insects_10" => self.ecology.discovered_insects.len() >= 8,
                "insp_journal_ch3" => self.fishing.journal_chapters() >= 1,
                "insp_comp_all" => comp_total >= 40,
                _ => false,
            };
            if met {
                newly_unlocked.push((insp.id.clone(), insp.name.clone()));
            }
        }

        for (id, name) in newly_unlocked {
            self.unlocked_inspirations.push(id);
            self.push_event(format!("灵感顿悟: {name} (全局产率 +4%)"), Some("fx_inspiration"));
        }
    }

    pub(crate) fn advance_task_progress(&mut self, kind: MiniTaskKind, amount: u32) {
        for task in &mut self.active_tasks {
            if task.kind == kind {
                task.progress = task.progress.saturating_add(amount).min(task.target);
            }
        }
    }

    pub(crate) fn coin_f64(&self) -> f64 {
        self.resources
            .get("coin")
            .copied()
            .unwrap_or_else(BigNumber::zero)
            .to_f64_clamped()
    }

    pub fn step(&mut self, dt_secs: f64) {
        let before = self.coin_f64();
        self.step_inner(dt_secs);
        let after = self.coin_f64();
        if after > before {
            self.lifetime_coins_earned += after - before;
        }
    }

    pub(crate) fn step_inner(&mut self, dt_secs: f64) {
        self.world_time_secs += dt_secs;
        let term = current_solar_term(self.world_time_secs, &self.solar_terms).clone();
        if term.index != self.last_solar_index {
            let prev_season = self
                .solar_terms
                .get(self.last_solar_index)
                .map(|s| s.season.as_str())
                .unwrap_or("");
            let season_changed = prev_season != term.season;
            self.inventory.on_solar_term_change(season_changed);
            self.last_solar_index = term.index;
        }
        self.inventory.advance_sapling_restock(dt_secs);
        self.inventory.ensure_starter_seeds();
        if let Some(weather_ev) = advance_weather(&mut self.weather, dt_secs, &mut self.rng) {
            self.push_event(weather_ev, Some("fx_weather"));
            if let Some((won, coins, flux)) =
                settle_weather_guess(&mut self.events_state.guess, self.weather.current, &mut self.rng)
            {
                let coin = self
                    .resources
                    .entry("coin".to_string())
                    .or_insert_with(BigNumber::zero);
                *coin = coin.add(BigNumber::from_f64(coins as f64));
                self.offline_flux_secs =
                    (self.offline_flux_secs + flux).min(MAX_OFFLINE_FLUX_SECS);
                let msg = if won {
                    format!("农谚气象竞猜命中! +{coins} 铜钱, +{flux:.0}s 沙漏")
                } else {
                    format!("气象竞猜未中，获安慰奖 +{coins} 铜钱")
                };
                self.push_event(msg, Some("fx_guess"));
            }
        }

        let protected = self.weather.defenses.is_protected(self.weather.current);
        let winter_immune = self.bonsai.winter_immunity;
        let (weather_speed_mult, weather_moisture_delta, weather_fertility_delta): (f64, f64, f64) =
            match (self.weather.current, protected) {
                (WeatherKind::Drought, false) => (0.95, -0.25, 0.0),
                (WeatherKind::Rainstorm, _) => (1.0, 0.5, -0.03),
                (WeatherKind::Frost, false) => {
                    if winter_immune {
                        (1.0, 0.0, 0.0)
                    } else {
                        (0.85, 0.0, 0.0)
                    }
                }
                (WeatherKind::Gale, false) => (0.90, -0.05, 0.0),
                (WeatherKind::DenseFog, _) => (0.92, 0.08, 0.0),
                (WeatherKind::Hail, false) => (0.80, 0.05, -0.04),
                _ => (1.0, 0.0, 0.0),
            };

        let hanging_gardens =
            self.era5.unlocked && self.era5.wonders.hanging_gardens_completed();
        let weather_speed_mult = if hanging_gardens {
            weather_speed_mult.max(1.0)
        } else {
            weather_speed_mult
        };
        let weather_moisture_delta = if hanging_gardens {
            weather_moisture_delta.max(0.0)
        } else {
            weather_moisture_delta
        };
        let weather_fertility_delta = if hanging_gardens {
            weather_fertility_delta.max(0.0)
        } else {
            weather_fertility_delta
        };

        let rate = self.current_rate_f64();
        let gain = BigNumber::from_f64(rate * dt_secs);
        let entry = self
            .resources
            .entry("wheat".to_string())
            .or_insert_with(BigNumber::zero);
        *entry = entry.add(gain);

        let manure_active = self.era2.unlocked && self.era2.trusteeship.manure_buff_active;
        let speed_mult = self.focus_tier_multiplier()
            * if self.overdrive_secs > 0.0 { 2.0 } else { 1.0 }
            * if self.irrigation_tier == 1 { 0.85 } else { 1.0 }
            * if manure_active { MANURE_YIELD_MULTIPLIER } else { 1.0 }
            * if self.era4.unlocked {
                self.era4.steam.era1_farm_feedback_multiplier()
            } else {
                1.0
            }
            * if self.era5.unlocked {
                self.era5.industry_railway.era1_farm_feedback_multiplier()
            } else {
                1.0
            };
        let eff_weather_moisture = match (self.weather.current, self.irrigation_tier) {
            (WeatherKind::Drought, 2) => weather_moisture_delta * 0.5,
            (WeatherKind::Drought, 3) => 0.0,
            _ => weather_moisture_delta,
        };
        let tend_cap = self.farm_tend_capacity();
        for (idx, plot) in self.plots.iter_mut().enumerate() {
            if manure_active {
                plot.fertility = MANURE_FERTILITY_LOCK;
            }
            if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                let plot_speed_mult = if hanging_gardens && plot.rotation_streak >= 1 {
                    speed_mult * 2.0
                } else {
                    speed_mult
                };
                advance_plot(
                    plot,
                    crop,
                    &term,
                    plot_speed_mult,
                    weather_speed_mult,
                    eff_weather_moisture,
                    weather_fertility_delta,
                    dt_secs,
                    idx < tend_cap,
                );
                apply_irrigation_tier_to_plot(plot, self.irrigation_tier);
            }
        }
        if tend_cap > 0 {
            let secs_per_plot = self.auto_harvest_secs_per_plot();
            self.farm_auto_harvest_accum_secs += dt_secs;
            while self.farm_auto_harvest_accum_secs >= secs_per_plot {
                let ready_plot_id = self
                    .plots
                    .iter()
                    .take(tend_cap)
                    .find(|p| p.ready_count > 0)
                    .map(|p| p.plot_id);
                if let Some(pid) = ready_plot_id {
                    self.farm_auto_harvest_accum_secs -= secs_per_plot;
                    let _ = self.harvest_plots_internal(Some(pid), &format!("自动收割#{pid}"), false);
                } else {
                    self.farm_auto_harvest_accum_secs =
                        self.farm_auto_harvest_accum_secs.min(secs_per_plot);
                    break;
                }
            }
        } else {
            self.farm_auto_harvest_accum_secs = 0.0;
        }

        let ch_mods = self.era6.prestige_timelines.active_modifiers();
        let eff_focus = ch_mods.effective_focus(self.focus_energy);
        let storage_cap_mult = ch_mods.storage_cap_mult();

        if let Some(mut reclaim) = self.reclaim_queue.active.take() {
            let workers = self.workforce.allocated_on("reclaim");
            if workers > 0 {
                let focus_boost = if eff_focus >= 70.0 { 2.0 } else { 1.0 };
                let step_dt = dt_secs * WorkforcePool::coop_speed_multiplier(workers) * focus_boost;
                reclaim.elapsed_secs += step_dt;
            }
            if reclaim.elapsed_secs >= reclaim.duration_secs {
                self.complete_reclaim_plot(reclaim.target_plot_id);
            } else {
                self.reclaim_queue.active = Some(reclaim);
            }
        }

        self.tools.advance_sharpness(eff_focus, dt_secs);
        if let Some(mut forge) = self.tools.active_forge.take() {
            let workers = self.workforce.allocated_on("forging");
            if workers > 0 {
                forge.elapsed_secs += dt_secs * WorkforcePool::coop_speed_multiplier(workers);
            }
            if forge.elapsed_secs >= forge.duration_secs {
                if let Some(prog) = self.tools.tools.iter_mut().find(|t| t.id == forge.tool_id) {
                    prog.tier = forge.target_tier;
                }
                let _ = self.workforce.allocations.remove("forging");
                let tool_name = self
                    .tool_defs
                    .iter()
                    .find(|d| d.id == forge.tool_id)
                    .map(|d| d.name.as_str())
                    .unwrap_or(&forge.tool_id);
                self.push_event(
                    format!(
                        "{} 锻造完成，晋升为「{}」!",
                        tool_name,
                        tool_tier_label(forge.target_tier)
                    ),
                    Some("fx_unlock"),
                );
            } else {
                self.tools.active_forge = Some(forge);
            }
        }

        let refill_ids = advance_tea(&mut self.tea, dt_secs);
        for tid in refill_ids {
            let used_dried = if let Some(cnt) = self.tea.dried_stock.get_mut(&tid) {
                if *cnt > 0 {
                    *cnt -= 1;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if used_dried {
                if let Some(def) = self.tea_defs.iter().find(|t| t.id == tid).cloned() {
                    if self.tea.active_tea_id.is_none() {
                        self.tea.active_tea_id = Some(def.id.clone());
                        self.tea.remaining_secs = def.duration_secs;
                    } else if self.tea.second_tea_id.is_none() {
                        self.tea.second_tea_id = Some(def.id.clone());
                        self.tea.second_remaining_secs = def.duration_secs;
                    }
                    self.tea.total_brewed += 1;
                }
            } else if let Some(def) = self.tea_defs.iter().find(|t| t.id == tid).cloned() {
                let cost = BigNumber::from_f64(def.cost as f64);
                let coin = self
                    .resources
                    .get("coin")
                    .copied()
                    .unwrap_or_else(BigNumber::zero);
                if coin.gte(cost) {
                    self.resources
                        .insert("coin".to_string(), coin.sub_clamped(cost));
                    if self.tea.active_tea_id.is_none() {
                        self.tea.active_tea_id = Some(def.id.clone());
                        self.tea.remaining_secs = def.duration_secs;
                    } else if self.tea.second_tea_id.is_none() {
                        self.tea.second_tea_id = Some(def.id.clone());
                        self.tea.second_remaining_secs = def.duration_secs;
                    }
                    self.tea.total_brewed += 1;
                }
            }
        }

        if self.ecology.trap_lamp_built {
            self.ecology.trap_progress_secs += dt_secs;
            while self.ecology.trap_progress_secs >= INSECT_TRAP_INTERVAL_SECS {
                self.ecology.trap_progress_secs -= INSECT_TRAP_INTERVAL_SECS;
                if let Some((ins, newly)) = try_discover_insect(
                    &mut self.ecology,
                    &self.insects,
                    term.name == "惊蛰",
                    true,
                    &mut self.rng,
                ) {
                    if newly {
                        self.push_event(
                            format!("诱虫灯捕获新昆虫: {}", ins.name),
                            Some("fx_insect"),
                        );
                    }
                }
            }
        }
        let totem_bonus = evaluate_grid(&self.totem_grid, &self.totem_defs);
        let (_, tea_fish_mult, tea_forage_mult, _) =
            active_tea_multipliers(&self.tea, &self.tea_defs);

        let fish_workers = self.workforce.allocated_on("fishing");
        if fish_workers > 0 || self.endgame.farm_manager_enabled {
            let fish_coop = if fish_workers > 0 {
                WorkforcePool::coop_speed_multiplier(fish_workers)
            } else {
                1.0
            };
            let fish_speed = self.stats.evaluate("fishing", 1.0)
                * self.companions_state.fishing_multiplier()
                * self.tools.fishing_multiplier(&self.affixes)
                * totem_bonus.fishing_mult
                * tea_fish_mult
                * fish_coop;
            let spot_env_mult = match self.fishing.active_spot_id.as_str() {
                "storm_rapids" if self.weather.current == WeatherKind::Rainstorm => 1.8,
                "foggy_river"
                    if self.weather.current == WeatherKind::DenseFog || term.season == "冬" =>
                {
                    1.6
                }
                "underground_river" if term.name == "大雪" => 1.4,
                _ => 1.0,
            };
            let catches = advance_fishing(
                &mut self.fishing,
                &self.spots,
                &self.fish,
                &self.baits,
                fish_speed,
                spot_env_mult,
                eff_focus,
                dt_secs,
                &mut self.rng,
            );
            if !catches.is_empty() {
                let mastery_mult = self.mastery.global_multiplier();
                let mut overflow_coins = 0.0;
                for c in &catches {
                    self.mastery.add_xp(&c.fish_id, 15.0);
                    if !c.is_bottle {
                        let (_stored, overflow) = self.inventory.add_item_with_cap_mult(&c.fish_id, 1, storage_cap_mult);
                        if overflow > 0 {
                            overflow_coins += (overflow as f64) * c.value * mastery_mult;
                        }
                    } else {
                        overflow_coins += c.value * mastery_mult;
                    }
                    if c.newly_discovered {
                        self.push_event(format!("垂钓解锁新图鉴: {}", c.fish_name), Some("fx_fish"));
                    }
                }
                if overflow_coins > 0.0 {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(overflow_coins));
                }
                self.advance_task_progress(MiniTaskKind::FishCount, catches.len() as u32);
            }
        }

        let forage_workers = self.workforce.allocated_on("foraging");
        if forage_workers > 0 || self.endgame.farm_manager_enabled {
            let forage_coop = if forage_workers > 0 {
                WorkforcePool::coop_speed_multiplier(forage_workers)
            } else {
                1.0
            };
            let forage_speed = self.companions_state.foraging_multiplier()
                * self.tools.foraging_multiplier(&self.affixes)
                * totem_bonus.foraging_mult
                * tea_forage_mult
                * forage_coop
                * (1.0 + 0.35 * (eff_focus / 100.0));
            let post_rain = self.weather.post_rain_mushroom_secs > 0.0;
            let forage_drops = advance_foraging(
                &mut self.foraging,
                &self.forage_zones,
                &self.forage_items,
                forage_speed,
                post_rain,
                dt_secs,
                &mut self.rng,
            );
            if !forage_drops.is_empty() {
                let mastery_mult = self.mastery.global_multiplier();
                let mut overflow_coins = 0.0;
                for d in &forage_drops {
                    self.mastery.add_xp(&d.item_id, 10.0);
                    let (_stored, overflow) = self.inventory.add_item_with_cap_mult(&d.item_id, d.qty, storage_cap_mult);
                    if overflow > 0 {
                        overflow_coins += (overflow as f64) * d.value * mastery_mult;
                    }
                    if d.newly_discovered {
                        self.push_event(format!("荒野采集发现: {}", d.item_name), Some("fx_forage"));
                    }
                }
                if (self.rng.next_u32() % 100) < 15 {
                    self.compendium_state.add_clue("clue_forage", 1);
                }
                if overflow_coins > 0.0 {
                    let coin = self
                        .resources
                        .entry("coin".to_string())
                        .or_insert_with(BigNumber::zero);
                    *coin = coin.add(BigNumber::from_f64(overflow_coins));
                }
            }
        }

        let comp_fetches = advance_companions(
            &mut self.companions_state,
            &self.companion_defs,
            eff_focus,
            dt_secs,
            &mut self.rng,
        );
        if !comp_fetches.is_empty() {
            let mut total_comp_coins = 0.0;
            for f in &comp_fetches {
                let (_stored, overflow) = self.inventory.add_item_with_cap_mult(&f.item_id, 1, storage_cap_mult);
                total_comp_coins += f.coins_bonus + if overflow > 0 { 25.0 } else { 0.0 };
                if f.grants_seed && !self.crops.is_empty() {
                    let s_idx = (self.rng.next_u32() as usize) % self.crops.len();
                    let seed_id = self.crops[s_idx].id.clone();
                    self.inventory.add_seed(&seed_id, 1);
                }
                if f.catches_insect {
                    let _ = try_discover_insect(
                        &mut self.ecology,
                        &self.insects,
                        term.name == "惊蛰",
                        true,
                        &mut self.rng,
                    );
                }
                self.push_event(
                    format!("{} 衔回 {} (+{:.0}铜钱)", f.companion_name, f.item_name, f.coins_bonus),
                    Some("fx_companion"),
                );
            }
            if total_comp_coins > 0.0 {
                let coin = self
                    .resources
                    .entry("coin".to_string())
                    .or_insert_with(BigNumber::zero);
                *coin = coin.add(BigNumber::from_f64(total_comp_coins));
            }
        }

        let breeding_workers = self.workforce.allocated_on("breeding");
        if breeding_workers > 0 || self.endgame.farm_manager_enabled {
            let breed_coop = if breeding_workers > 0 {
                WorkforcePool::coop_speed_multiplier(breeding_workers)
            } else {
                1.0
            };
            advance_genetics(&mut self.genetics, eff_focus, dt_secs * breed_coop);
        }
        if advance_bonsai(&mut self.bonsai, dt_secs, eff_focus, term.season == "冬")
            && self.is_era1_tab_unlocked("wonder")
        {
            self.push_event(
                format!("案头盆景晋升至 Lv.{}!", self.bonsai.stage),
                Some("fx_bonsai"),
            );
        }
        if self.is_era1_tab_unlocked("tasks") {
            let traveler_dt = if self.companions_state.is_pigeon_unlocked() {
                dt_secs * 1.35
            } else {
                dt_secs
            };
            if let Some(tr_ev) =
                advance_events(&mut self.events_state, &self.travelers, traveler_dt, &mut self.rng)
            {
                self.push_event(tr_ev, Some("fx_traveler"));
            }
        }

        if self.endgame.farm_manager_unlocked && self.endgame.farm_manager_enabled {
            self.endgame.auto_manage_accum_secs += dt_secs;
            if self.endgame.auto_manage_accum_secs >= 30.0 {
                self.endgame.auto_manage_accum_secs = 0.0;
                let storage_cap_mult = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .storage_cap_mult();
        for plot in &mut self.plots {
                    if plot.moisture < 70.0 {
                        plot.moisture = 100.0;
                    }
                }
                let has_ready = self.plots.iter().any(|p| p.ready_count > 0);
                if has_ready {
                    let mastery_mult = self.mastery.global_multiplier();
                    let sat_active = self.market_saturation_active();
                    let storage_cap_mult = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .storage_cap_mult();
        for plot in &mut self.plots {
                        if plot.ready_count > 0 {
                            if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                                let qty = ((plot.ready_count as f64) * crop.base_yield).round().max(1.0) as u64;
                                let (_stored, overflow) = self.inventory.add_item_with_cap_mult(&crop.id, qty, storage_cap_mult);
                                if overflow > 0 {
                                    let sat_mult = self.inventory.saturation_multiplier(&crop.id, sat_active);
                                    let gain = (overflow as f64) * crop.base_price * sat_mult * mastery_mult;
                                    let coin = self
                                        .resources
                                        .entry("coin".to_string())
                                        .or_insert_with(BigNumber::zero);
                                    *coin = coin.add(BigNumber::from_f64(gain));
                                }
                            }
                            plot.ready_count = 0;
                        }
                    }
                    self.total_harvests += 1;
                }
                if self.inventory.used_count() * 100 >= self.inventory.effective_capacity(storage_cap_mult).max(1) * 85 {
                    let _ = self.apply_command(GameCommand::SellAll { category: None });
                }
            }
        }

        if self.era6.unlocked {
            let orchard_units = self.era1_orchard_carbon_units();
            let era5_wonders = self.era5.wonders.completed_wonders_count();
            let total_compendium = self.total_game_compendium_count();
            let peak_rate = self
                .era5
                .last_pounds_rate_per_sec
                .max(self.era6.last_credits_rate_per_sec)
                .max(1.0);
            self.era6.advance_era6_with_cross_era(
                dt_secs,
                self.focus_energy,
                orchard_units,
                era5_wonders,
                total_compendium,
                peak_rate,
            );
        }
        self.era6
            .prestige_timelines
            .advance_speedrun_clock(dt_secs, self.era4.unlocked);

        if self.era5.unlocked {
            let counts = self.era5_museum_counts();
            self.era5.advance_era5_with_modifiers(
                dt_secs,
                eff_focus,
                counts,
                ch_mods.self_industry_mult,
                ch_mods.immune_negative_laws,
            );
        }

        if self.era4.unlocked {
            if eff_focus >= 80.0 {
                self.era4.add_overclock_energy((4.0 / 60.0) * dt_secs);
            }
            let focus_mult_e4 = if eff_focus >= 70.0 {
                3.0
            } else if eff_focus >= 30.0 {
                1.5
            } else {
                1.0
            };
            let is_winter_e4 = ch_mods.eternal_winter
                || current_solar_term(self.world_time_secs, &self.solar_terms).season == "冬";
            self.era4
                .step_era4(dt_secs, focus_mult_e4, eff_focus, is_winter_e4);
            self.era3.science_points +=
                (self.era4.workforce.total_capacity as f64) * 5.0 * dt_secs;
            if self.era5.unlocked && self.era4.scripting.master_enabled {
                self.run_e4_cross_era_futures_scripts(dt_secs, is_winter_e4);
            }
        }

        if self.era3.unlocked {
            if eff_focus >= 80.0 {
                self.era3.add_collective_flow((3.0 / 60.0) * dt_secs);
            }
            if self.era3.village_overdrive_secs > 0.0 {
                self.era3.village_overdrive_secs =
                    (self.era3.village_overdrive_secs - dt_secs).max(0.0);
            }
            if self.era3.militia_inspire_secs > 0.0 {
                self.era3.militia_inspire_secs =
                    (self.era3.militia_inspire_secs - dt_secs).max(0.0);
            }
            let focus_mult_e3 = if eff_focus >= 70.0 {
                2.5
            } else if eff_focus >= 30.0 {
                1.5
            } else {
                1.0
            };
            let season_e3 = if ch_mods.eternal_winter {
                "winter"
            } else {
                match current_solar_term(self.world_time_secs, &self.solar_terms)
                    .season
                    .as_str()
                {
                    "春" => "spring",
                    "夏" => "summer",
                    "秋" => "autumn",
                    "冬" => "winter",
                    other => other,
                }
            };
            let era2_dish_variety = self.era2.kitchen.discovered_dishes.len();
            let ceramic_jars = self.era3.step_era3_with_industry_mult(
                dt_secs,
                focus_mult_e3,
                season_e3,
                era2_dish_variety,
                ch_mods.self_industry_mult,
            );
            if ceramic_jars > 0 && self.era2.unlocked {
                *self
                    .era2
                    .goods
                    .entry("ceramic_aging_jar".to_string())
                    .or_insert(0) += ceramic_jars;
                self.era2.trusteeship.raw_craft_supply_pool += (ceramic_jars as f64) * 2.0;
            }
            if ch_mods.morale_cap_80 {
                self.era3.civic.morale_pct = self.era3.civic.morale_pct.min(80.0);
            }
        }

        self.check_inspirations();
        if self.era2.unlocked {
            if eff_focus >= 80.0 {
                let craft_rate_mult = if self.era2.manor.has_style_set("style_04") {
                    1.12
                } else {
                    1.0
                };
                self.era2.craftsmanship_energy = (self.era2.craftsmanship_energy
                    + (2.0 / 60.0) * craft_rate_mult * dt_secs)
                    .min(MAX_CRAFTSMANSHIP_ENERGY);
            }
            if self.era2.workshop_overdrive_secs > 0.0 {
                self.era2.workshop_overdrive_secs =
                    (self.era2.workshop_overdrive_secs - dt_secs).max(0.0);
            }
            let item_meta: HashMap<String, (ItemCategory, f64)> = self
                .era2
                .unlocked
                .then(|| {
                    self.inventory
                        .items
                        .keys()
                        .filter_map(|k| self.resolve_item_meta(k).map(|(_, c, p)| (k.clone(), (c, p))))
                        .collect()
                })
                .unwrap_or_default();
            let (silver_from_trusteeship, manure_triggered) = advance_trusteeship(
                &mut self.era2.trusteeship,
                &mut self.inventory,
                |k| item_meta.get(k).copied(),
                self.era2.livestock.barns.len(),
                dt_secs,
            );
            if silver_from_trusteeship > 0.0 {
                self.era2.add_silver(silver_from_trusteeship);
            }
            if manure_triggered {
                self.push_event(
                    "牧场厩肥回流农田，肥力永久锁定 100% 且时代 1 基础产率 +30%".to_string(),
                    Some("fx_era2"),
                );
            }
            if self.era2.trusteeship.manure_buff_active {
                for plot in &mut self.plots {
                    plot.fertility = MANURE_FERTILITY_LOCK;
                }
            }
            let pasture_workers = self.era2.workforce.allocated_on("pasture");
            let breeding_workers = self.era2.workforce.allocated_on("livestock_breeding");
            let (kitchen_speed_mult, _, _, _) =
                kitchen_active_multipliers(&self.era2.kitchen, self.tea.remaining_secs > 0.0);
            let era2_trial_speed = if self
                .era2
                .progression
                .completed_trials
                .iter()
                .any(|t| t == "trial_winter")
            {
                1.25
            } else {
                1.0
            };
            let trial_noble_mult = if self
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
            let trial_pureblood_mult = if self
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
            let has_aura_10 = self.era2.greenhouse.has_aura("aura_10");
            let active_synergy_count = self.era2_active_synergies_count();
            let raw_era2_conv_mult = kitchen_speed_mult
                * self.era2.greenhouse.logistics_speed_multiplier()
                * self.era2.manor.comfort_worker_multiplier_with_aura(has_aura_10)
                * ManorState::synergy_efficiency_multiplier(active_synergy_count);
            let era2_conv_mult = crate::bignum::softcap(raw_era2_conv_mult, 3.0, 0.55);
            let era2_focus_mult = self.focus_tier_multiplier()
                * if self.era2.workshop_overdrive_secs > 0.0 {
                    2.0
                } else {
                    1.0
                }
                * era2_conv_mult
                * self.era2.progression.tech_multiplier()
                * self.era2.progression.inspiration_multiplier()
                * era2_trial_speed;
            let feed_cost_mult = if self.era2.greenhouse.has_aura("aura_06") {
                0.75
            } else {
                1.0
            };
            let livestock_yield_mult = (if self.era2.manor.has_style_set("style_01") {
                1.12
            } else {
                1.0
            }) * trial_pureblood_mult
                * if ch_mods.eternal_winter { 0.3 } else { 1.0 };
            let mut silver_f64 = self.era2.silver_coins.to_f64_clamped();
            let (_harvested, ls_events) = advance_livestock_with_bonus(
                &mut self.era2.livestock,
                &mut self.era2.goods,
                &mut self.era2.trusteeship.raw_feed_supply_pool,
                &mut silver_f64,
                pasture_workers,
                breeding_workers,
                era2_focus_mult,
                feed_cost_mult,
                livestock_yield_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(silver_f64.max(0.0));
            for ev in ls_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let workshops_workers = self.era2.workforce.allocated_on("workshops");
            let mut ws_silver = self.era2.silver_coins.to_f64_clamped();
            let ws_focus_mult = era2_focus_mult
                * ch_mods.self_industry_mult
                * if self.era2.manor.has_style_set("style_08") {
                    1.12
                } else {
                    1.0
                };
            let ws_events = advance_workshops(
                &mut self.era2.workshops,
                &mut self.era2.goods,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut self.era2.trusteeship.raw_feed_supply_pool,
                &mut ws_silver,
                workshops_workers,
                eff_focus,
                ws_focus_mult,
                dt_secs,
                &mut self.rng,
            );
            self.era2.silver_coins = BigNumber::from_f64(ws_silver.max(0.0));
            for ev in ws_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let cellar_workers = self.era2.workforce.allocated_on("cellar");
            let mut cl_silver = self.era2.silver_coins.to_f64_clamped();
            let cellar_dt = if self.era2.greenhouse.has_aura("aura_03") {
                dt_secs * 1.20
            } else {
                dt_secs
            };
            let (cellar_earned, cl_events) = advance_cellar(
                &mut self.era2.cellar,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut cl_silver,
                &mut self.era2.reputation,
                cellar_workers,
                cellar_dt,
                &mut self.rng,
            );
            self.era2.silver_coins = BigNumber::from_f64(cl_silver.max(0.0));
            if cellar_earned > 0.0 {
                let style_02_mult = if self.era2.manor.has_style_set("style_02") {
                    1.12
                } else {
                    1.0
                };
                let e6_crop_mult = self.era6.farm_university.era2_culinary_cellar_multiplier();
                self.era2.add_silver(cellar_earned * style_02_mult * e6_crop_mult);
            }
            for ev in cl_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let kitchen_workers = self.era2.workforce.allocated_on("kitchen");
            let mut kt_silver = self.era2.silver_coins.to_f64_clamped();
            let e6_kitchen_mult = self.era6.farm_university.era2_culinary_cellar_multiplier();
            let kt_events = advance_kitchen(
                &mut self.era2.kitchen,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut kt_silver,
                kitchen_workers,
                era2_focus_mult * e6_kitchen_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(kt_silver.max(0.0));
            for ev in kt_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let crafts_workers = self.era2.workforce.allocated_on("crafts");
            let mut cr_silver = self.era2.silver_coins.to_f64_clamped();
            advance_crafts(
                &mut self.era2.crafts,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut cr_silver,
                crafts_workers,
                era2_focus_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(cr_silver.max(0.0));

            let gh_workers = self.era2.workforce.allocated_on("greenhouse");
            let mut gh_silver = self.era2.silver_coins.to_f64_clamped();
            let gh_focus_mult = era2_focus_mult
                * if self.era2.manor.has_style_set("style_06") {
                    1.12
                } else {
                    1.0
                };
            let gh_events = advance_greenhouse(
                &mut self.era2.greenhouse,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut gh_silver,
                gh_workers,
                gh_focus_mult,
                dt_secs,
            );
            self.era2.silver_coins = BigNumber::from_f64(gh_silver.max(0.0));
            for ev in gh_events {
                self.push_event(ev, Some("fx_era2"));
            }

            let mut cm_silver = self.era2.silver_coins.to_f64_clamped();
            advance_commerce_with_mult(
                &mut self.era2.commerce,
                &mut self.era2.trusteeship.raw_craft_supply_pool,
                &mut cm_silver,
                &mut self.era2.reputation,
                dt_secs,
                &mut self.rng,
                trial_noble_mult,
            );
            self.era2.silver_coins = BigNumber::from_f64(cm_silver.max(0.0));
            if (self.rng.next_u32() % 100) < 8 {
                let clues = default_era2_clues();
                let pick = &clues[(self.rng.next_u32() as usize) % clues.len()];
                self.era2.progression.add_clue(pick.0, 1);
            }
            self.check_era2_inspirations();
        }
        if !ch_mods.no_focus_boost
            && (eff_focus >= 80.0 || self.focus_sensor_mode == FocusSensorMode::Pomodoro)
        {
            self.workflow_energy =
                (self.workflow_energy + (2.0 / 60.0) * dt_secs).min(MAX_WORKFLOW_ENERGY);
        }
        if self.focus_sensor_mode == FocusSensorMode::Pomodoro {
            self.focus_energy = self.focus_energy.max(POMODORO_STEADY_FOCUS_PCT);
        } else {
            let t0 = self.focus_idle_secs;
            let t1 = t0 + dt_secs;
            let d_gentle = (t1.min(FOCUS_GENTLE_DECAY_END_SECS) - t0.max(FOCUS_DECAY_BUFFER_SECS)).max(0.0);
            let d_fast = (t1 - t0.max(FOCUS_GENTLE_DECAY_END_SECS)).max(0.0);
            let decay = d_gentle * FOCUS_GENTLE_DECAY_PER_SEC + d_fast * FOCUS_FAST_DECAY_PER_SEC;
            self.focus_energy = (self.focus_energy - decay).max(0.0);
            self.focus_idle_secs = t1;
            self.focus_buffer_secs = (FOCUS_DECAY_BUFFER_SECS - self.focus_idle_secs).max(0.0);
        }
        if self.overdrive_secs > 0.0 {
            self.overdrive_secs = (self.overdrive_secs - dt_secs).max(0.0);
        }
        if self.tool_enchant_secs > 0.0 {
            self.tool_enchant_secs = (self.tool_enchant_secs - dt_secs).max(0.0);
        }
        self.revision += 1;
    }

    pub(crate) fn resolve_item_meta(&self, item_id: &str) -> Option<(String, ItemCategory, f64)> {
        if let Some(crop) = find_crop(&self.crops, item_id) {
            let term = current_solar_term(self.world_time_secs, &self.solar_terms);
            let mut price_mult: f64 = if term.name == "霜降" && crop.category == CropCategory::Root {
                2.0
            } else {
                1.0
            };
            if self.weather.current == WeatherKind::Frost && crop.category == CropCategory::Root {
                price_mult = price_mult.max(2.5);
            }
            if self.weather.current == WeatherKind::Drought
                && (crop.id == "sunflower" || crop.id == "sweet_potato")
            {
                price_mult *= 2.0;
            }
            return Some((
                crop.name.clone(),
                ItemCategory::Crop,
                crop.base_price * price_mult,
            ));
        }
        if let Some(fish) = self.fish.iter().find(|f| f.id == item_id) {
            let cat = if fish.asset_key.contains("curio_") {
                ItemCategory::Curio
            } else {
                ItemCategory::Fish
            };
            return Some((fish.name.clone(), cat, fish.value));
        }
        if let Some(forage) = self.forage_items.iter().find(|f| f.id == item_id) {
            return Some((forage.name.clone(), ItemCategory::Forage, forage.value));
        }
        match item_id {
            "ore_shard" => Some(("矿屑".to_string(), ItemCategory::Curio, 18.0)),
            "odd_stone" => Some(("奇石".to_string(), ItemCategory::Curio, 45.0)),
            "wild_mushroom" => Some(("野生菌菇".to_string(), ItemCategory::Curio, 28.0)),
            "matsutake" => Some(("松茸".to_string(), ItemCategory::Curio, 95.0)),
            "pure_ice_crystal" => Some(("纯净冰晶".to_string(), ItemCategory::Curio, 80.0)),
            "rare_bird_nest" => Some(("珍奇鸟巢".to_string(), ItemCategory::Curio, 120.0)),
            _ => None,
        }
    }

    pub(crate) fn warehouse_total_value(&self) -> (u64, f64) {
        let mastery_mult = self.mastery.global_multiplier();
        let mut sellable_count = 0u64;
        let mut total_val = 0.0f64;
        for (item_id, entry) in &self.inventory.items {
            if entry.quantity == 0 {
                continue;
            }
            if let Some((_, _, unit_price)) = self.resolve_item_meta(item_id) {
                total_val += (entry.quantity as f64) * unit_price * mastery_mult;
                if !entry.locked {
                    sellable_count += entry.quantity;
                }
            }
        }
        (sellable_count, total_val)
    }

    pub(crate) fn push_event(&mut self, text: String, fx_event: Option<&str>) {
        if self.events.len() >= MAX_EVENT_LOG_LEN {
            self.events.pop_back();
        }
        let level = match fx_event {
            Some("fx_unlock") | Some("fx_bottle") | Some("fx_rare") | Some("fx_auction")
            | Some("fx_breeding") => "gold",
            Some("fx_harvest") | Some("fx_sell") | Some("fx_task") | Some("fx_forage")
            | Some("fx_fish") => "sage",
            Some("fx_weather") | Some("fx_guess") | Some("fx_tech") | Some("fx_tea") => "blue",
            _ => {
                if text.contains("传世")
                    || text.contains("异色")
                    || text.contains("纯血")
                    || text.contains("解锁")
                    || text.contains("拍卖")
                    || text.contains("沙龙")
                    || text.contains("博览会")
                {
                    "gold"
                } else if text.contains("售出")
                    || text.contains("收获")
                    || text.contains("出窖")
                    || text.contains("任务")
                {
                    "sage"
                } else if text.contains("节气") || text.contains("自动") || text.contains("离线") {
                    "blue"
                } else {
                    "muted"
                }
            }
        };
        let target_tab = if text.contains("酒窖") || text.contains("陈酿") || text.contains("出窖")
        {
            "cellar"
        } else if text.contains("拍卖") || text.contains("沙龙") || text.contains("订单") {
            "commerce"
        } else if text.contains("牧场") || text.contains("血统") || text.contains("幼崽") {
            "livestock"
        } else if text.contains("加工") || text.contains("石磨") || text.contains("榨油") {
            "workshops"
        } else if text.contains("料理") || text.contains("灶台") {
            "kitchen"
        } else if text.contains("工艺") || text.contains("铭刻") {
            "crafts"
        } else if text.contains("温室") || text.contains("香氛") || text.contains("蜂") {
            "greenhouse"
        } else if text.contains("宅院") || text.contains("家具") {
            "manor"
        } else if text.contains("总仓") || text.contains("溢出品") {
            "warehouse"
        } else if text.contains("垂钓") || text.contains("漂流瓶") || text.contains("钓") {
            "fishing"
        } else if text.contains("采集") || text.contains("伴侣") {
            "foraging"
        } else if text.contains("任务") || text.contains("旅人") || text.contains("竞猜") {
            "tasks"
        } else if text.contains("图鉴") || text.contains("线索") {
            "compendium"
        } else if text.contains("科技") {
            "tech"
        } else if text.contains("集市") || text.contains("售出") || text.contains("仓库") {
            if self.era2.unlocked && !text.contains("铜钱") {
                "warehouse"
            } else {
                "inventory"
            }
        } else {
            "farming"
        };
        self.events.push_front(EventLogItem {
            ts_ms: self.last_tick_ms,
            text,
            fx_event: fx_event.map(ToString::to_string),
            level: Some(level.to_string()),
            target_tab: Some(target_tab.to_string()),
        });
    }

    pub(crate) fn plots_per_farm_worker(&self) -> usize {
        if self.unlocked_techs.len() >= 4 {
            4
        } else {
            2
        }
    }

    pub(crate) fn farm_tend_capacity(&self) -> usize {
        if self.endgame.farm_manager_enabled {
            MAX_PLOTS
        } else {
            (self.workforce.allocated_on("farming") as usize) * self.plots_per_farm_worker()
        }
    }

    pub(crate) fn sickle_harvest_secs(&self) -> f64 {
        let tier = self
            .tools
            .tools
            .iter()
            .find(|t| t.id == "sickle")
            .map(|t| t.tier)
            .unwrap_or(0);
        match tier {
            0 => 3.0,
            1 => 2.2,
            2 => 1.5,
            3 => 1.0,
            _ => 0.5,
        }
    }

    pub(crate) fn auto_harvest_secs_per_plot(&self) -> f64 {
        let workers = self.workforce.allocated_on("farming");
        let coop = if workers > 0 {
            WorkforcePool::coop_speed_multiplier(workers)
        } else {
            1.0
        };
        (self.sickle_harvest_secs() / coop).max(0.25)
    }

    pub(crate) fn harvest_plots(&mut self, only_plot_id: Option<u32>, node_group: &str) -> (bool, String) {
        self.harvest_plots_internal(only_plot_id, node_group, true)
    }

    pub(crate) fn harvest_plots_internal(
        &mut self,
        only_plot_id: Option<u32>,
        node_group: &str,
        emit_event: bool,
    ) -> (bool, String) {
        if let Some(pid) = only_plot_id {
            if !self.plots.iter().any(|p| p.plot_id == pid) {
                return (false, format!("未找到地块 #{pid}"));
            }
        }
        let term = current_solar_term(self.world_time_secs, &self.solar_terms).clone();
        let mastery_mult = self.mastery.global_multiplier();
        let weather_now = self.weather.current;
        let frost_shed_built = self.weather.defenses.frost_shed_built;
        let post_rain_mushroom = self.weather.post_rain_mushroom_secs > 0.0;
        let mut overflow_coins = 0.0f64;
        let mut total_units = 0u32;
        let mut stored_qty = 0u64;
        let mut bonus_items: Vec<(String, u64, f64)> = Vec::new();
        let mut has_firefly_plot = false;

        let sat_active = self.market_saturation_active();
        let storage_cap_mult = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .storage_cap_mult();
        for plot in &mut self.plots {
            if only_plot_id.is_some_and(|pid| plot.plot_id != pid) {
                continue;
            }
            if plot.intercrop == IntercropKind::FireflyAura {
                has_firefly_plot = true;
            }
            if plot.ready_count > 0 {
                if let Some(crop) = find_crop(&self.crops, &plot.crop_id) {
                    if !self.discovered_crops.contains(&crop.id) {
                        self.discovered_crops.push(crop.id.clone());
                    }
                    let units = plot.ready_count;
                    total_units += units;
                    let mut price_mult: f64 =
                        if term.name == "霜降" && crop.category == CropCategory::Root {
                            2.0
                        } else {
                            1.0
                        };
                    if weather_now == WeatherKind::Frost && crop.category == CropCategory::Root {
                        price_mult = price_mult.max(2.5);
                    }
                    if weather_now == WeatherKind::Drought
                        && (crop.id == "sunflower" || crop.id == "sweet_potato")
                    {
                        price_mult *= 2.0;
                    }
                    let fog_yield_mult = if weather_now == WeatherKind::DenseFog
                        && crop.category == CropCategory::FiberHerb
                    {
                        1.35
                    } else {
                        1.0
                    };
                    let moisture_yield_mult = if plot.moisture >= 70.0 { 1.10 } else { 1.0 };
                    let yield_val =
                        (units as f64) * crop.base_yield * fog_yield_mult * moisture_yield_mult;
                    let qty = yield_val.round().max(1.0) as u64;
                    let res = self
                        .resources
                        .entry(crop.id.clone())
                        .or_insert_with(BigNumber::zero);
                    *res = res.add(BigNumber::from_f64(yield_val));
                    self.mastery.add_xp(&crop.id, (units as f64) * 12.0);
                    let seed_rate =
                        (0.35 + 0.02 * (self.mastery.global_level() as f64)).min(1.10);
                    let roll = ((self.rng.next_u32() % 100) as f64) / 100.0;
                    if roll < seed_rate {
                        self.inventory.add_seed(&crop.id, 1);
                    }
                    let (stored, overflow) =
                        self.inventory
                            .add_item_with_cap_mult(&crop.id, qty, storage_cap_mult);
                    stored_qty += stored;
                    if overflow > 0 {
                        let sat_mult = self
                            .inventory
                            .saturation_multiplier(&crop.id, sat_active);
                        overflow_coins += (overflow as f64)
                            * crop.base_price
                            * price_mult
                            * sat_mult
                            * mastery_mult;
                    }

                    if plot.terrain == MicroTerrain::GravelBank {
                        bonus_items.push(("ore_shard".to_string(), 1, 18.0));
                        if (self.rng.next_u32() % 4) == 0 {
                            bonus_items.push(("odd_stone".to_string(), 1, 45.0));
                        }
                    }
                    match plot.intercrop {
                        IntercropKind::RiceFish => {
                            plot.fertility = (plot.fertility + 8.0).min(100.0);
                            bonus_items.push(("crucian".to_string(), 1, 3.0));
                            self.ecology.rice_fish_harvests += 1;
                        }
                        IntercropKind::UnderstoryMushroom => {
                            let mult = if post_rain_mushroom { 3 } else { 1 };
                            bonus_items.push(("wild_mushroom".to_string(), mult, 28.0));
                            if (self.rng.next_u32() % 5) == 0 {
                                bonus_items.push(("matsutake".to_string(), mult, 95.0));
                            }
                            self.ecology.understory_mushroom_harvests += 1;
                        }
                        _ => {}
                    }
                    if weather_now == WeatherKind::Hail && frost_shed_built {
                        bonus_items.push(("pure_ice_crystal".to_string(), 1, 80.0));
                    }
                    if weather_now == WeatherKind::Gale && (self.rng.next_u32() % 4) == 0 {
                        bonus_items.push(("rare_bird_nest".to_string(), 1, 120.0));
                    }
                }
                plot.ready_count = 0;
            }
        }

        if only_plot_id.is_some() && total_units == 0 {
            return (false, format!("{node_group} 暂无待收作物"));
        }

        for (item_id, qty, unit_val) in bonus_items {
            let (stored, overflow) =
                self.inventory
                    .add_item_with_cap_mult(&item_id, qty, storage_cap_mult);
            stored_qty += stored;
            if overflow > 0 {
                overflow_coins += (overflow as f64) * unit_val * mastery_mult;
            }
        }

        if total_units > 0 {
            if let Some((ins, newly)) = try_discover_insect(
                &mut self.ecology,
                &self.insects,
                term.name == "惊蛰",
                has_firefly_plot,
                &mut self.rng,
            ) {
                if newly {
                    self.push_event(
                        format!("发现新田间昆虫: {}（{}）", ins.name, ins.rarity.label()),
                        Some("fx_insect"),
                    );
                }
            }
        }

        if total_units == 0 {
            overflow_coins = (8.0 + (self.rng.next_u32() % 5) as f64) * mastery_mult;
        }
        if overflow_coins > 0.0 {
            let bonus = BigNumber::from_f64(overflow_coins);
            let coin = self
                .resources
                .entry("coin".to_string())
                .or_insert_with(BigNumber::zero);
            *coin = coin.add(bonus);
        }
        self.total_harvests += 1;
        self.advance_task_progress(MiniTaskKind::HarvestCount, 1);
        let msg = if overflow_coins > 0.0 && stored_qty > 0 {
            format!(
                "收获 {node_group} ({total_units}轮): 入库 {stored_qty}，溢出直卖 +{} 铜钱",
                BigNumber::from_f64(overflow_coins).format_short()
            )
        } else if stored_qty > 0 {
            format!("收获 {node_group} ({total_units}轮): 已入库 {stored_qty} 件物品")
        } else {
            format!(
                "手勤采收 {node_group} ({total_units}轮): +{} 铜钱",
                BigNumber::from_f64(overflow_coins).format_short()
            )
        };
        if emit_event {
            self.push_event(msg.clone(), Some("fx_harvest"));
        }
        (true, msg)
    }

    pub(crate) fn run_e4_cross_era_futures_scripts(&mut self, dt_secs: f64, is_winter: bool) {
        let eff_focus = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .effective_focus(self.focus_energy);
        let mut ctx = self.era4.build_script_eval_context(eff_focus, is_winter);
        self.era5.futures_warehouse.ensure_initialized();
        let cat = crate::era5::catalog::futures_industry_catalog();
        if let Some(c0) = cat.futures_contracts.first() {
            let cur_price = self.era5.futures_warehouse.current_price(&c0.id);
            ctx.futures_price_pct = if c0.base_price > 0.0 {
                (cur_price / c0.base_price) * 100.0
            } else {
                100.0
            };
            ctx.futures_insider_hint_dir = self
                .era5
                .futures_warehouse
                .next_direction_hint
                .get(&c0.id)
                .copied()
                .unwrap_or(0);
            let treasury = self.era5.treasury_pounds.to_f64_clamped().max(1.0);
            let total_margin: f64 = self
                .era5
                .futures_warehouse
                .positions
                .iter()
                .map(|p| p.margin_pounds)
                .sum();
            ctx.futures_margin_ratio_pct = (total_margin / treasury) * 100.0;

            let mut best_pnl_pct = 0.0_f64;
            for p in &self.era5.futures_warehouse.positions {
                let p_cur = self.era5.futures_warehouse.current_price(&p.contract_id);
                let dir = if p.is_long { 1.0 } else { -1.0 };
                let pct = if p.entry_price > 0.0 {
                    ((p_cur - p.entry_price) / p.entry_price) * (p.leverage as f64) * dir * 100.0
                } else {
                    0.0
                };
                if pct > best_pnl_pct {
                    best_pnl_pct = pct;
                }
            }
            ctx.futures_unrealized_pnl_pct = best_pnl_pct;

            let mut triggered = Vec::new();
            for s in &mut self.era4.scripting.slots {
                if !s.enabled
                    || s.cooldown_remaining_secs > 0.0
                    || !s.action_id.starts_with("act_e5_futures_")
                {
                    continue;
                }
                let cond_a = crate::era4::scripting::ScriptingState::eval_condition(
                    &s.cond_a_id,
                    s.cond_a_threshold,
                    &ctx,
                );
                let matched = match (&s.logic_op, &s.cond_b_id) {
                    (Some(LogicOp::And), Some(cb)) => {
                        cond_a
                            && crate::era4::scripting::ScriptingState::eval_condition(
                                cb,
                                s.cond_b_threshold,
                                &ctx,
                            )
                    }
                    (Some(LogicOp::Or), Some(cb)) => {
                        cond_a
                            || crate::era4::scripting::ScriptingState::eval_condition(
                                cb,
                                s.cond_b_threshold,
                                &ctx,
                            )
                    }
                    _ => cond_a,
                };
                if matched {
                    s.cooldown_remaining_secs = 30.0_f64.max(dt_secs);
                    s.trigger_count += 1;
                    self.era4.scripting.total_triggers += 1;
                    triggered.push(s.action_id.clone());
                }
            }

            let margin = (self.era5.treasury_pounds.to_f64_clamped() * 0.10).max(50.0);
            for act in triggered {
                match act.as_str() {
                    "act_e5_futures_open_long" => {
                        let _ = self
                            .era5
                            .open_futures_position(&c0.id, true, 2, margin, Some(25.0), Some(15.0));
                    }
                    "act_e5_futures_open_short" => {
                        let _ = self
                            .era5
                            .open_futures_position(&c0.id, false, 2, margin, Some(25.0), Some(15.0));
                    }
                    "act_e5_futures_take_profit" => {
                        let to_close: Vec<u64> = self
                            .era5
                            .futures_warehouse
                            .positions
                            .iter()
                            .filter(|p| {
                                let p_cur = self.era5.futures_warehouse.current_price(&p.contract_id);
                                let dir = if p.is_long { 1.0 } else { -1.0 };
                                p.entry_price > 0.0 && ((p_cur - p.entry_price) / p.entry_price) * dir > 0.0
                            })
                            .map(|p| p.id)
                            .collect();
                        for pid in to_close {
                            let _ = self.era5.close_futures_position(pid);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
