mod activity;
mod local_server;
mod persistence;
mod win32_stealth;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use activity::FocusSensorMode;
use game_core::command::{
    CommandResult, DrawerQuickDto, Era2WarehousePanelDto, GameCommand, HudSummaryDto,
};
use game_core::companions::CompanionsPanelDto;
use game_core::ecology::EcologyPanelDto;
use game_core::era2::cellar::CellarPanelDto;
use game_core::era2::commerce::CommercePanelDto;
use game_core::era2::crafts::CraftsPanelDto;
use game_core::era2::greenhouse::GreenhousePanelDto;
use game_core::era2::kitchen::KitchenPanelDto;
use game_core::era2::livestock::LivestockPanelDto;
use game_core::era2::manor::ManorPanelDto;
use game_core::era2::progression::{Era2CompendiumPanelDto, Era2TechPanelDto};
use game_core::era2::trusteeship::TrusteeshipPanelDto;
use game_core::era2::workshops::WorkshopsPanelDto;
use game_core::era2::Era2OverviewPanelDto;
use game_core::era3::civic::Era3CivicPanelDto;
use game_core::era3::governance::Era3GovernancePanelDto;
use game_core::era3::hydro::Era3HydroPanelDto;
use game_core::era3::market::Era3MarketPanelDto;
use game_core::era3::metallurgy::Era3MetallurgyPanelDto;
use game_core::era3::militia::Era3MilitiaPanelDto;
use game_core::era3::progression::Era3ProgressionPanelDto;
use game_core::era3::research::Era3ResearchPanelDto;
use game_core::era3::shipping::Era3ShippingPanelDto;
use game_core::era3::wilderness::Era3WildernessPanelDto;
use game_core::era3::Era3OverviewPanelDto;
use game_core::era4::bank::Era4BankPanelDto;
use game_core::era4::grid::CityGridPanelDto;
use game_core::era4::guilds::Era4GuildsPanelDto;
use game_core::era4::military_council::Era4MilitaryCouncilPanelDto;
use game_core::era4::notables::Era4NotablesPanelDto;
use game_core::era4::prestige::Era4PrestigePanelDto;
use game_core::era4::print_luxury::Era4PrintLuxuryPanelDto;
use game_core::era4::progression::Era4ProgressionPanelDto;
use game_core::era4::scripting::Era4ScriptingPanelDto;
use game_core::era4::steam::Era4SteamPanelDto;
use game_core::era4::trade::Era4TradePanelDto;
use game_core::era4::Era4OverviewPanelDto;
use game_core::era5::cabinet_diplomacy::{
    Era5CabinetPolicyPanelDto, Era5DiplomacyMuseumPanelDto,
};
use game_core::era5::futures_warehouse::Era5FuturesWarehousePanelDto;
use game_core::era5::industry_railway::{Era5HeavyIndustryPanelDto, Era5RailwaysGovernorsPanelDto};
use game_core::era5::progression::{Era5CompendiumPanelDto, Era5TechPanelDto};
use game_core::era5::provinces::Era5ProvincesPanelDto;
use game_core::era5::voyage_frontier::{Era5FrontierPanelDto, Era5OceanVoyagePanelDto};
use game_core::era5::wonders::Era5WondersPanelDto;
use game_core::era5::Era5OverviewPanelDto;
use game_core::era6::bank_council_forces::{
    Era6CentralBankWarehousePanelDto, Era6CouncilExpeditionPanelDto,
};
use game_core::era6::farm_university::Era6FarmUniversityPanelDto;
use game_core::era6::grid_compute::Era6GridComputePanelDto;
use game_core::era6::prestige_timelines::Era6PrestigeTimelinesPanelDto;
use game_core::era6::progression::{Era6CompendiumPanelDto, Era6TechPanelDto};
use game_core::era6::wonders_spark::Era6WondersSparkPanelDto;
use game_core::era6::Era6OverviewPanelDto;
use game_core::farming::FarmingPanelDto;
use game_core::fishing::FishingPanelDto;
use game_core::foraging::ForagingPanelDto;
use game_core::heirloom::HeirloomChroniclePanelDto;
use game_core::inventory::InventoryPanelDto;
use game_core::progression::{ProgressionPanelDto, TasksPanelDto, TechPanelDto};
use game_core::{CompendiumEndgamePanelDto, CraftPanelDto, GameEngine, WonderPanelDto};
use local_server::LocalServerHandle;
use persistence::{AsyncSaveHandle, SaveStatus, SaveStore};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct EngineState {
    engine: Arc<Mutex<GameEngine>>,
    sensor_mode: Arc<Mutex<FocusSensorMode>>,
    saver: AsyncSaveHandle,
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

fn resolve_save_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("saves")))
        .unwrap_or_else(|| PathBuf::from("saves"))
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
fn get_farming_panel(state: tauri::State<'_, EngineState>) -> Result<FarmingPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.farming_panel())
}

