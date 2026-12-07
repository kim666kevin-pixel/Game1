use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use game_core::command::GameCommand;
use game_core::GameEngine;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tiny_http::{Header, Method, Response, Server, StatusCode};

use crate::activity::FocusSensorMode;

#[derive(Debug, Clone)]
pub struct LocalServerHandle {
    pub port: u16,
    pub token: String,
}

impl LocalServerHandle {
    pub fn console_url(&self) -> String {
        format!("http://127.0.0.1:{}/#/l3?token={}", self.port, self.token)
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct SensorModePayload {
    mode: FocusSensorMode,
}

fn current_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn is_origin_allowed(origin: Option<&str>, port: u16) -> bool {
    match origin {
        None => true,
        Some(val) => {
            val == format!("http://127.0.0.1:{port}") || val == format!("http://localhost:{port}")
        }
    }
}

fn content_type_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        _ => "application/octet-stream",
    }
}

fn resolve_safe_static_path(static_dir: &Path, url_path: &str) -> Option<PathBuf> {
    let clean = url_path.split('?').next().unwrap_or("/");
    let rel = if clean == "/" {
        "index.html"
    } else {
        clean.trim_start_matches('/')
    };
    let candidate = Path::new(rel);
    if candidate.components().any(|c| {
        matches!(
            c,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    }) {
        return None;
    }
    Some(static_dir.join(candidate))
}

fn json_response(status: u16, body: String) -> Response<std::io::Cursor<Vec<u8>>> {
    let mut resp = Response::from_string(body).with_status_code(StatusCode(status));
    if let Ok(h) = Header::from_bytes("Content-Type", "application/json; charset=utf-8") {
        resp.add_header(h);
    }
    resp
}

pub fn spawn_local_server(
    app_handle: AppHandle,
    engine: Arc<Mutex<GameEngine>>,
    sensor_mode: Arc<Mutex<FocusSensorMode>>,
    static_dir: PathBuf,
) -> Result<LocalServerHandle, String> {
    let server = Server::http("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .ok_or_else(|| "failed to resolve local server port".to_string())?;
    let token = uuid::Uuid::new_v4().simple().to_string();

    let handle = LocalServerHandle {
        port,
        token: token.clone(),
    };

    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let url = req.url().to_string();
            let path_only = url.split('?').next().unwrap_or("/");

            if path_only.starts_with("/api/") {
                let origin = req
                    .headers()
                    .iter()
                    .find(|h| h.field.equiv("Origin"))
                    .map(|h| h.value.as_str());
                if !is_origin_allowed(origin, port) {
                    let _ = req.respond(json_response(403, r#"{"error":"origin_forbidden"}"#.into()));
                    continue;
                }

                let req_token = req
                    .headers()
                    .iter()
                    .find(|h| h.field.equiv("X-Game1-Token"))
                    .map(|h| h.value.as_str());
                if req_token != Some(token.as_str()) {
                    let _ = req.respond(json_response(401, r#"{"error":"unauthorized"}"#.into()));
                    continue;
                }

                let resp = match (req.method(), path_only) {
                    (Method::Get, "/api/hud") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.hud_summary();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/drawer") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.drawer_quick();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/farming") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.farming_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/fishing") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.fishing_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/progression") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.progression_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/inventory") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.inventory_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/tasks") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.tasks_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/tech") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.tech_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/ecology") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.ecology_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/foraging") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.foraging_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/companions") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.companions_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/craft") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.craft_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/wonder") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.wonder_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/compendium") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.compendium_endgame_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_overview") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_overview_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_trusteeship") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_trusteeship_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_livestock") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_livestock_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_workshops") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_workshops_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_cellar") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_cellar_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_kitchen") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_kitchen_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_crafts") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_crafts_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_greenhouse") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_greenhouse_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_warehouse") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_warehouse_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_commerce") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_commerce_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_manor") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_manor_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_tech") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_tech_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era2_compendium") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era2_compendium_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_overview") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_overview_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_wilderness") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_wilderness_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_metallurgy") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_metallurgy_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_shipping") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_shipping_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_market") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_market_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_hydro") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_hydro_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_civic") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_civic_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_research") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_research_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_militia") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_militia_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_governance") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_governance_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era3_progression") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era3_progression_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/heirloom_chronicle") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.heirloom_chronicle_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_overview") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_overview_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_grid") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_grid_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_steam") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_steam_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_trade") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_trade_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_bank") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_bank_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_prestige") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_prestige_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_scripting") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_scripting_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_guilds") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_guilds_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_notables") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_notables_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_print_luxury") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_print_luxury_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_military_council") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_military_council_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era4_progression") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era4_progression_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_overview") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_overview_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_provinces") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_provinces_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_futures_warehouse") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_futures_warehouse_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_heavy_industry") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_heavy_industry_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_railways_governors") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_railways_governors_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_cabinet_policy") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_cabinet_policy_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_diplomacy_museum") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_diplomacy_museum_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_ocean_voyage") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_ocean_voyage_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_frontier") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_frontier_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_wonders") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_wonders_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_tech") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_tech_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era5_compendium") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era5_compendium_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_overview") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_overview_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_grid_compute") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_grid_compute_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_bank_warehouse")
                    | (Method::Get, "/api/panel/era6_central_bank") => {
                        let category = req
                            .url()
                            .split_once('?')
                            .and_then(|(_, q)| {
                                q.split('&').find_map(|kv| {
                                    let (k, v) = kv.split_once('=')?;
                                    if k == "category" && !v.is_empty() {
                                        Some(v.to_string())
                                    } else {
                                        None
                                    }
                                })
                            });
                        match engine.lock() {
                            Ok(mut g) => {
                                g.tick(current_epoch_ms());
                                let dto = g.era6_bank_warehouse_panel(category.as_deref());
                                json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                            }
                            Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                        }
                    }
                    (Method::Get, "/api/panel/era6_farm_university") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_farm_university_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_prestige_timelines") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_prestige_timelines_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_council_expedition") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_council_expedition_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_wonders_spark") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_wonders_spark_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_tech") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_tech_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Get, "/api/panel/era6_compendium") => match engine.lock() {
                        Ok(mut g) => {
                            g.tick(current_epoch_ms());
                            let dto = g.era6_compendium_panel();
                            json_response(200, serde_json::to_string(&dto).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Post, "/api/command") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<GameCommand>(&body) {
                            Ok(cmd) => match engine.lock() {
                                Ok(mut g) => {
                                    g.tick(current_epoch_ms());
                                    let res = g.apply_command(cmd);
                                    json_response(200, serde_json::to_string(&res).unwrap_or_default())
                                }
                                Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                            },
                            Err(e) => json_response(
                                400,
                                format!(r#"{{"error":"invalid_command","detail":"{}"}}"#, e),
                            ),
                        }
                    }
                    (Method::Get, "/api/sensor") => match sensor_mode.lock() {
                        Ok(m) => {
                            let payload = SensorModePayload { mode: *m };
                            json_response(200, serde_json::to_string(&payload).unwrap_or_default())
                        }
                        Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                    },
                    (Method::Post, "/api/sensor") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<SensorModePayload>(&body) {
                            Ok(payload) => match sensor_mode.lock() {
                                Ok(mut m) => {
                                    *m = payload.mode;
                                    json_response(
                                        200,
                                        serde_json::to_string(&payload).unwrap_or_default(),
                                    )
                                }
                                Err(_) => json_response(500, r#"{"error":"lock_failed"}"#.into()),
                            },
                            Err(_) => json_response(400, r#"{"error":"invalid_sensor_mode"}"#.into()),
                        }
                    }
                    _ => json_response(404, r#"{"error":"not_found"}"#.into()),
                };
                let _ = req.respond(resp);
                continue;
            }

            let served = resolve_safe_static_path(&static_dir, path_only).and_then(|p| {
                if let Ok(bytes) = fs::read(&p) {
                    return Some((p, bytes));
                }
                let clean = path_only.split('?').next().unwrap_or("/");
                let rel = if clean == "/" {
                    "index.html"
                } else {
                    clean.trim_start_matches('/')
                };
                app_handle
                    .asset_resolver()
                    .get(rel.to_string())
                    .map(|asset| (PathBuf::from(rel), asset.bytes.to_vec()))
            });
            if let Some((file_path, bytes)) = served {
                let mut resp = Response::from_data(bytes).with_status_code(StatusCode(200));
                if let Ok(h) = Header::from_bytes("Content-Type", content_type_for(&file_path)) {
                    resp.add_header(h);
                }
                let _ = req.respond(resp);
            } else {
                let _ = req.respond(Response::from_string("Not Found").with_status_code(StatusCode(404)));
            }
        }
    });

    Ok(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_validation_blocks_foreign_hosts() {
        assert!(is_origin_allowed(None, 51234));
        assert!(is_origin_allowed(Some("http://127.0.0.1:51234"), 51234));
        assert!(is_origin_allowed(Some("http://localhost:51234"), 51234));
        assert!(!is_origin_allowed(Some("http://127.0.0.1:9999"), 51234));
        assert!(!is_origin_allowed(Some("https://evil.example"), 51234));
    }
}
