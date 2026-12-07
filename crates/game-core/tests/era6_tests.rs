#![allow(unused_imports)]
use game_core::*;
use game_core::bignum::BigNumber;
use game_core::command::*;
use game_core::era2::*;
use game_core::era3::*;
use game_core::era4::*;
use game_core::era5::*;
use game_core::era6::*;
use game_core::progression::{ActiveTaskState, MiniTaskKind};
use game_core::snapshot::SaveSnapshot;

    #[test]
    fn e6_enter_gate_starting_credits_isolation_and_save_compat() {
        let mut engine = GameEngine::new(15_000);

        // Cannot enter Era 6 before Era 5 electrification charter is completed
        let blocked = engine.apply_command(GameCommand::EnterEra6);
        assert!(!blocked.ok);

        engine.era5.unlocked = true;
        engine.era5.add_starting_pounds(5_000_000.0);
        engine.era5.progression.electrification_charter_completed = true;

        let res = engine.apply_command(GameCommand::EnterEra6);
        assert!(res.ok);
        assert!(engine.era6.unlocked);
        // 5,000,000 / 1000 = 5,000 starting credits (capped at 10,000)
        assert_eq!(engine.era6.global_credits.to_f64_clamped(), 5_000.0);
        // Starting credits MUST NOT count toward era6_total_credits_earned
        assert_eq!(
            engine.era6.era6_total_credits_earned.to_f64_clamped(),
            0.0
        );
        assert_eq!(engine.era6.workforce.total_capacity, 100);
        assert!(engine.chronicles.iter().any(|c| c.era == 6));

        // Backward compatibility: a v0.6.0-like JSON snapshot without `era6` field deserializes cleanly
        let snap = engine.export_snapshot();
        let mut val = serde_json::to_value(&snap).unwrap();
        val.as_object_mut().unwrap().remove("era6");
        let legacy_snap: SaveSnapshot = serde_json::from_value(val).unwrap();
        assert!(!legacy_snap.era6.unlocked);
        assert_eq!(legacy_snap.era6.workforce.total_capacity, 100);
    }

    #[test]
    fn e6_acyclic_11_tab_dag_and_roadmap() {
        let mut engine = GameEngine::new(16_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);

        // Day 71 initial 3 tabs open
        assert_eq!(
            engine.era6.unlocked_tabs(),
            vec!["grid_fusion", "central_bank", "e6_compendium"]
        );
        let dq = engine.drawer_quick();
        assert_eq!(dq.era6_unlock_roadmap.len(), 8);
        assert!(dq.era6_next_unlock_hint.is_some());

        // Step-by-step AND-gated DAG progression
        engine.era6.unlock_metrics.power_redundancy_pct = 115.0;
        engine.era6.workforce.total_capacity = 180;
        engine.era6.add_credits(80_000.0);
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"compute_scripts".to_string()));

        engine.era6.unlock_metrics.compute_tier = 2;
        engine.era6.unlock_metrics.derivatives_profitable_closes = 3;
        assert!(engine.era6.unlocked_tabs().contains(&"e6_tech".to_string()));

        engine.era6.unlock_metrics.unlocked_techs_count = 12;
        engine.era6.workforce.total_capacity = 400;
        engine.era6.add_credits(600_000.0);
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"reincarnation_challenges".to_string()));

        engine.era6.unlock_metrics.clean_energy_pct = 75.0;
        engine.era6.unlock_metrics.unlocked_techs_count = 24;
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"vertical_farm_genetics".to_string()));

        engine.era6.unlock_metrics.vertical_farm_layers = 20;
        engine.era6.unlock_metrics.super_crops_fused_count = 3;
        engine.era6.workforce.total_capacity = 800;
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"university_frontier".to_string()));

        engine.era6.unlock_metrics.frontier_topics_completed = 4;
        engine.era6.unlock_metrics.zero_carbon_utopia_active = true;
        engine.era6.add_credits(2_500_000.0);
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"council_expedition".to_string()));

        engine.era6.unlock_metrics.covenants_passed_count = 5;
        engine.era6.unlock_metrics.expedition_stage_cleared = 30;
        engine.era6.unlock_metrics.unlocked_techs_count = 55;
        assert!(engine
            .era6
            .unlocked_tabs()
            .contains(&"wonders_spark".to_string()));

        engine.era6.unlock_metrics.compute_tier = 4;
        engine.era6.unlock_metrics.completed_mid_final_wonders_count = 4;
        engine.era6.unlock_metrics.challenges_completed_count = 1;
        assert_eq!(engine.era6.unlocked_tabs().len(), 11);
    }

    #[test]
    fn e6_grid_superconduct_utopia_compute_scripts_and_pulse() {
        let mut engine = GameEngine::new(17_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(50_000_000.0);

        // Apply preset -> 0 idle
        assert!(
            engine
                .apply_command(GameCommand::ApplyEra6WorkforcePreset {
                    preset_id: "energy_compute".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era6.workforce.idle_count(), 0);

        // Plant perennial apple tree in Era 1 plot -> boosts Era 6 carbon sink
        engine.plots[0].crop_id = "apple_tree".to_string();
        assert!(engine.era1_orchard_carbon_units() >= 5);

        assert!(
            engine
                .apply_command(GameCommand::BuildEra6PowerPlant {
                    plant_id: "desert_solar".to_string(),
                })
                .ok
        );
        let gc = engine.era6_grid_compute_panel();
        assert!(gc.superconduct_active);
        assert!(gc.era1_orchard_carbon_sink > 0.0);

        // Advance 10 minutes with focus >= 80% -> Zero Carbon Utopia x2 & 60 Singularity Pulse
        engine.focus_energy = 85.0;
        engine.step(600.0);
        assert!(engine.era6.grid_compute.zero_carbon_utopia_active);
        assert!(engine.era6.singularity_pulse >= 59.0);

        // Use Singularity Pulse operations
        assert!(engine.apply_command(GameCommand::Era6FocusSynchronousWarp).ok);
        assert!(engine.era6.warp_total_secs >= 10_800.0);
    }

    #[test]
    fn e6_m2_central_bank_warehouse_derivatives_and_cycles() {
        let mut engine = GameEngine::new(18_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(500_000.0);

        // Add goods to global warehouse, verify auto-lock reserves 5 and SellAllEra6Overflow sells excess
        engine
            .era6
            .bank_warehouse
            .add_good("sc_01", "永生黄金麦", "super_crop", 5_000.0, 20);
        let earned_before = engine.era6.era6_total_credits_earned.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::SellAllEra6Overflow).ok);
        assert_eq!(engine.era6.bank_warehouse.goods.get("sc_01").copied(), Some(5));
        assert!(engine.era6.era6_total_credits_earned.to_f64_clamped() > earned_before);

        // Set interest rate 8.5% -> treasury compound works; open & close derivative -> principal isolated
        assert!(
            engine
                .apply_command(GameCommand::SetEra6InterestRate { rate_pct: 8.5 })
                .ok
        );
        assert_eq!(engine.era6.bank_warehouse.base_interest_rate_pct, 8.5);

        let earned_before_deriv = engine.era6.era6_total_credits_earned.to_f64_clamped();
        assert!(
            engine
                .apply_command(GameCommand::OpenEra6Derivative {
                    derivative_id: "deriv_nasdaq_tech".to_string(),
                    is_long: true,
                    leverage: 5,
                    margin_credits: 10_000.0,
                    take_profit_pct: None,
                    stop_loss_pct: None,
                })
                .ok
        );
        // Simulate price jump -> close derivative -> principal NOT counted in era6_total_credits_earned
        engine
            .era6
            .bank_warehouse
            .prices
            .insert("deriv_nasdaq_tech".to_string(), 2_200.0);
        assert!(
            engine
                .apply_command(GameCommand::CloseEra6Derivative { position_id: 1 })
                .ok
        );
        assert_eq!(engine.era6.bank_warehouse.profitable_closes, 1);
        let earned_after_deriv = engine.era6.era6_total_credits_earned.to_f64_clamped();
        assert!(earned_after_deriv > earned_before_deriv);
        assert!(earned_after_deriv - earned_before_deriv < 10_000.0);

        // Economic cycle rotates after 600s
        let cycle_before = engine.era6.bank_warehouse.current_cycle_idx;
        engine.step(600.0);
        assert_ne!(engine.era6.bank_warehouse.current_cycle_idx, cycle_before);

        // L2 quick actions expose Era 6 sell initially, and warp once wonders_spark unlocks
        let dq = engine.drawer_quick();
        assert!(dq.quick_actions.iter().any(|a| a.id == "e6_sell_overflow"));
        assert!(!dq.quick_actions.iter().any(|a| a.id == "e6_synchronous_warp"));
        engine.era6.unlock_metrics.covenants_passed_count = 5;
        engine.era6.unlock_metrics.expedition_stage_cleared = 30;
        engine.era6.unlock_metrics.unlocked_techs_count = 55;
        let dq_wonders = engine.drawer_quick();
        assert!(dq_wonders
            .quick_actions
            .iter()
            .any(|a| a.id == "e6_synchronous_warp"));
    }

    #[test]
    fn e6_m2_vertical_farm_gene_fusion_era2_feedback_and_university_matrices() {
        let mut engine = GameEngine::new(19_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(50_000_000.0);

        // Expand vertical farm to 10+ layers
        for _ in 0..10 {
            assert!(engine.apply_command(GameCommand::ExpandEra6VerticalFarm).ok);
        }
        assert_eq!(engine.era6.farm_university.vertical_farm_layers, 10);

        // Fuse a super crop with 4 affixes -> claim -> Era 2 culinary/cellar multiplier becomes x5
        assert_eq!(engine.era6.farm_university.era2_culinary_cellar_multiplier(), 1.0);
        assert!(
            engine
                .apply_command(GameCommand::StartEra6GeneFusion {
                    crop_id: "sc_01".to_string(),
                    affix_ids: vec![
                        "affix_golden_yield".to_string(),
                        "affix_zero_carbon".to_string(),
                        "affix_quantum_growth".to_string(),
                        "affix_era2_synergy".to_string(),
                    ],
                })
                .ok
        );
        engine.step(700.0);
        assert!(engine.apply_command(GameCommand::ClaimEra6GeneFusion).ok);
        assert_eq!(engine.era6.farm_university.era2_culinary_cellar_multiplier(), 5.0);

        // Start & complete bio_genetics frontier topic -> notable level cap breaks Lv.100
        engine.era6.research_points = 50_000.0;
        assert!(
            engine
                .apply_command(GameCommand::StartEra6FrontierTopic {
                    topic_id: "ft_bio_genetics_01".to_string(),
                })
                .ok
        );
        engine.step(8_000.0);
        let fu = engine.era6_farm_university_panel();
        assert!(fu.completed_topics_count >= 1);
        assert!(fu.notable_level_cap > 100);
    }

    #[test]
    fn e6_m3_tier2_reincarnation_challenges_and_parallel_timelines() {
        let mut engine = GameEngine::new(20_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);

        // Populate whitelist items across Eras 1-5
        engine.genetics.unlocked_genes.push("gene_test".to_string());
        engine.era2.livestock.discovered_traits.push("trait_test".to_string());
        engine.era4.prestige.unlocked_blueprint_ids.push("bp_test".to_string());
        engine.era4.prestige.completed_terrain_badges.push("ter_test".to_string());
        engine.era4.notables.notables.insert(
            "notable_e4".to_string(),
            crate::era4::notables::NotableRuntime {
                hired: true,
                stationed: false,
                level: 10,
                exp: 0.0,
                equip_slots: Vec::new(),
            },
        );
        engine.era5.wonders.ensure_initialized();
        engine.era5.wonders.wonders.get_mut("hanging_gardens").unwrap().completed_stages = 10;
        engine.era5.cabinet_diplomacy.hired_notables.push("notable_e5".to_string());

        // Select a challenge and earn enough credits for Tier-2 reincarnation
        // Toggle ch_isolated_island only queues it for the NEXT run (cannot cheese mid-run)
        assert!(
            engine
                .apply_command(GameCommand::ToggleEra6Challenge {
                    challenge_id: "ch_isolated_island".to_string(),
                    selected: true,
                })
                .ok
        );
        assert!(engine
            .era6
            .prestige_timelines
            .pending_next_run_challenges
            .contains(&"ch_isolated_island".to_string()));
        assert!(engine
            .era6
            .prestige_timelines
            .locked_run_challenges
            .is_empty());

        // Execute Tier-2 Reincarnation #1 -> locks ch_isolated_island for run #2
        engine.era6.add_credits(250_000.0);
        let reinc = engine.apply_command(GameCommand::ReincarnateEra6 {
            doctrine_id: "compute_polis".to_string(),
        });
        assert!(reinc.ok);
        assert_eq!(engine.era6.prestige_timelines.reincarnation_count, 1);
        assert!(engine.era6.civilization_genes >= 12);
        assert_eq!(
            engine.era6.prestige_timelines.active_doctrine_id.as_deref(),
            Some("compute_polis")
        );
        assert!(engine
            .era6
            .prestige_timelines
            .locked_run_challenges
            .contains(&"ch_isolated_island".to_string()));

        // Now in run #2, locked ch_isolated_island blocks derivative trading
        engine.era6.add_credits(250_000.0);
        let blocked_deriv = engine.apply_command(GameCommand::OpenEra6Derivative {
            derivative_id: "deriv_nasdaq_tech".to_string(),
            is_long: true,
            leverage: 2,
            margin_credits: 1_000.0,
            take_profit_pct: None,
            stop_loss_pct: None,
        });
        assert!(!blocked_deriv.ok);

        // Execute Tier-2 Reincarnation #2 -> settles locked ch_isolated_island and awards star
        let reinc2 = engine.apply_command(GameCommand::ReincarnateEra6 {
            doctrine_id: "compute_polis".to_string(),
        });
        assert!(reinc2.ok);
        assert_eq!(
            engine
                .era6
                .prestige_timelines
                .challenge_stars
                .get("ch_isolated_island")
                .copied(),
            Some(1)
        );
        // Era 1-5 conventional & Tier-1 prestige reset, whitelist preserved
        assert!(!engine.era4.unlocked);
        assert!(engine.era4.prestige.unlocked_blueprint_ids.is_empty());
        assert!(engine
            .genetics
            .unlocked_genes
            .contains(&"gene_test".to_string()));
        assert!(engine
            .era2
            .livestock
            .discovered_traits
            .contains(&"trait_test".to_string()));
        assert!(engine
            .era4
            .prestige
            .completed_terrain_badges
            .contains(&"ter_test".to_string()));
        assert!(engine
            .era4
            .notables
            .notables
            .contains_key("notable_e4"));
        assert_eq!(
            engine.era5.wonders.wonders.get("hanging_gardens").unwrap().completed_stages,
            10
        );
        assert!(engine
            .era5
            .cabinet_diplomacy
            .hired_notables
            .contains(&"notable_e5".to_string()));

        // Unlock 60-node gene tree node
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra6GeneNode {
                    node_id: "gene_compute_01".to_string(),
                })
                .ok
        );

        // Unlock timelines tab & run parallel sub-timeline + 3h Singularity Pulse warp
        engine.era6.unlock_metrics.compute_tier = 4;
        engine.era6.unlock_metrics.completed_mid_final_wonders_count = 4;
        engine.era6.grid_compute.flops_reserve = 10_000_000.0;
        engine.era6.civilization_genes += 50;
        assert!(
            engine
                .apply_command(GameCommand::StartEra6SubTimeline {
                    slot: 1,
                    doctrine_id: "agri_utopia".to_string(),
                })
                .ok
        );
        engine.step(10.0);
        assert!(engine.era6.prestige_timelines.timelines[0].elapsed_secs >= 10.0);
        engine.era6.add_singularity_pulse(60.0);
        assert!(engine.apply_command(GameCommand::Era6FocusSynchronousWarp).ok);
        assert!(engine.era6.prestige_timelines.timelines[0].elapsed_secs >= 10_810.0);
    }

    #[test]
    fn e6_m4_council_covenants_and_150_stage_expedition() {
        let mut engine = GameEngine::new(21_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(1e10);
        engine.era6.soft_power = 50_000.0;

        // Pass 10 global covenants
        for i in 1..=10 {
            let cid = format!("cov_compute_share_{i:02}");
            assert!(
                engine
                    .apply_command(GameCommand::PassEra6Covenant { covenant_id: cid })
                    .ok
            );
        }
        assert_eq!(engine.era6.council_forces.active_covenant_ids.len(), 10);

        // Recruit defense units, push expedition, and verify zero-loss retreat on insufficient power
        assert!(
            engine
                .apply_command(GameCommand::RecruitEra6DefenseUnit {
                    unit_id: "u_main_battle_tank".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::ToggleEra6ExpeditionPush { enabled: true })
                .ok
        );
        engine.step(25.0);
        assert_eq!(engine.era6.council_forces.max_stage_cleared, 0);
        assert!(engine.era6.council_forces.last_battle_retreated);
        // Unit count is preserved (zero-loss retreat)
        assert_eq!(
            engine
                .era6
                .council_forces
                .unit_counts
                .get("u_main_battle_tank")
                .copied(),
            Some(1)
        );

        // Recruit overwhelming orbital forces + orbital strike -> clear 150 stages & drop multiverse coords
        for _ in 0..400 {
            assert!(
                engine
                    .apply_command(GameCommand::RecruitEra6DefenseUnit {
                        unit_id: "u_orbital_cannon".to_string(),
                    })
                    .ok
            );
        }
        engine.era6.add_singularity_pulse(50.0);
        assert!(engine.apply_command(GameCommand::Era6FocusOrbitalStrike).ok);
        assert!(
            engine
                .apply_command(GameCommand::ToggleEra6ExpeditionPush { enabled: true })
                .ok
        );
        engine.step(3_100.0);
        assert_eq!(engine.era6.council_forces.max_stage_cleared, 150);
        assert!(engine.era6.council_forces.has_multiverse_full_coords);
        assert!(engine.apply_command(GameCommand::CollectEra6ExpeditionRewards).ok);
    }

    #[test]
    fn e6_m5_wonders_spark_tech_compendium_trials_and_endgame() {
        let mut engine = GameEngine::new(22_000);
        engine.era5.unlocked = true;
        engine.era5.progression.electrification_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra6).ok);
        engine.era6.add_starting_credits(1e15);
        engine.era6.research_points = 1e9;
        engine.era6.culture_points = 1e9;
        engine.era6.grid_compute.flops_reserve = 1e9;

        // Tech ladder prerequisite check
        let blocked_t2 = engine.apply_command(GameCommand::UnlockEra6Tech {
            tech_id: "e6t_grid_fusion_02".to_string(),
        });
        assert!(!blocked_t2.ok);
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra6Tech {
                    tech_id: "e6t_grid_fusion_01".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra6Tech {
                    tech_id: "e6t_grid_fusion_02".to_string(),
                })
                .ok
        );

        // Final wonders blocked before mid wonders + 90 expedition + 2000 workforce
        let blocked_final = engine.apply_command(GameCommand::StartEra6WonderStage {
            wonder_id: "large_hadron_collider".to_string(),
        });
        assert!(!blocked_final.ok);

        // Complete mid 3 wonders
        for wid in [
            "world_expo_pavilion",
            "global_free_trade_port",
            "doomsday_seed_gene_vault",
        ] {
            for _ in 0..10 {
                assert!(
                    engine
                        .apply_command(GameCommand::StartEra6WonderStage {
                            wonder_id: wid.to_string(),
                        })
                        .ok
                );
                engine.step(10_000.0);
            }
        }
        assert_eq!(engine.era6.wonders_spark.completed_mid_wonders_count(), 3);

        // Satisfy secondary gate & complete final 3 wonders + Era 5 2 wonders
        engine.era6.workforce.total_capacity = 3_200;
        engine.era6.council_forces.max_stage_cleared = 150;
        engine.era6.council_forces.has_multiverse_full_coords = true;
        engine.era5.wonders.ensure_initialized();
        for w in engine.era5.wonders.wonders.values_mut() {
            w.completed_stages = 10;
        }
        engine.era6.sync_metrics_with_era5_wonders(0, 2);

        for wid in [
            "large_hadron_collider",
            "deep_space_radio_array",
            "human_civilization_museum",
        ] {
            for _ in 0..10 {
                assert!(
                    engine
                        .apply_command(GameCommand::StartEra6WonderStage {
                            wonder_id: wid.to_string(),
                        })
                        .ok
                );
                engine.step(15_000.0);
            }
        }

        // Complete 12-stage Spark Tower
        for _ in 0..12 {
            assert!(engine.apply_command(GameCommand::StartEra6SparkTowerStage).ok);
            engine.step(20_000.0);
        }
        assert!(engine.era6.wonders_spark.spark_tower_completed());

        // Unlock >= 130 techs & >= 2 challenges -> complete Spark Endgame & decode multiverse coords
        for t in &crate::era6::catalog::tech_compendium_catalog().techs {
            if engine.era6.progression.unlocked_techs.len() >= 135 {
                break;
            }
            if !engine.era6.progression.unlocked_techs.contains(&t.id) {
                engine.era6.progression.unlocked_techs.push(t.id.clone());
            }
        }
        engine
            .era6
            .prestige_timelines
            .challenge_stars
            .insert("ch_eternal_winter".to_string(), 1);
        engine
            .era6
            .prestige_timelines
            .challenge_stars
            .insert("ch_isolated_island".to_string(), 1);
        assert!(engine.apply_command(GameCommand::CompleteEra6SparkEndgame).ok);
        assert!(engine.era6.progression.multiverse_endgame_completed);
        assert!(engine.era6.wonders_spark.multiverse_gateway_active);

        // Clue usage & overflow + Trial
        engine
            .era6
            .progression
            .clues
            .insert("clue_quantum_chip".to_string(), 1);
        assert!(
            engine
                .apply_command(GameCommand::UseEra6Clue {
                    clue_id: "clue_quantum_chip".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era6_compendium_panel().hinted_count, 1);

        engine.era6.grid_compute.zero_carbon_utopia_active = true;
        assert!(
            engine
                .apply_command(GameCommand::CompleteEra6Trial {
                    trial_id: "trial_carbon_countdown".to_string(),
                })
                .ok
        );

        // Decode multiverse coordinate via Singularity Pulse
        engine.era6.add_singularity_pulse(50.0);
        assert!(
            engine
                .apply_command(GameCommand::DecodeEra6MultiverseCoord {
                    coord_id: "coord_cultivation".to_string(),
                })
                .ok
        );
    }

    #[test]
    fn e6_heirlooms_and_cross_era_resonances() {
        let mut engine = GameEngine::new(23_000);
        engine.genetics.total_breeds = 1;
        engine.era5.unlocked = true;
        engine.era5.wonders.ensure_initialized();
        engine.era5.wonders.wonders.get_mut("hanging_gardens").unwrap().completed_stages = 10;

        engine.era6.unlocked = true;
        engine
            .era6
            .farm_university
            .fused_super_crops
            .insert("sc_01".to_string(), 1);
        engine.era6.grid_compute.zero_carbon_utopia_active = true;
        engine.era6.wonders_spark.spark_tower.completed_stages = 12;
        engine.era6.council_forces.has_multiverse_full_coords = true;

        // Seal e1_dual_gold_crop + e6_future_crop -> radish_to_tower resonance
        // Seal e5_wonder_stone + e6_spark_tower -> human_stars resonance
        for slot in [
            "e1_dual_gold_crop",
            "e5_wonder_stone",
            "e6_future_crop",
            "e6_zero_carbon",
            "e6_spark_tower",
            "e6_multiverse_dial",
        ] {
            let res = engine.seal_heirloom(slot, "");
            assert!(res.is_ok(), "failed sealing {slot}: {:?}", res);
        }
        assert!(engine.heirlooms.len() >= 6);
    }

    #[test]
    fn e6_r01_challenge_lock_per_run_no_last_second_cheese_and_unified_modifiers() {
        let mut engine = GameEngine::new(2026_0701);
        engine.era6.unlocked = true;
        engine.era6.add_credits(400_000.0);

        let base_preview = engine.era6.prestige_timelines.preview_genes(
            engine.era6.era6_total_credits_earned.to_f64_clamped(),
            0,
            0,
        );

        // Toggle all 6 challenges right before reincarnation -> must NOT inflate current run's preview_genes
        for cid in [
            "ch_eternal_winter",
            "ch_isolated_island",
            "ch_minimal_workshop",
            "ch_harsh_rule",
            "ch_silent_monastery",
            "ch_unification_24h",
        ] {
            let res = engine.apply_command(GameCommand::ToggleEra6Challenge {
                challenge_id: cid.to_string(),
                selected: true,
            });
            assert!(res.ok);
        }
        let after_toggle_preview = engine.era6.prestige_timelines.preview_genes(
            engine.era6.era6_total_credits_earned.to_f64_clamped(),
            0,
            0,
        );
        assert_eq!(base_preview, after_toggle_preview);

        // Reincarnation #1: 0 stars awarded because locked_run_challenges was empty; pending becomes locked
        let r1 = engine.apply_command(GameCommand::ReincarnateEra6 {
            doctrine_id: "agri_utopia".to_string(),
        });
        assert!(r1.ok);
        assert_eq!(engine.era6.prestige_timelines.total_challenge_stars(), 0);
        assert_eq!(engine.era6.prestige_timelines.locked_run_challenges.len(), 6);

        // Verify all 6 unified modifiers are active on run #2
        let mods = engine.era6.prestige_timelines.active_modifiers();
        assert!(mods.eternal_winter);
        assert!(mods.no_commerce);
        assert!(mods.storage_minus_85);
        assert!(mods.morale_cap_80);
        assert!(mods.no_focus_boost);
        assert!(mods.speedrun_24h);
        assert_eq!(mods.effective_focus(95.0), 0.0);
        assert!((mods.storage_cap_mult() - 0.15).abs() < 1e-9);
        assert_eq!(engine.inventory.effective_capacity(mods.storage_cap_mult()), 30);

        // Era 4/5/6 commerce blocked by no_commerce
        engine.era4.unlocked = true;
        engine.era4.add_guild_gold(50_000.0);
        assert!(
            !engine
                .apply_command(GameCommand::Era4BankDepositDemand { amount: 100.0 })
                .ok
        );
        engine.era5.unlocked = true;
        engine.era5.add_pounds(50_000.0);
        assert!(
            !engine
                .apply_command(GameCommand::OpenEra5Futures {
                    contract_id: "fut_cotton".to_string(),
                    is_long: true,
                    leverage: 2,
                    margin_pounds: 500.0,
                    take_profit_pct: None,
                    stop_loss_pct: None,
                })
                .ok
        );

        // Morale cap 80% enforced on tick
        engine.era3.unlocked = true;
        engine.era3.civic.morale_pct = 150.0;
        engine.tick(2026_0701 + 1_000);
        assert!(engine.era3.civic.morale_pct <= 80.0);

        // Backward compatibility: v0.7 JSON with `active_challenges` deserializes into `locked_run_challenges`
        let legacy_json = r#"{"active_challenges":["ch_isolated_island"],"challenge_stars":{}}"#;
        let parsed: game_core::era6::prestige_timelines::PrestigeTimelinesState =
            serde_json::from_str(legacy_json).expect("v0.7 prestige_timelines compat");
        assert!(parsed.has_active_rule("no_commerce"));
        assert!(parsed.pending_next_run_challenges.is_empty());
    }

    #[test]
    fn e6_r03_tier2_reincarnation_preserves_full_era1_to_4_whitelist() {
        let mut engine = GameEngine::new(2026_0703);
        engine.era6.unlocked = true;
        engine.era6.add_credits(200_000.0);

        // Populate Era 1-4 permanent discoveries + run states
        engine.fishing.discovered_fish.push("fish_r03".to_string());
        engine.foraging.discovered_items.push("forage_r03".to_string());
        engine.irrigation_tier = 3;
        engine.era2.kitchen.discovered_dishes.push("dish_r03".to_string());
        engine.era2.crafts.unlocked_dyes.push("dye_r03".to_string());
        engine.era2.livestock.species_mastery.insert("cow".to_string(), 7);
        engine.era2.progression.hinted_entries.push("hint_e2".to_string());
        engine.era3.research.repaired_relics.push("relic_r03".to_string());
        engine.era3.research.fragments_total = 42;
        engine.era4.unlocked = true;
        engine.era4.prestige.completed_terrain_badges.push("ter_r03".to_string());
        engine.era4.prestige.unlocked_blueprint_ids.push("bp_temp".to_string());

        let res = engine.apply_command(GameCommand::ReincarnateEra6 {
            doctrine_id: "agri_utopia".to_string(),
        });
        assert!(res.ok);

        // Run state reset
        assert_eq!(engine.irrigation_tier, 0);
        assert!(!engine.era4.unlocked);
        assert!(engine.era4.prestige.unlocked_blueprint_ids.is_empty());

        // Full Era 1-4 permanent whitelist preserved
        assert!(engine.fishing.discovered_fish.contains(&"fish_r03".to_string()));
        assert!(engine.foraging.discovered_items.contains(&"forage_r03".to_string()));
        assert!(engine.era2.kitchen.discovered_dishes.contains(&"dish_r03".to_string()));
        assert!(engine.era2.crafts.unlocked_dyes.contains(&"dye_r03".to_string()));
        assert_eq!(engine.era2.livestock.species_mastery.get("cow").copied(), Some(7));
        assert!(engine.era2.progression.hinted_entries.contains(&"hint_e2".to_string()));
        assert!(engine.era3.research.repaired_relics.contains(&"relic_r03".to_string()));
        assert_eq!(engine.era3.research.fragments_total, 42);
        assert!(engine.era4.prestige.completed_terrain_badges.contains(&"ter_r03".to_string()));
    }

    #[test]
    fn e6_r04_derivatives_cap_tpsl_validation_and_per_epoch_settlement() {
        use game_core::era6::bank_council_forces::{CentralBankWarehouseState, MAX_OPEN_DERIVATIVES};

        let mut bank = CentralBankWarehouseState::default();
        bank.ensure_initialized();

        // Invalid TP/SL rejected
        assert!(bank
            .open_derivative("deriv_nasdaq_tech", true, 2, 1_000.0, Some(f64::NAN), None, 100_000.0, false)
            .is_err());
        assert!(bank
            .open_derivative("deriv_nasdaq_tech", true, 2, 1_000.0, Some(0.5), None, 100_000.0, false)
            .is_err());
        assert!(bank
            .open_derivative("deriv_nasdaq_tech", true, 2, 1_000.0, Some(1001.0), None, 100_000.0, false)
            .is_err());
        assert!(bank
            .open_derivative("deriv_nasdaq_tech", true, 2, 1_000.0, None, Some(0.5), 100_000.0, false)
            .is_err());
        assert!(bank
            .open_derivative("deriv_nasdaq_tech", true, 2, 1_000.0, None, Some(95.0), 100_000.0, false)
            .is_err());

        // Cap at MAX_OPEN_DERIVATIVES = 12
        for _ in 0..MAX_OPEN_DERIVATIVES {
            assert!(bank
                .open_derivative(
                    "deriv_nasdaq_tech",
                    true,
                    5,
                    1_000.0,
                    Some(10.0),
                    Some(10.0),
                    100_000.0,
                    false
                )
                .is_ok());
        }
        assert!(bank
            .open_derivative(
                "deriv_nasdaq_tech",
                true,
                5,
                1_000.0,
                Some(10.0),
                Some(10.0),
                100_000.0,
                false
            )
            .is_err());

        // Per-epoch settlement on large offline jump (600s = 10 quote epochs) triggers TP/SL inside loop
        let settlement = bank.advance(600.0, 100_000.0, 1_000.0, false);
        assert!(settlement.auto_closed_count > 0);
        assert!(bank.positions.len() < MAX_OPEN_DERIVATIVES);
    }

    #[test]
    fn e6_r02_engine_script_modifies_central_bank_rate_and_wonder_progress() {
        let mut engine = GameEngine::new(2026_0702);
        engine.era6.unlocked = true;
        engine.era6.add_credits(50_000_000.0);
        engine.era6.grid_compute.compute_tier = 4;
        engine.era6.bank_warehouse.ensure_initialized();
        let _ = engine.era6.bank_warehouse.set_base_interest_rate(8.0);
        let _ = engine
            .era6
            .wonders_spark
            .start_wonder_stage("world_expo_pavilion", 1e12, 1.0, false);

        // Configure slot 0 -> set_rate_low_for_build, slot 1 -> wonder_in_progress -> boost_wonder_construction -> calls slot_0
        assert!(engine
            .era6
            .grid_compute
            .configure_script_slot(
                0,
                true,
                "credits_above:1000".into(),
                "set_rate_low_for_build".into(),
                None,
                1,
            )
            .is_ok());
        assert!(engine
            .era6
            .grid_compute
            .configure_script_slot(
                1,
                true,
                "wonder_in_progress".into(),
                "boost_wonder_construction".into(),
                Some("slot_0".into()),
                1,
            )
            .is_ok());

        engine.tick(2026_0702 + 10_000);

        // Central bank interest rate lowered by script
        assert!((engine.era6.bank_warehouse.base_interest_rate_pct - 1.5).abs() < 1e-6);
        // Wonder progress boosted beyond raw 10s
        let w = engine
            .era6
            .wonders_spark
            .wonders
            .get("world_expo_pavilion")
            .unwrap();
        assert!(w.stage_elapsed_secs > 10.0);
        // Panel DTO exposes execution_count
        let panel = engine.era6.grid_compute_panel(0);
        assert_eq!(panel.script_slots[0].execution_count, 40); // 10s / 0.5s = 20 ticks * (root + sub) = 40
        assert_eq!(panel.script_slots[1].execution_count, 20);
    }

    #[test]
    fn e6_n01_wonders_and_spark_tower_exponential_costs() {
        use game_core::era6::catalog::wonders_gateway_catalog;
        use game_core::era6::wonders_spark::WondersSparkState;

        let cat = wonders_gateway_catalog();
        let cost_of = |id: &str| {
            cat.wonders
                .iter()
                .find(|w| w.id == id)
                .unwrap()
                .stage_cost_credits
        };
        assert_eq!(cost_of("world_expo_pavilion"), 1e7);
        assert_eq!(cost_of("global_free_trade_port"), 3e7);
        assert_eq!(cost_of("doomsday_seed_gene_vault"), 8e7);
        assert_eq!(cost_of("large_hadron_collider"), 5e8);
        assert_eq!(cost_of("deep_space_radio_array"), 2e9);
        assert_eq!(cost_of("human_civilization_museum"), 1e10);

        assert_eq!(WondersSparkState::spark_tower_stage_cost(1), 1e10);
        assert_eq!(WondersSparkState::spark_tower_stage_cost(12), 1e14);
        assert!(WondersSparkState::spark_tower_stage_cost(6) > 1e11);

        let mut ws = WondersSparkState::default();
        ws.ensure_initialized();
        let dto = ws.panel_dto(0, 1.0, false);
        assert_eq!(dto.next_stage_cost_credits, Some(1e10));
    }

    #[test]
    fn e6_n02_compendium_softcap_and_world_expo_separate_cap() {
        use game_core::compendium::CompendiumEntryState;
        use game_core::era6::catalog::tech_compendium_catalog;
        use game_core::era6::progression::Era6ProgressionState;

        let mut prog = Era6ProgressionState::default();
        for c in &tech_compendium_catalog().compendium {
            prog.compendium_states
                .insert(c.id.clone(), CompendiumEntryState::Discovered);
        }
        // Strict unified softcap, unaffected by Expo
        let count = tech_compendium_catalog().compendium.len();
        let expected = game_core::bignum::unified_compendium_multiplier(count);
        let base = prog.compendium_multiplier(true, 4000);
        assert!((base - expected).abs() < 1e-9);
        assert!((prog.compendium_multiplier(false, 0) - expected).abs() < 1e-9);

        // World Expo separate multiplier
        assert_eq!(prog.world_expo_multiplier(false, 4000), 1.0);
        assert_eq!(prog.world_expo_multiplier(true, 1999), 1.0);
        assert!((prog.world_expo_multiplier(true, 3000) - 2.5).abs() < 1e-9);
        assert!((prog.world_expo_multiplier(true, 5000) - 2.5).abs() < 1e-9);

        // With 《万国收藏家》 (`e6_insp_16`), cap increases to 3.0x
        prog.unlock_inspiration("e6_insp_16");
        assert!((prog.world_expo_multiplier(true, 5000) - 3.0).abs() < 1e-9);
    }

    #[test]
    fn e6_n03_central_bank_compound_anchored_to_entity_rate() {
        use game_core::era6::bank_council_forces::CentralBankWarehouseState;

        let mut bank = CentralBankWarehouseState::default();
        bank.ensure_initialized();
        bank.set_base_interest_rate(10.0).unwrap();

        // With 0 entity rate, principal is capped at 10_000 floor even with 1e12 credits
        let rate_zero = bank.compound_per_sec(1e12, 0.0, false);
        // With 1e6/s entity rate, principal is capped at 1e6 * 3600 * 4 = 1.44e10
        let rate_1m = bank.compound_per_sec(1e12, 1e6, false);
        assert!(rate_zero > 0.0);
        assert!(rate_1m > rate_zero * 1000.0);
        // Still far below uncapped 1e12 principal
        let rate_100m = bank.compound_per_sec(1e12, 1e8, false);
        assert!(rate_100m > rate_1m);
    }
