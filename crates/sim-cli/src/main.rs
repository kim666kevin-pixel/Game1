use std::fs;

use game_core::command::GameCommand;
use game_core::GameEngine;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let csv_path = args
        .windows(2)
        .find(|w| w[0] == "--csv")
        .map(|w| w[1].clone());
    let export_era1_path = args
        .windows(2)
        .find(|w| w[0] == "--export-era1-clear")
        .map(|w| w[1].clone());
    let export_era2_path = args
        .windows(2)
        .find(|w| w[0] == "--export-era2-clear")
        .map(|w| w[1].clone());
    let allow_force_jump = args.iter().any(|a| a == "--allow-force-jump");

    let mut engine = GameEngine::new(0);
    let mut now_ms: i64 = 0;
    let mut festival_day: Option<u32> = None;
    let mut csv_lines = vec![
        "day,rate,coins,plots,techs,comp,catches,mastery_lv".to_string(),
    ];

    for day in 1..=14 {
        for _hour in 0..8 {
            // Simulate realistic active periods (~20 min active/hour => ~4m active, ~56m background)
            engine.apply_command(GameCommand::PulseFocus { active_secs: 240.0 });
            now_ms += 3_600 * 1000;
            engine.tick(now_ms);
            engine.apply_command(GameCommand::HarvestAll {
                node_group: "farming".into(),
            });
            engine.apply_command(GameCommand::SellAll { category: None });
            engine.apply_command(GameCommand::IrrigateAll);
            engine.apply_command(GameCommand::OpenBottle);

            // Housing & Workforce allocation: prioritize reclaim when unlocking plots, keep 1+ on fishing/foraging
            engine.apply_command(GameCommand::UpgradeHousing);
            if engine.farming_panel().plots.len() < 12 {
                engine.apply_command(GameCommand::ReclaimIdleWorkforce);
                engine.apply_command(GameCommand::FillWorkforce {
                    node_id: "reclaim".into(),
                });
            }
            engine.apply_command(GameCommand::AllocateWorkforce {
                node_id: "fishing".into(),
                delta: 1,
            });
            engine.apply_command(GameCommand::AllocateWorkforce {
                node_id: "foraging".into(),
                delta: 1,
            });
            engine.apply_command(GameCommand::FillWorkforce {
                node_id: "forging".into(),
            });
            engine.apply_command(GameCommand::FillWorkforce {
                node_id: "farming".into(),
            });

            // Upgrade tools (hoe first for plot reclaim), irrigation & plots
            for tool_id in ["hoe", "sickle", "rod", "basket", "watering_can", "axe"] {
                engine.apply_command(GameCommand::UpgradeTool {
                    tool_id: tool_id.into(),
                });
            }
            engine.apply_command(GameCommand::UpgradeIrrigation);
            if engine.farming_panel().can_unlock_more {
                engine.apply_command(GameCommand::UnlockPlot);
            }

            // Tasks, milestones, clues, fishing spots & techs
            for t in engine.progression_panel().tasks {
                if t.claimable {
                    engine.apply_command(GameCommand::ClaimTask { task_id: t.task_id });
                }
            }
            engine.apply_command(GameCommand::ClaimAllMilestones);
            for clue in ["clue_farm", "clue_fish", "clue_forage", "clue_traveler", "clue_slate"] {
                engine.apply_command(GameCommand::UseClue {
                    clue_id: clue.into(),
                });
            }
            for s in engine.fishing_panel().spots {
                if !s.unlocked {
                    engine.apply_command(GameCommand::SelectFishingSpot { spot_id: s.id });
                }
            }
            if festival_day.is_none()
                && engine.apply_command(GameCommand::CompleteHarvestFestival).ok
            {
                festival_day = Some(day);
            }
            for tech in engine.progression_panel().techs {
                if !tech.unlocked {
                    engine.apply_command(GameCommand::UnlockTech { tech_id: tech.id });
                }
            }

            if festival_day.is_none()
                && engine.apply_command(GameCommand::CompleteHarvestFestival).ok
            {
                festival_day = Some(day);
            }
        }

        now_ms += 16 * 3_600 * 1000;
        engine.tick(now_ms);
        engine.apply_command(GameCommand::ConsumeOfflineFlux { secs: 1800.0 });

        let hud = engine.hud_summary();
        let plots = engine.farming_panel().plots.len();
        let fish = engine.fishing_panel();
        let forage = engine.foraging_panel();
        let tech = engine.tech_panel();
        let comp = engine.compendium_endgame_panel().compendium;

        println!(
            "Day {day:02} | rate={} | coins={} | plots={}/16 | techs={}/{} | insp={}/20 | comp={}/{} | fish={} | forage={} | mastery=Lv.{}",
            hud.rate_display,
            hud.coin_display,
            plots,
            tech.unlocked_tech_count,
            tech.total_tech_count,
            tech.unlocked_inspirations_count,
            comp.discovered_total,
            comp.total_entries,
            fish.total_catches,
            forage.total_forages,
            tech.mastery_global_level
        );
        csv_lines.push(format!(
            "{day},{},{},{plots},{},{},{},{},{}",
            hud.rate_display,
            hud.coin_display,
            tech.unlocked_tech_count,
            comp.discovered_total,
            fish.total_catches,
            forage.total_forages,
            tech.mastery_global_level
        ));
    }

    match festival_day {
        Some(d) => println!("Harvest Festival cleared on Day {d:02}!"),
        None => println!("Harvest Festival NOT cleared by Day 14."),
    }

    if let Some(out_path) = export_era1_path {
        let mut snap = engine.export_snapshot();
        let now_unix_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(snap.last_tick_ms);
        snap.last_tick_ms = now_unix_ms;
        let encoded = game_core::snapshot::encode_compressed_snapshot(&snap)
            .expect("encode era1 cleared snapshot");
        let path = std::path::Path::new(&out_path);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).expect("create save parent dir");
            }
        }
        fs::write(path, &encoded).expect("write era1 cleared save");
        let verify_bytes = fs::read(path).expect("read back save");
        let verified = game_core::snapshot::decode_compressed_snapshot(&verify_bytes)
            .expect("verify save CRC32 + gzip + schema");
        assert!(verified.endgame.festival_completed, "festival must be completed");
        assert!(!verified.era2.unlocked, "era2 must not be unlocked yet");
        let hud = engine.hud_summary();
        println!(
            "Exported Era1-cleared save: path={} bytes={} coins={} plots={}/16 workforce={} techs={}/80",
            out_path,
            encoded.len(),
            hud.coin_display,
            verified.plots.len(),
            verified.workforce.total_capacity,
            verified.unlocked_techs.len()
        );
        return;
    }

    // Era 2 simulation (Day 15 - Day 28)
    let mut expo_day: Option<u32> = None;
    if engine.apply_command(GameCommand::EnterEra2).ok {
        let mut cell_loaded = false;
        for day in 15..=28 {
            for _hour in 0..8 {
                engine.apply_command(GameCommand::PulseFocus { active_secs: 240.0 });
                now_ms += 3_600 * 1000;
                engine.tick(now_ms);

                engine.apply_command(GameCommand::UpgradeEra2Dorm);
                engine.apply_command(GameCommand::AllocateEra2Workforce {
                    node_id: "pasture".into(),
                    delta: 2,
                });
                engine.apply_command(GameCommand::AllocateEra2Workforce {
                    node_id: "workshops".into(),
                    delta: 4,
                });
                engine.apply_command(GameCommand::AllocateEra2Workforce {
                    node_id: "cellar".into(),
                    delta: 2,
                });
                engine.apply_command(GameCommand::AllocateEra2Workforce {
                    node_id: "kitchen".into(),
                    delta: 1,
                });
                engine.apply_command(GameCommand::AllocateEra2Workforce {
                    node_id: "crafts".into(),
                    delta: 3,
                });
                engine.apply_command(GameCommand::AllocateEra2Workforce {
                    node_id: "greenhouse".into(),
                    delta: 3,
                });

                engine.apply_command(GameCommand::UnlockMasterAniu);
                engine.apply_command(GameCommand::UnlockMasterBrewer);
                engine.apply_command(GameCommand::UnlockMasterChef);
                engine.apply_command(GameCommand::UnlockMasterEmbroiderer);
                engine.apply_command(GameCommand::UnlockMasterFlorist);
                engine.apply_command(GameCommand::UnlockMasterAccountant);

                for barn in engine.era2_livestock_panel().barns {
                    if barn.ready_count > 0 {
                        engine.apply_command(GameCommand::HarvestBarn { barn_id: barn.barn_id });
                    }
                    if barn.barn_id >= 2 && barn.barn_id <= 4 {
                        let pool = ["stream_duck", "guard_goose", "high_yield_quail"];
                        let sp = pool[(barn.barn_id as usize - 2) % pool.len()];
                        if barn.species_id != sp {
                            engine.apply_command(GameCommand::AssignBarnSpecies {
                                barn_id: barn.barn_id,
                                species_id: sp.into(),
                            });
                        }
                    }
                    if barn.tier < 4 {
                        engine.apply_command(GameCommand::BuildOrUpgradeBarn {
                            barn_id: Some(barn.barn_id),
                            target_tier: barn.tier + 1,
                        });
                    }
                }
                if engine.era2_livestock_panel().can_build_new_barn {
                    engine.apply_command(GameCommand::BuildOrUpgradeBarn {
                        barn_id: None,
                        target_tier: 1,
                    });
                }

                if !cell_loaded {
                    for slot in 1..=6 {
                        engine.apply_command(GameCommand::LoadCellarSlot {
                            slot_id: slot,
                            recipe_id: format!("cellar_{:02}", slot),
                            barrel_id: None,
                            target_tier: Some(2),
                        });
                    }
                    cell_loaded = true;
                }
                engine.apply_command(GameCommand::UncorkAllReadyCellar);

                for z in ["tropical", "mediterranean", "alpine"] {
                    engine.apply_command(GameCommand::UnlockGreenhouseZone { zone_id: z.into() });
                }
                engine.apply_command(GameCommand::UpgradeColdStorage);
                for i in 1..=8 {
                    engine.apply_command(GameCommand::BuildLogisticsFacility {
                        facility_id: format!("log_{:02}", i),
                    });
                }

                for ord in engine.era2_commerce_panel().active_orders {
                    engine.apply_command(GameCommand::CompleteEra2Order { order_id: ord.order_id });
                }
                for nob in engine.era2_commerce_panel().active_noble_orders {
                    engine.apply_command(GameCommand::CompleteNobleOrder { order_id: nob.order_id });
                }
                engine.apply_command(GameCommand::StartTastingSalon);
                engine.apply_command(GameCommand::StartPrivateAuction);

                engine.apply_command(GameCommand::SellAllEra2Goods);
                engine.apply_command(GameCommand::SellAllCraftGoods);
                engine.apply_command(GameCommand::SellAllGreenhouseGoods);
                engine.apply_command(GameCommand::ClaimAllEra2Milestones);

                // Breeding, dyes, rooms, furniture, clues
                engine.apply_command(GameCommand::ClaimAnimalBreeding);
                let ls_panel = engine.era2_livestock_panel();
                let breed_target = ls_panel
                    .species_catalog
                    .iter()
                    .find(|s| ls_panel.species_mastery.get(&s.id).copied().unwrap_or(0) >= 10)
                    .map(|s| s.id.clone())
                    .unwrap_or_else(|| "free_range_chicken".into());
                let pool = ["free_range_chicken", "stream_duck", "guard_goose", "high_yield_quail"];
                let chosen_breed = pool[(day as usize) % pool.len()];
                let final_breed = if ls_panel.species_mastery.get(chosen_breed).copied().unwrap_or(0) >= 10 {
                    chosen_breed.to_string()
                } else {
                    breed_target
                };
                if !engine
                    .apply_command(GameCommand::StartAnimalBreeding {
                        species_id: final_breed.clone(),
                        use_catalyst: true,
                    })
                    .ok
                {
                    engine.apply_command(GameCommand::StartAnimalBreeding {
                        species_id: final_breed,
                        use_catalyst: false,
                    });
                }
                for d in 1..=16 {
                    engine.apply_command(GameCommand::UnlockNaturalDye {
                        dye_id: format!("dye_{:02}", d),
                    });
                }
                for r in 2..=8 {
                    engine.apply_command(GameCommand::UnlockManorRoom {
                        room_id: format!("room_{:02}", r),
                    });
                }
                for f in 1..=52 {
                    engine.apply_command(GameCommand::BuyFurniture {
                        furniture_id: format!("furn_{:02}", f),
                    });
                }
                for cid in ["e2_clue_vet", "e2_clue_cellar", "e2_clue_chef", "e2_clue_dye", "e2_clue_salon"] {
                    engine.apply_command(GameCommand::UseEra2Clue { clue_id: cid.into() });
                }

                for t in engine.era2_tech_panel().techs {
                    if !t.unlocked {
                        engine.apply_command(GameCommand::UnlockEra2Tech { tech_id: t.id });
                    }
                }
                for tr in engine.era2_compendium_panel().trials {
                    if tr.can_complete && !tr.completed {
                        engine.apply_command(GameCommand::CompleteEra2Trial { trial_id: tr.id });
                    }
                }
                if expo_day.is_none()
                    && engine.apply_command(GameCommand::CompleteManorExpo).ok
                {
                    expo_day = Some(day);
                }
            }

            now_ms += 16 * 3_600 * 1000;
            engine.tick(now_ms);
            engine.apply_command(GameCommand::Era2FocusOverdrive);
            engine.apply_command(GameCommand::Era2FocusCellarWarp);

            let ov = engine.era2_overview_panel();
            let tp = engine.era2_tech_panel();
            let cp = engine.era2_compendium_panel();
            println!(
                "Day {day:02} (Era2) | silver={} | rep={} | techs={}/{} | comp={}/{}",
                ov.silver_display,
                ov.reputation,
                tp.unlocked_tech_count,
                tp.total_tech_count,
                cp.discovered_total,
                cp.total_entries
            );
        }
        match expo_day {
            Some(d) => println!("Manor Expo cleared on Day {d:02}!"),
            None => println!("Manor Expo NOT cleared by Day 28."),
        }

        if let Some(ref out_path) = export_era2_path {
            let snap = engine.export_snapshot();
            match game_core::snapshot::encode_compressed_snapshot(&snap) {
                Ok(bytes) => {
                    if let Err(e) = fs::write(out_path, bytes) {
                        eprintln!("failed to write era2 clear save {out_path}: {e}");
                    } else {
                        println!("Exported Era 2 cleared save -> {out_path}");
                    }
                }
                Err(e) => eprintln!("failed to encode era2 clear save: {e}"),
            }
        }

        // Day 29 - Day 42 Era 3 simulation
        if engine.apply_command(GameCommand::EnterEra3).ok {
            let mut charter_day: Option<u32> = None;
            for day in 29..=42 {
                for hour in 0..8 {
                    engine.apply_command(GameCommand::PulseFocus { active_secs: 240.0 });
                    now_ms += 3_600 * 1000;
                    engine.tick(now_ms);
                    engine.apply_command(GameCommand::UpgradeEra3Housing);
                    engine.apply_command(GameCommand::ApplyEra3WorkforcePreset {
                        preset_id: if day >= 34 && engine.era3_militia_panel().max_stage_cleared < 40 {
                            "militia".into()
                        } else if day % 2 == 0 {
                            "science".into()
                        } else {
                            "balanced".into()
                        },
                    });
                    engine.apply_command(GameCommand::CollectEra3AllOutputs);
                    engine.apply_command(GameCommand::SellAllEra3Overflow);
                    engine.apply_command(GameCommand::ClaimEra3BattleLoot);
                    engine.apply_command(GameCommand::UpgradeEra3Academy);
                    engine.apply_command(GameCommand::UpgradeEra3Defense);
                    for wid in ["smelter", "blacksmith", "kiln", "lumber_stone"] {
                        engine.apply_command(GameCommand::UpgradeEra3WorkshopQueues {
                            workshop_id: wid.into(),
                        });
                    }
                    if hour == 0 {
                        engine.apply_command(GameCommand::SetEra3WorkshopRecipe {
                            workshop_id: "blacksmith".into(),
                            queue_idx: 0,
                            recipe_id: if day >= 35 {
                                "e3_rec_42".into()
                            } else if day >= 33 {
                                "e3_rec_37".into()
                            } else {
                                "e3_rec_25".into()
                            },
                        });
                        engine.apply_command(GameCommand::SetEra3WorkshopRecipe {
                            workshop_id: "kiln".into(),
                            queue_idx: 0,
                            recipe_id: "e3_rec_53".into(),
                        });
                    }
                    engine.apply_command(GameCommand::ToggleEra3AutoBattle { enabled: true });
                    for mid in ["map_03", "map_04", "map_05", "map_06", "map_07"] {
                        engine.apply_command(GameCommand::OpenEra3Map {
                            map_id: mid.into(),
                        });
                    }
                    for hid in 1..=12 {
                        engine.apply_command(GameCommand::BuildEra3Hydro {
                            facility_id: format!("hydro_{hid:02}"),
                        });
                    }
                    let snap_r = &engine.export_snapshot().era3.research;
                    let need_next_topic = snap_r
                        .active_topic_id
                        .as_ref()
                        .is_none_or(|id| snap_r.completed_topics.contains(id));
                    if need_next_topic {
                        for tid in 1..=24 {
                            let cand = format!("topic_{tid:02}");
                            if !snap_r.completed_topics.contains(&cand)
                                && engine
                                    .apply_command(GameCommand::SelectEra3ResearchTopic {
                                        topic_id: cand,
                                    })
                                    .ok
                            {
                                break;
                            }
                        }
                    }
                    engine.apply_command(GameCommand::Era3FocusRelicAccelerate);
                    engine.apply_command(GameCommand::Era3FocusOverdrive);
                    engine.apply_command(GameCommand::Era3FocusScienceBurst);
                    engine.apply_command(GameCommand::Era3FocusMilitiaInspire);
                    engine.apply_command(GameCommand::Era3FocusGoldForge);
                    for rid in 1..=36 {
                        if engine
                            .apply_command(GameCommand::StartEra3RelicRepair {
                                relic_id: format!("relic_{rid:02}"),
                            })
                            .ok
                        {
                            break;
                        }
                    }
                    for tid in 1..=180 {
                        engine.apply_command(GameCommand::UnlockEra3Tech {
                            tech_id: format!("e3_tech_{tid:03}"),
                        });
                    }
                    for tr in ["trial_flood", "trial_bandit", "trial_infra"] {
                        engine.apply_command(GameCommand::CompleteEra3Trial {
                            trial_id: tr.into(),
                        });
                    }
                    engine.apply_command(GameCommand::ClaimAllEra3Milestones);
                    if charter_day.is_none()
                        && engine.apply_command(GameCommand::CompleteEra3TownCharter).ok
                    {
                        charter_day = Some(day);
                    }
                }
                now_ms += 16 * 3_600 * 1000;
                engine.tick(now_ms);
                let ov3 = engine.era3_overview_panel();
                let pr3 = engine.era3_progression_panel();
                let ml3 = engine.era3_militia_panel();
                println!(
                    "Day {day:02} (Era3) | coins={} | sci={:.0} | pop={} | stage={}/40 | techs={}/{} | tabs={}/11",
                    ov3.town_coins_display,
                    ov3.science_points,
                    ov3.workforce.total_capacity,
                    ml3.max_stage_cleared,
                    pr3.unlocked_techs_count,
                    pr3.total_techs_count,
                    ov3.unlocked_tabs.len()
                );
            }
            match charter_day {
                Some(d) => println!("Town Charter cleared on Day {d:02}!"),
                None => println!("Era 3 Day 29-42 simulation completed (charter conditions tracked)."),
            }
            let t0 = std::time::Instant::now();
            now_ms += 48 * 3_600 * 1000;
            engine.tick(now_ms);
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
            println!("Era 3 48h offline tick elapsed: {elapsed_ms:.2} ms (< 250 ms target)");

            // Era 4 simulation (Day 43 - Day 56, with Day 45 Tier-1 Prestige)
            if !engine.era3_progression_panel().town_charter_completed {
                if allow_force_jump {
                    eprintln!("[WARN] --allow-force-jump enabled: bypassing Era 3 town_charter gate.");
                    let mut snap = engine.export_snapshot();
                    snap.era3.unlock_metrics.town_charter_completed = true;
                    snap.era3.progression.town_charter_completed = true;
                    engine = GameEngine::from_snapshot(snap).expect("valid snapshot");
                } else {
                    let p3 = engine.era3_progression_panel();
                    let snap = engine.export_snapshot();
                    eprintln!(
                        "[GATE FAIL] Era 3 -> Era 4 门控未满足 (town_charter_completed=false): unlocked_techs={}, discovered_compendium={}, completed_trials={}, total_town_coins_earned={:.2}, militia_stage={}, relics={}/18, frags={}, topics={}, map07={}",
                        p3.unlocked_techs_count,
                        p3.discovered_compendium_count,
                        p3.completed_trials.len(),
                        snap.era3.era3_total_town_coins_earned.to_f64_clamped(),
                        snap.era3.militia.max_stage_cleared,
                        snap.era3.research.repaired_relics.len(),
                        snap.era3.research.fragments_total,
                        snap.era3.research.completed_topics.len(),
                        snap.era3.wilderness.maps.get("map_07").is_some_and(|m| m.unlocked),
                    );
                    std::process::exit(1);
                }
            }
            if engine.apply_command(GameCommand::EnterEra4).ok {
                let mut prestiged = false;
                let e4_tech_ids: Vec<String> = game_core::era4::catalog::tech_compendium_catalog()
                    .techs
                    .iter()
                    .map(|t| t.id.clone())
                    .collect();
                let e4_unit_ids: Vec<String> =
                    game_core::era4::catalog::guilds_specialists_combat_catalog()
                        .army_units
                        .iter()
                        .map(|u| u.id.clone())
                        .collect();
                let e4_pub_ids: Vec<String> = game_core::era4::catalog::trade_bank_print_catalog()
                    .publications
                    .iter()
                    .map(|p| p.id.clone())
                    .collect();
                for day in 43..=56 {
                    for _hour in 0..8 {
                        engine.apply_command(GameCommand::PulseFocus { active_secs: 240.0 });
                        now_ms += 3_600 * 1000;
                        engine.tick(now_ms);

                        let _ = engine.apply_command(GameCommand::ExpandEra4Grid);
                        for (idx, bid) in [
                            "commerce_plaza",
                            "citizen_tenement",
                            "clock_tower",
                            "chamber_bank",
                            "freight_station",
                            "central_park",
                            "waterworks",
                            "commerce_plaza",
                        ]
                        .iter()
                        .enumerate()
                        {
                            let _ = engine.apply_command(GameCommand::PlaceEra4Building {
                                x: (idx % 8) as u8,
                                y: (idx / 8) as u8,
                                building_id: (*bid).into(),
                            });
                        }
                        for y in 1..=7_u8 {
                            for x in 0..=7_u8 {
                                let bid = if x % 3 == 0 {
                                    "citizen_tenement"
                                } else if x % 3 == 1 {
                                    "commerce_plaza"
                                } else {
                                    "clock_tower"
                                };
                                let _ = engine.apply_command(GameCommand::PlaceEra4Building {
                                    x,
                                    y,
                                    building_id: bid.into(),
                                });
                            }
                        }
                        for y in 0..=7_u8 {
                            for x in 0..=7_u8 {
                                let _ = engine.apply_command(GameCommand::UpgradeEra4Building { x, y });
                            }
                        }
                        let _ = engine.apply_command(GameCommand::ApplyEra4WorkforcePreset {
                            preset_id: "balanced".into(),
                        });
                        if day >= 49
                            && engine.export_snapshot().era4.military_council.max_stage_cleared < 60
                        {
                            let _ = engine.apply_command(GameCommand::FillEra4Workforce {
                                node_id: "soldier".into(),
                            });
                        }
                        let _ = engine.apply_command(GameCommand::BuildEra4SteamFactory {
                            factory_id: "steam_coal_shaft".into(),
                        });
                        let _ = engine.apply_command(GameCommand::BuildEra4SteamFactory {
                            factory_id: "steam_watt_engine".into(),
                        });
                        let _ = engine.apply_command(GameCommand::BuildEra4SteamFactory {
                            factory_id: "steam_fertilizer".into(),
                        });
                        let _ = engine.apply_command(GameCommand::CollectEra4SteamOutputs);
                        let _ = engine.apply_command(GameCommand::BuyEra4Caravan {
                            caravan_id: "caravan_01".into(),
                        });
                        let _ = engine.apply_command(GameCommand::AssignEra4CaravanRoute {
                            caravan_id: "caravan_01".into(),
                            origin_city_id: "salt_lake".into(),
                            target_city_id: "anvil_fort".into(),
                            insured: true,
                        });
                        let _ = engine.apply_command(GameCommand::CollectEra4CaravanProfits);
                        let _ = engine.apply_command(GameCommand::SellAllEra4Overflow);
                        let _ = engine.apply_command(GameCommand::ToggleEra4AutoExpedition {
                            enabled: true,
                        });
                        if engine.export_snapshot().era4.military_council.max_stage_cleared < 60 {
                            for _ in 0..25 {
                                for uid in &e4_unit_ids {
                                    let _ = engine.apply_command(GameCommand::RecruitEra4ArmyUnit {
                                        unit_id: uid.clone(),
                                    });
                                }
                            }
                        }
                        let _ = engine.apply_command(GameCommand::Era4FocusExpeditionVolley);
                        let _ = engine.apply_command(GameCommand::ClaimEra4BattleLoot);
                        for pid in &e4_pub_ids {
                            let _ = engine.apply_command(GameCommand::PublishEra4Edition {
                                pub_id: pid.clone(),
                            });
                        }
                        for tid in &e4_tech_ids {
                            let _ = engine.apply_command(GameCommand::UnlockEra4Tech {
                                tech_id: tid.clone(),
                            });
                        }
                        for tr in ["trade_blockade", "steam_overload", "relocation_sprint_36h"] {
                            let _ = engine.apply_command(GameCommand::CompleteEra4Trial {
                                trial_id: tr.into(),
                            });
                        }
                        let _ = engine.apply_command(GameCommand::CompleteEra4FoundingExpo);
                    }
                    if day == 45 && !prestiged {
                        if engine
                            .apply_command(GameCommand::ExecuteEra4Reincarnation {
                                terrain_id: "canal_city".into(),
                            })
                            .ok
                        {
                            prestiged = true;
                            let _ = engine.apply_command(GameCommand::UnlockEra4BlueprintNode {
                                node_id: "bp_rush_01".into(),
                            });
                        }
                    }
                    now_ms += 16 * 3_600 * 1000;
                    engine.tick(now_ms);
                    let ov4 = engine.era4_overview_panel();
                    let pp4 = engine.era4_prestige_panel();
                    println!(
                        "Day {day:02} (Era4) | gold={} | rate={} | pop={} | grid={}x{}({}) | prestige={} | bp={}/48 | tabs={}/11",
                        ov4.guild_gold_display,
                        ov4.era4_rate_display,
                        ov4.workforce.total_capacity,
                        ov4.grid_size,
                        ov4.grid_buildings_built,
                        ov4.grid_net_pollution,
                        pp4.reincarnation_count,
                        pp4.unlocked_blueprints_count,
                        ov4.unlocked_tabs.len()
                    );
                }
                println!("Era 4 Day 43-56 simulation completed (prestiged={prestiged}).");

                // Era 5 simulation (Day 57 - Day 70)
                if !engine.era4_progression_panel().founding_expo_completed {
                    if allow_force_jump {
                        eprintln!("[WARN] --allow-force-jump enabled: bypassing Era 4 founding_expo gate.");
                        let mut snap = engine.export_snapshot();
                        snap.era4.progression.founding_expo_completed = true;
                        snap.era4.unlock_metrics.founding_expo_completed = true;
                        engine = GameEngine::from_snapshot(snap).expect("valid snapshot");
                    } else {
                        let p4 = engine.era4_progression_panel();
                        let snap = engine.export_snapshot();
                        eprintln!(
                            "[GATE FAIL] Era 4 -> Era 5 门控未满足 (founding_expo_completed=false): unlocked_techs={}, discovered_compendium={}, completed_trials={}, guild_gold_earned={:.2}, stage={}/60, jade={}, guilds_avg={:.2}",
                            p4.unlocked_techs_count,
                            p4.discovered_compendium_count,
                            snap.era4.progression.completed_trials.len(),
                            snap.era4.era4_total_guild_gold_earned.to_f64_clamped(),
                            snap.era4.military_council.max_stage_cleared,
                            snap.era4.military_council.has_jade_seal_fragment,
                            snap.era4.guilds.average_guild_level(),
                        );
                        std::process::exit(1);
                    }
                }
                if engine.apply_command(GameCommand::EnterEra5).ok {
                    let mut charter_day: Option<u32> = None;
                    let all_tech_ids: Vec<String> = game_core::era5::catalog::tech_compendium_catalog()
                        .techs
                        .iter()
                        .map(|t| t.id.clone())
                        .collect();
                    let all_railways: Vec<String> = game_core::era5::catalog::provinces_railways_catalog()
                        .railways
                        .iter()
                        .map(|r| r.id.clone())
                        .collect();
                    let all_megaprojects: Vec<String> = game_core::era5::catalog::wonders_governors_catalog()
                        .megaprojects
                        .iter()
                        .map(|m| m.id.clone())
                        .collect();

                    for day in 57..=70 {
                        for _hour in 0..8 {
                            engine.apply_command(GameCommand::PulseFocus { active_secs: 240.0 });
                            now_ms += 3_600 * 1000;
                            engine.tick(now_ms);

                            let _ = engine.apply_command(GameCommand::HarvestEra5Provinces);
                            let _ = engine.apply_command(GameCommand::ApplyEra5WorkforcePreset {
                                preset_id: if day >= 62 { "frontier_war" } else { "heavy_ind" }.into(),
                            });
                            for pid in [
                                "great_plains",
                                "equatorial_rainforest",
                                "golden_desert",
                                "polar_tundra",
                                "volcanic_islands",
                                "azure_archipelago",
                            ] {
                                let _ = engine.apply_command(GameCommand::OpenEra5Province {
                                    province_id: pid.into(),
                                });
                                let _ = engine.apply_command(GameCommand::UpgradeEra5Province {
                                    province_id: pid.into(),
                                });
                                let _ = engine.apply_command(GameCommand::BuildEra5ProvinceFacility {
                                    province_id: pid.into(),
                                });
                            }
                            let _ = engine.apply_command(GameCommand::SetEra5IndustryRecipe {
                                line_id: "petrochemical".into(),
                                queue_idx: 0,
                                recipe_id: "synthetic_fertilizer".into(),
                            });
                            let _ = engine.apply_command(GameCommand::SellAllEra5Overflow);
                            for rid in &all_railways {
                                let _ = engine.apply_command(GameCommand::BuildEra5Railway {
                                    railway_id: rid.clone(),
                                });
                            }
                            for (pid, tpl) in [
                                ("great_plains", "gov_max_grain"),
                                ("equatorial_rainforest", "gov_eco_balance"),
                                ("golden_desert", "gov_heavy_petro"),
                                ("polar_tundra", "gov_aurora_research"),
                            ] {
                                let _ = engine.apply_command(GameCommand::AssignEra5Governor {
                                    province_id: pid.into(),
                                    template_id: tpl.into(),
                                });
                            }
                            for tid in &all_tech_ids {
                                let _ = engine.apply_command(GameCommand::UnlockEra5Tech {
                                    tech_id: tid.clone(),
                                });
                            }
                            for uid in [
                                "unit_breech_artillery",
                                "unit_steam_tank",
                                "unit_rail_gun",
                                "unit_marines",
                                "unit_ski_jaeger",
                                "unit_balloon_recon",
                            ] {
                                let _ = engine.apply_command(GameCommand::RecruitEra5ArmyUnit {
                                    unit_id: uid.into(),
                                });
                            }
                            let _ = engine.apply_command(GameCommand::CollectEra5FrontierRewards);
                            for mp in &all_megaprojects {
                                let _ = engine.apply_command(GameCommand::StartEra5MegaprojectStage {
                                    project_id: mp.clone(),
                                });
                            }
                            for wid in ["hanging_gardens", "great_library"] {
                                let _ = engine.apply_command(GameCommand::StartEra5WonderStage {
                                    wonder_id: wid.into(),
                                });
                            }
                            let _ = engine.apply_command(GameCommand::Era5FocusWonderRush);
                            let _ = engine.apply_command(GameCommand::DisplayEra5MuseumWing {
                                wing_id: "wing_aquatic".into(),
                            });
                            let _ = engine.apply_command(GameCommand::DisplayEra5MuseumWing {
                                wing_id: "wing_insect".into(),
                            });
                            let _ = engine.apply_command(GameCommand::BuildEra5Ship {
                                ship_id: "ship_paddle_frigate".into(),
                            });
                            let _ = engine.apply_command(GameCommand::DispatchEra5Fleet {
                                ship_id: "ship_paddle_frigate".into(),
                                sea_id: "sea_emerald".into(),
                            });
                            let _ = engine.apply_command(GameCommand::CollectEra5VoyageRewards);
                            if charter_day.is_none()
                                && engine
                                    .apply_command(GameCommand::CompleteEra5ElectrificationExpo)
                                    .ok
                            {
                                charter_day = Some(day);
                            }
                        }
                        now_ms += 16 * 3_600 * 1000;
                        engine.tick(now_ms);
                        let ov5 = engine.era5_overview_panel();
                        let fr5 = engine.era5_frontier_panel();
                        let wd5 = engine.era5_wonders_panel();
                        let tp5 = engine.era5_tech_panel();
                        println!(
                            "Day {day:02} (Era5) | pounds={} | rate={} | pop={} | stage={}/100 | mega={}/6 | wonders={}/2 | techs={}/220 | tabs={}/11",
                            ov5.treasury_pounds_display,
                            ov5.era5_rate_display,
                            ov5.workforce.total_capacity,
                            fr5.max_stage_cleared,
                            wd5.completed_megaprojects_count,
                            wd5.completed_wonders_count,
                            tp5.unlocked_techs_count,
                            ov5.unlocked_tabs.len()
                        );
                    }
                    match charter_day {
                        Some(d) => println!("Era 5 Electrification Charter cleared on Day {d:02}!"),
                        None => println!("Era 5 Day 57-70 simulation completed (charter tracked)."),
                    }
                    let t5_0 = std::time::Instant::now();
                    now_ms += 48 * 3_600 * 1000;
                    engine.tick(now_ms);
                    let elapsed5_ms = t5_0.elapsed().as_secs_f64() * 1000.0;
                    println!("Era 5 48h offline tick elapsed: {elapsed5_ms:.2} ms (< 250 ms target)");

                    // Era 6 simulation (Day 71 - Day 84+)
                    if !engine.export_snapshot().era5.progression.electrification_charter_completed {
                        if allow_force_jump {
                            eprintln!("[WARN] --allow-force-jump enabled: bypassing Era 5 electrification_charter gate.");
                            let mut snap = engine.export_snapshot();
                            snap.era5.progression.electrification_charter_completed = true;
                            snap.era5.unlock_metrics.electrification_charter_completed = true;
                            // Ensure both Era 5 wonders are recorded for the 8-wonder total check
                            for wid in ["hanging_gardens", "great_library"] {
                                let entry = snap
                                    .era5
                                    .wonders
                                    .wonders
                                    .entry(wid.into())
                                    .or_insert_with(|| game_core::era5::wonders::ConstructionRuntime {
                                        id: wid.into(),
                                        completed_stages: 10,
                                        in_progress: false,
                                        stage_elapsed_secs: 0.0,
                                    });
                                entry.completed_stages = 10;
                                entry.in_progress = false;
                            }
                            engine = GameEngine::from_snapshot(snap).expect("valid snapshot");
                        } else {
                            let snap = engine.export_snapshot();
                            eprintln!(
                                "[GATE FAIL] Era 5 -> Era 6 门控未满足 (electrification_charter_completed=false): unlocked_techs={}, total_pounds_earned={:.2}, wonders_completed={}",
                                snap.era5.progression.unlocked_techs.len(),
                                snap.era5.era5_total_pounds_earned.to_f64_clamped(),
                                snap.era5.wonders.completed_wonders_count()
                            );
                            std::process::exit(1);
                        }
                    }
                    if engine.apply_command(GameCommand::EnterEra6).ok {
                        let e6_plants: Vec<String> = game_core::era6::catalog::grid_compute_ecology_catalog()
                            .power_plants
                            .iter()
                            .map(|p| p.id.clone())
                            .collect();
                        let e6_crops: Vec<String> = game_core::era6::catalog::vertical_farms_frontier_catalog()
                            .super_crops
                            .iter()
                            .map(|c| c.id.clone())
                            .collect();
                        let e6_affixes: Vec<String> = game_core::era6::catalog::vertical_farms_frontier_catalog()
                            .gene_affixes
                            .iter()
                            .take(4)
                            .map(|a| a.id.clone())
                            .collect();
                        let e6_topics: Vec<String> = game_core::era6::catalog::vertical_farms_frontier_catalog()
                            .frontier_topics
                            .iter()
                            .map(|t| t.id.clone())
                            .collect();
                        let e6_covenants: Vec<String> = game_core::era6::catalog::central_bank_council_forces_catalog()
                            .global_covenants
                            .iter()
                            .map(|c| c.id.clone())
                            .collect();
                        let e6_units: Vec<String> = game_core::era6::catalog::central_bank_council_forces_catalog()
                            .defense_units
                            .iter()
                            .map(|u| u.id.clone())
                            .collect();
                        let e6_wonders: Vec<String> = game_core::era6::catalog::wonders_gateway_catalog()
                            .wonders
                            .iter()
                            .map(|w| w.id.clone())
                            .collect();
                        let e6_coords: Vec<String> = game_core::era6::catalog::wonders_gateway_catalog()
                            .multiverse_gateway
                            .iter()
                            .map(|c| c.id.clone())
                            .collect();
                        let e6_techs: Vec<String> = game_core::era6::catalog::tech_compendium_catalog()
                            .techs
                            .iter()
                            .map(|t| t.id.clone())
                            .collect();
                        let e6_milestones: Vec<String> = game_core::era6::catalog::tech_compendium_catalog()
                            .milestones
                            .iter()
                            .map(|m| m.id.clone())
                            .collect();
                        let e6_trials: Vec<String> = game_core::era6::catalog::tech_compendium_catalog()
                            .trials
                            .iter()
                            .map(|t| t.id.clone())
                            .collect();
                        let e6_genes: Vec<String> = game_core::era6::catalog::prestige_challenges_timelines_catalog()
                            .gene_tree
                            .iter()
                            .map(|g| g.id.clone())
                            .collect();

                        // Reserve Era 6 star challenges ahead of time for Run #2 (no last-second cheese)
                        let _ = engine.apply_command(GameCommand::ToggleEra6Challenge {
                            challenge_id: "ch_eternal_winter".into(),
                            selected: true,
                        });
                        let _ = engine.apply_command(GameCommand::ToggleEra6Challenge {
                            challenge_id: "ch_minimal_workshop".into(),
                            selected: true,
                        });
                        let mut reincarnated_e6 = false;
                        let mut settled_challenge_run = false;
                        let mut spark_endgame_day: Option<u32> = None;

                        for day in 71..=84 {
                            for hour in 0..8 {
                                engine.apply_command(GameCommand::PulseFocus { active_secs: 240.0 });
                                now_ms += 3_600 * 1000;
                                engine.tick(now_ms);

                                let _ = engine.apply_command(GameCommand::ApplyEra6WorkforcePreset {
                                    preset_id: if day >= 79 { "wonder_expedition" } else if day >= 75 { "agri_research" } else { "energy_compute" }.into(),
                                });

                                // Grid & Compute
                                for pid in &e6_plants {
                                    if pid != "supercritical_thermal" {
                                        let _ = engine.apply_command(GameCommand::BuildEra6PowerPlant {
                                            plant_id: pid.clone(),
                                        });
                                    }
                                }
                                let _ = engine.apply_command(GameCommand::BuildEra6CarbonCaptureTower);
                                let _ = engine.apply_command(GameCommand::ElectrifyEra6LegacyFactory);
                                let _ = engine.apply_command(GameCommand::UpgradeEra6ComputeCenter);
                                let _ = engine.apply_command(GameCommand::ToggleEra6AiOptimizer { enabled: true });
                                for slot in 0..36 {
                                    let _ = engine.apply_command(GameCommand::ConfigureEra6ScriptSlot {
                                        slot_idx: slot,
                                        enabled: true,
                                        condition: "always".into(),
                                        action: "rebalance_grid".into(),
                                        subroutine_id: Some("sub_macro".into()),
                                    });
                                }

                                // Central Bank & Derivatives
                                let _ = engine.apply_command(GameCommand::SetEra6InterestRate { rate_pct: 6.5 });
                                let _ = engine.apply_command(GameCommand::SetEra6QuantRule {
                                    enabled: true,
                                    derivative_id: "deriv_nasdaq_tech".into(),
                                    buy_below_pct: 95.0,
                                    sell_above_pct: 105.0,
                                    leverage: 5,
                                    margin_per_trade: 50_000.0,
                                    margin_pct_of_credits: None,
                                });
                                let _ = engine.apply_command(GameCommand::OpenEra6Derivative {
                                    derivative_id: "deriv_eur_usd".into(),
                                    is_long: true,
                                    leverage: 4,
                                    margin_credits: 20_000.0,
                                    take_profit_pct: Some(10.0),
                                    stop_loss_pct: Some(10.0),
                                });
                                let _ = engine.apply_command(GameCommand::SellAllEra6Overflow);

                                // Techs & Milestones
                                for tid in &e6_techs {
                                    let _ = engine.apply_command(GameCommand::UnlockEra6Tech {
                                        tech_id: tid.clone(),
                                    });
                                }
                                for mid in &e6_milestones {
                                    let _ = engine.apply_command(GameCommand::ClaimEra6Milestone {
                                        milestone_id: mid.clone(),
                                    });
                                }

                                // Vertical Farm & Frontier University
                                for _ in 0..5 {
                                    let _ = engine.apply_command(GameCommand::ExpandEra6VerticalFarm);
                                }
                                let _ = engine.apply_command(GameCommand::ClaimEra6GeneFusion);
                                let _ = engine.apply_command(GameCommand::Era6FocusGeneLosslessFusion);
                                if let Some(crop_id) = e6_crops.get((day as usize * 8 + hour) % e6_crops.len()) {
                                    let _ = engine.apply_command(GameCommand::StartEra6GeneFusion {
                                        crop_id: crop_id.clone(),
                                        affix_ids: e6_affixes.clone(),
                                    });
                                }
                                for tid in &e6_topics {
                                    let _ = engine.apply_command(GameCommand::StartEra6FrontierTopic {
                                        topic_id: tid.clone(),
                                    });
                                }

                                // Council & 150-stage Expedition
                                for cid in &e6_covenants {
                                    let _ = engine.apply_command(GameCommand::PassEra6Covenant {
                                        covenant_id: cid.clone(),
                                    });
                                }
                                for (idx, cid) in e6_covenants.iter().take(10).enumerate() {
                                    let _ = engine.apply_command(GameCommand::EquipEra6Covenant {
                                        covenant_id: cid.clone(),
                                        equip: idx < 10,
                                    });
                                }
                                for uid in &e6_units {
                                    let _ = engine.apply_command(GameCommand::RecruitEra6DefenseUnit {
                                        unit_id: uid.clone(),
                                    });
                                }
                                let _ = engine.apply_command(GameCommand::ToggleEra6ExpeditionPush { enabled: true });
                                let _ = engine.apply_command(GameCommand::CollectEra6ExpeditionRewards);

                                // Wonders & Spark Tower
                                for wid in &e6_wonders {
                                    let _ = engine.apply_command(GameCommand::StartEra6WonderStage {
                                        wonder_id: wid.clone(),
                                    });
                                }
                                let _ = engine.apply_command(GameCommand::StartEra6SparkTowerStage);
                                let _ = engine.apply_command(GameCommand::Era6FocusSynchronousWarp);
                                let _ = engine.apply_command(GameCommand::Era6FocusQuantumOverclock);
                                let _ = engine.apply_command(GameCommand::Era6FocusOrbitalStrike);

                                // Sub-timelines & Multiverse
                                for (slot, doc) in [
                                    (1, "agri_utopia"),
                                    (2, "compute_polis"),
                                    (3, "industrial_behemoth"),
                                    (4, "science_singularity"),
                                ] {
                                    let _ = engine.apply_command(GameCommand::StartEra6SubTimeline {
                                        slot,
                                        doctrine_id: doc.into(),
                                    });
                                }
                                for cid in &e6_coords {
                                    let _ = engine.apply_command(GameCommand::DecodeEra6MultiverseCoord {
                                        coord_id: cid.clone(),
                                    });
                                }
                                for tr in &e6_trials {
                                    let _ = engine.apply_command(GameCommand::CompleteEra6Trial {
                                        trial_id: tr.clone(),
                                    });
                                }
                                if spark_endgame_day.is_none()
                                    && engine.apply_command(GameCommand::CompleteEra6SparkEndgame).ok
                                {
                                    spark_endgame_day = Some(day);
                                }
                            }

                            // Day 73 Layer-2 Reincarnation #1 -> locks pre-reserved challenges for Run #2
                            if day == 73 && !reincarnated_e6 {
                                if engine
                                    .apply_command(GameCommand::ReincarnateEra6 {
                                        doctrine_id: "compute_polis".into(),
                                    })
                                    .ok
                                {
                                    reincarnated_e6 = true;
                                    // Un-reserve for Run #3 after we finish Run #2 under the locked challenges
                                    let _ = engine.apply_command(GameCommand::ToggleEra6Challenge {
                                        challenge_id: "ch_eternal_winter".into(),
                                        selected: false,
                                    });
                                    let _ = engine.apply_command(GameCommand::ToggleEra6Challenge {
                                        challenge_id: "ch_minimal_workshop".into(),
                                        selected: false,
                                    });
                                    for gid in e6_genes.iter().take(6) {
                                        let _ = engine.apply_command(GameCommand::UnlockEra6GeneNode {
                                            node_id: gid.clone(),
                                        });
                                    }
                                }
                            }
                            // Day 75 Layer-2 Reincarnation #2 -> legitimately settles Run #2 locked challenges & awards stars
                            if day >= 75 && reincarnated_e6 && !settled_challenge_run {
                                if engine
                                    .apply_command(GameCommand::ReincarnateEra6 {
                                        doctrine_id: "compute_polis".into(),
                                    })
                                    .ok
                                {
                                    settled_challenge_run = true;
                                    for gid in e6_genes.iter().take(12) {
                                        let _ = engine.apply_command(GameCommand::UnlockEra6GeneNode {
                                            node_id: gid.clone(),
                                        });
                                    }
                                }
                            }

                            now_ms += 16 * 3_600 * 1000;
                            engine.tick(now_ms);
                            let ov6 = engine.era6_overview_panel();
                            let gc6 = engine.era6_grid_compute_panel();
                            let ce6 = engine.era6_council_expedition_panel();
                            let ws6 = engine.era6_wonders_spark_panel();
                            let tp6 = engine.era6_tech_panel();
                            println!(
                                "Day {day:02} (Era6) | credits={} | flops={} | pop={} | grid={:.0}%/utopia={} | stage={}/150 | wonders={}/6 | spark={}/12 | techs={}/260 | tabs={}/11",
                                ov6.global_credits_display,
                                ov6.flops_display,
                                ov6.workforce.total_capacity,
                                gc6.redundancy_pct,
                                gc6.zero_carbon_utopia_active,
                                ce6.max_stage_cleared,
                                ws6.completed_new_wonders_count,
                                ws6.spark_tower_stage,
                                tp6.unlocked_count,
                                ov6.unlocked_tabs.len()
                            );
                        }

                        match spark_endgame_day {
                            Some(d) => println!("Era 6 Civilization Spark Tower & Multiverse Gateway completed on Day {d:02}!"),
                            None => {
                                let res = engine.apply_command(GameCommand::CompleteEra6SparkEndgame);
                                println!("Era 6 Day 71-84 simulation completed (endgame check: {}, tabs={:?}).", res.message, engine.era6_overview_panel().unlocked_tabs);
                            }
                        }
                        let t6_0 = std::time::Instant::now();
                        now_ms += 48 * 3_600 * 1000;
                        engine.tick(now_ms);
                        let elapsed6_ms = t6_0.elapsed().as_secs_f64() * 1000.0;
                        println!("Era 6 48h offline tick elapsed: {elapsed6_ms:.2} ms (< 250 ms target)");
                    }
                }
            }
        }
    }

    if let Some(path) = csv_path {
        if let Err(e) = fs::write(&path, csv_lines.join("\n")) {
            eprintln!("failed to write csv {path}: {e}");
        }
    }
}
