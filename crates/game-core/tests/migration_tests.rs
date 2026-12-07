#![allow(unused_imports)]
use game_core::*;
use game_core::bignum::BigNumber;
use game_core::command::*;
use game_core::era2::*;
use game_core::era3::*;
use game_core::era4::*;
use game_core::era5::*;
use game_core::era6::*;
use game_core::progression::{ActiveTaskState, MiniTaskKind};
use game_core::snapshot::SaveSnapshot;

    #[test]
    fn v01_minimal_snapshot_migrates_cleanly_to_v02() {
        let legacy_json = r#"{
            "schema_version": 1,
            "revision": 12,
            "last_tick_ms": 100000,
            "focus_energy": 45.0,
            "offline_flux_secs": 300.0,
            "auto_replant": true,
            "skin_id": "ime",
            "unlocked_techs": ["t_farm_1"],
            "resources": {}
        }"#;
        let snap: SaveSnapshot = serde_json::from_str(legacy_json).expect("legacy v0.1 json parses");
        let mut engine = GameEngine::from_snapshot(snap).expect("legacy snapshot loads");
        engine.tick(160_000);
        assert_eq!(engine.tech_panel().unlocked_tech_count, 1);
        assert_eq!(engine.farming_panel().catalog.len(), 42);
    }

    #[test]
    fn v02_snapshot_migrates_cleanly_to_v021() {
        let v02_json = r#"{
            "schema_version": 1,
            "revision": 42,
            "last_tick_ms": 500000,
            "focus_energy": 85.0,
            "offline_flux_secs": 600.0,
            "auto_replant": true,
            "skin_id": "game",
            "unlocked_techs": ["t_farm_1", "t_soil_1"],
            "companions": {
                "companions": [
                    { "id": "farm_dog", "unlocked": true, "level": 3, "fetch_progress_secs": 10.0, "total_fetches": 2 },
                    { "id": "barn_cat", "unlocked": false, "level": 1, "fetch_progress_secs": 0.0, "total_fetches": 0 },
                    { "id": "crane", "unlocked": true, "level": 4, "fetch_progress_secs": 25.0, "total_fetches": 5 }
                ]
            },
            "tools": {
                "tools": [
                    { "id": "hoe", "tier": 2, "sharpness": 90.0, "affixes": ["sharp"], "locked_affixes": [] }
                ]
            },
            "bonsai": {
                "stage": 3,
                "exp": 120.0,
                "age_secs": 3600.0,
                "winter_immunity": false
            },
            "resources": {}
        }"#;
        let snap: SaveSnapshot = serde_json::from_str(v02_json).expect("v0.2 json parses");
        let mut engine = GameEngine::from_snapshot(snap).expect("v0.2 snapshot loads");
        engine.tick(560_000);

        let wf = engine.drawer_quick().workforce;
        assert!(wf.total_capacity >= 1);
        assert!(wf.allocated_total <= wf.total_capacity);

        let comp = engine.companions_panel();
        let heiyu = comp
            .companions
            .iter()
            .find(|c| c.id == "pigeon_heiyu")
            .expect("legacy crane migrates to pigeon_heiyu");
        assert!(heiyu.unlocked);
        assert_eq!(heiyu.level, 4);

        let wonder = engine.wonder_panel();
        assert_eq!(wonder.bonsai.slots.len(), 3);
        assert_eq!(wonder.bonsai.nurture_cost, 0);

        let cmp = engine.compendium_endgame_panel();
        assert!(!cmp.compendium.entries.is_empty());
        assert_eq!(cmp.compendium.clues.len(), 5);

        let farm = engine.farming_panel();
        assert_eq!(farm.irrigation_tier, 0);
        assert_eq!(farm.max_plots, 16);
    }

    #[test]
    fn v022_snapshot_migrates_cleanly_to_v03_era2() {
        let snap = SaveSnapshot::default();
        let mut val = serde_json::to_value(&snap).unwrap();
        val.as_object_mut().unwrap().remove("era2");
        let parsed: SaveSnapshot = serde_json::from_value(val).unwrap();
        let engine = GameEngine::from_snapshot(parsed).unwrap();
        assert!(!engine.era2_overview_panel().unlocked);
    }


#[test]
fn all_v01_to_v06_fixture_snapshots_load_and_tick_safely() {
    let fixtures = [
        ("v0.1", include_str!("fixtures/v0.1.json")),
        ("v0.2", include_str!("fixtures/v0.2.json")),
        ("v0.3", include_str!("fixtures/v0.3.json")),
        ("v0.4", include_str!("fixtures/v0.4.json")),
        ("v0.5", include_str!("fixtures/v0.5.json")),
        ("v0.6", include_str!("fixtures/v0.6.json")),
    ];
    for (ver, raw) in fixtures {
        let snap: SaveSnapshot = serde_json::from_str(raw)
            .unwrap_or_else(|e| panic!("{ver} fixture deserialize failed: {e}"));
        let last_ms = snap.last_tick_ms;
        let mut engine = GameEngine::from_snapshot(snap)
            .unwrap_or_else(|e| panic!("{ver} fixture from_snapshot failed: {e}"));
        engine.tick(last_ms + 60_000);
        let hud = engine.hud_summary();
        assert!(!hud.coin_display.is_empty(), "{ver} hud coin_display empty");
    }
}
