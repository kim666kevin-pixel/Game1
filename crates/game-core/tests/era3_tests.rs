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
    fn enter_era3_converts_coins_and_keeps_snapshot_compat() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.silver_coins = BigNumber::from_f64(5_000_000.0);
        let mut engine = GameEngine::from_snapshot(snap).unwrap();

        // Must fail before Manor Expo is completed
        assert!(!engine.apply_command(GameCommand::EnterEra3).ok);

        engine.era2.progression.expo_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        let ov = engine.era3_overview_panel();
        assert!(ov.unlocked);
        assert_eq!(ov.town_coins_raw, ERA3_STARTING_TOWN_COINS_CAP);
        assert_eq!(ov.era3_earned_display, "0");
        assert_eq!(ov.workforce.total_capacity, 30);
        assert_eq!(ov.unlocked_tabs, vec!["wilderness", "market_warehouse", "e3_compendium"]);
        assert!(!engine.drawer_quick().era3_unlock_roadmap.is_empty());

        // Backward compat: JSON without `era3` field must deserialize cleanly
        let full_snap = engine.export_snapshot();
        let mut json_val = serde_json::to_value(&full_snap).unwrap();
        json_val.as_object_mut().unwrap().remove("era3");
        let parsed: SaveSnapshot = serde_json::from_value(json_val).unwrap();
        assert!(!parsed.era3.unlocked);
        assert_eq!(parsed.era3.workforce.total_capacity, 30);
    }

    #[test]
    fn era3_wilderness_maps_milestones_and_collect_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);

        // Assign 10 miners so map_01 & map_02 progress
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "miner".into(),
                delta: 10,
            })
            .ok);
        engine.tick(300_000);
        let wp = engine.era3_wilderness_panel();
        assert!(wp.total_cycles > 0);
        assert!(wp.total_pending_goods > 0);
        assert!(engine.apply_command(GameCommand::CollectEra3AllOutputs).ok);
        assert_eq!(engine.era3_wilderness_panel().total_pending_goods, 0);
        assert!(!engine.era3.goods.is_empty());
    }

    #[test]
    fn era3_metallurgy_queues_gold_forge_and_era2_jar_link_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(20_000.0);
        engine.era3.collective_flow_energy = 60.0;

        assert!(engine
            .apply_command(GameCommand::UpgradeEra3WorkshopQueues {
                workshop_id: "blacksmith".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "blacksmith".into(),
                delta: 4,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "potter".into(),
                delta: 2,
            })
            .ok);
        assert!(engine.apply_command(GameCommand::Era3FocusGoldForge).ok);

        // e3_rec_25 = blacksmith equip_tier 1; e3_rec_53 = kiln ceramic aging jar (feeds_era2_cellar)
        assert!(engine
            .apply_command(GameCommand::SetEra3WorkshopRecipe {
                workshop_id: "blacksmith".into(),
                queue_idx: 0,
                recipe_id: "e3_rec_25".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetEra3WorkshopRecipe {
                workshop_id: "kiln".into(),
                queue_idx: 0,
                recipe_id: "e3_rec_53".into(),
            })
            .ok);

        engine.tick(400_000);
        let mp = engine.era3_metallurgy_panel();
        assert!(mp.total_batches >= 2);
        assert!(mp.gold_gear_count >= 1);
        assert!(mp.ceramic_jars_fed_to_era2 >= 1);
        assert!(
            engine
                .era2
                .goods
                .get("ceramic_aging_jar")
                .copied()
                .unwrap_or(0)
                >= 1
        );
    }

    #[test]
    fn era3_shipping_routes_loss_reduction_and_fishing_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(200_000.0);

        assert!(engine
            .apply_command(GameCommand::BuildEra3Ship {
                ship_id: "ship_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "river_fisher".into(),
                delta: 3,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleEra3Route {
                route_id: "route_01".into(),
            })
            .ok);
        engine.tick(300_000);
        let sp = engine.era3_shipping_panel();
        assert_eq!(sp.active_route_map_ids, vec!["map_01"]);
        assert!(sp.total_catches >= 1);
    }

    #[test]
    fn era3_market_overflow_auto_lock_and_mystery_box_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);

        // Seed goods: 15 of map_01_r01 (5 overflow), 5 of map_01_r02 (locked), 20 of map_02_r01 (sluggish)
        engine.era3.goods.insert("map_01_r01".into(), 15);
        engine.era3.goods.insert("map_01_r02".into(), 5);
        engine.era3.goods.insert("map_02_r01".into(), 20);
        engine.era3.market.sales_count.insert("map_02_r01".into(), 150);

        assert!(engine.apply_command(GameCommand::SellAllEra3Overflow).ok);
        assert_eq!(engine.era3.goods.get("map_01_r01").copied().unwrap_or(0), 10);
        assert_eq!(engine.era3.goods.get("map_01_r02").copied().unwrap_or(0), 5);
        assert_eq!(engine.era3.goods.get("map_02_r01").copied().unwrap_or(0), 20);

        // Unlock metallurgy -> merchant tier 1 -> open mystery box
        engine.era3.workforce.total_capacity = 40;
        engine.era3.wilderness.maps.get_mut("map_01").unwrap().explore_pct = 25.0;
        engine.era3.wilderness.maps.get_mut("map_02").unwrap().explore_pct = 25.0;
        engine.era3.add_town_coins(20_000.0);
        engine.era3.sync_m2_metrics();
        assert!(engine
            .apply_command(GameCommand::OpenEra3MysteryBox {
                box_id: "mbox_01".into(),
            })
            .ok);
        assert_eq!(engine.era3_market_panel().boxes_opened, 1);
    }

    #[test]
    fn era3_hydro_seasonal_flywheel_and_priority_shedding_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(500_000.0);

        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "brewer_weaver".into(),
                delta: 5,
            })
            .ok);

        // Build 2 vertical wooden waterwheels (60kW each -> 120kW base; spring 1.5x = 180kW)
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_01".into(),
            })
            .ok);
        // Build hydro_06 (forge hammer, 95kW, pri 1) and hydro_10 (rice mill, 35kW, pri 5) -> demand 130kW
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_06".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_10".into(),
            })
            .ok);

        // Unlock dam & flywheel gate (300kW, 15 techs, 180k coins) -> build flywheel
        for i in 1..=15 {
            engine
                .era3
                .progression
                .unlocked_techs
                .push(format!("e3_tech_{i:03}"));
        }
        for _ in 0..2 {
            assert!(engine
                .apply_command(GameCommand::BuildEra3Hydro {
                    facility_id: "hydro_02".into(),
                })
                .ok);
        }
        assert!(engine.era3.secondary_gates().dam_flywheel_unlocked);
        assert!(engine
            .apply_command(GameCommand::BuildEra3Hydro {
                facility_id: "hydro_12".into(),
            })
            .ok);

        // Charge flywheel in spring, then verify winter shedding if output < demand
        engine.era3.hydro.step(3600.0, "spring", 5);
        assert!(engine.era3_hydro_panel().flywheel_stored_kwh > 0.0);

        // Force deficit in winter with 0 flywheel reserve -> 180kW * 0.6 = 108kW powers pri-1 hydro_06 (95kW), sheds pri-5 hydro_10 (35kW)
        engine.era3.hydro.flywheel_stored_kwh = 0.0;
        engine.era3.hydro.facilities.get_mut("hydro_02").unwrap().count = 0;
        engine.era3.hydro.facilities.get_mut("hydro_01").unwrap().count = 3;
        engine.era3.hydro.step(60.0, "winter", 5);
        let hp = engine.era3_hydro_panel();
        let hammer = hp.facilities.iter().find(|f| f.id == "hydro_06").unwrap();
        let mill = hp.facilities.iter().find(|f| f.id == "hydro_10").unwrap();
        assert_eq!(hammer.load_pct, 100);
        assert_eq!(mill.load_pct, 0);
    }

    #[test]
    fn era3_civic_morale_tavern_era2_vintage_and_clinic_tonics_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        snap.era2.goods.insert("cellar_01".into(), 5);
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(50_000.0);

        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "public_chef".into(),
                delta: 4,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "tavern_server".into(),
                delta: 2,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "herbalist".into(),
                delta: 4,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::StartEra3TavernEvent {
                event_id: "tav_01".into(),
            })
            .ok);
        assert_eq!(engine.era2.goods.get("cellar_01").copied().unwrap_or(0), 4);

        // Select battle heal tonic (tonic_04) and tick 400s
        assert!(engine
            .apply_command(GameCommand::SelectEra3Tonic {
                tonic_id: "tonic_04".into(),
            })
            .ok);
        engine.tick(400_000);
        let cp = engine.era3_civic_panel();
        assert!(cp.morale_pct > 100.0);
        assert!(cp.morale_output_multiplier > 1.0);
        assert!(cp.total_tonics_brewed >= 1);
        assert!(cp.battle_heal_charges >= 1);
        assert_eq!(cp.wanderers_attracted, 1);
    }

    #[test]
    fn era3_research_academy_topics_and_36_relic_sets_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(200_000.0);
        engine.era3.workforce.total_capacity = 120;

        assert!(engine.apply_command(GameCommand::UpgradeEra3Academy).ok);
        assert!(engine.apply_command(GameCommand::UpgradeEra3Academy).ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "scholar".into(),
                delta: 10,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "archaeologist".into(),
                delta: 5,
            })
            .ok);
        engine.tick(3_600_000);
        assert!(engine.era3_overview_panel().science_points > 0.0);
        assert!(engine.era3_research_panel().completed_topics.contains(&"topic_01".to_string()));

        // Seed archaeology secondary gate (academy >= 2, map_07 unlocked, 4 completed topics)
        engine.era3.wilderness.unlock_map("map_07");
        engine.era3.research.completed_topics = vec![
            "topic_01".into(),
            "topic_02".into(),
            "topic_03".into(),
            "topic_04".into(),
        ];
        engine.era3.research.fragments_total = 20;
        engine.era3.collective_flow_energy = 60.0;
        assert!(engine.apply_command(GameCommand::Era3FocusRelicAccelerate).ok);
        assert!(engine
            .apply_command(GameCommand::StartEra3RelicRepair {
                relic_id: "relic_01".into(),
            })
            .ok);
        engine.tick(7_200_000);
        assert!(engine
            .era3_research_panel()
            .repaired_relics
            .contains(&"relic_01".to_string()));
    }

    #[test]
    fn era3_militia_40_stages_clinic_instant_heal_and_no_loss_retreat_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(50_000.0);
        engine.era3.workforce.total_capacity = 60;
        engine.era3.metallurgy.highest_equip_tier = 4;
        engine.era3.civic.battle_heal_charges = 2;

        assert!(engine
            .apply_command(GameCommand::AllocateEra3Workforce {
                node_id: "militia".into(),
                delta: 20,
            })
            .ok);
        assert!(engine.apply_command(GameCommand::UpgradeEra3Defense).ok);
        engine.tick(600_000);

        let mp = engine.era3_militia_panel();
        assert!(mp.max_stage_cleared >= 5);
        assert!(mp.pending_loot_coins > 0.0);
        assert!(engine.apply_command(GameCommand::ClaimEra3BattleLoot).ok);
        assert_eq!(engine.era3_militia_panel().pending_loot_coins, 0.0);

        // Verify instant heal charge when retreating from an unbeatable stage
        engine.era3.militia.current_stage = 40;
        engine.era3.militia.battle_progress_secs = 60.0;
        engine.tick(60_000);
        assert!(!engine.era3_militia_panel().recovering_in_clinic);
        assert_eq!(engine.era3.metallurgy.highest_equip_tier, 4);
    }

    #[test]
    fn era3_policies_3_slots_presets_and_festivals_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(500_000.0);

        assert!(engine
            .apply_command(GameCommand::SetEra3PolicySlot {
                slot: 0,
                policy_id: Some("pol_01".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetEra3PolicySlot {
                slot: 1,
                policy_id: Some("pol_02".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetEra3PolicySlot {
                slot: 2,
                policy_id: Some("pol_03".into()),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SaveEra3PolicyPreset {
                name: "科研流".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ApplyEra3PolicyPreset {
                name: "科研流".into(),
            })
            .ok);

        engine.era3.civic.peak_morale_pct = 160.0;
        engine.era3.sync_m2_metrics();
        assert!(engine
            .apply_command(GameCommand::StartEra3Festival {
                festival_id: "fest_01".into(),
            })
            .ok);
        assert!(engine.era3_militia_panel().active_festival.is_some());
    }

    #[test]
    fn era3_governance_60_rules_auto_actions_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);

        // Enable population & hydro_prod rules
        assert!(engine
            .apply_command(GameCommand::ToggleEra3GovernanceRule {
                rule_id: "e3_rule_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleEra3GovernanceRule {
                rule_id: "e3_rule_16".into(),
            })
            .ok);

        engine.tick(120_000);
        let gp = engine.era3_governance_panel();
        assert_eq!(gp.total_rules_count, 60);
        assert!(gp.total_auto_actions >= 1);
        assert!(engine.era3.workforce.allocated_on("miner") >= 1);
    }

    #[test]
    fn era3_progression_180_techs_520_compendium_clues_trials_and_town_charter_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.era2.unlocked = true;
        snap.era2.progression.expo_completed = true;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra3).ok);
        engine.era3.add_town_coins(10_000_000.0);
        engine.era3.add_science(5_000.0);

        // Unlock tech & use clue
        assert!(engine
            .apply_command(GameCommand::UnlockEra3Tech {
                tech_id: "e3_tech_001".into(),
            })
            .ok);
        *engine.era3.clues.entry("clue_hunter".into()).or_insert(0) += 1;
        assert!(engine
            .apply_command(GameCommand::UseEra3Clue {
                clue_id: "clue_hunter".into(),
            })
            .ok);
        let pp0 = engine.era3_progression_panel();
        assert_eq!(pp0.unlocked_techs_count, 1);
        assert_eq!(pp0.hinted_compendium_count, 1);
        assert_eq!(pp0.total_techs_count, 180);
        assert_eq!(pp0.total_compendium_count, 520);

        // Seed all 6 hard conditions for Town Charter
        engine.era3.workforce.total_capacity = 300;
        engine.era3.hydro.effective_output_kw = 300;
        engine.era3.militia.max_stage_cleared = 40;
        engine.era3.metallurgy.total_batches = 120;
        for i in 2..=90 {
            engine
                .era3
                .progression
                .unlocked_techs
                .push(format!("e3_tech_{i:03}"));
        }
        for i in 1..=18 {
            engine
                .era3
                .research
                .repaired_relics
                .push(format!("relic_{i:02}"));
        }

        // Complete 3 trials
        for tid in ["trial_flood", "trial_bandit", "trial_infra"] {
            assert!(engine
                .apply_command(GameCommand::CompleteEra3Trial {
                    trial_id: tid.into(),
                })
                .ok);
        }

        // Pass Town Charter
        assert!(engine.apply_command(GameCommand::CompleteEra3TownCharter).ok);
        let pp1 = engine.era3_progression_panel();
        assert!(pp1.town_charter_completed);
        assert!(pp1.armillary_relic_owned);
        assert!(pp1.era4_gate_lit);
    }

