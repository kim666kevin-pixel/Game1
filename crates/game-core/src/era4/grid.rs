use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::catalog::{grid_buildings_civic_catalog, E4BuildingDef};

pub const GRID_SIZE_INIT: u8 = 8;
pub const GRID_SIZE_TIER2: u8 = 9;
pub const GRID_SIZE_TIER3: u8 = 10;
pub const GRID_EXPAND_9X9_COST: f64 = 50_000.0;
pub const GRID_EXPAND_10X10_COST: f64 = 500_000.0;
pub const MAX_CITY_PRESETS: usize = 3;
pub const MAX_BUILDING_LEVEL: u8 = 5;
pub const ERA4_BASE_POPULATION: u32 = 500;
pub const MAX_ERA4_POPULATION: u32 = 5_500;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CityTileState {
    pub x: u8,
    pub y: u8,
    pub building_id: String,
    pub level: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CityLayoutPreset {
    pub name: String,
    pub tiles: Vec<CityTileState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CityGridState {
    pub size: u8,
    pub tiles: Vec<CityTileState>,
    pub presets: Vec<CityLayoutPreset>,
    pub full_refund_unlocked: bool,
}

impl Default for CityGridState {
    fn default() -> Self {
        Self {
            size: GRID_SIZE_INIT,
            tiles: Vec::new(),
            presets: Vec::new(),
            full_refund_unlocked: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityTileEvalDto {
    pub x: u8,
    pub y: u8,
    pub building_id: String,
    pub name: String,
    pub zone: String,
    pub level: u8,
    pub land_value_mult: f64,
    pub output_mult: f64,
    pub pollution_delta: i32,
    pub morale_penalty_pct: f64,
    pub active_rules: Vec<String>,
    pub park_isolated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CityGridEvaluation {
    pub built_count: usize,
    pub population_capacity: u32,
    pub total_tax_per_sec: f64,
    pub total_culture_per_sec: f64,
    pub net_pollution: i32,
    pub morale_penalty_pct: f64,
    pub peak_single_tile_land_mult: f64,
    pub distinct_building_types_built: usize,
    pub has_waterworks: bool,
    pub has_police_station: bool,
    pub tile_evals: Vec<CityTileEvalDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityBuildingOptionDto {
    pub id: String,
    pub name: String,
    pub zone: String,
    pub grid_tier: u8,
    pub cost_guild_gold: f64,
    pub population_bonus: u32,
    pub land_value_base: f64,
    pub pollution: i32,
    pub tax_per_sec: f64,
    pub culture_per_sec: f64,
    pub is_park: bool,
    pub unlocked_at_current_size: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityGridPanelDto {
    pub size: u8,
    pub max_tiles: usize,
    pub built_count: usize,
    pub next_expand_size: Option<u8>,
    pub next_expand_cost: Option<f64>,
    pub next_expand_hint: Option<String>,
    pub full_refund_unlocked: bool,
    pub evaluation: CityGridEvaluation,
    pub tiles: Vec<CityTileEvalDto>,
    pub available_buildings: Vec<CityBuildingOptionDto>,
    pub saved_preset_names: Vec<String>,
}

fn find_building_def(building_id: &str) -> Option<&'static E4BuildingDef> {
    grid_buildings_civic_catalog()
        .buildings
        .iter()
        .find(|b| b.id == building_id)
}

fn max_tier_for_size(size: u8) -> u8 {
    if size >= GRID_SIZE_TIER3 {
        3
    } else if size >= GRID_SIZE_TIER2 {
        2
    } else {
        1
    }
}

fn tag_matches(def: &E4BuildingDef, tag: &str) -> bool {
    def.id == tag || def.zone == tag
}

fn chebyshev_dist(a: &CityTileState, b: &CityTileState) -> u8 {
    let dx = a.x.abs_diff(b.x);
    let dy = a.y.abs_diff(b.y);
    dx.max(dy)
}

impl CityGridState {
    pub fn max_tiles(&self) -> usize {
        (self.size as usize) * (self.size as usize)
    }

    pub fn tile_invested_cost(base_cost: f64, level: u8) -> f64 {
        let mut total = base_cost;
        for lv in 1..level.max(1) {
            total += Self::upgrade_cost_for_level(base_cost, lv);
        }
        total
    }

    pub fn upgrade_cost_for_level(base_cost: f64, current_level: u8) -> f64 {
        base_cost * ((current_level as f64) + 1.0) * 1.5
    }

    pub fn validate_place(&self, x: u8, y: u8, building_id: &str) -> Result<f64, String> {
        if x >= self.size || y >= self.size {
            return Err(format!(
                "坐标 ({x}, {y}) 超出当前 {}×{} 城区范围",
                self.size, self.size
            ));
        }
        if self.tiles.iter().any(|t| t.x == x && t.y == y) {
            return Err(format!("坐标 ({x}, {y}) 已有建筑，请先拆除或选择空地"));
        }
        let def = find_building_def(building_id)
            .ok_or_else(|| format!("未知城镇建筑：{building_id}"))?;
        let max_tier = max_tier_for_size(self.size);
        if def.grid_tier > max_tier {
            let req_size = if def.grid_tier == 2 { "9×9" } else { "10×10" };
            return Err(format!(
                "建筑「{}」需先将城区扩建至 {} 才可建造",
                def.name, req_size
            ));
        }
        Ok(def.cost_guild_gold)
    }

    pub fn commit_place(&mut self, x: u8, y: u8, building_id: &str) -> String {
        let name = find_building_def(building_id)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| building_id.to_string());
        self.tiles.push(CityTileState {
            x,
            y,
            building_id: building_id.to_string(),
            level: 1,
        });
        name
    }

    pub fn validate_upgrade(&self, x: u8, y: u8) -> Result<(String, u8, f64), String> {
        let tile = self
            .tiles
            .iter()
            .find(|t| t.x == x && t.y == y)
            .ok_or_else(|| format!("坐标 ({x}, {y}) 没有可升级的建筑"))?;
        if tile.level >= MAX_BUILDING_LEVEL {
            return Err(format!("建筑已达最高 {MAX_BUILDING_LEVEL} 级"));
        }
        let def = find_building_def(&tile.building_id)
            .ok_or_else(|| format!("未知城镇建筑：{}", tile.building_id))?;
        let cost = Self::upgrade_cost_for_level(def.cost_guild_gold, tile.level);
        Ok((def.name.clone(), tile.level + 1, cost))
    }

    pub fn commit_upgrade(&mut self, x: u8, y: u8) {
        if let Some(tile) = self.tiles.iter_mut().find(|t| t.x == x && t.y == y) {
            if tile.level < MAX_BUILDING_LEVEL {
                tile.level += 1;
            }
        }
    }

    pub fn demolish(&mut self, x: u8, y: u8) -> Result<(String, f64), String> {
        let idx = self
            .tiles
            .iter()
            .position(|t| t.x == x && t.y == y)
            .ok_or_else(|| format!("坐标 ({x}, {y}) 没有可拆除的建筑"))?;
        let removed = self.tiles.remove(idx);
        let def = find_building_def(&removed.building_id);
        let name = def
            .map(|b| b.name.clone())
            .unwrap_or_else(|| removed.building_id.clone());
        let invested = def
            .map(|b| Self::tile_invested_cost(b.cost_guild_gold, removed.level))
            .unwrap_or(0.0);
        let ratio = if self.full_refund_unlocked { 1.0 } else { 0.5 };
        Ok((name, invested * ratio))
    }

    pub fn can_expand(&self, pop: u32, guilds_lv6: usize) -> Result<(u8, f64), String> {
        let eval = self.evaluate();
        if self.size < GRID_SIZE_TIER2 {
            if pop < 1_500 || !eval.has_waterworks {
                return Err(format!(
                    "扩建至 9×9 需市民上限 ≥ 1,500（当前 {pop}）且建成自来水厂（{}）",
                    if eval.has_waterworks { "已建成" } else { "未建成" }
                ));
            }
            Ok((GRID_SIZE_TIER2, GRID_EXPAND_9X9_COST))
        } else if self.size < GRID_SIZE_TIER3 {
            if pop < 3_000 || guilds_lv6 < 2 {
                return Err(format!(
                    "扩建至 10×10 需市民上限 ≥ 3,000（当前 {pop}）且至少 2 个行会达 6 级（当前 {guilds_lv6}）"
                ));
            }
            Ok((GRID_SIZE_TIER3, GRID_EXPAND_10X10_COST))
        } else {
            Err("城区网格已扩建至最大 10×10 规模".to_string())
        }
    }

    pub fn expand_hint(&self, pop: u32, guilds_lv6: usize) -> (Option<u8>, Option<f64>, Option<String>) {
        let eval = self.evaluate();
        if self.size < GRID_SIZE_TIER2 {
            (
                Some(GRID_SIZE_TIER2),
                Some(GRID_EXPAND_9X9_COST),
                Some(format!(
                    "需市民 {pop}/1,500 · 自来水厂({}) · 50k 金币扩至 9×9",
                    if eval.has_waterworks { "已成" } else { "未成" }
                )),
            )
        } else if self.size < GRID_SIZE_TIER3 {
            (
                Some(GRID_SIZE_TIER3),
                Some(GRID_EXPAND_10X10_COST),
                Some(format!(
                    "需市民 {pop}/3,000 · 6级行会 {guilds_lv6}/2 · 500k 金币扩至 10×10"
                )),
            )
        } else {
            (None, None, None)
        }
    }

    pub fn save_preset(&mut self, slot: usize, name: String) -> Result<String, String> {
        if slot >= MAX_CITY_PRESETS {
            return Err(format!("布局预设槽位仅支持 0–{}", MAX_CITY_PRESETS - 1));
        }
        let clean_name = if name.trim().is_empty() {
            format!("城区方案 {}", slot + 1)
        } else {
            name.trim().to_string()
        };
        while self.presets.len() <= slot {
            self.presets.push(CityLayoutPreset {
                name: format!("城区方案 {}", self.presets.len() + 1),
                tiles: Vec::new(),
            });
        }
        self.presets[slot] = CityLayoutPreset {
            name: clean_name.clone(),
            tiles: self.tiles.clone(),
        };
        Ok(clean_name)
    }

    pub fn apply_preset(&mut self, slot: usize) -> Result<(String, usize), String> {
        let preset = self
            .presets
            .get(slot)
            .ok_or_else(|| format!("预设槽位 {} 尚未保存", slot + 1))?
            .clone();
        if preset.tiles.is_empty() {
            return Err(format!("预设「{}」为空", preset.name));
        }
        let max_tier = max_tier_for_size(self.size);
        let filtered: Vec<CityTileState> = preset
            .tiles
            .into_iter()
            .filter(|t| t.x < self.size && t.y < self.size)
            .filter(|t| {
                find_building_def(&t.building_id)
                    .is_some_and(|def| def.grid_tier <= max_tier)
            })
            .collect();
        let count = filtered.len();
        self.tiles = filtered;
        Ok((preset.name, count))
    }

    pub fn evaluate(&self) -> CityGridEvaluation {
        let cat = grid_buildings_civic_catalog();
        let mut pop_bonus = 0u32;
        let mut total_tax = 0.0;
        let mut total_culture = 0.0;
        let mut net_pollution = 0i32;
        let mut total_morale_penalty = 0.0;
        let mut peak_land_mult = 1.0f64;
        let mut distinct_types: HashSet<String> = HashSet::new();
        let mut has_waterworks = false;
        let mut has_police_station = false;
        let mut tile_evals = Vec::with_capacity(self.tiles.len());

        for (idx, tile) in self.tiles.iter().enumerate() {
            let Some(def) = find_building_def(&tile.building_id) else {
                continue;
            };
            let level = tile.level.max(1);
            distinct_types.insert(def.id.clone());
            pop_bonus = pop_bonus.saturating_add(def.population_bonus.saturating_mul(level as u32));
            net_pollution += def.pollution * (level as i32);

            if def.civic_key.as_deref() == Some("waterworks") {
                has_waterworks = true;
            }
            if def.civic_key.as_deref() == Some("police_station") {
                has_police_station = true;
            }

            let has_adjacent_park = self.tiles.iter().enumerate().any(|(j, other)| {
                if j == idx || chebyshev_dist(tile, other) > 1 {
                    return false;
                }
                find_building_def(&other.building_id).is_some_and(|o| o.is_park)
            });

            let mut land_value_mult = def.land_value_base;
            let mut output_mult = 1.0;
            let mut tile_morale_penalty = 0.0;
            let mut park_isolated = false;
            let mut active_rules = Vec::new();

            for rule in &cat.synergy_rules {
                if !tag_matches(def, &rule.source_tag) {
                    continue;
                }
                let matched_neighbor = self.tiles.iter().enumerate().any(|(j, other)| {
                    if j == idx || chebyshev_dist(tile, other) > rule.radius {
                        return false;
                    }
                    find_building_def(&other.building_id)
                        .is_some_and(|o| tag_matches(o, &rule.neighbor_tag))
                });
                if !matched_neighbor {
                    continue;
                }
                if rule.is_negative && rule.mitigated_by_park && has_adjacent_park {
                    park_isolated = true;
                    continue;
                }
                land_value_mult += rule.land_value_mult_delta;
                output_mult += rule.output_mult_delta;
                if rule.is_negative {
                    tile_morale_penalty += rule.morale_penalty_pct;
                }
                active_rules.push(rule.name.clone());
            }

            land_value_mult = land_value_mult.max(0.25);
            output_mult = output_mult.max(0.25);
            peak_land_mult = peak_land_mult.max(land_value_mult);
            total_morale_penalty += tile_morale_penalty;

            let lv_f = level as f64;
            total_tax += def.tax_per_sec * lv_f * land_value_mult * output_mult;
            total_culture += def.culture_per_sec * lv_f * output_mult;

            tile_evals.push(CityTileEvalDto {
                x: tile.x,
                y: tile.y,
                building_id: def.id.clone(),
                name: def.name.clone(),
                zone: def.zone.clone(),
                level,
                land_value_mult,
                output_mult,
                pollution_delta: def.pollution * (level as i32),
                morale_penalty_pct: tile_morale_penalty,
                active_rules,
                park_isolated,
            });
        }

        CityGridEvaluation {
            built_count: self.tiles.len(),
            population_capacity: (ERA4_BASE_POPULATION + pop_bonus).min(MAX_ERA4_POPULATION),
            total_tax_per_sec: total_tax,
            total_culture_per_sec: total_culture,
            net_pollution,
            morale_penalty_pct: total_morale_penalty,
            peak_single_tile_land_mult: peak_land_mult,
            distinct_building_types_built: distinct_types.len(),
            has_waterworks,
            has_police_station,
            tile_evals,
        }
    }

    pub fn panel_dto(&self, pop: u32, guilds_lv6: usize) -> CityGridPanelDto {
        let eval = self.evaluate();
        let max_tier = max_tier_for_size(self.size);
        let (next_expand_size, next_expand_cost, next_expand_hint) =
            self.expand_hint(pop, guilds_lv6);
        let available_buildings = grid_buildings_civic_catalog()
            .buildings
            .iter()
            .map(|b| CityBuildingOptionDto {
                id: b.id.clone(),
                name: b.name.clone(),
                zone: b.zone.clone(),
                grid_tier: b.grid_tier,
                cost_guild_gold: b.cost_guild_gold,
                population_bonus: b.population_bonus,
                land_value_base: b.land_value_base,
                pollution: b.pollution,
                tax_per_sec: b.tax_per_sec,
                culture_per_sec: b.culture_per_sec,
                is_park: b.is_park,
                unlocked_at_current_size: b.grid_tier <= max_tier,
            })
            .collect();
        let saved_preset_names = self.presets.iter().map(|p| p.name.clone()).collect();
        CityGridPanelDto {
            size: self.size,
            max_tiles: self.max_tiles(),
            built_count: eval.built_count,
            next_expand_size,
            next_expand_cost,
            next_expand_hint,
            full_refund_unlocked: self.full_refund_unlocked,
            tiles: eval.tile_evals.clone(),
            evaluation: eval,
            available_buildings,
            saved_preset_names,
        }
    }
}
