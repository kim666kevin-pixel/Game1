use std::fs;

use game_core::command::GameCommand;
use game_core::GameEngine;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let csv_path = args
        .windows(2)
        .find(|w| w[0] == "--csv")
        .map(|w| w[1].clone());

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

    if let Some(path) = csv_path {
        if let Err(e) = fs::write(&path, csv_lines.join("\n")) {
            eprintln!("failed to write csv {path}: {e}");
        }
    }
}