#[tauri::command]
fn get_fishing_panel(state: tauri::State<'_, EngineState>) -> Result<FishingPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.fishing_panel())
}

#[tauri::command]
fn get_progression_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<ProgressionPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.progression_panel())
}

#[tauri::command]
fn get_inventory_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<InventoryPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.inventory_panel())
}

#[tauri::command]
fn get_tasks_panel(state: tauri::State<'_, EngineState>) -> Result<TasksPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.tasks_panel())
}

#[tauri::command]
fn get_tech_panel(state: tauri::State<'_, EngineState>) -> Result<TechPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.tech_panel())
}

#[tauri::command]
fn get_ecology_panel(state: tauri::State<'_, EngineState>) -> Result<EcologyPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.ecology_panel())
}

#[tauri::command]
fn get_foraging_panel(state: tauri::State<'_, EngineState>) -> Result<ForagingPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.foraging_panel())
}

#[tauri::command]
fn get_companions_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<CompanionsPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.companions_panel())
}

#[tauri::command]
fn get_craft_panel(state: tauri::State<'_, EngineState>) -> Result<CraftPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.craft_panel())
}

#[tauri::command]
fn get_wonder_panel(state: tauri::State<'_, EngineState>) -> Result<WonderPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.wonder_panel())
}

#[tauri::command]
fn get_compendium_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<CompendiumEndgamePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.compendium_endgame_panel())
}

#[tauri::command]
fn get_era2_overview_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era2OverviewPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_overview_panel())
}

#[tauri::command]
fn get_era2_trusteeship_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<TrusteeshipPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_trusteeship_panel())
}

#[tauri::command]
fn get_era2_livestock_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<LivestockPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_livestock_panel())
}

#[tauri::command]
fn get_era2_workshops_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<WorkshopsPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_workshops_panel())
}

#[tauri::command]
fn get_era2_cellar_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<CellarPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_cellar_panel())
}

#[tauri::command]
fn get_era2_kitchen_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<KitchenPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_kitchen_panel())
}

#[tauri::command]
fn get_era2_crafts_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<CraftsPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_crafts_panel())
}

#[tauri::command]
fn get_era2_greenhouse_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<GreenhousePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_greenhouse_panel())
}

#[tauri::command]
fn get_era2_commerce_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<CommercePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_commerce_panel())
}

#[tauri::command]
fn get_era2_manor_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<ManorPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_manor_panel())
}

#[tauri::command]
fn get_era2_tech_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era2TechPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_tech_panel())
}

#[tauri::command]
fn get_era2_compendium_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era2CompendiumPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_compendium_panel())
}

#[tauri::command]
fn get_era2_warehouse_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era2WarehousePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era2_warehouse_panel())
}

#[tauri::command]
fn get_era3_overview_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3OverviewPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_overview_panel())
}

#[tauri::command]
fn get_era3_wilderness_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3WildernessPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_wilderness_panel())
}

#[tauri::command]
fn get_era3_metallurgy_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3MetallurgyPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_metallurgy_panel())
}

#[tauri::command]
fn get_era3_shipping_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3ShippingPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_shipping_panel())
}

