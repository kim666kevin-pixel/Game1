use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use game_core::command::{CommandResult, GameCommand, HudSummaryDto};
use game_core::GameEngine;
use tauri::Manager;

struct EngineState {
    engine: Mutex<GameEngine>,
}

fn current_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[tauri::command]
fn get_hud_summary(state: tauri::State<'_, EngineState>) -> Result<HudSummaryDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.hud_summary())
}

#[tauri::command]
fn dispatch_command(
    state: tauri::State<'_, EngineState>,
    cmd: GameCommand,
) -> Result<CommandResult, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.apply_command(cmd))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = GameEngine::new(current_epoch_ms());

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("l1-bar") {
                let _ = win.show();
            }
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(EngineState {
            engine: Mutex::new(engine),
        })
        .invoke_handler(tauri::generate_handler![get_hud_summary, dispatch_command])
        .setup(|_app| {
            // V02 will attach Windows WS_EX_NOACTIVATE and WDA_EXCLUDEFROMCAPTURE here.
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Game1 desktop shell");
}
