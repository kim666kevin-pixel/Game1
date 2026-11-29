mod win32_stealth;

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

#[tauri::command]
fn set_capture_excluded(app: tauri::AppHandle, excluded: bool) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("l1-bar") {
        win32_stealth::set_capture_excluded(&win, excluded)?;
    }
    Ok(())
}

#[tauri::command]
fn snap_l1_to_edge(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("l1-bar") {
        win32_stealth::snap_to_nearest_edge(&win)?;
    }
    Ok(())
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
        .invoke_handler(tauri::generate_handler![
            get_hud_summary,
            dispatch_command,
            set_capture_excluded,
            snap_l1_to_edge
        ])
        .setup(|app| {
            if let Some(win) = app.get_webview_window("l1-bar") {
                let _ = win32_stealth::apply_no_activate_and_toolwindow(&win);
                let _ = win32_stealth::set_capture_excluded(&win, true);
                let _ = win32_stealth::position_default_bottom_right(&win);
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Game1 desktop shell");
}
