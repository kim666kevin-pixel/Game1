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
    let mut csv_lines = vec![
        "day,rate,coins,plots,techs,catches,mastery_lv".to_string(),
    ];

    for day in 1..=14 {
        for _hour in 0..8 {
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
            engine.apply_command(GameCommand::ClaimAllMilestones);
            if engine.farming_panel().can_unlock_more {
                engine.apply_command(GameCommand::UnlockPlot);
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
            "Day {day:02} | rate={} | coins={} | plots={} | techs={}/{} | insp={}/20 | comp={}/{} | fish={} | forage={} | mastery=Lv.{}",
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
            "{day},{},{},{plots},{},{},{},{}",
            hud.rate_display,
            hud.coin_display,
            tech.unlocked_tech_count,
            fish.total_catches,
            forage.total_forages,
            tech.mastery_global_level
        ));
    }

    if let Some(path) = csv_path {
        if let Err(e) = fs::write(&path, csv_lines.join("\n")) {
            eprintln!("failed to write csv {path}: {e}");
        }
    }
}
