#![allow(unused_imports)]
use game_core::*;
use game_core::bignum::BigNumber;
use game_core::command::*;
use game_core::farming::PlotState;
use game_core::era2::*;
use game_core::era3::*;
use game_core::era4::*;
use game_core::era5::*;
use game_core::era6::*;
use game_core::progression::{ActiveTaskState, MiniTaskKind};
use game_core::snapshot::SaveSnapshot;

    #[test]
    fn clock_skew_negative_delta_is_clamped() {
        let mut engine = GameEngine::new(100_000);
        let report = engine.tick(50_000).expect("clock skew emits report");
        assert!(report.clock_skew_detected);
        let snap = engine.export_snapshot();
        assert_eq!(snap.last_tick_ms, 100_000);
        assert_eq!(snap.revision, 0);
    }

    #[test]
    fn offline_48h_step_runs_deterministically() {
        let mut a = GameEngine::new(0);
        let mut b = GameEngine::new(0);
        a.tick(48 * 3600 * 1000);
        b.tick(48 * 3600 * 1000);
        assert_eq!(a.export_snapshot().resources, b.export_snapshot().resources);
    }

    #[test]
    fn offline_catchup_accumulates_flux_and_perennial_age() {
        let mut engine = GameEngine::new(0);
        let report = engine
            .tick(4 * 3600 * 1000)
            .expect("4h offline must produce report");
        assert!(!report.clock_skew_detected);
        assert!((report.flux_gained_secs - 3600.0).abs() < 1e-6);
        assert_eq!(report.steps_executed, 240);
        let snap = engine.export_snapshot();
        assert!((snap.perennial_age_secs - 14400.0).abs() < 1e-6);
    }

    #[test]
    fn consume_offline_flux_boosts_resources() {
        let mut engine = GameEngine::new(0);
        engine.tick(4 * 3600 * 1000);
        let before = engine.export_snapshot().resources["wheat"].to_f64_clamped();
        engine.apply_command(GameCommand::ConsumeOfflineFlux { secs: 300.0 });
        let after = engine.export_snapshot().resources["wheat"].to_f64_clamped();
        assert!(after > before);
        assert!((engine.export_snapshot().offline_flux_secs - 3300.0).abs() < 1e-6);
    }

    #[test]
    fn farming_unlock_and_harvest_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        engine.tick(600_000);
        let res = engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(res.ok);
        assert!(engine.inventory_panel().used_count > 0);
        let sell = engine.apply_command(GameCommand::SellAll { category: None });
        assert!(sell.ok);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(1_000.0));
        let unlock = engine.apply_command(GameCommand::UnlockPlot);
        assert!(unlock.ok);
        assert!(engine.farming_panel().reclaim_active.is_some());
        engine.tick(950_000);
        assert_eq!(engine.farming_panel().plots.len(), 2);
    }

    #[test]
    fn tech_unlock_fishing_and_task_claim_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(1_800_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(2_400_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });
        let tech = engine.apply_command(GameCommand::UnlockTech {
            tech_id: "t_farm_1".into(),
        });
        assert!(tech.ok);
        assert_eq!(engine.tech_panel().unlocked_tech_count, 1);
        assert!(engine.fishing_panel().total_catches > 0);
    }

    #[test]
    fn inventory_lock_upgrade_and_l2_progressive_unlock_work() {
        let mut engine = GameEngine::new(0);
        let initial_actions: Vec<String> = engine
            .drawer_quick()
            .quick_actions
            .into_iter()
            .map(|a| a.id)
            .collect();
        assert_eq!(
            initial_actions,
            vec!["harvest_all", "irrigate_all", "sell_warehouse"]
        );

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(1_800_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(2_400_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        let inv = engine.inventory_panel();
        let first_id = inv.items[0].item_id.clone();
        assert!(engine
            .apply_command(GameCommand::ToggleItemLock {
                item_id: first_id.clone()
            })
            .ok);
        let sell_locked = engine.apply_command(GameCommand::SellItem {
            item_id: first_id.clone(),
            amount: 0,
        });
        assert!(!sell_locked.ok);
        assert!(engine
            .apply_command(GameCommand::ToggleItemLock { item_id: first_id })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SellAll { category: None })
            .ok);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(1_000.0));
        assert!(engine.apply_command(GameCommand::UpgradeWarehouse).ok);
        assert_eq!(engine.inventory_panel().capacity, 400);

        let progressed_actions: Vec<String> = engine
            .drawer_quick()
            .quick_actions
            .into_iter()
            .map(|a| a.id)
            .collect();
        assert!(progressed_actions.contains(&"claim_all_tasks".to_string()));
        assert!(progressed_actions.contains(&"open_bottle".to_string()));
    }

    #[test]
    fn offline_48h_performance_under_250ms() {
        let mut engine = GameEngine::new(0);
        let start = std::time::Instant::now();
        engine.tick(48 * 3600 * 1000);
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 250,
            "48h offline simulation took too long: {elapsed:?}"
        );
    }

    #[test]
    fn balance_14_day_curve_stays_within_target_band() {
        let mut engine = GameEngine::new(0);
        let mut now_ms: i64 = 0;
        let mut day1_techs = 0usize;

        for day in 1..=14 {
            for _ in 0..8 {
                engine.apply_command(GameCommand::UpgradeHousing);
                engine.apply_command(GameCommand::FillWorkforce {
                    node_id: "farming".into(),
                });
                engine.apply_command(GameCommand::PulseFocus { active_secs: 60.0 });
                now_ms += 3_600 * 1000;
                engine.tick(now_ms);
                engine.apply_command(GameCommand::HarvestAll {
                    node_group: "farming".into(),
                });
                engine.apply_command(GameCommand::SellAll { category: None });
                engine.apply_command(GameCommand::IrrigateAll);
                engine.apply_command(GameCommand::OpenBottle);
                for t in engine.progression_panel().tasks {
                    if t.claimable {
                        engine.apply_command(GameCommand::ClaimTask { task_id: t.task_id });
                    }
                }
                if engine.farming_panel().can_unlock_more {
                    engine.apply_command(GameCommand::UnlockPlot);
                }
                engine.apply_command(GameCommand::ReclaimIdleWorkforce);
                if engine.farming_panel().reclaim_active.is_some() {
                    engine.apply_command(GameCommand::FillWorkforce {
                        node_id: "reclaim".into(),
                    });
                }
                engine.apply_command(GameCommand::FillWorkforce {
                    node_id: "farming".into(),
                });
                for s in engine.fishing_panel().spots {
                    if !s.unlocked {
                        engine.apply_command(GameCommand::SelectFishingSpot { spot_id: s.id });
                    }
                }
                for tech in engine.progression_panel().techs {
                    if !tech.unlocked {
                        engine.apply_command(GameCommand::UnlockTech { tech_id: tech.id });
                    }
                }
            }
            now_ms += 16 * 3_600 * 1000;
            engine.tick(now_ms);
            engine.apply_command(GameCommand::ConsumeOfflineFlux { secs: 1800.0 });
            if day == 1 {
                day1_techs = engine.progression_panel().unlocked_tech_count;
            }
        }

        let prog = engine.progression_panel();
        let rate = engine.current_rate_f64();
        assert!(day1_techs < 80, "Day 1 should not finish all 80 techs: {day1_techs}");
        assert!(rate.is_finite() && rate >= 500.0 && rate <= 500_000.0, "unexpected Day 14 rate: {rate}");
        assert!(prog.mastery_global_level >= 5 && prog.mastery_global_level <= 95, "unexpected mastery lv: {}", prog.mastery_global_level);
    }

    #[test]
    fn drawer_quick_caps_events_at_five() {
        let mut engine = GameEngine::new(1_000);
        for _ in 0..7 {
            engine.apply_command(GameCommand::HarvestAll {
                node_group: "farming".into(),
            });
        }
        engine.apply_command(GameCommand::ToggleAutoReplant);
        engine.apply_command(GameCommand::ActivateFocusOverdrive);
        let drawer = engine.drawer_quick();
        assert_eq!(drawer.recent_events.len(), 5);
        assert!(!drawer.auto_replant);
        assert_eq!(drawer.hud.focus_pct, 100);
    }

    #[test]
    fn m1_land_tier_intercrop_weather_defense_and_insects_work() {
        let mut engine = GameEngine::new(0);
        assert_eq!(engine.farming_panel().catalog.len(), 42);
        assert_eq!(engine.ecology_panel().total_count, 40);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(7_200_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });

        // Build weather defense & upgrade plot 1 tier to 熟地, then enable 稻田养鱼
        assert!(engine
            .apply_command(GameCommand::BuildWeatherDefense {
                defense_id: "reservoir".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::UpgradePlotTier { plot_id: 1 })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetIntercrop {
                plot_id: 1,
                intercrop: "rice_fish".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ApplyGreenManure { plot_id: 1 })
            .ok);

        engine.tick(7_800_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(engine.ecology_panel().rice_fish_harvests >= 1);
    }

    #[test]
    fn m2_baits_foraging_and_companions_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        assert_eq!(engine.fishing_panel().spots.len(), 7);
        assert_eq!(engine.fishing_panel().total_fish_count, 64);
        assert_eq!(engine.fishing_panel().baits.len(), 10);
        assert_eq!(engine.foraging_panel().zones.len(), 6);
        assert_eq!(engine.foraging_panel().total_item_count, 54);
        assert_eq!(engine.companions_panel().companions.len(), 3);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(600_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "foraging".into(),
        });
        engine.tick(1_200_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(5_000.0));

        assert!(engine
            .apply_command(GameCommand::ApplyBait {
                bait_id: "corn_mash".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::UnlockCompanion {
                companion_id: "farm_dog".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::FeedCompanion {
                companion_id: "farm_dog".into(),
            })
            .ok);
        assert!(engine.foraging_panel().total_forages > 0);
        assert_eq!(engine.companions_panel().companions[0].level, 2);
    }

    #[test]
    fn m3_tools_totems_and_tea_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        let craft0 = engine.craft_panel();
        assert_eq!(craft0.tools.tools.len(), 6);
        assert_eq!(craft0.totem_grid.totems.len(), 12);
        assert_eq!(craft0.tea.teas.len(), 16);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(7_200_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        engine.apply_command(GameCommand::SellAll { category: None });
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "forging".into(),
        });

        assert!(engine
            .apply_command(GameCommand::UpgradeTool {
                tool_id: "hoe".into(),
            })
            .ok);
        engine.tick(7_350_000); // finish 120s forge queue
        assert_eq!(engine.craft_panel().tools.tools[0].tier, 1);
        assert!(engine
            .apply_command(GameCommand::ReforgeTool {
                tool_id: "hoe".into(),
            })
            .ok);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(5_000.0));
        assert!(engine
            .apply_command(GameCommand::UnlockTotem {
                totem_id: "sun_totem".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::PlaceTotem {
                slot: 4,
                totem_id: Some("sun_totem".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BrewTea {
                tea_id: "calm_offline_tea".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BrewTea {
                tea_id: "green_tea".into(),
            })
            .ok);
        let craft1 = engine.craft_panel();
        assert_eq!(craft1.tea.active_tea_name.as_deref(), Some("安神离线茶"));
        assert_eq!(craft1.tea.second_tea_name.as_deref(), Some("清心绿茶"));

        assert!(engine.apply_command(GameCommand::BuildInsectTrap).ok);
        engine.tick(4_500_000);
        if let Some(first_ins) = engine
            .ecology_panel()
            .insects
            .into_iter()
            .find(|i| i.discovered)
        {
            assert!(engine
                .apply_command(GameCommand::EquipInsectAura {
                    slot: 0,
                    insect_id: Some(first_ins.id),
                })
                .ok);
        }
    }

    #[test]
    fn m4_genetics_bonsai_and_events_work_end_to_end() {
        let mut engine = GameEngine::new(0);
        let wonder0 = engine.wonder_panel();
        assert_eq!(wonder0.genetics.genes.len(), 24);

        assert!(engine
            .apply_command(GameCommand::StartBreeding {
                parent_a: "wheat".into(),
                parent_b: "soybean".into(),
            })
            .ok);
        // 0 workers on breeding: progress remains 0.
        engine.tick(300_000);
        assert_eq!(engine.wonder_panel().genetics.progress_pct, 0);

        // Allocate 1 worker to breeding -> completes breeding after ticking.
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "breeding".into(),
                delta: 1,
            })
            .ok);
        engine.tick(1_000_000);
        assert!(engine.apply_command(GameCommand::ClaimBreeding).ok);
        assert_eq!(engine.wonder_panel().genetics.unlocked_count, 1);

        assert!(engine
            .apply_command(GameCommand::PlaceWeatherGuess {
                weather_kind: "hint".into(),
            })
            .ok);
        assert!(engine.wonder_panel().events.guessed_weather_name.is_some());

        // 3-slot pure companionship bonsai (free nurture, 0 coin cost)
        assert_eq!(engine.wonder_panel().bonsai.slots.len(), 3);
        assert_eq!(engine.wonder_panel().bonsai.nurture_cost, 0);
        assert!(engine.apply_command(GameCommand::NurtureBonsai).ok);

        // Tree grafting
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(20_000.0));
        assert!(engine
            .apply_command(GameCommand::GraftTrees {
                tree_a: "apple_tree".into(),
                tree_b: "peach_tree".into(),
            })
            .ok);
        assert_eq!(engine.wonder_panel().genetics.grafts.len(), 1);

        // Clue reveal & overflow conversion
        engine.compendium_state.add_clue("clue_farm", 1);
        assert!(engine
            .apply_command(GameCommand::UseClue {
                clue_id: "clue_farm".into(),
            })
            .ok);
        assert!(engine.compendium_endgame_panel().compendium.hinted_total >= 1);
    }

    #[test]
    fn m5_inspirations_milestones_compendium_and_festival_work() {
        let mut engine = GameEngine::new(0);
        assert_eq!(engine.tech_panel().total_tech_count, 80);
        assert_eq!(engine.tech_panel().inspirations.len(), 20);
        assert_eq!(engine.tasks_panel().milestones.len(), 8);
        assert_eq!(engine.tasks_panel().total_milestones_count, 80);
        assert_eq!(engine.compendium_endgame_panel().compendium.total_entries, 264);

        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "farming".into(),
        });
        engine.tick(1_800_000);
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        engine.apply_command(GameCommand::FillWorkforce {
            node_id: "fishing".into(),
        });
        engine.tick(2_400_000);
        engine.apply_command(GameCommand::HarvestAll {
            node_group: "farming".into(),
        });
        assert!(engine
            .tech_panel()
            .inspirations
            .iter()
            .any(|i| i.id == "insp_first_harvest" && i.unlocked));
        assert!(engine.apply_command(GameCommand::ClaimAllMilestones).ok);
    }

    #[test]
    fn all_six_era1_config_files_exist_and_parse() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("configs");
        let files = [
            "e1_population_housing.json",
            "e1_crops_trees.json",
            "e1_fishing.json",
            "e1_foraging_pets.json",
            "e1_tools_totems_tea.json",
            "e1_tasks_events.json",
            "e1_tech_compendium.json",
        ];
        for f in files {
            let text = std::fs::read_to_string(root.join(f))
                .unwrap_or_else(|e| panic!("missing config {f}: {e}"));
            let parsed: serde_json::Value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("invalid json {f}: {e}"));
            assert!(parsed.is_object(), "{f} must be a JSON object");
        }
    }

    #[test]
    fn focus_buffer_condensation_and_four_workflow_interfaces() {
        let mut engine = GameEngine::new(100_000);

        // Pulse focus to 100% (500s * 0.20 = 100%) and verify 1-minute buffer prevents decay.
        engine.apply_command(GameCommand::PulseFocus { active_secs: 500.0 });
        assert_eq!(engine.hud_summary().focus_pct, 100);

        // Step 40s (< 60s buffer): focus stays 100% and condenses workflow energy.
        engine.tick(140_000);
        let hud1 = engine.hud_summary();
        assert_eq!(hud1.focus_pct, 100);
        assert!(hud1.workflow_energy >= 1);

        // Advance another 140s (total 180s idle: 60s buffer + 120s gentle decay at -3%/min -> 94%).
        engine.tick(280_000);
        let hud2 = engine.hud_summary();
        assert_eq!(hud2.focus_pct, 94, "expected gentle decay to 94, got {}", hud2.focus_pct);

        // Test 10-energy free tool reforge & 15-energy full tool enchant & 20-energy overdrive.
        for i in 1..=35 {
            engine.apply_command(GameCommand::PulseFocus { active_secs: 500.0 });
            engine.tick(280_000 + i * 120_000);
        }
        assert_eq!(engine.hud_summary().workflow_energy, 100);

        assert!(engine
            .apply_command(GameCommand::FocusReforgeTool {
                tool_id: "hoe".into()
            })
            .ok);
        assert!(engine.apply_command(GameCommand::FocusEnchantTools).ok);
        assert!(engine.drawer_quick().tool_enchant_secs > 0);
        assert!(engine.apply_command(GameCommand::ActivateFocusOverdrive).ok);
        assert!(engine.hud_summary().overdrive_secs > 0);
    }

    #[test]
    fn workforce_allocation_and_housing_upgrade_work_in_engine() {
        let mut engine = GameEngine::new(100_000);
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(2_000.0));

        assert_eq!(engine.hud_summary().workforce_capacity, 1);
        assert_eq!(engine.hud_summary().workforce_idle, 1);

        assert!(engine.apply_command(GameCommand::UpgradeHousing).ok);
        assert_eq!(engine.hud_summary().workforce_capacity, 2);

        assert!(engine
            .apply_command(GameCommand::FillWorkforce {
                node_id: "farming".into()
            })
            .ok);
        assert_eq!(engine.hud_summary().workforce_allocated, 2);
        assert_eq!(engine.hud_summary().workforce_idle, 0);

        assert!(engine.apply_command(GameCommand::ReclaimIdleWorkforce).ok);
        assert_eq!(engine.hud_summary().workforce_allocated, 0);
        assert_eq!(engine.hud_summary().workforce_idle, 2);
    }

    #[test]
    fn reclaim_pause_resumes_with_progress_irrigation_and_seeds_work() {
        let mut engine = GameEngine::new(0);
        engine.plots.push(PlotState {
            plot_id: 2,
            ..PlotState::default()
        });
        engine.plots.push(PlotState {
            plot_id: 3,
            ..PlotState::default()
        });
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(10_000_000.0));

        // Start reclaiming plot #4 (300s base, 1 worker auto-assigned)
        assert!(engine.apply_command(GameCommand::UnlockPlot).ok);
        engine.tick(150_000);
        let mid_pct = engine
            .farming_panel()
            .reclaim_active
            .expect("reclaim in progress")
            .progress_pct;
        assert!(mid_pct >= 45 && mid_pct < 100);

        // Withdraw worker -> progress pauses without losing elapsed time
        assert!(engine.apply_command(GameCommand::ReclaimIdleWorkforce).ok);
        engine.tick(250_000);
        assert_eq!(
            engine.farming_panel().reclaim_active.unwrap().progress_pct,
            mid_pct
        );

        // Re-assign worker -> completes plot #4
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "reclaim".into(),
                delta: 1
            })
            .ok);
        engine.tick(450_000);
        assert_eq!(engine.farming_panel().plots.len(), 4);

        // Upgrade irrigation to water well (tier 1) -> keeps moisture >= 65%
        assert!(engine.apply_command(GameCommand::UpgradeIrrigation).ok);
        assert_eq!(engine.farming_panel().irrigation_tier, 1);

        // Free radish seed fallback & market buy seed
        assert!(engine
            .apply_command(GameCommand::BuySeed {
                crop_id: "radish".into(),
                qty: 5
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuySeed {
                crop_id: "apple_tree".into(),
                qty: 2
            })
            .ok);
        assert_eq!(engine.inventory_panel().sapling_stock, 3);
    }

    #[test]
    fn fishing_and_foraging_require_allocated_workforce() {
        let mut engine = GameEngine::new(0);
        // 0 workers allocated to fishing/foraging: ticking 600s produces no progress or drops.
        engine.tick(600_000);
        assert_eq!(engine.fishing_panel().total_catches, 0);
        assert_eq!(engine.fishing_panel().cast_progress_pct, 0);
        assert_eq!(engine.foraging_panel().total_forages, 0);
        assert_eq!(engine.foraging_panel().progress_pct, 0);

        // Allocate 1 worker to fishing -> advances & catches fish.
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "fishing".into(),
                delta: 1,
            })
            .ok);
        engine.tick(1_200_000);
        assert!(engine.fishing_panel().total_catches > 0);
        assert_eq!(engine.foraging_panel().total_forages, 0);

        // Reclaim & allocate 1 worker to foraging -> advances & gathers items.
        engine.apply_command(GameCommand::ReclaimIdleWorkforce);
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "foraging".into(),
                delta: 1,
            })
            .ok);
        engine.tick(1_800_000);
        assert!(engine.foraging_panel().total_forages > 0);
    }

    #[test]
    fn harvest_plot_and_progressive_tabs_work() {
        let mut engine = GameEngine::new(0);
        let d0 = engine.drawer_quick();
        assert_eq!(d0.unlocked_tabs, vec!["farming", "inventory", "compendium"]);
        assert!(d0
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("任务旅人与竞猜")));
        assert!(!d0.era1_unlock_roadmap.is_empty());

        // Fresh save has 1 starter plot (#1). Reclaim plot #2 (30 coins, 30s) to test per-plot harvest.
        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(200.0));
        assert!(engine.apply_command(GameCommand::UnlockPlot).ok);
        assert!(engine
            .apply_command(GameCommand::FillWorkforce {
                node_id: "reclaim".into(),
            })
            .ok);
        engine.tick(300_000);
        let farm0 = engine.farming_panel();
        assert_eq!(farm0.plots.len(), 2);
        assert!(farm0.plots[0].ready_count > 0);
        assert!(farm0.plots[1].ready_count > 0);

        // Harvest only plot #1; plot #2 remains ready.
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 1 }).ok);
        let farm1 = engine.farming_panel();
        assert_eq!(farm1.plots[0].ready_count, 0);
        assert!(farm1.plots[1].ready_count > 0);

        // Section 2.5 AND-lock: 1 harvest keeps "tasks" locked until total_harvests >= 15.
        let d1 = engine.drawer_quick();
        assert!(!d1.unlocked_tabs.contains(&"tasks".to_string()));
        assert!(d1
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("任务旅人与竞猜") && h.contains("1/15")));
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 2 }).ok);
        engine.total_harvests = 15;
        let d2 = engine.drawer_quick();
        assert!(d2.unlocked_tabs.contains(&"tasks".to_string()));
        assert!(!d2.unlocked_tabs.contains(&"fishing".to_string()));
        assert!(d2
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("溪畔垂钓")));
        engine.workforce.total_capacity = 2;
        engine.lifetime_coins_earned = 500.0;
        let d2b = engine.drawer_quick();
        assert!(!d2b.unlocked_tabs.contains(&"fishing".to_string()));
        engine.lifetime_coins_earned = 2_500.0;
        let d3 = engine.drawer_quick();
        assert!(d3.unlocked_tabs.contains(&"fishing".to_string()));
        assert!(d3
            .next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("农学科技")));
    }

    #[test]
    fn farming_workforce_tending_and_auto_harvest_work() {
        let mut engine = GameEngine::new(0);
        // Add plots #2 and #3 so 1 worker tends 2 plots and leaves #3 untended.
        engine.plots.push(PlotState {
            plot_id: 2,
            ..PlotState::default()
        });
        engine.plots.push(PlotState {
            plot_id: 3,
            ..PlotState::default()
        });
        // 0 workers on farming: plots grow 1 cycle and stop at ready_count == 1 waiting for manual harvest.
        engine.tick(300_000);
        let f0 = engine.farming_panel();
        assert_eq!(f0.tend_capacity, 0);
        assert_eq!(f0.tended_plots_count, 0);
        for p in &f0.plots {
            assert_eq!(p.ready_count, 1);
            assert_eq!(p.progress_pct, 0);
            assert!(!p.tended);
        }

        // Manual harvest works instantly with 0 workers and resets only plot #1.
        assert!(engine.apply_command(GameCommand::HarvestPlot { plot_id: 1 }).ok);
        assert_eq!(engine.farming_panel().plots[0].ready_count, 0);
        assert_eq!(engine.farming_panel().plots[1].ready_count, 1);

        // Allocate 1 worker to farming -> tends 2 plots (#1 & #2) and auto-harvests them over time.
        assert!(engine
            .apply_command(GameCommand::AllocateWorkforce {
                node_id: "farming".into(),
                delta: 1,
            })
            .ok);
        let f1 = engine.farming_panel();
        assert_eq!(f1.tend_capacity, 2);
        assert_eq!(f1.tended_plots_count, 2);
        assert!(f1.plots[0].tended && f1.plots[1].tended && !f1.plots[2].tended);

        let used_before = engine.inventory_panel().used_count;
        engine.tick(600_000);
        assert!(engine.inventory_panel().used_count > used_before);
        // Plot #3 remains untended and capped at ready_count == 1.
        assert_eq!(engine.farming_panel().plots[2].ready_count, 1);
    }

    #[test]
    fn early_travelers_gated_and_progressive_milestones_and_tech_prereqs_work() {
        let mut engine = GameEngine::new(0);
        // Travelers must NOT spawn before "tasks" tab is unlocked.
        engine.tick(3_600_000);
        assert!(engine.events_state.pending_traveler.is_none());
        assert!(!engine
            .drawer_quick()
            .quick_actions
            .iter()
            .any(|a| a.id == "resolve_traveler"));

        // Fresh rolling tasks never roll fishing or tech before unlocked.
        for t in &engine.active_tasks {
            assert!(!matches!(
                t.kind,
                MiniTaskKind::FishCount | MiniTaskKind::OpenBottleCount | MiniTaskKind::UnlockTechCount
            ));
        }

        // Progressive milestones: 8 metric chains => initially 8 visible (tier 1 only), total 80.
        let tp = engine.tasks_panel();
        assert_eq!(tp.total_milestones_count, 80);
        assert_eq!(tp.milestones.len(), 8);
        assert!(tp.milestones.iter().all(|m| m.id.ends_with("_1")));

        // Progressive techs: t_farm_2 hidden until t_farm_1 is unlocked, and cannot bypass prereq.
        let tech0 = engine.tech_panel();
        assert!(tech0.techs.iter().any(|t| t.id == "t_farm_1"));
        assert!(!tech0.techs.iter().any(|t| t.id == "t_farm_2"));
        assert!(!engine
            .apply_command(GameCommand::UnlockTech {
                tech_id: "t_farm_2".into(),
            })
            .ok);

        engine
            .resources
            .insert("coin".into(), BigNumber::from_f64(10_000.0));
        let base_before = engine.stats.evaluate("farming", 10.0);
        assert!(engine
            .apply_command(GameCommand::UnlockTech {
                tech_id: "t_farm_1".into(),
            })
            .ok);
        assert!(engine.tech_panel().techs.iter().any(|t| t.id == "t_farm_2"));
        assert!(engine
            .apply_command(GameCommand::UnlockTech {
                tech_id: "t_farm_2".into(),
            })
            .ok);
        // Additive stacking: +30% + 45% = +75% => 10.0 * 1.75 = 17.5
        let base_after = engine.stats.evaluate("farming", 10.0);
        assert!((base_after - base_before * 1.75).abs() < 1e-6);

        // Acyclic unlock order: craft unlocks before foraging (which needs stone hoe from craft).
        let roadmap = engine.era1_unlock_roadmap();
        let craft_idx = roadmap.iter().position(|r| r.tab_id == "craft").unwrap();
        let forage_idx = roadmap.iter().position(|r| r.tab_id == "foraging").unwrap();
        assert!(craft_idx < forage_idx);
    }

    #[test]
    fn offline_digest_triggers_at_15m_with_era_highlights_and_dismiss() {
        let mut engine = GameEngine::new(0);
        // 5 minutes (< 15m): macro report generated, but show_digest == false
        let r_short = engine.tick(300_000).expect("5m offline report");
        assert!(!r_short.show_digest);
        assert!(engine.hud_summary().offline_digest_pending_label.is_none());

        // 16 hours (>= 15m): show_digest == true with highlights & pending label
        let r_long = engine.tick(300_000 + 16 * 3600 * 1000).expect("16h offline report");
        assert!(r_long.show_digest);
        assert!(!r_long.highlights.is_empty());
        assert_eq!(r_long.era_label, "时代 1·荒野农耕");
        assert!(engine
            .hud_summary()
            .offline_digest_pending_label
            .as_deref()
            .is_some_and(|s| s.contains("16h")));

        // Dismiss clears pending digest
        assert!(engine.apply_command(GameCommand::DismissOfflineDigest).ok);
        assert!(engine.hud_summary().offline_digest_pending_label.is_none());
        assert!(!engine.drawer_quick().last_offline_report.unwrap().show_digest);
    }

    #[test]
    fn heirloom_seal_lineage_resonance_and_chronicle_work() {
        let mut engine = GameEngine::new(10_000);
        // Not eligible before bonsai stage 4
        assert!(!engine
            .apply_command(GameCommand::SealHeirloom {
                slot_id: "e1_bonsai".into(),
                custom_name: "加班小松".into(),
            })
            .ok);

        // Make bonsai & companion eligible, seal e1_bonsai
        engine.bonsai.stage = 4;
        engine.companions_state.companions[0].unlocked = true;
        assert!(engine
            .apply_command(GameCommand::SealHeirloom {
                slot_id: "e1_bonsai".into(),
                custom_name: "加班小松".into(),
            })
            .ok);

        // Rename companion lineage
        assert!(engine
            .apply_command(GameCommand::RenameCompanionLineage {
                companion_id: "dog".into(),
                family_name: "阿财".into(),
            })
            .ok);

        // Advance to Era 2 -> Era 1 heirloom gives +25 manor comfort, lineage advances to gen 2
        engine.endgame.festival_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        assert!(engine.era2_manor_panel().comfort_total >= 25);

        let hc2 = engine.heirloom_chronicle_panel();
        assert_eq!(hc2.slots.len(), 24);
        assert_eq!(hc2.manor_comfort_bonus, 25);
        assert_eq!(
            hc2.lineages
                .iter()
                .find(|l| l.companion_id == "dog")
                .map(|l| (l.family_name.as_str(), l.generation)),
            Some(("阿财", 2))
        );

        // Seal e2_vintage_168h -> activates 《时间的朋友》 (+5% warm bonus)
        engine.era2.cellar.legendary_uncorked = 1;
        assert!(engine
            .apply_command(GameCommand::SealHeirloom {
                slot_id: "e2_vintage_168h".into(),
                custom_name: "周一救命冰酒".into(),
            })
            .ok);
        let hc3 = engine.heirloom_chronicle_panel();
        assert_eq!(hc3.active_resonance_count, 1);
        assert_eq!(hc3.warm_bonus_pct, 5);
        assert!(hc3.chronicles.len() >= 3);

        // Backward compat: JSON without P1 fields deserializes cleanly
        let full_snap = engine.export_snapshot();
        let mut json_val = serde_json::to_value(&full_snap).unwrap();
        let obj = json_val.as_object_mut().unwrap();
        obj.remove("heirlooms");
        obj.remove("chronicles");
        obj.remove("companion_lineages");
        let parsed: SaveSnapshot = serde_json::from_value(json_val).unwrap();
        let restored = GameEngine::from_snapshot(parsed).unwrap();
        assert_eq!(restored.heirloom_chronicle_panel().lineages.len(), 3);
    }

    #[test]
    fn focus_three_stage_inertia_and_pomodoro_steady_state() {
        let mut engine = GameEngine::new(0);
        engine.apply_command(GameCommand::PulseFocus { active_secs: 600.0 });
        assert!((engine.focus_energy - 100.0).abs() < 1e-6);
        assert_eq!(engine.hud_summary().focus_inertia_phase, "buffer");

        // 0-60s: 0%/min decay
        engine.step(60.0);
        assert!((engine.focus_energy - 100.0).abs() < 1e-6);
        assert_eq!(engine.hud_summary().focus_inertia_phase, "buffer");

        // 60-300s (4 minutes): -3%/min -> 88% remaining, still >= 70% flow tier
        engine.step(240.0);
        assert!((engine.focus_energy - 88.0).abs() < 1e-6);
        assert_eq!(engine.hud_summary().focus_inertia_phase, "gentle_decay");
        assert!(engine.focus_energy >= 70.0);

        // >300s: -12%/min fast decay
        engine.step(60.0);
        assert!((engine.focus_energy - 76.0).abs() < 1e-6);
        assert_eq!(engine.hud_summary().focus_inertia_phase, "fast_decay");

        // Pomodoro mode holds 75% steady state and 1.0x workflow energy condensation
        engine.focus_energy = 10.0;
        engine.workflow_energy = 0.0;
        engine.apply_command(GameCommand::SetFocusSensorMode {
            mode: FocusSensorMode::Pomodoro,
        });
        assert!((engine.focus_energy - 75.0).abs() < 1e-6);
        assert_eq!(engine.hud_summary().focus_inertia_phase, "pomodoro");
        engine.step(60.0);
        assert!((engine.focus_energy - 75.0).abs() < 1e-6);
        assert!((engine.workflow_energy - 2.0).abs() < 1e-6);
    }

