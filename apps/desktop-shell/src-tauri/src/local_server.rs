use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use game_core::command::GameCommand;
use game_core::GameEngine;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::activity::FocusSensorMode;
use crate::persistence::AsyncSaveHandle;

const MAX_POST_BODY_BYTES: usize = 64 * 1024;
const WORKER_COUNT: usize = 4;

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

fn error_code_json(code: &str) -> String {
    serde_json::json!({ "error": code }).to_string()
}

fn error_detail_json(code: &str, detail: impl std::fmt::Display) -> String {
    serde_json::json!({
        "error": code,
        "detail": detail.to_string(),
    })
    .to_string()
}

enum BodyReadError {
    PayloadTooLarge,
    Io(std::io::Error),
    InvalidUtf8(std::string::FromUtf8Error),
}

fn read_limited_body<R: Read>(reader: R, max_bytes: usize) -> Result<String, BodyReadError> {
    let mut buf = Vec::with_capacity(max_bytes.min(4096));
    let limit = (max_bytes as u64).saturating_add(1);
    reader
        .take(limit)
        .read_to_end(&mut buf)
        .map_err(BodyReadError::Io)?;
    if buf.len() > max_bytes {
        return Err(BodyReadError::PayloadTooLarge);
    }
    String::from_utf8(buf).map_err(BodyReadError::InvalidUtf8)
}

fn read_post_body_or_response(
    req: &mut Request,
    max_bytes: usize,
) -> Result<String, Response<std::io::Cursor<Vec<u8>>>> {
    read_limited_body(req.as_reader(), max_bytes).map_err(|err| match err {
        BodyReadError::PayloadTooLarge => json_response(
            413,
            error_detail_json(
                "payload_too_large",
                format!("request body exceeds {max_bytes} bytes limit"),
            ),
        ),
        BodyReadError::Io(e) => json_response(400, error_detail_json("invalid_body", e)),
        BodyReadError::InvalidUtf8(e) => json_response(400, error_detail_json("invalid_utf8", e)),
    })
}

fn with_engine_readonly<T, F>(
    engine: &Mutex<GameEngine>,
    f: F,
) -> Response<std::io::Cursor<Vec<u8>>>
where
    T: Serialize,
    F: FnOnce(&mut GameEngine) -> T,
{
    let dto = match engine.lock() {
        Ok(mut g) => f(&mut g),
        Err(_) => return json_response(500, error_code_json("lock_failed")),
    };
    json_response(200, serde_json::to_string(&dto).unwrap_or_default())
}

pub fn spawn_local_server(
    app_handle: AppHandle,
    engine: Arc<Mutex<GameEngine>>,
    sensor_mode: Arc<Mutex<FocusSensorMode>>,
    saver: AsyncSaveHandle,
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

    let (tx, rx) = mpsc::channel::<Request>();
    let rx = Arc::new(Mutex::new(rx));

    for _ in 0..WORKER_COUNT {
        let worker_rx = Arc::clone(&rx);
        let worker_app = app_handle.clone();
        let worker_engine = Arc::clone(&engine);
        let worker_sensor = Arc::clone(&sensor_mode);
        let worker_saver = saver.clone();
        let worker_static_dir = static_dir.clone();
        let worker_token = token.clone();

        std::thread::spawn(move || loop {
            let req = {
                let Ok(guard) = worker_rx.lock() else {
                    break;
                };
                guard.recv()
            };
            let Ok(req) = req else {
                break;
            };
            handle_http_request(
                req,
                Some(&worker_app),
                &worker_engine,
                &worker_sensor,
                &worker_saver,
                &worker_static_dir,
                port,
                &worker_token,
            );
        });
    }

    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            if tx.send(req).is_err() {
                break;
            }
        }
    });

    Ok(handle)
}