#[tauri::command]
fn get_era3_market_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3MarketPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_market_panel())
}

#[tauri::command]
fn get_era3_hydro_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3HydroPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_hydro_panel())
}

#[tauri::command]
fn get_era3_civic_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3CivicPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_civic_panel())
}

#[tauri::command]
fn get_era3_research_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3ResearchPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_research_panel())
}

#[tauri::command]
fn get_era3_militia_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3MilitiaPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_militia_panel())
}

#[tauri::command]
fn get_era3_governance_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3GovernancePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_governance_panel())
}

#[tauri::command]
fn get_era3_progression_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era3ProgressionPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era3_progression_panel())
}

#[tauri::command]
fn get_heirloom_chronicle_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<HeirloomChroniclePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.heirloom_chronicle_panel())
}

#[tauri::command]
fn get_era4_overview_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4OverviewPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_overview_panel())
}

#[tauri::command]
fn get_era4_grid_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<CityGridPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_grid_panel())
}

#[tauri::command]
fn get_era4_steam_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4SteamPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_steam_panel())
}

#[tauri::command]
fn get_era4_trade_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4TradePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_trade_panel())
}

#[tauri::command]
fn get_era4_bank_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4BankPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_bank_panel())
}

#[tauri::command]
fn get_era4_prestige_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4PrestigePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_prestige_panel())
}

#[tauri::command]
fn get_era4_scripting_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4ScriptingPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_scripting_panel())
}

#[tauri::command]
fn get_era4_guilds_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4GuildsPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_guilds_panel())
}

#[tauri::command]
fn get_era4_notables_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4NotablesPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_notables_panel())
}

#[tauri::command]
fn get_era4_print_luxury_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4PrintLuxuryPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_print_luxury_panel())
}

#[tauri::command]
fn get_era4_military_council_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4MilitaryCouncilPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_military_council_panel())
}

#[tauri::command]
fn get_era4_progression_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era4ProgressionPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era4_progression_panel())
}

#[tauri::command]
fn get_era5_overview_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5OverviewPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_overview_panel())
}

#[tauri::command]
fn get_era5_provinces_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5ProvincesPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_provinces_panel())
}

#[tauri::command]
fn get_era5_futures_warehouse_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5FuturesWarehousePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_futures_warehouse_panel())
}

#[tauri::command]
fn get_era5_heavy_industry_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5HeavyIndustryPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_heavy_industry_panel())
}

#[tauri::command]
fn get_era5_railways_governors_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5RailwaysGovernorsPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_railways_governors_panel())
}

#[tauri::command]
fn get_era5_cabinet_policy_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5CabinetPolicyPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_cabinet_policy_panel())
}

#[tauri::command]
fn get_era5_diplomacy_museum_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5DiplomacyMuseumPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_diplomacy_museum_panel())
}

#[tauri::command]
fn get_era5_ocean_voyage_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5OceanVoyagePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_ocean_voyage_panel())
}

#[tauri::command]
fn get_era5_frontier_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5FrontierPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_frontier_panel())
}

#[tauri::command]
fn get_era5_wonders_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5WondersPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_wonders_panel())
}

#[tauri::command]
fn get_era5_tech_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5TechPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_tech_panel())
}

#[tauri::command]
fn get_era5_compendium_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era5CompendiumPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era5_compendium_panel())
}

#[tauri::command]
fn get_era6_overview_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6OverviewPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_overview_panel())
}

#[tauri::command]
fn get_era6_grid_compute_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6GridComputePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_grid_compute_panel())
}

#[tauri::command]
fn get_era6_bank_warehouse_panel(
    state: tauri::State<'_, EngineState>,
    category_filter: Option<String>,
) -> Result<Era6CentralBankWarehousePanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_bank_warehouse_panel(category_filter.as_deref()))
}

#[tauri::command]
fn get_era6_farm_university_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6FarmUniversityPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_farm_university_panel())
}

#[tauri::command]
fn get_era6_prestige_timelines_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6PrestigeTimelinesPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_prestige_timelines_panel())
}

