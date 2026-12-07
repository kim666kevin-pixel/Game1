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
    fn enter_era4_gate_starting_gold_isolation_and_v04_snapshot_compat() {
        let mut engine = GameEngine::new(1000);
        // Blocked before town_charter_completed
        let blocked = engine.apply_command(GameCommand::EnterEra4);
        assert!(!blocked.ok);

        engine.era3.unlocked = true;
        engine.era3.unlock_metrics.town_charter_completed = true;
        engine.era3.add_town_coins(50_000_000.0);

        let res = engine.apply_command(GameCommand::EnterEra4);
        assert!(res.ok);
        let ov = engine.era4_overview_panel();
        assert!(ov.unlocked);
        assert_eq!(ov.grid_size, 8);
        assert_eq!(ov.workforce.total_capacity, 500);
        assert!((ov.guild_gold_raw - ERA4_STARTING_GUILD_GOLD_CAP).abs() < 1e-6);
        assert_eq!(ov.era4_earned_display, "0");
        assert_eq!(
            ov.unlocked_tabs,
            vec![
                "city_grid".to_string(),
                "trade_warehouse".to_string(),
                "e4_compendium".to_string()
            ]
        );
        assert!(!engine.drawer_quick().era4_unlock_roadmap.is_empty());

        // Place building via GameCommand & verify grid panel
        let place = engine.apply_command(GameCommand::PlaceEra4Building {
            x: 0,
            y: 0,
            building_id: "commerce_plaza".to_string(),
        });
        assert!(place.ok);
        let gp = engine.era4_grid_panel();
        assert_eq!(gp.built_count, 1);

        // Backward compat: v0.4 snapshot without "era4" field deserializes cleanly
        let full_snap = engine.export_snapshot();
        let mut json_val = serde_json::to_value(&full_snap).unwrap();
        json_val.as_object_mut().unwrap().remove("era4");
        let parsed: SaveSnapshot = serde_json::from_value(json_val).unwrap();
        let restored = GameEngine::from_snapshot(parsed).unwrap();
        assert!(!restored.era4_overview_panel().unlocked);
    }

    #[test]
    fn era4_m2_commands_and_overclock_powers_work_end_to_end() {
        let mut engine = GameEngine::new(1000);
        engine.era3.unlocked = true;
        engine.era3.unlock_metrics.town_charter_completed = true;
        engine.era3.add_town_coins(10_000_000.0);
        assert!(engine.apply_command(GameCommand::EnterEra4).ok);
        engine.era4.add_starting_guild_gold(500_000.0);
        engine.era4.overclock_energy = 200.0;

        // Build steam_fertilizer -> boosts Era 1 farm feedback x10
        assert!(
            engine
                .apply_command(GameCommand::BuildEra4SteamFactory {
                    factory_id: "steam_fertilizer".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era4_steam_panel().era1_farm_feedback_mult, 10.0);
        assert!(engine.apply_command(GameCommand::Era4FocusSteamOverclock).ok);
        assert!(engine.era4_overview_panel().steam_overclock_secs > 0);

        // Caravan warp & collect profits
        assert!(
            engine
                .apply_command(GameCommand::BuyEra4Caravan {
                    caravan_id: "caravan_01".to_string(),
                })
                .ok
        );
        assert!(
            engine
                .apply_command(GameCommand::AssignEra4CaravanRoute {
                    caravan_id: "caravan_01".to_string(),
                    origin_city_id: "salt_lake".to_string(),
                    target_city_id: "anvil_fort".to_string(),
                    insured: true,
                })
                .ok
        );
        assert!(engine.apply_command(GameCommand::Era4FocusCaravanWarp).ok);
        assert!(engine.era4_trade_panel().pending_caravan_gold > 0.0);
        assert!(engine.apply_command(GameCommand::CollectEra4CaravanProfits).ok);

        // Bank 12h deposit + 4h warp
        assert!(
            engine
                .apply_command(GameCommand::Era4BankOpenTermDeposit {
                    tier_id: "term_12h".to_string(),
                    amount: 50_000.0,
                })
                .ok
        );
        assert!(engine.apply_command(GameCommand::Era4FocusBankTimeWarp).ok);
        let bank_p = engine.era4_bank_panel();
        assert_eq!(bank_p.term_deposits.len(), 1);
        assert!(bank_p.term_deposits[0].accrued_interest > 0.0);
    }

    #[test]
    fn era4_prestige_48_blueprints_and_strict_whitelist_reincarnation() {
        let mut engine = GameEngine::new(1000);
        engine.era3.unlocked = true;
        engine.era3.unlock_metrics.town_charter_completed = true;
        assert!(engine.apply_command(GameCommand::EnterEra4).ok);

        // Populate whitelist items across Eras 1-4
        engine.genetics.unlocked_genes.push("gene_frost".to_string());
        engine.era2.livestock.discovered_shinies.push("shiny_cow".to_string());
        engine.era3.research.repaired_relics.push("relic_01".to_string());
        engine.era3.progression.discovered_compendium.push("comp_01".to_string());
        engine.era4.add_starting_guild_gold(20_000.0);
        engine.era4.hire_notable("notable_01").unwrap();
        engine.era4.progression.discover_entry("comp_e4_01");
        engine.era4.scripting.set_rule(
            0,
            "保留脚本".to_string(),
            true,
            "cond_04".to_string(),
            5.0,
            None,
            None,
            0.0,
            "act_01".to_string(),
        ).unwrap();
        let chronicles_before = engine.chronicles.len();

        // Populate run state that MUST be reset
        engine.era4.add_guild_gold(500_000.0);
        engine.era4.place_building(0, 0, "commerce_plaza").unwrap();
        engine.era4.goods.insert("steam_fertilizer".to_string(), 99);
        engine.resources.insert("coin".into(), BigNumber::from_f64(123_456.0));

        // Execute Tier-1 Prestige
        let res = engine.apply_command(GameCommand::ExecuteEra4Reincarnation {
            terrain_id: "canal_city".to_string(),
        });
        assert!(res.ok);

        // Verify reset items are cleared
        assert_eq!(engine.era4.era4_total_guild_gold_earned.to_f64_clamped(), 0.0);
        assert_eq!(engine.era4.grid.tiles.len(), 0);
        assert!(engine.era4.goods.is_empty());
        assert_eq!(engine.resources.get("coin").unwrap().to_f64_clamped(), 0.0);

        // Verify whitelist items are 100% preserved
        assert!(engine.genetics.unlocked_genes.contains(&"gene_frost".to_string()));
        assert!(engine.era2.livestock.discovered_shinies.contains(&"shiny_cow".to_string()));
        assert!(engine.era3.research.repaired_relics.contains(&"relic_01".to_string()));
        assert!(engine.era3.progression.discovered_compendium.contains(&"comp_01".to_string()));
        assert_eq!(engine.era4_notables_panel().hired_count, 1);
        assert_eq!(engine.era4_progression_panel().discovered_compendium_count, 1);
        assert_eq!(engine.era4_scripting_panel().slots.len(), 1);

        // Seal e4_capital_seal after reincarnation
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_capital_seal".into(),
                    custom_name: "运河迁都印信".into(),
                })
                .ok
        );
        // Seal e4_guild_box after master craft
        engine.era4.guilds.total_master_crafts = 1;
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_guild_box".into(),
                    custom_name: "皇家典藏礼盒".into(),
                })
                .ok
        );
        // Seal e4_script_stele after script trigger
        engine.era4.scripting.total_triggers = 1;
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_script_stele".into(),
                    custom_name: "极客金石碑".into(),
                })
                .ok
        );
        // Seal e4_jade_seal after founding expo
        engine.era4.progression.founding_expo_completed = true;
        assert!(
            engine
                .apply_command(GameCommand::SealHeirloom {
                    slot_id: "e4_jade_seal".into(),
                    custom_name: "传国立国玉玺".into(),
                })
                .ok
        );
        assert_eq!(engine.heirlooms.len(), 4);
        assert!(engine.chronicles.len() > chronicles_before);

        // Verify Legacy Points earned & blueprint node unlock works
        let pp = engine.era4_prestige_panel();
        assert_eq!(pp.reincarnation_count, 1);
        assert!(pp.current_legacy_points >= 10.0);
        assert_eq!(pp.active_terrain_id.as_deref(), Some("canal_city"));
        assert_eq!(pp.completed_badges_count, 1);
        assert!(
            engine
                .apply_command(GameCommand::UnlockEra4BlueprintNode {
                    node_id: "bp_rush_01".to_string(),
                })
                .ok
        );
        assert_eq!(engine.era4_prestige_panel().unlocked_blueprints_count, 1);
    }

    #[test]
    fn e4_reincarnation_strict_whitelist_and_full_reset() {
        let mut engine = GameEngine::new(0);
        engine.era4.unlocked = true;
        engine.era4.add_guild_gold(500_000.0);

        // Populate Era 1 run states that must reset
        engine.irrigation_tier = 4;
        engine.tea.remaining_secs = 120.0;
        engine.events_state.travelers_hosted = 5;
        engine.foraging.total_forages = 12;
        engine.fishing.total_catches = 8;
        engine.tools.tools[0].tier = 3;

        // Populate Era 1 & Era 2 compendium discoveries that must survive
        engine.fishing.discovered_fish.push("fish_01".into());
        engine.foraging.discovered_items.push("forage_01".into());
        engine.era2.kitchen.discovered_dishes.push("dish_01".into());
        engine.era2.crafts.unlocked_dyes.push("dye_01".into());
        engine.era2.livestock.species_mastery.insert("cow".into(), 3);

        // Guard: forbidden when Era 5 or Era 6 is unlocked
        engine.era5.unlocked = true;
        assert!(engine.execute_era4_reincarnation("canal_city").is_err());
        engine.era5.unlocked = false;
        engine.era6.unlocked = true;
        assert!(engine.execute_era4_reincarnation("canal_city").is_err());
        engine.era6.unlocked = false;

        // Execute reincarnation
        assert!(engine.execute_era4_reincarnation("canal_city").is_ok());

        // Verify Era 1 run states reset
        assert_eq!(engine.irrigation_tier, 0);
        assert_eq!(engine.tea.remaining_secs, 0.0);
        assert_eq!(engine.events_state.travelers_hosted, 0);
        assert!(engine.active_tasks.is_empty());
        assert_eq!(engine.foraging.total_forages, 0);
        assert_eq!(engine.fishing.total_catches, 0);
        assert_eq!(engine.tools.tools[0].tier, 0);

        // Verify Era 1 & Era 2 discoveries preserved
        assert!(engine.fishing.discovered_fish.contains(&"fish_01".to_string()));
        assert!(engine.foraging.discovered_items.contains(&"forage_01".to_string()));
        assert!(engine.era2.kitchen.discovered_dishes.contains(&"dish_01".to_string()));
        assert!(engine.era2.crafts.unlocked_dyes.contains(&"dye_01".to_string()));
        assert_eq!(engine.era2.livestock.species_mastery.get("cow").copied(), Some(3));
    }

    #[test]
    fn e4_bank_loan_accrual_and_reincarnation_guard() {
        let mut engine = GameEngine::new(0);
        engine.era4.unlocked = true;
        engine.era4.add_guild_gold(500_000.0);
        engine.era4.bank.take_leverage_loan(1_000.0, true).unwrap();
        let initial_rem = engine.era4.bank.active_loan.as_ref().unwrap().remaining;

        // 1. Reincarnation blocked while loan is active
        assert!(engine.execute_era4_reincarnation("canal_city").is_err());

        // 2. Hourly +0.5% interest accrual
        engine.era4.bank.step(3600.0, 50.0);
        let after_interest = engine.era4.bank.active_loan.as_ref().unwrap().remaining;
        assert!(after_interest > initial_rem);
        assert!((after_interest - initial_rem * 1.005).abs() < 1e-6);

        // 3. Auto 25% repayment from new guild gold output
        let gold_before = engine.era4.guild_gold.to_f64_clamped();
        engine.era4.add_guild_gold(1_000.0);
        let after_repay = engine.era4.bank.active_loan.as_ref().unwrap().remaining;
        assert!((after_repay - (after_interest - 250.0)).abs() < 1e-6);
        assert!((engine.era4.guild_gold.to_f64_clamped() - (gold_before + 750.0)).abs() < 1e-6);

        // 4. Clearing loan unblocks reincarnation
        engine.era4.bank.repay_loan(100_000.0).unwrap();
        assert!(engine.era4.bank.active_loan.is_none());
        assert!(engine.execute_era4_reincarnation("canal_city").is_ok());
    }

    #[test]
    fn e4_script_engine_drives_e5_futures_end_to_end() {
        let mut engine = GameEngine::new(0);
        engine.era4.unlocked = true;
        engine.era5.unlocked = true;
        engine.era5.add_starting_pounds(50_000.0);
        engine.era5.futures_warehouse.ensure_initialized();
        let cid = game_core::era5::catalog::futures_industry_catalog().futures_contracts[0]
            .id
            .clone();
        engine
            .era5
            .futures_warehouse
            .next_direction_hint
            .insert(cid.clone(), 1);

        let res = engine.apply_command(GameCommand::SetEra4ScriptRule {
            slot_idx: 0,
            name: "AutoLongE5".into(),
            enabled: true,
            cond_a_id: "cond_e5_insider_bullish".into(),
            cond_a_threshold: 0.0,
            logic_op: None,
            cond_b_id: None,
            cond_b_threshold: 0.0,
            action_id: "act_e5_futures_open_long".into(),
        });
        assert!(res.ok);

        engine.step(2.0);
        assert_eq!(engine.era5.futures_warehouse.positions.len(), 1);
        assert!(engine.era5.futures_warehouse.positions[0].is_long);
    }