#[allow(clippy::too_many_arguments)]
fn handle_http_request(
    mut req: Request,
    app_handle: Option<&AppHandle>,
    engine: &Arc<Mutex<GameEngine>>,
    sensor_mode: &Arc<Mutex<FocusSensorMode>>,
    saver: &AsyncSaveHandle,
    static_dir: &Path,
    port: u16,
    token: &str,
) {
    let url = req.url().to_string();
    let path_only = url.split('?').next().unwrap_or("/");

    if path_only.starts_with("/api/") {
        let origin = req
            .headers()
            .iter()
            .find(|h| h.field.equiv("Origin"))
            .map(|h| h.value.as_str());
        if !is_origin_allowed(origin, port) {
            let _ = req.respond(json_response(403, error_code_json("origin_forbidden")));
            return;
        }

        let req_token = req
            .headers()
            .iter()
            .find(|h| h.field.equiv("X-Game1-Token"))
            .map(|h| h.value.as_str());
        if req_token != Some(token) {
            let _ = req.respond(json_response(401, error_code_json("unauthorized")));
            return;
        }

        let resp = match (req.method(), path_only) {
            (Method::Get, "/api/hud") => with_engine_readonly(engine, |g| g.hud_summary()),
            (Method::Get, "/api/drawer") => with_engine_readonly(engine, |g| g.drawer_quick()),
            (Method::Get, "/api/save_status") => {
                let st = saver.status();
                json_response(200, serde_json::to_string(&st).unwrap_or_default())
            }
                    (Method::Get, "/api/panel/farming") => with_engine_readonly(engine, |g| g.farming_panel()),
                    (Method::Get, "/api/panel/fishing") => with_engine_readonly(engine, |g| g.fishing_panel()),
                    (Method::Get, "/api/panel/progression") => with_engine_readonly(engine, |g| g.progression_panel()),
                    (Method::Get, "/api/panel/inventory") => with_engine_readonly(engine, |g| g.inventory_panel()),
                    (Method::Get, "/api/panel/tasks") => with_engine_readonly(engine, |g| g.tasks_panel()),
                    (Method::Get, "/api/panel/tech") => with_engine_readonly(engine, |g| g.tech_panel()),
                    (Method::Get, "/api/panel/ecology") => with_engine_readonly(engine, |g| g.ecology_panel()),
                    (Method::Get, "/api/panel/foraging") => with_engine_readonly(engine, |g| g.foraging_panel()),
                    (Method::Get, "/api/panel/companions") => with_engine_readonly(engine, |g| g.companions_panel()),
                    (Method::Get, "/api/panel/craft") => with_engine_readonly(engine, |g| g.craft_panel()),
                    (Method::Get, "/api/panel/wonder") => with_engine_readonly(engine, |g| g.wonder_panel()),
                    (Method::Get, "/api/panel/compendium") => with_engine_readonly(engine, |g| g.compendium_endgame_panel()),
                    (Method::Get, "/api/panel/era2_overview") => with_engine_readonly(engine, |g| g.era2_overview_panel()),
                    (Method::Get, "/api/panel/era2_trusteeship") => with_engine_readonly(engine, |g| g.era2_trusteeship_panel()),
                    (Method::Get, "/api/panel/era2_livestock") => with_engine_readonly(engine, |g| g.era2_livestock_panel()),
                    (Method::Get, "/api/panel/era2_workshops") => with_engine_readonly(engine, |g| g.era2_workshops_panel()),
                    (Method::Get, "/api/panel/era2_cellar") => with_engine_readonly(engine, |g| g.era2_cellar_panel()),
                    (Method::Get, "/api/panel/era2_kitchen") => with_engine_readonly(engine, |g| g.era2_kitchen_panel()),
                    (Method::Get, "/api/panel/era2_crafts") => with_engine_readonly(engine, |g| g.era2_crafts_panel()),
                    (Method::Get, "/api/panel/era2_greenhouse") => with_engine_readonly(engine, |g| g.era2_greenhouse_panel()),
                    (Method::Get, "/api/panel/era2_warehouse") => with_engine_readonly(engine, |g| g.era2_warehouse_panel()),
                    (Method::Get, "/api/panel/era2_commerce") => with_engine_readonly(engine, |g| g.era2_commerce_panel()),
                    (Method::Get, "/api/panel/era2_manor") => with_engine_readonly(engine, |g| g.era2_manor_panel()),
                    (Method::Get, "/api/panel/era2_tech") => with_engine_readonly(engine, |g| g.era2_tech_panel()),
                    (Method::Get, "/api/panel/era2_compendium") => with_engine_readonly(engine, |g| g.era2_compendium_panel()),
                    (Method::Get, "/api/panel/era3_overview") => with_engine_readonly(engine, |g| g.era3_overview_panel()),
                    (Method::Get, "/api/panel/era3_wilderness") => with_engine_readonly(engine, |g| g.era3_wilderness_panel()),
                    (Method::Get, "/api/panel/era3_metallurgy") => with_engine_readonly(engine, |g| g.era3_metallurgy_panel()),
                    (Method::Get, "/api/panel/era3_shipping") => with_engine_readonly(engine, |g| g.era3_shipping_panel()),
                    (Method::Get, "/api/panel/era3_market") => with_engine_readonly(engine, |g| g.era3_market_panel()),
                    (Method::Get, "/api/panel/era3_hydro") => with_engine_readonly(engine, |g| g.era3_hydro_panel()),
                    (Method::Get, "/api/panel/era3_civic") => with_engine_readonly(engine, |g| g.era3_civic_panel()),
                    (Method::Get, "/api/panel/era3_research") => with_engine_readonly(engine, |g| g.era3_research_panel()),
                    (Method::Get, "/api/panel/era3_militia") => with_engine_readonly(engine, |g| g.era3_militia_panel()),
                    (Method::Get, "/api/panel/era3_governance") => with_engine_readonly(engine, |g| g.era3_governance_panel()),
                    (Method::Get, "/api/panel/era3_progression") => with_engine_readonly(engine, |g| g.era3_progression_panel()),
                    (Method::Get, "/api/panel/heirloom_chronicle") => with_engine_readonly(engine, |g| g.heirloom_chronicle_panel()),
                    (Method::Get, "/api/panel/era4_overview") => with_engine_readonly(engine, |g| g.era4_overview_panel()),
                    (Method::Get, "/api/panel/era4_grid") => with_engine_readonly(engine, |g| g.era4_grid_panel()),
                    (Method::Get, "/api/panel/era4_steam") => with_engine_readonly(engine, |g| g.era4_steam_panel()),
                    (Method::Get, "/api/panel/era4_trade") => with_engine_readonly(engine, |g| g.era4_trade_panel()),
                    (Method::Get, "/api/panel/era4_bank") => with_engine_readonly(engine, |g| g.era4_bank_panel()),
                    (Method::Get, "/api/panel/era4_prestige") => with_engine_readonly(engine, |g| g.era4_prestige_panel()),
                    (Method::Get, "/api/panel/era4_scripting") => with_engine_readonly(engine, |g| g.era4_scripting_panel()),
                    (Method::Get, "/api/panel/era4_guilds") => with_engine_readonly(engine, |g| g.era4_guilds_panel()),
                    (Method::Get, "/api/panel/era4_notables") => with_engine_readonly(engine, |g| g.era4_notables_panel()),
                    (Method::Get, "/api/panel/era4_print_luxury") => with_engine_readonly(engine, |g| g.era4_print_luxury_panel()),
                    (Method::Get, "/api/panel/era4_military_council") => with_engine_readonly(engine, |g| g.era4_military_council_panel()),
                    (Method::Get, "/api/panel/era4_progression") => with_engine_readonly(engine, |g| g.era4_progression_panel()),
                    (Method::Get, "/api/panel/era5_overview") => with_engine_readonly(engine, |g| g.era5_overview_panel()),
                    (Method::Get, "/api/panel/era5_provinces") => with_engine_readonly(engine, |g| g.era5_provinces_panel()),
                    (Method::Get, "/api/panel/era5_futures_warehouse") => with_engine_readonly(engine, |g| g.era5_futures_warehouse_panel()),
                    (Method::Get, "/api/panel/era5_heavy_industry") => with_engine_readonly(engine, |g| g.era5_heavy_industry_panel()),
                    (Method::Get, "/api/panel/era5_railways_governors") => with_engine_readonly(engine, |g| g.era5_railways_governors_panel()),
                    (Method::Get, "/api/panel/era5_cabinet_policy") => with_engine_readonly(engine, |g| g.era5_cabinet_policy_panel()),
                    (Method::Get, "/api/panel/era5_diplomacy_museum") => with_engine_readonly(engine, |g| g.era5_diplomacy_museum_panel()),
                    (Method::Get, "/api/panel/era5_ocean_voyage") => with_engine_readonly(engine, |g| g.era5_ocean_voyage_panel()),
                    (Method::Get, "/api/panel/era5_frontier") => with_engine_readonly(engine, |g| g.era5_frontier_panel()),
                    (Method::Get, "/api/panel/era5_wonders") => with_engine_readonly(engine, |g| g.era5_wonders_panel()),
                    (Method::Get, "/api/panel/era5_tech") => with_engine_readonly(engine, |g| g.era5_tech_panel()),
                    (Method::Get, "/api/panel/era5_compendium") => with_engine_readonly(engine, |g| g.era5_compendium_panel()),
                    (Method::Get, "/api/panel/era6_overview") => with_engine_readonly(engine, |g| g.era6_overview_panel()),
                    (Method::Get, "/api/panel/era6_grid_compute") => with_engine_readonly(engine, |g| g.era6_grid_compute_panel()),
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
                        with_engine_readonly(engine, |g| {
                            g.era6_bank_warehouse_panel(category.as_deref())
                        })
                    }
                    (Method::Get, "/api/panel/era6_farm_university") => {
                        with_engine_readonly(engine, |g| g.era6_farm_university_panel())
                    }
                    (Method::Get, "/api/panel/era6_prestige_timelines") => {
                        with_engine_readonly(engine, |g| g.era6_prestige_timelines_panel())
                    }
                    (Method::Get, "/api/panel/era6_council_expedition") => {
                        with_engine_readonly(engine, |g| g.era6_council_expedition_panel())
                    }
                    (Method::Get, "/api/panel/era6_wonders_spark") => {
                        with_engine_readonly(engine, |g| g.era6_wonders_spark_panel())
                    }
                    (Method::Get, "/api/panel/era6_tech") => {
                        with_engine_readonly(engine, |g| g.era6_tech_panel())
                    }
                    (Method::Get, "/api/panel/era6_compendium") => {
                        with_engine_readonly(engine, |g| g.era6_compendium_panel())
                    }
                    (Method::Post, "/api/command") => match read_post_body_or_response(&mut req, MAX_POST_BODY_BYTES) {
                        Ok(body) => match serde_json::from_str::<GameCommand>(&body) {
                            Ok(cmd) => {
                                let res = match engine.lock() {
                                    Ok(mut g) => {
                                        g.tick(current_epoch_ms());
                                        g.apply_command(cmd)
                                    }
                                    Err(_) => {
                                        let _ = req.respond(json_response(
                                            500,
                                            error_code_json("lock_failed"),
                                        ));
                                        return;
                                    }
                                };
                                json_response(200, serde_json::to_string(&res).unwrap_or_default())
                            }
                            Err(e) => json_response(400, error_detail_json("invalid_command", e)),
                        },
                        Err(err_resp) => err_resp,
                    },
                    (Method::Get, "/api/sensor") => match sensor_mode.lock() {
                        Ok(m) => {
                            let payload = SensorModePayload { mode: *m };
                            drop(m);
                            json_response(200, serde_json::to_string(&payload).unwrap_or_default())
                        }
                        Err(_) => json_response(500, error_code_json("lock_failed")),
                    },
                    (Method::Post, "/api/sensor") => match read_post_body_or_response(&mut req, MAX_POST_BODY_BYTES) {
                        Ok(body) => match serde_json::from_str::<SensorModePayload>(&body) {
                            Ok(payload) => match sensor_mode.lock() {
                                Ok(mut m) => {
                                    *m = payload.mode;
                                    drop(m);
                                    json_response(
                                        200,
                                        serde_json::to_string(&payload).unwrap_or_default(),
                                    )
                                }
                                Err(_) => json_response(500, error_code_json("lock_failed")),
                            },
                            Err(e) => json_response(400, error_detail_json("invalid_sensor_mode", e)),
                        },
                        Err(err_resp) => err_resp,
                    },
                    _ => json_response(404, error_code_json("not_found")),
                };
        let _ = req.respond(resp);
        return;
    }

    let served = resolve_safe_static_path(static_dir, path_only).and_then(|p| {
        if let Ok(bytes) = fs::read(&p) {
            return Some((p, bytes));
        }
        let clean = path_only.split('?').next().unwrap_or("/");
        let rel = if clean == "/" {
            "index.html"
        } else {
            clean.trim_start_matches('/')
        };
        app_handle.and_then(|app| {
            app.asset_resolver()
                .get(rel.to_string())
                .map(|asset| (PathBuf::from(rel), asset.bytes.to_vec()))
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;
    use std::net::TcpStream;

    #[test]
    fn origin_validation_blocks_foreign_hosts() {
        assert!(is_origin_allowed(None, 51234));
        assert!(is_origin_allowed(Some("http://127.0.0.1:51234"), 51234));
        assert!(is_origin_allowed(Some("http://localhost:51234"), 51234));
        assert!(!is_origin_allowed(Some("http://127.0.0.1:9999"), 51234));
        assert!(!is_origin_allowed(Some("https://evil.example"), 51234));
    }

    fn send_raw_http_post(
        port: u16,
        path: &str,
        token: &str,
        body: &[u8],
    ) -> (u16, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect test server");
        let header = format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-Game1-Token: {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).unwrap();
        stream.write_all(body).unwrap();
        stream.flush().unwrap();

        let mut raw_bytes = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut expected_total: Option<usize> = None;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    raw_bytes.extend_from_slice(&chunk[..n]);
                    if expected_total.is_none() {
                        if let Some(pos) = raw_bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                            let head_str = String::from_utf8_lossy(&raw_bytes[..pos]);
                            let content_len = head_str
                                .lines()
                                .find_map(|l| {
                                    let (k, v) = l.split_once(':')?;
                                    if k.trim().eq_ignore_ascii_case("Content-Length") {
                                        v.trim().parse::<usize>().ok()
                                    } else {
                                        None
                                    }
                                })
                                .unwrap_or(0);
                            expected_total = Some(pos + 4 + content_len);
                        }
                    }
                    if let Some(total) = expected_total {
                        if raw_bytes.len() >= total {
                            break;
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset && !raw_bytes.is_empty() => {
                    break;
                }
                Err(e) => panic!("failed reading test response: {e}"),
            }
        }
        let raw = String::from_utf8_lossy(&raw_bytes).into_owned();
        let (head, resp_body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
        let status = head
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(0);
        (status, resp_body.to_string())
    }

    #[test]
    fn local_server_body_limit_and_valid_error_json() {
        let server = Server::http("127.0.0.1:0").expect("bind test server");
        let port = server.server_addr().to_ip().unwrap().port();
        let token = "test_token_123".to_string();

        let engine = Arc::new(Mutex::new(GameEngine::new(1_700_000_000_000)));
        let sensor_mode = Arc::new(Mutex::new(FocusSensorMode::ActivityPoll));
        let temp_dir = std::env::temp_dir().join(format!(
            "game1_local_server_test_{}_{}",
            std::process::id(),
            current_epoch_ms()
        ));
        let store = crate::persistence::SaveStore::new(temp_dir.clone());
        let saver = AsyncSaveHandle::spawn(store);

        let srv_engine = Arc::clone(&engine);
        let srv_sensor = Arc::clone(&sensor_mode);
        let srv_saver = saver.clone();
        let srv_token = token.clone();
        let srv_dir = temp_dir.clone();

        let (done_tx, done_rx) = mpsc::channel::<()>();
        let join = std::thread::spawn(move || {
            for req in server.incoming_requests().take(3) {
                handle_http_request(
                    req,
                    None,
                    &srv_engine,
                    &srv_sensor,
                    &srv_saver,
                    &srv_dir,
                    port,
                    &srv_token,
                );
            }
            let _ = done_rx.recv();
        });

        // 1. Malformed JSON with unescaped quotes must return 400 and valid, parseable JSON
        let (status_bad, body_bad) =
            send_raw_http_post(port, "/api/command", &token, br#"{"bad": "unclosed \"quote"#);
        assert_eq!(status_bad, 400);
        let parsed_bad: serde_json::Value =
            serde_json::from_str(&body_bad).expect("400 error body must be valid JSON");
        assert_eq!(parsed_bad["error"], "invalid_command");
        assert!(parsed_bad["detail"].as_str().map(|s| !s.is_empty()).unwrap_or(false));

        // 2. Body > 64KB (64 * 1024 + 1 bytes) must return 413 Payload Too Large
        let oversized = vec![b'a'; MAX_POST_BODY_BYTES + 1];
        let (status_413, body_413) =
            send_raw_http_post(port, "/api/command", &token, &oversized);
        assert_eq!(status_413, 413);
        let parsed_413: serde_json::Value =
            serde_json::from_str(&body_413).expect("413 error body must be valid JSON");
        assert_eq!(parsed_413["error"], "payload_too_large");

        // 3. Body == 64KB must NOT be rejected with 413 (fails JSON parse with 400 instead)
        let exact_limit = vec![b' '; MAX_POST_BODY_BYTES];
        let (status_exact, _) =
            send_raw_http_post(port, "/api/sensor", &token, &exact_limit);
        assert_eq!(status_exact, 400);

        let _ = done_tx.send(());
        join.join().unwrap();
        saver.shutdown_and_join();
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