#[tauri::command]
fn get_era6_council_expedition_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6CouncilExpeditionPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_council_expedition_panel())
}

#[tauri::command]
fn get_era6_wonders_spark_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6WondersSparkPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_wonders_spark_panel())
}

#[tauri::command]
fn get_era6_tech_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6TechPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_tech_panel())
}

#[tauri::command]
fn get_era6_compendium_panel(
    state: tauri::State<'_, EngineState>,
) -> Result<Era6CompendiumPanelDto, String> {
    let mut engine = state.engine.lock().map_err(|e| e.to_string())?;
    engine.tick(current_epoch_ms());
    Ok(engine.era6_compendium_panel())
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
fn get_save_status(state: tauri::State<'_, EngineState>) -> SaveStatus {
    state.saver.status()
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
fn get_l1_position(app: tauri::AppHandle) -> Result<(i32, i32), String> {
    let win = app
        .get_webview_window("l1-bar")
        .ok_or_else(|| "l1-bar not found".to_string())?;
    let pos = win.outer_position().map_err(|e| e.to_string())?;
    Ok((pos.x, pos.y))
}

#[tauri::command]
fn move_l1_to(app: tauri::AppHandle, x: i32, y: i32) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("l1-bar") {
        win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(x, y)))
            .map_err(|e| e.to_string())?;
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
fn open_l3_console(
    server: tauri::State<'_, LocalServerState>,
    era: Option<String>,
    tab: Option<String>,
) -> String {
    let base = server.handle.console_url();
    let mut params: Vec<String> = Vec::new();
    if let Some(e) = era.filter(|v| !v.is_empty()) {
        params.push(format!("era={e}"));
    }
    if let Some(t) = tab.filter(|v| !v.is_empty()) {
        params.push(format!("tab={t}"));
    }
    let url = if params.is_empty() {
        base
    } else if let Some((head, hash)) = base.split_once('#') {
        format!("{head}?{}#{hash}", params.join("&"))
    } else {
        format!("{base}?{}", params.join("&"))
    };
    open_url_in_browser(&url);
    url
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let boss_shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyH);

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
        .manage(BossState {
            hidden: AtomicBool::new(false),
        })
        .invoke_handler(tauri::generate_handler![
            get_hud_summary,
            get_drawer_quick,
            get_farming_panel,
            get_fishing_panel,
            get_progression_panel,
            get_inventory_panel,
            get_tasks_panel,
            get_tech_panel,
            get_ecology_panel,
            get_foraging_panel,
            get_companions_panel,
            get_craft_panel,
            get_wonder_panel,
            get_compendium_panel,
            get_era2_overview_panel,
            get_era2_trusteeship_panel,
            get_era2_livestock_panel,
            get_era2_workshops_panel,
            get_era2_cellar_panel,
            get_era2_kitchen_panel,
            get_era2_crafts_panel,
            get_era2_greenhouse_panel,
            get_era2_commerce_panel,
            get_era2_manor_panel,
            get_era2_tech_panel,
            get_era2_compendium_panel,
            get_era2_warehouse_panel,
            get_era3_overview_panel,
            get_era3_wilderness_panel,
            get_era3_metallurgy_panel,
            get_era3_shipping_panel,
            get_era3_market_panel,
            get_era3_hydro_panel,
            get_era3_civic_panel,
            get_era3_research_panel,
            get_era3_militia_panel,
            get_era3_governance_panel,
            get_era3_progression_panel,
            get_heirloom_chronicle_panel,
            get_era4_overview_panel,
            get_era4_grid_panel,
            get_era4_steam_panel,
            get_era4_trade_panel,
            get_era4_bank_panel,
            get_era4_prestige_panel,
            get_era4_scripting_panel,
            get_era4_guilds_panel,
            get_era4_notables_panel,
            get_era4_print_luxury_panel,
            get_era4_military_council_panel,
            get_era4_progression_panel,
            get_era5_overview_panel,
            get_era5_provinces_panel,
            get_era5_futures_warehouse_panel,
            get_era5_heavy_industry_panel,
            get_era5_railways_governors_panel,
            get_era5_cabinet_policy_panel,
            get_era5_diplomacy_museum_panel,
            get_era5_ocean_voyage_panel,
            get_era5_frontier_panel,
            get_era5_wonders_panel,
            get_era5_tech_panel,
            get_era5_compendium_panel,
            get_era6_overview_panel,
            get_era6_grid_compute_panel,
            get_era6_bank_warehouse_panel,
            get_era6_farm_university_panel,
            get_era6_prestige_timelines_panel,
            get_era6_council_expedition_panel,
            get_era6_wonders_spark_panel,
            get_era6_tech_panel,
            get_era6_compendium_panel,
            dispatch_command,
            get_save_status,
            get_sensor_mode,
            set_sensor_mode,
            set_capture_excluded,
            get_l1_position,
            move_l1_to,
            snap_l1_to_edge,
            toggle_l2_drawer,
            hide_l2_drawer,
            toggle_boss_key,
            open_l3_console
        ])
        .setup(move |app| {
            let save_store = SaveStore::new(resolve_save_dir());
            let mut initial_engine = save_store
                .load_best()
                .and_then(|snap| GameEngine::from_snapshot(snap).ok())
                .unwrap_or_else(|| GameEngine::new(current_epoch_ms()));
            initial_engine.tick(current_epoch_ms());

            let saver = AsyncSaveHandle::spawn(save_store);
            let engine = Arc::new(Mutex::new(initial_engine));
            let sensor_mode = Arc::new(Mutex::new(FocusSensorMode::ActivityPoll));

            app.manage(EngineState {
                engine: Arc::clone(&engine),
                sensor_mode: Arc::clone(&sensor_mode),
                saver: saver.clone(),
            });

            let bg_engine = Arc::clone(&engine);
            let bg_sensor = Arc::clone(&sensor_mode);
            let bg_saver = saver.clone();
            std::thread::spawn(move || {
                let mut tick_count: u64 = 0;
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    tick_count = tick_count.wrapping_add(1);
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
                        FocusSensorMode::Pomodoro => 0.75,
                        FocusSensorMode::PureTime => 0.0,
                    };
                    if let Ok(mut g) = bg_engine.lock() {
                        g.tick(current_epoch_ms());
                        if pulse_secs > 0.0 {
                            g.apply_command(GameCommand::PulseFocus {
                                active_secs: pulse_secs,
                            });
                        }
                        if tick_count % 60 == 0 {
                            bg_saver.enqueue(g.export_snapshot());
                        }
                    }
                }
            });

            let static_dir = resolve_web_dist_dir(app.handle());
            let server_handle = local_server::spawn_local_server(
                app.handle().clone(),
                Arc::clone(&engine),
                Arc::clone(&sensor_mode),
                saver.clone(),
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
                let l1_app = app.handle().clone();
                l1.on_window_event(move |event| {
                    if matches!(event, WindowEvent::CloseRequested { .. }) {
                        let state = l1_app.state::<EngineState>();
                        let snap = state.engine.lock().ok().map(|g| g.export_snapshot());
                        if let Some(snap) = snap {
                            let _ = state.saver.flush_sync(&snap);
                        }
                        state.saver.shutdown_and_join();
                    }
                });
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
                MenuItemBuilder::with_id("toggle_l2", "快捷操作栏").build(app)?;
            let l3_item =
                MenuItemBuilder::with_id("open_l3", "打开游戏控制台").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit_app", "退出游戏").build(app)?;
            let menu = MenuBuilder::new(app)
                .items(&[&toggle_item, &drawer_item, &l3_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("一亩农田 (Game1)")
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
                        let state = app.state::<EngineState>();
                        let snap = state.engine.lock().ok().map(|g| g.export_snapshot());
                        if let Some(snap) = snap {
                            let _ = state.saver.flush_sync(&snap);
                        }
                        state.saver.shutdown_and_join();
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
