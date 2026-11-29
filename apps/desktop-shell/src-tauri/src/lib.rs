mod activity;
mod local_server;
mod win32_stealth;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use activity::FocusSensorMode;
use game_core::command::{CommandResult, DrawerQuickDto, GameCommand, HudSummaryDto};
use game_core::GameEngine;
use local_server::LocalServerHandle;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct EngineState {
    engine: Arc<Mutex<GameEngine>>,
    sensor_mode: Arc<Mutex<FocusSensorMode>>,
}

struct BossState {
    hidden: AtomicBool,
}

struct LocalServerState {
    handle: LocalServerHandle,
}

fn current_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn resolve_web_dist_dir(app: &tauri::AppHandle) -> PathBuf {
    if let Ok(res_dir) = app.path().resource_dir() {
        let candidate = res_dir.join("dist");
        if candidate.join("index.html").exists() {
            return candidate;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("web-console")
        .join("dist")
}

fn open_url_in_browser(url: &str) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn toggle_boss_visibility(app: &tauri::AppHandle) -> bool {
    let boss = app.state::<BossState>();
    let was_hidden = boss.hidden.load(Ordering::SeqCst);
    let next_hidden = !was_hidden;
    boss.hidden.store(next_hidden, Ordering::SeqCst);

    if next_hidden {
        if let Some(l2) = app.get_webview_window("l2-drawer") {
            let _ = l2.hide();
        }
        if let Some(l1) = app.get_webview_window("l1-bar") {
            let _ = l1.hide();
        }
    } else if let Some(l1) = app.get_webview_window("l1-bar") {
        let _ = l1.show();
    }

    let state = app.state::<EngineState>();
    if let Ok(mut engine) = state.engine.lock() {
        engine.apply_command(GameCommand::SetBossHidden {
            hidden: next_hidden,
        });
    }
    next_hidden
}

fn show_or_toggle_l2(app: &tauri::AppHandle) {
    let boss = app.state::<BossState>();
    if boss.hidden.load(Ordering::SeqCst) {
        return;
    }
    let Some(l2) = app.get_webview_window("l2-drawer") else {
        return;
    };
    if l2.is_visible().unwrap_or(false) {
        let _ = l2.hide();
    } else {
        if let Some(l1) = app.get_webview_window("l1-bar") {
            let _ = win32_stealth::position_l2_near_l1(&l1, &l2);
        }
        let _ = l2.show();
        let _ = l2.set_focus();
    }
}

#[tauri::command]
fn get_hud_summary(state: tauri::State<'_, EngineState>) -> Result<HudSummaryDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.hud_summary())
}

#[tauri::command]
fn get_drawer_quick(state: tauri::State<'_, EngineState>) -> Result<DrawerQuickDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.drawer_quick())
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
fn get_sensor_mode(state: tauri::State<'_, EngineState>) -> Result<FocusSensorMode, String> {
    state.sensor_mode.lock().map(|m| *m).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_sensor_mode(
    state: tauri::State<'_, EngineState>,
    mode: FocusSensorMode,
) -> Result<FocusSensorMode, String> {
    let mut m = state.sensor_mode.lock().map_err(|e| e.to_string())?;
    *m = mode;
    Ok(*m)
}

#[tauri::command]
fn set_capture_excluded(app: tauri::AppHandle, excluded: bool) -> Result<(), String> {
    for label in ["l1-bar", "l2-drawer"] {
        if let Some(win) = app.get_webview_window(label) {
            win32_stealth::set_capture_excluded(&win, excluded)?;
        }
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

#[tauri::command]
fn toggle_l2_drawer(app: tauri::AppHandle) {
    show_or_toggle_l2(&app);
}

#[tauri::command]
fn hide_l2_drawer(app: tauri::AppHandle) {
    if let Some(l2) = app.get_webview_window("l2-drawer") {
        let _ = l2.hide();
    }
}

#[tauri::command]
fn toggle_boss_key(app: tauri::AppHandle) -> bool {
    toggle_boss_visibility(&app)
}

#[tauri::command]
fn open_l3_console(server: tauri::State<'_, LocalServerState>) -> String {
    let url = server.handle.console_url();
    open_url_in_browser(&url);
    url
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = Arc::new(Mutex::new(GameEngine::new(current_epoch_ms())));
    let sensor_mode = Arc::new(Mutex::new(FocusSensorMode::ActivityPoll));
    let boss_shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyH);

    let bg_engine = Arc::clone(&engine);
    let bg_sensor = Arc::clone(&sensor_mode);
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        let mode = bg_sensor
            .lock()
            .map(|m| *m)
            .unwrap_or(FocusSensorMode::ActivityPoll);
        let pulse_secs = match mode {
            FocusSensorMode::ActivityPoll => {
                if activity::is_user_active_within_ms(1500) {
                    1.0
                } else {
                    0.0
                }
            }
            FocusSensorMode::Pomodoro => 0.5,
            FocusSensorMode::PureTime => 0.0,
        };
        if let Ok(mut g) = bg_engine.lock() {
            g.tick(current_epoch_ms());
            if pulse_secs > 0.0 {
                g.apply_command(GameCommand::PulseFocus {
                    active_secs: pulse_secs,
                });
            }
        }
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let boss = app.state::<BossState>();
            boss.hidden.store(false, Ordering::SeqCst);
            if let Some(win) = app.get_webview_window("l1-bar") {
                let _ = win.show();
            }
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if shortcut == &boss_shortcut && event.state() == ShortcutState::Pressed {
                        toggle_boss_visibility(app);
                    }
                })
                .build(),
        )
        .manage(EngineState {
            engine: Arc::clone(&engine),
            sensor_mode: Arc::clone(&sensor_mode),
        })
        .manage(BossState {
            hidden: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            get_hud_summary,
            get_drawer_quick,
            dispatch_command,
            get_sensor_mode,
            set_sensor_mode,
            set_capture_excluded,
            snap_l1_to_edge,
            toggle_l2_drawer,
            hide_l2_drawer,
            toggle_boss_key,
            open_l3_console
        ])
        .setup(move |app| {
            let static_dir = resolve_web_dist_dir(app.handle());
            let server_handle = local_server::spawn_local_server(
                Arc::clone(&engine),
                Arc::clone(&sensor_mode),
                static_dir,
            )
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            app.manage(LocalServerState {
                handle: server_handle,
            });

            if let Some(l1) = app.get_webview_window("l1-bar") {
                let _ = win32_stealth::apply_no_activate_and_toolwindow(&l1);
                let _ = win32_stealth::set_capture_excluded(&l1, true);
                let _ = win32_stealth::position_default_bottom_right(&l1);
            }

            if let Some(l2) = app.get_webview_window("l2-drawer") {
                let _ = win32_stealth::apply_toolwindow_only(&l2);
                let _ = win32_stealth::set_capture_excluded(&l2, true);
                let l2_handle = l2.clone();
                l2.on_window_event(move |event| {
                    if matches!(event, WindowEvent::Focused(false)) {
                        let _ = l2_handle.hide();
                    }
                });
            }

            let _ = app.global_shortcut().register(boss_shortcut);

            let toggle_item =
                MenuItemBuilder::with_id("toggle_boss", "显示/隐藏浮条 (Ctrl+Shift+H)").build(app)?;
            let drawer_item =
                MenuItemBuilder::with_id("toggle_l2", "快捷抽屉 (L2)").build(app)?;
            let l3_item =
                MenuItemBuilder::with_id("open_l3", "打开 L3 控制台").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit_app", "退出 Game1").build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&toggle_item, &drawer_item, &l3_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("IME Service Host")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "toggle_boss" => {
                        toggle_boss_visibility(app);
                    }
                    "toggle_l2" => {
                        show_or_toggle_l2(app);
                    }
                    "open_l3" => {
                        let server = app.state::<LocalServerState>();
                        open_url_in_browser(&server.handle.console_url());
                    }
                    "quit_app" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_boss_visibility(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Game1 desktop shell");
}
