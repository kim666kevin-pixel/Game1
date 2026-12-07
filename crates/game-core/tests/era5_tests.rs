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
    fn e5_all_six_config_tables_parse_and_meet_capacity() {
        use crate::era5::catalog::{
            cabinet_diplomacy_catalog, futures_industry_catalog, provinces_railways_catalog,
            tech_compendium_catalog, voyage_frontier_catalog, wonders_governors_catalog,
        };

        let pr = provinces_railways_catalog();
        assert_eq!(pr.provinces.len(), 6);
        let total_specs: usize = pr.provinces.iter().map(|p| p.specialties.len()).sum();
        assert_eq!(total_specs, 60);
        assert_eq!(pr.railways.len(), 12);
        assert_eq!(pr.train_types.len(), 8);
        assert_eq!(pr.imperial_professions.len(), 12);
        assert_eq!(pr.workforce_presets.len(), 4);

        let fi = futures_industry_catalog();
        assert_eq!(fi.futures_contracts.len(), 16);
        assert_eq!(fi.petrochemical_recipes.len(), 32);
        assert_eq!(fi.rare_metal_recipes.len(), 30);
        assert_eq!(fi.ordnance_recipes.len(), 28);
        assert!(fi
            .petrochemical_recipes
            .iter()
            .any(|r| r.id == "synthetic_fertilizer" && r.era1_farm_mult == Some(20.0)));

        let cd = cabinet_diplomacy_catalog();
        assert_eq!(cd.regimes.len(), 4);
        assert_eq!(cd.policies.len(), 48);
        assert_eq!(cd.notables.len(), 24);
        assert_eq!(cd.cabinet_synergies.len(), 20);
        assert_eq!(cd.neighbors.len(), 6);
        assert_eq!(cd.spy_missions.len(), 12);
        assert_eq!(cd.museum_wings.len(), 8);

        let vf = voyage_frontier_catalog();
        assert_eq!(vf.ships.len(), 12);
        assert_eq!(vf.seas.len(), 5);
        assert_eq!(vf.islands.len(), 40);
        assert_eq!(vf.army_units.len(), 12);
        assert_eq!(vf.frontier_theaters.len(), 10);

        let wg = wonders_governors_catalog();
        assert_eq!(wg.megaprojects.len(), 6);
        assert_eq!(wg.wonders.len(), 2);
        assert_eq!(wg.governor_templates.len(), 8);

        let tc = tech_compendium_catalog();
        assert_eq!(tc.techs.len(), 220);
        assert_eq!(tc.inspirations.len(), 40);
        assert_eq!(tc.milestones.len(), 200);
        assert_eq!(tc.clues.len(), 5);
        assert!(tc.compendium.len() >= 650);
        assert_eq!(tc.trials.len(), 3);

        // Verify every tech's prereq_id exists if Some.
        let tech_ids: std::collections::HashSet<&str> =
            tc.techs.iter().map(|t| t.id.as_str()).collect();
        for t in &tc.techs {
            if let Some(pid) = &t.prereq_id {
                assert!(tech_ids.contains(pid.as_str()), "missing prereq {pid}");
            }
        }
    }

    #[test]
    fn e5_enter_gate_starting_pounds_isolation_and_save_compat() {
        let mut engine = GameEngine::new(1_000);
        // Blocked before Era 4 founding expo.
        let blocked = engine.apply_command(GameCommand::EnterEra5);
        assert!(!blocked.ok);

        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        engine.era4.guild_gold = BigNumber::from_f64(25_000_000.0); // 1000:1 -> 25,000, clamped to 10,000

        let res = engine.apply_command(GameCommand::EnterEra5);
        assert!(res.ok);
        assert!(engine.era5.unlocked);
        assert_eq!(
            engine.era5.treasury_pounds.to_f64_clamped().round() as u64,
            10_000
        );
        // Starting pounds MUST NOT count toward era5_total_pounds_earned!
        assert_eq!(engine.era5.era5_total_pounds_earned.to_f64_clamped(), 0.0);
        assert_eq!(engine.era5.workforce.total_capacity, 100); // 50 base + 25 (plains lv1) + 25 (rainforest lv1)

        // Legacy snapshot JSON without `era5` field must deserialize cleanly.
        let mut snap_val = serde_json::to_value(engine.export_snapshot()).unwrap();
        snap_val.as_object_mut().unwrap().remove("era5");
        let legacy_snap: SaveSnapshot = serde_json::from_value(snap_val).unwrap();
        assert!(!legacy_snap.era5.unlocked);
        let restored = GameEngine::from_snapshot(legacy_snap).unwrap();
        assert!(!restored.era5.unlocked);
    }

    #[test]
    fn e5_workforce_presets_zero_idle_and_cap_guard() {
        let mut engine = GameEngine::new(2_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        for preset_id in ["balanced", "heavy_ind", "frontier_war", "research_ocean"] {
            let res = engine.apply_command(GameCommand::ApplyEra5WorkforcePreset {
                preset_id: preset_id.to_string(),
            });
            assert!(res.ok, "preset {preset_id} failed: {}", res.message);
            assert_eq!(
                engine.era5.workforce.idle_count(),
                0,
                "preset {preset_id} left idle workforce"
            );
            assert_eq!(
                engine.era5.workforce.allocated_total(),
                engine.era5.workforce.total_capacity
            );
        }

        // Cannot over-allocate past total capacity.
        let over = engine.apply_command(GameCommand::AllocateEra5Workforce {
            node_id: "prof_great_plains".to_string(),
            delta: 1,
        });
        assert!(!over.ok);
    }

    #[test]
    fn e5_provinces_lifecycle_and_debuff_mitigation() {
        let mut engine = GameEngine::new(3_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        engine.era4.guild_gold = BigNumber::from_f64(10_000_000.0);
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        let panel0 = engine.era5_provinces_panel();
        assert_eq!(panel0.opened_count, 2);
        assert_eq!(panel0.total_count, 6);

        // Desert is gated before plains tier 3 + railway tech.
        assert!(
            !engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "golden_desert".to_string(),
                })
                .ok
        );

        // Upgrade plains to tier 3 & unlock railway tech gate.
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5Province {
                    province_id: "great_plains".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5Province {
                    province_id: "great_plains".to_string(),
                })
                .ok
        );
        engine.era5.unlock_metrics.railway_tech_unlocked = true;
        assert!(
            engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "golden_desert".to_string(),
                })
                .ok
        );

        // Desert has debuff until counter facility is built.
        let before_rate = {
            engine.era5.advance_m1(10.0, 0.0);
            engine.era5.last_pounds_rate_per_sec
        };
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5ProvinceFacility {
                    province_id: "golden_desert".to_string(),
                })
                .ok
        );
        engine.era5.advance_m1(10.0, 85.0);
        let after_rate = engine.era5.last_pounds_rate_per_sec;
        assert!(after_rate > before_rate);
        assert!(engine.era5.executive_energy > 0.0);
        assert!(engine.era5.era5_total_pounds_earned.to_f64_clamped() > 0.0);
    }

    #[test]
    fn e5_acyclic_11_tab_dag_and_roadmap() {
        let mut engine = GameEngine::new(4_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        let tabs0 = engine.era5.unlocked_tabs();
        assert_eq!(tabs0, vec!["provinces", "imperial_warehouse", "e5_compendium"]);
        let roadmap0 = engine.era5.unlock_roadmap();
        assert_eq!(roadmap0.len(), 8);
        assert!(engine.era5.next_unlock_hint().is_some());

        // Step-by-step verify wonders unlocks before ocean_voyage (acyclic §2.5 order).
        engine.era5.add_pounds(2_000_000.0);
        engine.era5.workforce.total_capacity = 400;
        engine.era5.unlock_metrics.great_plains_tier = 3;
        engine.era5.unlock_metrics.rainforest_tier = 2;
        engine.era5.unlock_metrics.heavy_industry_batches = 45;
        engine.era5.unlock_metrics.futures_profitable_closes = 5;
        engine.era5.unlock_metrics.desert_opened = true;
        engine.era5.unlock_metrics.unlocked_techs_count = 30;
        engine.era5.unlock_metrics.railways_built_count = 3;
        engine.era5.unlock_metrics.governors_assigned_count = 2;
        engine.era5.unlock_metrics.ordnance_sets_produced = 25;
        engine.era5.unlock_metrics.frontier_stage_cleared = 35;
        engine.era5.unlock_metrics.active_policy_slots_count = 4;
        engine.era5.unlock_metrics.opened_provinces_count = 4;
        engine.era5.unlock_metrics.polar_opened = true;

        let tabs_mid = engine.era5.unlocked_tabs();
        assert!(tabs_mid.contains(&"wonders".to_string()));
        assert!(!tabs_mid.contains(&"ocean_voyage".to_string()));

        // Complete Canal stage 2 -> Azure -> Museum 2 -> Tech 45 => all 11 tabs unlocked!
        engine.era5.unlock_metrics.azure_opened = true;
        engine.era5.unlock_metrics.museum_wings_displayed = 2;
        engine.era5.unlock_metrics.unlocked_techs_count = 45;
        let tabs_all = engine.era5.unlocked_tabs();
        assert_eq!(tabs_all.len(), 11);
        assert!(engine.era5.next_unlock_hint().is_none());
    }

    #[test]
    fn e5_m2_warehouse_saturation_autolock_and_futures_principal_isolation() {
        let mut engine = GameEngine::new(5_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        engine.era4.guild_gold = BigNumber::from_f64(10_000_000.0);
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);

        // Seed 25 units of gp_winter_wheat in warehouse.
        engine.era5.goods.insert("gp_winter_wheat".to_string(), 25);
        let p0 = engine.era5_futures_warehouse_panel();
        assert!(p0.auto_lock_materials);
        assert_eq!(p0.warehouse_items[0].locked_qty, 5);
        assert_eq!(p0.warehouse_items[0].sellable_qty, 20);

        assert!(engine.apply_command(GameCommand::SellAllEra5Overflow).ok);
        assert_eq!(engine.era5.goods.get("gp_winter_wheat").copied(), Some(5));
        assert!(
            engine
                .era5
                .futures_warehouse
                .saturation_of("gp_winter_wheat")
                < 100
        );

        // Activate insider lock with 35 executive energy -> 0 fees.
        engine.era5.executive_energy = 40.0;
        assert!(
            engine
                .apply_command(GameCommand::Era5FocusFuturesInsiderLock)
                .ok
        );
        assert_eq!(engine.era5.futures_warehouse.insider_lock_secs, 600.0);

        // Open a futures position; earned pounds should still reflect only warehouse sale so far.
        let earned_before = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(
            engine
                .apply_command(GameCommand::OpenEra5Futures {
                    contract_id: "fut_wheat".to_string(),
                    is_long: true,
                    leverage: 3,
                    margin_pounds: 1_000.0,
                    take_profit_pct: None,
                    stop_loss_pct: None,
                })
                .ok
        );
        let pos_id = engine.era5.futures_warehouse.positions[0].id;
        // Simulate price rising +20% and close.
        let entry = engine.era5.futures_warehouse.positions[0].entry_price;
        engine
            .era5
            .futures_warehouse
            .prices
            .insert("fut_wheat".to_string(), entry * 1.20);
        assert!(
            engine
                .apply_command(GameCommand::CloseEra5Futures { position_id: pos_id })
                .ok
        );
        // Profit = 1000 * 3 * 0.20 = 600. Principal (1000) must NOT be added to era5_total_pounds_earned.
        let earned_after = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!((earned_after - earned_before - 600.0).abs() < 1e-3);
        assert_eq!(engine.era5.futures_warehouse.profitable_closes, 1);
    }

    #[test]
    fn e5_m2_heavy_industry_90_recipes_and_era1_fertilizer_x20_feedback() {
        let mut engine = GameEngine::new(6_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(500_000.0);

        assert_eq!(
            engine
                .era5
                .industry_railway
                .era1_farm_feedback_multiplier(),
            1.0
        );
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5IndustryQueues {
                    line_id: "petrochemical".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::SetEra5IndustryRecipe {
                    line_id: "petrochemical".to_string(),
                    queue_idx: 1,
                    recipe_id: "synthetic_fertilizer".to_string(),
                })
                .ok
        );

        // Assign workforce & advance enough time for synthetic_fertilizer (420s base).
        assert!(
            engine
                .apply_command(GameCommand::FillEra5Workforce {
                    node_id: "prof_heavy_industry".to_string(),
                })
                .ok
        );
        engine.era5.advance_era5(600.0, 80.0);
        let panel = engine.era5_heavy_industry_panel();
        assert!(panel.synthetic_fertilizer_batches >= 1);
        assert_eq!(panel.era1_farm_feedback_mult, 20.0);
        assert!(panel.ordnance_sets_produced >= 1);
    }

    #[test]
    fn e5_m2_railways_12_trains_8_and_governors_zero_workforce() {
        let mut engine = GameEngine::new(7_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(200_000.0);

        let cap_before = engine.era5.workforce.total_capacity;
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5Railway {
                    railway_id: "rail_capital_plains".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5Railway {
                    railway_id: "rail_plains_rainforest".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.workforce.total_capacity, cap_before + 30);

        assert!(
            engine
                .apply_command(GameCommand::BuyEra5Train {
                    train_id: "train_cold_chain".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.industry_railway.cold_chain_guard_pct(), 20);

        // Assign governors with 0 workforce cost.
        let idle_before = engine.era5.workforce.idle_count();
        assert!(
            engine
                .apply_command(GameCommand::AssignEra5Governor {
                    province_id: "great_plains".to_string(),
                    template_id: "gov_max_grain".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::AssignEra5Governor {
                    province_id: "equatorial_rainforest".to_string(),
                    template_id: "gov_eco_balance".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.workforce.idle_count(), idle_before);
        assert_eq!(engine.era5.unlock_metrics.governors_assigned_count, 2);

        let rg_panel = engine.era5_railways_governors_panel();
        assert_eq!(rg_panel.built_railways_count, 2);
        assert_eq!(rg_panel.owned_trains_count, 1);
        assert_eq!(rg_panel.province_governors.len(), 2);
    }

    #[test]
    fn e5_m3_regimes_policies_presets_and_24_notables_zero_workforce() {
        let mut engine = GameEngine::new(8_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(1_000_000.0);
        engine.era5.add_soft_power(2_000.0);

        // Switch regime & unlock + equip policies
        assert!(
            engine
                .apply_command(GameCommand::SwitchEra5Regime {
                    regime_id: "industrial_empire".to_string(),
                })
                .ok
        );
        for pid in ["pol_fiscal_1", "pol_industry_1", "pol_military_1", "pol_academy_1"] {
            assert!(
                engine
                    .apply_command(GameCommand::UnlockEra5Policy {
                        policy_id: pid.to_string(),
                    })
                    .ok
            );
            assert!(
                engine
                    .apply_command(GameCommand::EquipEra5Policy {
                        policy_id: pid.to_string(),
                        equip: true,
                    })
                    .ok
            );
        }
        assert_eq!(engine.era5.unlock_metrics.active_policy_slots_count, 4);

        // Save day preset, switch regime, and restore preset
        assert!(
            engine
                .apply_command(GameCommand::SaveEra5RegimePreset {
                    slot: 0,
                    name: "夜间重工".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::SwitchEra5Regime {
                    regime_id: "iron_autocracy".to_string(),
                })
                .ok
        );
        assert!(engine.apply_command(GameCommand::ApplyEra5RegimePreset { slot: 0 }).ok);
        assert_eq!(
            engine.era5.cabinet_diplomacy.active_regime_id,
            "industrial_empire"
        );

        // Hire notables (0 workforce cost) and appoint to cabinet to trigger synergy
        let idle_before = engine.era5.workforce.idle_count();
        assert!(
            engine
                .apply_command(GameCommand::HireEra5Notable {
                    notable_id: "notable_agriculture_1".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::HireEra5Notable {
                    notable_id: "notable_industry_2".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.workforce.idle_count(), idle_before);
        assert!(
            engine
                .apply_command(GameCommand::AppointEra5Minister {
                    ministry: "agriculture".to_string(),
                    notable_id: "notable_agriculture_1".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::AppointEra5Minister {
                    ministry: "industry".to_string(),
                    notable_id: "notable_industry_2".to_string(),
                })
                .ok
        );
        let cp = engine.era5_cabinet_policy_panel();
        assert_eq!(cp.hired_notables_count, 2);
        assert!(cp.active_synergies_count >= 1);
        assert!(cp.global_output_mult > 1.5);
    }

    #[test]
    fn e5_m3_diplomacy_peaceful_assimilation_spy_lightning_and_8_museum_wings() {
        let mut engine = GameEngine::new(9_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(500_000.0);

        // Seed Era 1 fish & insects and display 2 museum wings -> soft power burst
        engine.fishing.discovered_fish.push("fish_01".to_string());
        engine.ecology.discovered_insects.push("ins_01".to_string());
        assert!(
            engine
                .apply_command(GameCommand::DisplayEra5MuseumWing {
                    wing_id: "wing_aquatic".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::DisplayEra5MuseumWing {
                    wing_id: "wing_insect".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5.unlock_metrics.museum_wings_displayed, 2);

        // Boost soft power and assimilate nei_academic_fed (threshold 900)
        engine.era5.add_soft_power(1_000.0);
        for _ in 0..3 {
            assert!(
                engine
                    .apply_command(GameCommand::Era5DiplomacyAction {
                        neighbor_id: "nei_academic_fed".to_string(),
                        action: "envoy".to_string(),
                    })
                    .ok
            );
        }
        assert!(
            engine
                .apply_command(GameCommand::Era5DiplomacyAction {
                    neighbor_id: "nei_academic_fed".to_string(),
                    action: "assimilate".to_string(),
                })
                .ok
        );

        // Allocate intelligence workforce, start 2 spy missions, and execute lightning complete (30 energy)
        assert!(
            engine
                .apply_command(GameCommand::AllocateEra5Workforce {
                    node_id: "prof_intelligence".to_string(),
                    delta: 5,
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::StartEra5SpyMission {
                    mission_id: "spy_futures_insider".to_string(),
                    neighbor_id: "nei_maritime".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::StartEra5SpyMission {
                    mission_id: "spy_sabotage_boss".to_string(),
                    neighbor_id: "nei_polar_kingdom".to_string(),
                })
                .ok
        );
        engine.era5.executive_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era5FocusSpyLightning).ok);
        let dm = engine.era5_diplomacy_museum_panel();
        assert_eq!(dm.completed_spy_missions, 2);
        assert_eq!(dm.futures_insider_steals, 1);
        assert!(dm.boss_hp_debuff_active);
        assert_eq!(dm.assimilated_neighbors_count, 1);
    }

    #[test]
    fn e5_m4_ocean_voyage_fleets_surge_and_40_islands_discovery() {
        let mut engine = GameEngine::new(10_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(500_000.0);

        // Allocate ocean fleet workforce & build paddle frigate (power 120 >= sea_emerald min 80)
        assert!(
            engine
                .apply_command(GameCommand::AllocateEra5Workforce {
                    node_id: "prof_ocean_fleet".to_string(),
                    delta: 10,
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::BuildEra5Ship {
                    ship_id: "ship_paddle_frigate".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::DispatchEra5Fleet {
                    ship_id: "ship_paddle_frigate".to_string(),
                    sea_id: "sea_emerald".to_string(),
                })
                .ok
        );

        let rem_before = engine.era5.voyage_frontier.active_fleets[0].remaining_secs;
        engine.era5.executive_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era5FocusFleetSurge).ok);
        let rem_after = engine.era5.voyage_frontier.active_fleets[0].remaining_secs;
        assert!((rem_after - rem_before * 0.5).abs() < 1e-3);

        // Advance offline to finish voyage and discover island 1
        engine.era5.advance_era5(4_000.0, 0.0);
        let vp = engine.era5_ocean_voyage_panel();
        assert_eq!(vp.completed_voyages, 1);
        assert_eq!(vp.discovered_islands_count, 1);
        assert!(vp.pending_voyage_pounds > 0.0);

        let earned_before = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::CollectEra5VoyageRewards).ok);
        assert!(engine.era5.era5_total_pounds_earned.to_f64_clamped() > earned_before);
        assert_eq!(engine.era5_museum_counts().era5_voyage_count, 1);
    }

    #[test]
    fn e5_m4_frontier_100_stages_retreat_zero_loss_barrage_and_emblem() {
        let mut engine = GameEngine::new(11_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(5_000_000.0);
        engine.era5.workforce.total_capacity = 400;

        // With 0 army units, pushing stage 1 triggers zero-loss medical retreat
        engine.era5.advance_era5(50.0, 0.0);
        assert_eq!(engine.era5.voyage_frontier.retreats_healed_count, 1);
        assert_eq!(engine.era5.voyage_frontier.max_stage_cleared, 0);

        // Recruit strong modern army, switch to iron_autocracy, allocate army workforce, activate barrage
        assert!(
            engine
                .apply_command(GameCommand::SwitchEra5Regime {
                    regime_id: "iron_autocracy".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::FillEra5Workforce {
                    node_id: "prof_frontier_army".to_string(),
                })
                .ok
        );
        for _ in 0..8 {
            for uid in [
                "unit_breech_artillery",
                "unit_steam_tank",
                "unit_rail_gun",
                "unit_marines",
                "unit_ski_jaeger",
                "unit_balloon_recon",
            ] {
                assert!(
                    engine
                        .apply_command(GameCommand::RecruitEra5ArmyUnit {
                            unit_id: uid.to_string(),
                        })
                        .ok
                );
            }
        }
        engine.era5.executive_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era5FocusArmyBarrage).ok);

        // Advance enough time with focus >= 70% to clear all 100 stages
        engine.era5.advance_era5(2_500.0, 80.0);
        let fp = engine.era5_frontier_panel();
        assert_eq!(fp.max_stage_cleared, 100);
        assert!(fp.has_unification_emblem);
        assert!(engine.era5.unlock_metrics.has_unification_emblem);
        assert!(fp.pending_frontier_pounds > 0.0);
        assert!(engine.apply_command(GameCommand::CollectEra5FrontierRewards).ok);
    }

    #[test]
    fn e5_m5_megaprojects_canal_unlocks_azure_wonders_and_40_energy_rush() {
        let mut engine = GameEngine::new(12_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(50_000_000.0);

        // Azure archipelago is blocked until transcontinental_canal reaches stage 2
        assert!(
            !engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "azure_archipelago".to_string(),
                })
                .ok
        );

        // Build 2 stages of transcontinental_canal using 40-energy rush (2h warp)
        for _ in 0..2 {
            assert!(
                engine
                    .apply_command(GameCommand::StartEra5MegaprojectStage {
                        project_id: "transcontinental_canal".to_string(),
                    })
                    .ok
            );
            engine.era5.executive_energy = 50.0;
            assert!(engine.apply_command(GameCommand::Era5FocusWonderRush).ok);
        }
        assert_eq!(engine.era5_wonders_panel().canal_stage, 2);
        assert!(
            engine
                .apply_command(GameCommand::OpenEra5Province {
                    province_id: "azure_archipelago".to_string(),
                })
                .ok
        );

        // World wonders require 3 completed megaprojects + grand_architecture + 1.5M earned pounds
        assert!(
            !engine
                .apply_command(GameCommand::StartEra5WonderStage {
                    wonder_id: "hanging_gardens".to_string(),
                })
                .ok
        );
        for pid in [
            "transcontinental_canal",
            "continental_rail_hub",
            "royal_academy",
        ] {
            if let Some(rt) = engine.era5.wonders.megaprojects.get_mut(pid) {
                rt.completed_stages = 5;
                rt.in_progress = false;
            }
        }
        engine
            .era5
            .progression
            .unlocked_techs
            .push("e5_grand_architecture".to_string());
        engine.era5.add_pounds(2_000_000.0);
        engine.era5.sync_province_metrics();

        assert!(
            engine
                .apply_command(GameCommand::StartEra5WonderStage {
                    wonder_id: "hanging_gardens".to_string(),
                })
                .ok
        );
        if let Some(rt) = engine.era5.wonders.wonders.get_mut("hanging_gardens") {
            rt.completed_stages = 10;
            rt.in_progress = false;
        }
        assert!(engine.era5_wonders_panel().hanging_gardens_completed);
    }

    #[test]
    fn e5_m5_progressive_220_techs_200_milestones_clues_trials_and_electrification_expo() {
        let mut engine = GameEngine::new(13_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(100_000_000.0);
        engine.era5.progression.research_points = 1_000_000_000.0;
        engine.era5.progression.culture_points = 1_000_000_000.0;

        // Progressive tech & milestone reveal: initially only 5 branch roots and 10 category step-1s
        let tp0 = engine.era5_tech_panel();
        assert_eq!(tp0.total_techs_count, 220);
        assert_eq!(tp0.techs.len(), 5);
        assert_eq!(tp0.total_milestones_count, 200);
        assert_eq!(tp0.milestones.len(), 10);

        // Cannot skip prereq in branch
        assert!(
            !engine
                .apply_command(GameCommand::UnlockEra5Tech {
                    tech_id: "e5t_provinces_rail_02".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra5Tech {
                    tech_id: "e5t_provinces_rail_01".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra5Tech {
                    tech_id: "e5t_provinces_rail_02".to_string(),
                })
                .ok
        );

        // Milestone gating: cannot claim before target reached
        assert!(
            !engine
                .apply_command(GameCommand::ClaimEra5Milestone {
                    milestone_id: "e5m_pounds_earned_01".to_string(),
                })
                .ok
        );
        engine.era5.add_pounds(2_000.0);
        // Claim milestone step 1 -> reveals step 2
        assert!(
            engine
                .apply_command(GameCommand::ClaimEra5Milestone {
                    milestone_id: "e5m_pounds_earned_01".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5_tech_panel().milestones.len(), 11);

        // Use clue -> prioritizes Fog -> Hinted
        engine.era5.clues.insert("clue_geology".to_string(), 1);
        assert!(
            engine
                .apply_command(GameCommand::UseEra5Clue {
                    clue_id: "clue_geology".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era5_compendium_panel().hinted_count, 1);

        // Complete trial (hard-gated until condition met)
        assert!(
            !engine
                .apply_command(GameCommand::CompleteEra5Trial {
                    trial_id: "global_financial_crisis".to_string(),
                })
                .ok
        );
        engine.era5.futures_warehouse.profitable_closes = 1;
        assert!(
            engine
                .apply_command(GameCommand::CompleteEra5Trial {
                    trial_id: "global_financial_crisis".to_string(),
                })
                .ok
        );

        // Electrification Expo hard-gated until all 6 conditions met
        assert!(
            !engine
                .apply_command(GameCommand::CompleteEra5ElectrificationExpo)
                .ok
        );
        for p in &mut engine.era5.provinces.provinces {
            p.unlocked = true;
            p.tier = 6;
        }
        for t in &crate::era5::catalog::tech_compendium_catalog().techs {
            if engine.era5.progression.unlocked_techs.len() >= 110 {
                break;
            }
            if !engine.era5.progression.unlocked_techs.contains(&t.id) {
                engine.era5.progression.unlocked_techs.push(t.id.clone());
            }
        }
        engine.era5.voyage_frontier.has_unification_emblem = true;
        for rt in engine.era5.wonders.megaprojects.values_mut() {
            rt.completed_stages = 5;
        }
        if let Some(rt) = engine.era5.wonders.wonders.get_mut("great_library") {
            rt.completed_stages = 10;
        }
        assert!(
            engine
                .apply_command(GameCommand::CompleteEra5ElectrificationExpo)
                .ok
        );
        assert!(engine.era5.progression.electrification_charter_completed);
        assert!(engine.era5.progression.era6_ready);
        assert_eq!(engine.era5.unlocked_tabs().len(), 11);
    }

    #[test]
    fn e5_audit_fixes_no_double_count_milestone_gate_governor_bonus_and_wonders_rules() {
        let mut engine = GameEngine::new(14_000);
        engine.era4.unlocked = true;
        engine.era4.progression.founding_expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra5).ok);
        engine.era5.add_starting_pounds(5_000_000.0);

        // 1. Province advance credits pounds directly without double-counting on HarvestEra5Provinces
        engine.era5.advance_era5(120.0, 0.0);
        let earned_after_tick = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(earned_after_tick > 0.0);
        assert!(engine.apply_command(GameCommand::HarvestEra5Provinces).ok);
        let earned_after_harvest = engine.era5.era5_total_pounds_earned.to_f64_clamped();
        assert!(
            (earned_after_harvest - earned_after_tick).abs() < 1e-6,
            "HarvestEra5Provinces must not double-count province pounds"
        );
        assert!(!engine.era5.goods.is_empty(), "Specialty goods harvested into warehouse");

        // 2. Governor bonus increases province rate without consuming workforce
        let rate_before_gov = engine.era5.last_pounds_rate_per_sec;
        assert!(
            engine
                .apply_command(GameCommand::AssignEra5Governor {
                    province_id: "great_plains".to_string(),
                    template_id: "gov_max_grain".to_string(),
                })
                .ok
        );
        engine.era5.advance_era5(10.0, 0.0);
        assert!(engine.era5.last_pounds_rate_per_sec > rate_before_gov);

        // 3. Polar icebreaker port removes polar freeze debuff and doubles aurora research (+160%)
        if let Some(p) = engine.era5.provinces.instance_mut("polar_tundra") {
            p.unlocked = true;
            p.tier = 1;
        }
        if let Some(mp) = engine
            .era5
            .wonders
            .megaprojects
            .get_mut("polar_icebreaker_port")
        {
            mp.completed_stages = 5;
        }
        assert_eq!(engine.era5_provinces_panel().active_research_bonus_pct, 160);

        // 4. Hanging Gardens protects Era 1 plots from Drought & Winter (matches Clear weather)
        engine.weather.current = crate::weather::WeatherKind::Drought;
        let mut engine_no_garden = GameEngine::new(14_000);
        engine_no_garden.weather.current = crate::weather::WeatherKind::Drought;
        engine_no_garden.step(60.0);
        let drought_no_garden_m = engine_no_garden.plots[0].moisture;

        if let Some(w) = engine.era5.wonders.wonders.get_mut("hanging_gardens") {
            w.completed_stages = 10;
        }
        engine.step(60.0);
        assert!(
            engine.plots[0].moisture > drought_no_garden_m,
            "Hanging Gardens should prevent drought moisture penalty"
        );

        // 5. Compendium auto-discovers goods/railways & geology clues drop on province upgrade
        let clues_before = engine.era5.clues.get("clue_geology").copied().unwrap_or(0);
        assert!(
            engine
                .apply_command(GameCommand::UpgradeEra5Province {
                    province_id: "great_plains".to_string(),
                })
                .ok
        );
        assert_eq!(
            engine.era5.clues.get("clue_geology").copied().unwrap_or(0),
            clues_before + 1
        );
        assert!(engine.era5_compendium_panel().discovered_count >= 1);

        // 6. L2 quick_actions includes Era 5 actions
        let dq = engine.drawer_quick();
        assert!(dq.quick_actions.iter().any(|a| a.id == "e5_harvest_provinces"));
        assert!(dq.quick_actions.iter().any(|a| a.id == "e5_sell_overflow"));
        assert!(dq.quick_actions.iter().any(|a| a.id == "e5_futures_lock"));
    }

