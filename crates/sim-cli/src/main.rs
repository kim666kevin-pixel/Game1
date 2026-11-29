use game_core::command::GameCommand;
use game_core::GameEngine;

fn main() {
    let mut engine = GameEngine::new(0);
    let mut now_ms: i64 = 0;

    // Simulate 14 days: 8h active work + 16h offline per day
    for day in 1..=14 {
        for _hour in 0..8 {
            engine.apply_command(GameCommand::PulseFocus { active_secs: 60.0 });
            now_ms += 3_600 * 1000;
            engine.tick(now_ms);
        }
        now_ms += 16 * 3_600 * 1000;
        engine.tick(now_ms);
        let hud = engine.hud_summary();
        println!(
            "Day {day:02} | rate={} | focus={}% | coins={}",
            hud.rate_display, hud.focus_pct, hud.coin_display
        );
    }
}
