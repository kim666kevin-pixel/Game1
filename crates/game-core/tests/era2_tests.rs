#![allow(unused_imports)]
use game_core::*;
use game_core::bignum::BigNumber;
use game_core::command::*;
use game_core::era2::*;
use game_core::era2::{
    cellar::*, commerce::*, crafts::*, greenhouse::*, kitchen::*, livestock::*, manor::*,
    progression::*, trusteeship::*, workshops::*,
};
use game_core::era3::*;
use game_core::era4::*;
use game_core::era5::*;
use game_core::era6::*;
use game_core::progression::{ActiveTaskState, MiniTaskKind};
use game_core::snapshot::SaveSnapshot;

    #[test]
    fn enter_era2_converts_silver_and_releases_workforce() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(10_000_000.0));
        snap.workforce.total_capacity = 10;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();

        let res = engine.apply_command(GameCommand::EnterEra2);
        assert!(res.ok);
        let ov = engine.era2_overview_panel();
        assert!(ov.unlocked);
        assert!(ov.silver_raw > 0.0 && ov.silver_raw <= ERA2_STARTING_SILVER_CAP);
        assert_eq!(ov.workforce.total_capacity, 10);
        assert!(engine.endgame.farm_manager_enabled);
    }

    #[test]
    fn era2_trusteeship_ratios_and_manure_feedback_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(2_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        assert!(!engine
            .apply_command(GameCommand::SetTrusteeshipRatios {
                feed_pct: 50,
                cellar_pct: 30,
                market_pct: 10,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetTrusteeshipRatios {
                feed_pct: 60,
                cellar_pct: 25,
                market_pct: 15,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::SetTrusteeshipSafetyFloor { floor: 15 })
            .ok);

        engine.tick(660_000);
        let tp = engine.era2_trusteeship_panel();
        assert_eq!(tp.feed_ratio_pct, 60);
        assert_eq!(tp.safety_stock_floor, 15);
        assert!(tp.manure_buff_active);
        assert!(tp.total_manure_cycles >= 1);
        assert_eq!(engine.farming_panel().plots[0].fertility_pct, 100);
    }

    #[test]
    fn era2_livestock_barns_tending_breeding_and_master_aniu_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // 0 pasture workers -> barn #1 stops at ready_count == 1 waiting for manual harvest
        engine.tick(180_000);
        let lp0 = engine.era2_livestock_panel();
        assert_eq!(lp0.tend_capacity, 0);
        assert_eq!(lp0.barns[0].ready_count, 1);
        assert!(engine.apply_command(GameCommand::HarvestBarn { barn_id: 1 }).ok);
        assert!(!engine.era2_livestock_panel().goods.is_empty());

        // Allocate 1 pasture worker -> tends up to 4 barns & auto-harvests
        assert!(engine
            .apply_command(GameCommand::AllocateEra2Workforce {
                node_id: "pasture".into(),
                delta: 1,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::BuildOrUpgradeBarn {
                barn_id: None,
                target_tier: 1,
            })
            .ok);
        engine.tick(300_000);
        let lp1 = engine.era2_livestock_panel();
        assert_eq!(lp1.barns.len(), 2);
        assert_eq!(lp1.tended_barns_count, 2);

        // Unlock Master Aniu (0 workforce cost)
        assert!(engine.apply_command(GameCommand::UnlockMasterAniu).ok);
        assert!(engine.era2_livestock_panel().master_aniu_enabled);

        // Level up species mastery to >= 10 via ticks, then breed & claim
        engine.tick(1_200_000);
        assert!(engine
            .apply_command(GameCommand::StartAnimalBreeding {
                species_id: "free_range_chicken".into(),
                use_catalyst: false,
            })
            .ok);
        engine.tick(5_400_000);
        assert!(engine.apply_command(GameCommand::ClaimAnimalBreeding).ok);
        let lp2 = engine.era2_livestock_panel();
        assert!(lp2.traits_discovered_count >= 1);
        assert!(engine.era2_overview_panel().reputation >= 25);
    }

    #[test]
    fn era2_craftsmanship_energy_and_focus_interfaces_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(2_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Pulse focus to >= 80% and tick to condense craftsmanship_energy
        for i in 0..8 {
            engine.apply_command(GameCommand::PulseFocus { active_secs: 60.0 });
            engine.tick((i + 1) * 500_000);
        }
        engine.era2.craftsmanship_energy = 120.0;
        assert!(engine.apply_command(GameCommand::Era2FocusOverdrive).ok);
        assert!(engine.apply_command(GameCommand::Era2FocusCellarWarp).ok);
        assert!(engine.apply_command(GameCommand::Era2FocusShinyCatalyst).ok);
        assert!(engine.apply_command(GameCommand::Era2FocusCraftEngrave).ok);
        let ov = engine.era2_overview_panel();
        assert_eq!(ov.craftsmanship_energy, 15);
        assert!(ov.workshop_overdrive_secs > 0);
        assert!(ov.breeding_shiny_catalyst_active);
        assert_eq!(ov.craft_engrave_charges, 1);
        assert_eq!(ov.cellar_warp_count, 1);
    }

    #[test]
    fn era2_workshops_84_recipes_and_oil_cake_return_work() {
        assert_eq!(default_workshop_recipes().len(), 84);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Allocate 2 workshop workers -> powers Mill Q1 & OilPress Q1
        assert!(engine
            .apply_command(GameCommand::AllocateEra2Workforce {
                node_id: "workshops".into(),
                delta: 2,
            })
            .ok);
        engine.era2.craftsmanship_energy = 50.0;
        assert!(engine.apply_command(GameCommand::Era2FocusOverdrive).ok);

        let feed_before = engine.era2_trusteeship_panel().raw_feed_supply_pool;
        engine.tick(300_000);
        let wp = engine.era2_workshops_panel();
        assert!(wp.total_batches >= 2);
        assert!(wp.perfect_batches >= 1);
        assert!(wp.total_oil_cake_returned >= 2);
        assert!(engine.era2_trusteeship_panel().raw_feed_supply_pool >= feed_before);

        assert!(engine
            .apply_command(GameCommand::UpgradeWorkshopQueues {
                workshop_id: "mill".into(),
            })
            .ok);
        assert_eq!(engine.era2_workshops_panel().buildings[0].unlocked_queues, 2);
    }

    #[test]
    fn era2_cellar_42_recipes_aging_warp_and_master_brewer_work() {
        assert_eq!(default_cellar_recipes().len(), 42);
        assert_eq!(default_barrel_types().len(), 6);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        assert!(engine
            .apply_command(GameCommand::AllocateEra2Workforce {
                node_id: "cellar".into(),
                delta: 1,
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::LoadCellarSlot {
                slot_id: 1,
                recipe_id: "cellar_01".into(),
                barrel_id: None,
                target_tier: Some(2),
            })
            .ok);

        // Warp +3h -> reaches Tier 2 (10x / 3.0x) immediately
        engine.era2.craftsmanship_energy = 60.0;
        assert!(engine.apply_command(GameCommand::Era2FocusCellarWarp).ok);
        let cp = engine.era2_cellar_panel();
        assert!(cp.slots[0].current_tier >= 2);
        assert!(cp.slots[0].ready_to_uncork);

        let silver_before = engine.era2_overview_panel().silver_raw;
        assert!(engine.apply_command(GameCommand::UncorkCellarSlot { slot_id: 1 }).ok);
        assert!(engine.era2_overview_panel().silver_raw > silver_before);

        // Unlock Master Brewer (0 workforce cost; requires >= 5 uncorked)
        engine.era2.cellar.total_uncorked = 5;
        assert!(engine.apply_command(GameCommand::UnlockMasterBrewer).ok);
        assert!(engine.era2_cellar_panel().master_brewer_enabled);
    }

    #[test]
    fn era2_kitchen_68_dishes_12_combos_and_master_chef_work() {
        assert_eq!(default_dishes().len(), 68);
        assert_eq!(default_combo_sets().len(), 12);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Cook & eat dish_23 + dish_38 to trigger combo_03 (冬日暖胃宴 1.7x, no tea needed)
        engine.era2.kitchen.total_cooked = 15;
        assert!(engine.apply_command(GameCommand::UnlockMasterChef).ok);
        assert!(engine
            .apply_command(GameCommand::SelectKitchenDish {
                dish_id: "dish_23".into(),
            })
            .ok);
        engine.tick(300_000);
        assert!(engine
            .apply_command(GameCommand::SelectKitchenDish {
                dish_id: "dish_38".into(),
            })
            .ok);
        engine.tick(600_000);
        assert!(engine
            .apply_command(GameCommand::EatKitchenDish {
                slot: 1,
                dish_id: "dish_23".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::EatKitchenDish {
                slot: 2,
                dish_id: "dish_38".into(),
            })
            .ok);
        let kp = engine.era2_kitchen_panel();
        assert_eq!(kp.active_combo_name.as_deref(), Some("冬日暖胃宴"));
        assert!((kp.active_combo_mult - 1.7).abs() < 1e-6);
    }

    #[test]
    fn era2_crafts_16_dyes_48_items_engrave_and_master_embroiderer_work() {
        assert_eq!(default_natural_dyes().len(), 16);
        assert_eq!(default_craft_recipes().len(), 48);
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.workforce.total_capacity = 8;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        engine.era2.crafts.total_crafted = 12;
        assert!(engine.apply_command(GameCommand::UnlockMasterEmbroiderer).ok);
        assert!(engine
            .apply_command(GameCommand::UnlockNaturalDye {
                dye_id: "dye_01".into(),
            })
            .ok);
        engine.tick(300_000);
        let cp0 = engine.era2_crafts_panel();
        assert!(cp0.total_crafted >= 1);

        engine.era2.craftsmanship_energy = 30.0;
        assert!(engine.apply_command(GameCommand::Era2FocusCraftEngrave).ok);
        assert!(engine
            .apply_command(GameCommand::EngraveCraftGood {
                item_id: "craft_textile_01".into(),
            })
            .ok);
        let silver_before = engine.era2_overview_panel().silver_raw;
        assert!(engine.apply_command(GameCommand::SellAllCraftGoods).ok);
        assert!(engine.era2_overview_panel().silver_raw > silver_before);
    }

    #[test]
    fn era2_greenhouse_38_crops_14_honey_26_fragrances_and_auras_work() {
        assert_eq!(default_greenhouse_crops().len(), 38);
        assert_eq!(default_honey_products().len(), 14);
        assert_eq!(default_fragrances().len(), 26);
        assert_eq!(default_manor_auras().len(), 10);
        assert_eq!(default_logistics_facilities().len(), 8);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.era2.reputation = 100;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(100_000.0);
        engine.era2.reputation = 500;

        assert!(engine
            .apply_command(GameCommand::UnlockGreenhouseZone {
                zone_id: "tropical".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::UnlockGreenhouseZone {
                zone_id: "mediterranean".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleManorAura {
                aura_id: "aura_04".into(),
            })
            .ok);
        assert!(engine.apply_command(GameCommand::UnlockMasterFlorist).ok);

        engine.tick(7_800_000);
        let gp = engine.era2_greenhouse_panel();
        assert!(gp.total_greenhouse_harvests >= 1);
        assert!(gp.total_fragrances_distilled >= 2);
        assert!(gp.total_stock_count >= 3);
    }

    #[test]
    fn era2_cold_storage_logistics_and_daily_coffee_refill_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        snap.era2.reputation = 100;
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(10_000.0);

        assert!(engine.apply_command(GameCommand::UpgradeColdStorage).ok);
        assert!(engine
            .apply_command(GameCommand::BuildLogisticsFacility {
                facility_id: "log_01".into(),
            })
            .ok);
        assert_eq!(engine.era2_greenhouse_panel().cold_storage_tier, 1);
        assert_eq!(engine.era2_greenhouse_panel().logistics_speed_pct, 6);

        engine.era2.greenhouse.greenhouse_stock.insert("gh_coffee".into(), 1);
        assert!(engine.apply_command(GameCommand::DrinkGreenhouseCoffee).ok);
        assert_eq!(engine.hud_summary().focus_pct, 100);
        assert!(!engine.apply_command(GameCommand::DrinkGreenhouseCoffee).ok);
    }

    #[test]
    fn era2_commerce_120_orders_36_nobles_salons_and_auctions_work() {
        assert_eq!(crate::era2::commerce::default_order_templates().len(), 120);
        assert_eq!(crate::era2::commerce::default_noble_orders().len(), 36);
        assert_eq!(default_vips().len(), 12);
        assert_eq!(default_salon_themes().len(), 8);
        assert_eq!(default_auction_themes().len(), 12);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(10_000.0);
        engine.era2.trusteeship.raw_craft_supply_pool = 100.0;

        assert!(engine
            .apply_command(GameCommand::CompleteEra2Order {
                order_id: "ord_init_1".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::CompleteNobleOrder {
                order_id: "nob_01".into(),
            })
            .ok);
        engine.era2.commerce.total_orders_completed = 6;
        engine.era2.reputation = 40;
        assert!(engine.apply_command(GameCommand::StartTastingSalon).ok);
        assert!(engine.apply_command(GameCommand::StartPrivateAuction).ok);
        engine.era2.commerce.total_noble_orders_completed = 5;
        assert!(engine.apply_command(GameCommand::UnlockMasterAccountant).ok);

        let cp = engine.era2_commerce_panel();
        assert_eq!(cp.salons_completed, 1);
        assert_eq!(cp.auctions_completed, 1);
        assert!(!cp.last_auction_log.is_empty());
        assert!(cp.master_accountant_enabled);
    }

    #[test]
    fn era2_manor_8_rooms_52_furniture_48_rules_and_9_synergies_work() {
        assert_eq!(default_rooms().len(), 8);
        assert_eq!(default_style_sets().len(), 8);
        assert_eq!(default_furniture().len(), 52);
        assert_eq!(default_automation_rules().len(), 48);
        assert_eq!(default_partner_synergies().len(), 9);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(50_000.0);

        assert!(engine
            .apply_command(GameCommand::BuyFurniture {
                furniture_id: "furn_01".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::PromoteMaster {
                master_id: "aniu".into(),
            })
            .ok);
        assert!(engine
            .apply_command(GameCommand::ToggleMasterRule {
                rule_id: "rule_aniu_1".into(),
            })
            .ok);
        let mp = engine.era2_manor_panel();
        assert!(mp.comfort_total >= 12);
        assert_eq!(mp.masters[0].rank, 1);
        assert_eq!(mp.enabled_rules.len(), 1);
    }

    #[test]
    fn era2_tech_180_compendium_500_trials_and_manor_expo_work() {
        assert_eq!(default_era2_techs().len(), 180);
        assert_eq!(default_era2_inspirations().len(), 40);
        assert_eq!(default_era2_milestones().len(), 160);

        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(2_000_000_000.0);

        let first_tech = default_era2_techs()[0].id.clone();
        assert!(engine
            .apply_command(GameCommand::UnlockEra2Tech { tech_id: first_tech })
            .ok);
        engine.era2.progression.add_clue("e2_clue_vet", 1);
        assert!(engine
            .apply_command(GameCommand::UseEra2Clue {
                clue_id: "e2_clue_vet".into(),
            })
            .ok);
        let cp0 = engine.era2_compendium_panel();
        assert!(cp0.total_entries >= 500);
        assert_eq!(cp0.hinted_total, 1);

        // Satisfy Expo requirements & complete Manor Expo
        engine.era2.reputation = EXPO_REQUIRED_REP;
        engine.era2.greenhouse.continuous_fuel_secs = 4_000.0;
        engine.era2.commerce.total_noble_orders_completed = 12;
        engine.era2.livestock.discovered_shinies =
            (1..=4).map(|i| format!("s_{i}")).collect();
        engine.era2.livestock.pureblood_certified =
            (1..=3).map(|i| format!("p_{i}")).collect();
        for tid in ["trial_winter", "trial_noble", "trial_pureblood"] {
            assert!(engine
                .apply_command(GameCommand::CompleteEra2Trial {
                    trial_id: tid.into(),
                })
                .ok);
        }
        for t in default_era2_techs().into_iter().take(EXPO_REQUIRED_TECHS) {
            let _ = engine.apply_command(GameCommand::UnlockEra2Tech { tech_id: t.id });
        }
        engine.era2.workshops.total_batches = 84;
        engine.era2.cellar.total_uncorked = 42;
        engine.era2.crafts.total_crafted = 48;
        engine.era2.greenhouse.total_greenhouse_harvests = 38;

        assert!(engine.apply_command(GameCommand::CompleteManorExpo).ok);
        let cp1 = engine.era2_compendium_panel();
        assert!(cp1.expo_completed);
        assert!(cp1.era3_ready);
    }

    #[test]
    fn era2_auras_trials_style_sets_flux_and_inspirations_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(5_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);
        engine.era2.add_silver(500_000.0);

        // 1. aura_05 & style_03 boost dish buff duration (1.30 * 1.12)
        engine.era2.greenhouse.active_auras = vec!["aura_05".into(), "aura_08".into(), "aura_09".into(), "aura_10".into()];
        for room_id in ["room_02", "room_03", "room_04", "room_05", "room_06", "room_07", "room_08"] {
            let _ = engine.apply_command(GameCommand::UnlockManorRoom { room_id: room_id.into() });
        }
        // furn_03, furn_11, furn_19, furn_27 share style_03
        for fid in ["furn_03", "furn_11", "furn_19", "furn_27"] {
            assert!(engine.apply_command(GameCommand::BuyFurniture { furniture_id: fid.into() }).ok);
        }
        assert!(engine.era2.manor.has_style_set("style_03"));
        let mp = engine.era2_manor_panel();
        assert!(mp.comfort_total > engine.era2.manor.comfort_total()); // aura_10 +15%

        engine.era2.kitchen.cooked_stock.insert("dish_01".into(), 1);
        assert!(engine.apply_command(GameCommand::EatKitchenDish { slot: 1, dish_id: "dish_01".into() }).ok);
        let base_dur = find_dish("dish_01").unwrap().buff_duration_secs;
        let actual_dur = engine.era2.kitchen.active_slot_1.as_ref().unwrap().remaining_secs;
        assert!(actual_dur > base_dur * 1.40);

        // 2. aura_08 boosts craft sell silver (+20%)
        engine.era2.crafts.craft_stock.insert("craft_wood_01".into(), 1);
        let s0 = engine.era2.silver_coins.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::SellCraftGood { item_id: "craft_wood_01".into(), amount: 1 }).ok);
        let gained = engine.era2.silver_coins.to_f64_clamped() - s0;
        let expected_base = crate::era2::crafts::find_craft_recipe("craft_wood_01").unwrap().base_silver_price as f64;
        assert!((gained - expected_base * 1.20).abs() < 1e-3);

        // 3. aura_09 boosts dairy sell silver (+25%)
        engine.era2.goods.insert("fresh_milk".into(), 1);
        let s1 = engine.era2.silver_coins.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::SellEra2Good { good_id: "fresh_milk".into(), amount: 1 }).ok);
        let milk_gained = engine.era2.silver_coins.to_f64_clamped() - s1;
        assert!((milk_gained - 240.0 * 1.25).abs() < 1e-3);

        // 4. trial_noble boosts order silver (+20%)
        engine.era2.commerce.total_noble_orders_completed = 12;
        engine.era2.reputation = 3_000;
        assert!(engine.apply_command(GameCommand::CompleteEra2Trial { trial_id: "trial_noble".into() }).ok);
        engine.era2.trusteeship.raw_craft_supply_pool = 100.0;
        let ord_silver = engine.era2.commerce.active_orders[0].silver_reward as f64;
        let ord_id = engine.era2.commerce.active_orders[0].order_id.clone();
        let s2 = engine.era2.silver_coins.to_f64_clamped();
        assert!(engine.apply_command(GameCommand::CompleteEra2Order { order_id: ord_id }).ok);
        assert!(((engine.era2.silver_coins.to_f64_clamped() - s2) - ord_silver * 1.20).abs() < 1e-3);

        // 5. Offline flux uses comfort_flux_multiplier & expanded inspirations trigger
        engine.era2.livestock.total_animal_harvests = 10;
        engine.era2.greenhouse.cold_storage_tier = 3;
        engine.tick(120_000);
        assert!(engine.era2.progression.unlocked_inspirations.contains(&"e2i_02".to_string()));
        assert!(engine.era2.progression.unlocked_inspirations.contains(&"e2i_31".to_string()));

        let flux_before = engine.offline_flux_secs;
        let expected_flux_gain = 3600.0 * 0.25 * engine.era2.manor.comfort_flux_multiplier();
        engine.tick(120_000 + 3_600_000);
        assert!((engine.offline_flux_secs - flux_before - expected_flux_gain).abs() < 1.0);
    }

    #[test]
    fn era2_warehouse_overflow_auto_lock_and_compat_work() {
        let mut engine = GameEngine::new(0);
        engine.era2.unlocked = true;
        engine.era2.greenhouse.cold_storage_tier = 2; // 1.8x cold chain

        // Old save compatibility: warehouse_auto_lock defaults to true
        let legacy_json = serde_json::json!({
            "unlocked": true,
            "reputation": 10
        });
        let legacy_state: Era2State = serde_json::from_value(legacy_json).expect("legacy Era2State");
        assert!(legacy_state.warehouse_auto_lock);

        // Seed inventory:
        // 1) "egg" saturated to <= 50% (sluggish, should be skipped)
        engine.era2.goods.insert("egg".into(), 10);
        engine.era2.market_sales_count.insert("egg".into(), 10_000);
        // 2) "fresh_milk" healthy saturation, but active order locks it if raw_craft_supply_pool < req
        engine.era2.goods.insert("fresh_milk".into(), 5);
        engine.era2.commerce.active_orders = vec![crate::era2::commerce::ActiveOrder {
            order_id: "o1".into(),
            title: "t".into(),
            is_urgent: false,
            req_qty: 20,
            silver_reward: 100,
            rep_reward: 1,
            remaining_secs: 100.0,
        }];
        // 3) Engraved craft item (always reserved for auction/VIP)
        engine.era2.crafts.engraved_stock.insert("craft_01".into(), 2);
        // 4) Greenhouse item (cold chain applies, not locked)
        engine.era2.greenhouse.greenhouse_stock.insert("gh_coffee".into(), 3);

        let wh0 = engine.era2_warehouse_panel();
        assert!(wh0.auto_lock);
        assert!(wh0.items.iter().any(|i| i.item_id == "egg" && i.saturation_pct <= 50));
        assert!(wh0.items.iter().any(|i| i.item_id == "fresh_milk" && i.locked_for_orders));

        let s0 = engine.era2.silver_coins.to_f64_clamped();
        let res0 = engine.apply_command(GameCommand::SellAllEra2Overflow);
        assert!(res0.ok);
        // egg & fresh_milk & engraved craft_01 must remain, gh_coffee sold
        assert_eq!(engine.era2.goods.get("egg").copied().unwrap_or(0), 10);
        assert_eq!(engine.era2.goods.get("fresh_milk").copied().unwrap_or(0), 5);
        assert_eq!(engine.era2.crafts.engraved_stock.get("craft_01").copied().unwrap_or(0), 2);
        assert_eq!(engine.era2.greenhouse.greenhouse_stock.get("gh_coffee").copied().unwrap_or(0), 0);
        assert!(engine.era2.silver_coins.to_f64_clamped() > s0);

        // Disable auto-lock -> fresh_milk can now be sold as overflow, while sluggish egg still skipped
        assert!(engine.apply_command(GameCommand::SetEra2WarehouseAutoLock { enabled: false }).ok);
        let res1 = engine.apply_command(GameCommand::SellAllEra2Overflow);
        assert!(res1.ok);
        assert_eq!(engine.era2.goods.get("fresh_milk").copied().unwrap_or(0), 0);
        assert_eq!(engine.era2.goods.get("egg").copied().unwrap_or(0), 10);
    }

    #[test]
    fn era2_strict_and_lock_and_harvest_all_barns_work() {
        let mut snap = SaveSnapshot::default();
        snap.endgame.festival_completed = true;
        snap.resources.insert("coin".into(), BigNumber::from_f64(20_000_000.0));
        let mut engine = GameEngine::from_snapshot(snap).unwrap();
        assert!(engine.apply_command(GameCommand::EnterEra2).ok);

        // Even with max starting silver (5,000), only initial 4 tabs (incl. compendium) are unlocked
        let dq0 = engine.drawer_quick();
        assert_eq!(
            dq0.era2_unlocked_tabs,
            vec!["trusteeship", "livestock", "warehouse", "e2_compendium"]
        );
        assert!(!dq0.era2_unlock_roadmap.is_empty());
        // Progressive tech & milestone reveal + branch prerequisite check
        let e2_tp0 = engine.era2_tech_panel();
        assert_eq!(e2_tp0.total_tech_count, 180);
        assert_eq!(e2_tp0.techs.len(), 5);
        assert_eq!(e2_tp0.milestones.len(), 8);
        assert_eq!(e2_tp0.total_milestone_count, 160);
        assert!(!engine
            .apply_command(GameCommand::UnlockEra2Tech {
                tech_id: "e2t_livestock_02".into(),
            })
            .ok);
        assert!(dq0
            .era2_next_unlock_hint
            .as_deref()
            .is_some_and(|h| h.contains("四系加工坊")));
        assert_eq!(
            dq0.quick_actions.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            vec!["e2_harvest_barns", "e2_sell_overflow"]
        );

        // HarvestAllBarns works
        engine.era2.livestock.barns[0].ready_count = 3;
        assert!(engine.apply_command(GameCommand::HarvestAllBarns).ok);
        assert_eq!(engine.era2.livestock.barns[0].ready_count, 0);
        assert!(engine.era2.livestock.total_animal_harvests >= 1);

        // Unlock workshops only when ALL 3 AND conditions are met (including 15k new silver)
        engine.era2.livestock.barns.push(engine.era2.livestock.barns[0].clone());
        engine.era2.livestock.total_animal_harvests = 60;
        engine.era2.add_silver(2_000.0);
        let dq_low = engine.drawer_quick();
        assert!(!dq_low.era2_unlocked_tabs.contains(&"workshops".to_string()));
        engine.era2.add_silver(13_000.0);
        let dq1 = engine.drawer_quick();
        assert!(dq1.era2_unlocked_tabs.contains(&"workshops".to_string()));
        assert!(!dq1.era2_unlocked_tabs.contains(&"e2_tech".to_string()));
        assert!(dq1.quick_actions.iter().any(|a| a.id == "e2_overdrive"));

        // Commerce requires total_uncorked >= 3 AND tier2_plus_uncorked >= 1 AND earned >= 250k
        engine.era2.cellar.total_uncorked = 3;
        engine.era2.add_silver(250_000.0);
        assert!(!engine.era2.unlocked_tabs().contains(&"commerce".to_string()));
        engine.era2.cellar.tier2_plus_uncorked = 1;
        assert!(engine.era2.unlocked_tabs().contains(&"commerce".to_string()));
    }

