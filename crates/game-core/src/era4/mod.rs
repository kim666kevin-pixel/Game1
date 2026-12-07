pub mod bank;
pub mod catalog;
pub mod grid;
pub mod guilds;
pub mod military_council;
pub mod notables;
pub mod prestige;
pub mod print_luxury;
pub mod progression;
pub mod scripting;
pub mod steam;
pub mod trade;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::BigNumber;
use crate::workforce::{WorkforceAllocationDto, WorkforceOverviewDto, WorkforcePool};

use self::bank::BankState;
use self::catalog::grid_buildings_civic_catalog;
use self::grid::{CityGridState, ERA4_BASE_POPULATION};
use self::guilds::GuildsState;
use self::military_council::MilitaryCouncilState;
use self::notables::NotablesState;
use self::prestige::PrestigeState;
use self::print_luxury::PrintLuxuryState;
use self::progression::{Era4ProgressionState, FOUNDING_EXPO_GOLD_COST};
use self::scripting::{ScriptEvalContext, ScriptingState};
use self::steam::{SteamState, COOLING_TOWER_COST, RELIEF_VALVE_COST};
use self::trade::TradeState;

pub const ERA4_STARTING_GUILD_GOLD_CAP: f64 = 10_000.0;
pub const MAX_OVERCLOCK_ENERGY: f64 = 250.0;
pub const MAX_ERA4_CITIZEN_CAPACITY: u32 = 5_500;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era4UnlockMetrics {
    pub grid_buildings_built: usize,
    pub grid_size: u8,
    pub has_waterworks: bool,
    pub has_police_station: bool,
    pub steam_batches_completed: u64,
    pub steam_factories_installed: usize,
    pub caravan_arbitrage_trips: u64,
    pub active_city_routes: usize,
    pub unlocked_techs_count: usize,
    pub bank_term_settlements: u64,
    pub guilds_lv3_count: usize,
    pub guilds_lv6_count: usize,
    pub hired_notables_count: usize,
    pub total_culture_earned: f64,
    pub discovered_compendium_count: usize,
    pub expedition_stage_cleared: u32,
    pub high_pressure_unlocked: bool,
    pub extreme_pressure_unlocked: bool,
    pub prestige_count: u64,
    pub founding_expo_completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct Era4SecondaryGates {
    pub grid_9x9_ready: bool,
    pub grid_10x10_ready: bool,
    pub high_pressure_ready: bool,
    pub extreme_pressure_ready: bool,
    pub all_8_cities_ready: bool,
    pub bank_48h_leverage_ready: bool,
    pub council_6_slots_ready: bool,
    pub morale_300_ready: bool,
    pub founding_expo_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Era4State {
    pub unlocked: bool,
    pub guild_gold: BigNumber,
    pub era4_total_guild_gold_earned: BigNumber,
    pub culture_points: f64,
    pub total_culture_earned: f64,
    pub legacy_points: f64,
    pub overclock_energy: f64,
    pub steam_overclock_secs: f64,
    pub expedition_volley_secs: f64,
    pub workforce: WorkforcePool,
    pub active_preset: String,
    pub grid: CityGridState,
    pub steam: SteamState,
    pub trade: TradeState,
    pub bank: BankState,
    pub prestige: PrestigeState,
    pub scripting: ScriptingState,
    pub guilds: GuildsState,
    pub notables: NotablesState,
    pub print_luxury: PrintLuxuryState,
    pub military_council: MilitaryCouncilState,
    pub progression: Era4ProgressionState,
    pub unlock_metrics: Era4UnlockMetrics,
    pub goods: HashMap<String, u64>,
    pub clues: HashMap<String, u64>,
}

impl Default for Era4State {
    fn default() -> Self {
        Self {
            unlocked: false,
            guild_gold: BigNumber::zero(),
            era4_total_guild_gold_earned: BigNumber::zero(),
            culture_points: 0.0,
            total_culture_earned: 0.0,
            legacy_points: 0.0,
            overclock_energy: 0.0,
            steam_overclock_secs: 0.0,
            expedition_volley_secs: 0.0,
            workforce: WorkforcePool {
                pool_id: "era4_town".to_string(),
                display_name: "城镇市民".to_string(),
                housing_level: 0,
                total_capacity: ERA4_BASE_POPULATION,
                allocations: HashMap::new(),
                morale_ration_enabled: false,
            },
            active_preset: "balanced".to_string(),
            grid: CityGridState::default(),
            steam: SteamState::default(),
            trade: TradeState::default(),
            bank: BankState::default(),
            prestige: PrestigeState::default(),
            scripting: ScriptingState::default(),
            guilds: GuildsState::default(),
            notables: NotablesState::default(),
            print_luxury: PrintLuxuryState::default(),
            military_council: MilitaryCouncilState::default(),
            progression: Era4ProgressionState::default(),
            unlock_metrics: Era4UnlockMetrics {
                grid_size: 8,
                ..Era4UnlockMetrics::default()
            },
            goods: HashMap::new(),
            clues: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4OverviewPanelDto {
    pub unlocked: bool,
    pub guild_gold_display: String,
    pub guild_gold_raw: f64,
    pub era4_earned_display: String,
    pub era4_rate_display: String,
    pub culture_points: f64,
    pub total_culture_earned: f64,
    pub legacy_points: f64,
    pub overclock_energy: u32,
    pub overclock_energy_max: u32,
    pub steam_overclock_secs: u32,
    pub expedition_volley_secs: u32,
    pub active_preset: String,
    pub grid_size: u8,
    pub grid_buildings_built: usize,
    pub grid_net_pollution: i32,
    pub workforce: WorkforceOverviewDto,
    pub unlocked_tabs: Vec<String>,
    pub next_unlock_hint: Option<String>,
    pub secondary_gates: Era4SecondaryGates,
}

impl Era4State {
    /// Adds earned Guild Gold and counts toward Era 4 §2.5 unlock thresholds.
    pub fn add_guild_gold(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let mut net_amount = amount;
        if self.bank.active_loan.is_some() {
            let repay_budget = amount * 0.25;
            if let Ok((paid, _)) = self.bank.repay_loan(repay_budget) {
                net_amount = (amount - paid).max(0.0);
            }
        }
        let next = self.guild_gold.to_f64_clamped() + net_amount;
        self.guild_gold = BigNumber::from_f64(next);
        let earned = self.era4_total_guild_gold_earned.to_f64_clamped() + net_amount;
        self.era4_total_guild_gold_earned = BigNumber::from_f64(earned);
    }

    /// Adds converted starting Guild Gold or demolish refunds WITHOUT counting toward unlock thresholds.
    pub fn add_starting_guild_gold(&mut self, amount: f64) {
        if amount <= 0.0 || !amount.is_finite() {
            return;
        }
        let next = self.guild_gold.to_f64_clamped() + amount;
        self.guild_gold = BigNumber::from_f64(next);
    }

    pub fn spend_guild_gold(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        let cur = self.guild_gold.to_f64_clamped();
        if cur + 1e-6 < amount {
            return false;
        }
        self.guild_gold = BigNumber::from_f64((cur - amount).max(0.0));
        true
    }

    pub fn add_culture(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.culture_points += amount;
            self.total_culture_earned += amount;
            self.unlock_metrics.total_culture_earned = self.total_culture_earned;
        }
    }

    pub fn spend_culture(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return true;
        }
        if self.culture_points + 1e-6 < amount {
            return false;
        }
        self.culture_points = (self.culture_points - amount).max(0.0);
        true
    }

    pub fn add_overclock_energy(&mut self, amount: f64) {
        if amount > 0.0 && amount.is_finite() {
            self.overclock_energy = (self.overclock_energy + amount).min(MAX_OVERCLOCK_ENERGY);
        }
    }

    pub fn sync_grid_metrics(&mut self) {
        let eval = self.grid.evaluate();
        self.workforce.total_capacity = eval.population_capacity.min(MAX_ERA4_CITIZEN_CAPACITY);
        self.workforce.enforce_invariant();
        self.unlock_metrics.grid_buildings_built = eval.built_count;
        self.unlock_metrics.grid_size = self.grid.size;
        self.unlock_metrics.has_waterworks = eval.has_waterworks;
        self.unlock_metrics.has_police_station = eval.has_police_station;
    }

    pub fn profession_cap(&self, profession_id: &str) -> Option<u32> {
        grid_buildings_civic_catalog()
            .citizen_professions
            .iter()
            .find(|p| p.id == profession_id)
            .map(|p| p.default_cap.min(self.workforce.total_capacity))
    }

    pub fn allocate_citizen(&mut self, profession_id: &str, delta: i32) -> Result<u32, String> {
        let cap = self
            .profession_cap(profession_id)
            .ok_or_else(|| format!("未知城镇工种：{profession_id}"))?;
        self.workforce.allocate_delta(profession_id, delta, cap)
    }

    pub fn fill_citizen(&mut self, profession_id: &str) -> Result<u32, String> {
        let cap = self
            .profession_cap(profession_id)
            .ok_or_else(|| format!("未知城镇工种：{profession_id}"))?;
        Ok(self.workforce.fill_node(profession_id, cap))
    }

    pub fn reclaim_idle_citizens(&mut self) -> u32 {
        let cleared = self.workforce.allocated_total();
        self.workforce.allocations.clear();
        cleared
    }

    pub fn apply_citizen_preset(&mut self, preset_id: &str) -> Result<String, String> {
        let cat = grid_buildings_civic_catalog();
        let preset = cat
            .workforce_presets
            .iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| format!("未知市民排班预设：{preset_id}"))?;
        let total_weight: u32 = preset.weights.values().sum();
        if total_weight == 0 {
            return Err("市民排班预设权重为空".to_string());
        }
        self.workforce.allocations.clear();
        let cap_total = self.workforce.total_capacity;
        let mut weighted: Vec<(&str, u32, u32, f64)> = Vec::new();
        for prof in &cat.citizen_professions {
            let weight = preset.weights.get(&prof.id).copied().unwrap_or(0);
            if weight == 0 {
                continue;
            }
            let exact = (cap_total as f64) * (weight as f64) / (total_weight as f64);
            let floor_val = exact.floor() as u32;
            let capped = floor_val.min(prof.default_cap).min(self.workforce.idle_count());
            if capped > 0 {
                let _ = self
                    .workforce
                    .allocate_delta(&prof.id, capped as i32, prof.default_cap);
            }
            weighted.push((&prof.id, prof.default_cap, weight, exact - (floor_val as f64)));
        }
        weighted.sort_by(|a, b| {
            b.3.partial_cmp(&a.3)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.2.cmp(&a.2))
        });
        while self.workforce.idle_count() > 0 {
            let mut assigned_any = false;
            for (pid, cap, _, _) in &weighted {
                if self.workforce.idle_count() == 0 {
                    break;
                }
                if self.workforce.allocated_on(pid) < *cap
                    && self.workforce.allocate_delta(pid, 1, *cap).is_ok()
                {
                    assigned_any = true;
                }
            }
            if !assigned_any {
                break;
            }
        }
        for prof in &cat.citizen_professions {
            if self.workforce.idle_count() == 0 {
                break;
            }
            let cur = self.workforce.allocated_on(&prof.id);
            let room = prof.default_cap.saturating_sub(cur).min(self.workforce.idle_count());
            if room > 0 {
                let _ = self
                    .workforce
                    .allocate_delta(&prof.id, room as i32, prof.default_cap);
            }
        }
        self.active_preset = preset.id.clone();
        Ok(preset.name.clone())
    }

    pub fn place_building(&mut self, x: u8, y: u8, building_id: &str) -> Result<String, String> {
        let cost = self.grid.validate_place(x, y, building_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，建造需要 {cost:.0} 金币"));
        }
        let name = self.grid.commit_place(x, y, building_id);
        self.sync_grid_metrics();
        Ok(name)
    }

    pub fn upgrade_building(&mut self, x: u8, y: u8) -> Result<(String, u8), String> {
        let (name, next_level, cost) = self.grid.validate_upgrade(x, y)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!(
                "商埠金币不足，升级「{name}」至 Lv.{next_level} 需要 {cost:.0} 金币"
            ));
        }
        self.grid.commit_upgrade(x, y);
        self.sync_grid_metrics();
        Ok((name, next_level))
    }

    pub fn demolish_building(&mut self, x: u8, y: u8) -> Result<(String, f64), String> {
        let (name, refund) = self.grid.demolish(x, y)?;
        self.add_starting_guild_gold(refund);
        self.sync_grid_metrics();
        Ok((name, refund))
    }

    pub fn expand_grid(&mut self) -> Result<u8, String> {
        let (next_size, cost) = self
            .grid
            .can_expand(self.workforce.total_capacity, self.unlock_metrics.guilds_lv6_count)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!(
                "商埠金币不足，扩建至 {next_size}×{next_size} 需要 {cost:.0} 金币"
            ));
        }
        self.grid.size = next_size;
        self.sync_grid_metrics();
        Ok(next_size)
    }

    pub fn save_grid_preset(&mut self, slot: usize, name: String) -> Result<String, String> {
        self.grid.save_preset(slot, name)
    }

    pub fn apply_grid_preset(&mut self, slot: usize) -> Result<(String, usize), String> {
        let res = self.grid.apply_preset(slot)?;
        self.sync_grid_metrics();
        Ok(res)
    }

    /// Strict §2.5 AND-gated 11-tab unlocking.
    pub fn unlocked_tabs(&self) -> Vec<String> {
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era4_total_guild_gold_earned.to_f64_clamped();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let legacy = m.founding_expo_completed;

        let mut tabs = vec![
            "city_grid".to_string(),
            "trade_warehouse".to_string(),
            "e4_compendium".to_string(),
        ];

        // 3. 煤炭与蒸汽工厂: 城区 >= 8 格 且 市民 >= 650 且 时代 4 新增金币 >= 30,000
        if legacy || (m.grid_buildings_built >= 8 && pop >= 650 && earned >= 30_000.0) {
            tabs.push("steam_factories".to_string());
        }

        // 4. 城镇科技: 蒸汽工厂 >= 40 批 且 跨城套利 >= 5 趟 且 时代 4 新增金币 >= 15,000
        if legacy
            || (m.steam_batches_completed >= 40
                && m.caravan_arbitrage_trips >= 5
                && earned >= 15_000.0)
        {
            tabs.push("e4_tech".to_string());
        }

        // 5. 薪火传承与迁都: 时代 4 科技 >= 8 且 市民 >= 1,000 且 时代 4 新增金币 >= 200,000
        if legacy || (m.unlocked_techs_count >= 8 && pop >= 1_000 && earned >= 200_000.0) {
            tabs.push("legacy_prestige".to_string());
        }

        // 6. 商会银行与债券: 城邦商路 >= 4 且 时代 4 科技 >= 16 且 时代 4 新增金币 >= 600,000
        if legacy
            || (m.active_city_routes >= 4
                && m.unlocked_techs_count >= 16
                && earned >= 600_000.0)
        {
            tabs.push("bank_bonds".to_string());
        }

        // 7. 极客脚本中心: 蒸汽工厂装机 >= 6 且 银行定存结算 >= 2 次 且 时代 4 科技 >= 24
        if legacy
            || (m.steam_factories_installed >= 6
                && m.bank_term_settlements >= 2
                && m.unlocked_techs_count >= 24)
        {
            tabs.push("scripting".to_string());
        }

        // 8. 六大行会与名士: 市民 >= 1,500 且 城区扩至 9x9 且 时代 4 新增金币 >= 1,800,000
        if legacy || (pop >= 1_500 && m.grid_size >= 9 && earned >= 1_800_000.0) {
            tabs.push("guilds_notables".to_string());
        }

        // 9. 印刷报社与精密奢品: 任意 2 行会 >= 3 级 且 礼聘名士 >= 4 位 且 时代 4 科技 >= 40
        if legacy
            || (m.guilds_lv3_count >= 2
                && m.hired_notables_count >= 4
                && m.unlocked_techs_count >= 40)
        {
            tabs.push("print_luxury".to_string());
        }

        // 10. 正规军团与市政议会: 文化累计 >= 5,000 且 市民 >= 2,200 且 自来水厂+巡捕房
        if legacy
            || (m.total_culture_earned >= 5_000.0
                && pop >= 2_200
                && m.has_waterworks
                && m.has_police_station)
        {
            tabs.push("army_council".to_string());
        }

        tabs
    }

    pub fn unlock_roadmap(&self) -> Vec<crate::command::UnlockRoadmapItemDto> {
        use crate::command::{UnlockConditionDto, UnlockRoadmapItemDto};
        if !self.unlocked {
            return Vec::new();
        }
        let earned = self.era4_total_guild_gold_earned.to_f64_clamped();
        let earned_s = BigNumber::from_f64(earned).format_short();
        let pop = self.workforce.total_capacity;
        let m = &self.unlock_metrics;
        let tabs = self.unlocked_tabs();
        let has = |id: &str| tabs.iter().any(|t| t == id);

        vec![
            UnlockRoadmapItemDto {
                tab_id: "steam_factories".to_string(),
                tab_name: "煤炭与蒸汽工厂".to_string(),
                unlocked: has("steam_factories"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("城区建筑 {}/8", m.grid_buildings_built),
                        met: m.grid_buildings_built >= 8,
                        source_hint: Some("在「城区网格与地价」建造建筑".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("市民 {pop}/650"),
                        met: pop >= 650,
                        source_hint: Some("在城区网格建造市民住宅提升上限".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金币 {earned_s}/30k"),
                        met: earned >= 30_000.0,
                        source_hint: Some("在「城镇仓库与城邦」贸易套利赚取".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "e4_tech".to_string(),
                tab_name: "城镇科技".to_string(),
                unlocked: has("e4_tech"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("蒸汽批次 {}/40", m.steam_batches_completed),
                        met: m.steam_batches_completed >= 40,
                        source_hint: Some("在「煤炭与蒸汽工厂」派驻工人生产".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("商队套利 {}/5", m.caravan_arbitrage_trips),
                        met: m.caravan_arbitrage_trips >= 5,
                        source_hint: Some("在「城镇仓库与城邦」派遣商队跑商".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金币 {earned_s}/15k"),
                        met: earned >= 15_000.0,
                        source_hint: Some("出售蒸汽品或跑商累计金币".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "legacy_prestige".to_string(),
                tab_name: "薪火传承与迁都".to_string(),
                unlocked: has("legacy_prestige"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("已研科技 {}/8", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 8,
                        source_hint: Some("在「城镇科技」研发 8 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("市民 {pop}/1,000"),
                        met: pop >= 1_000,
                        source_hint: Some("在城区网格扩建市民住宅".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金币 {earned_s}/200k"),
                        met: earned >= 200_000.0,
                        source_hint: Some("累计商埠金币收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "bank_bonds".to_string(),
                tab_name: "商会银行与债券".to_string(),
                unlocked: has("bank_bonds"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("城邦商路 {}/4", m.active_city_routes),
                        met: m.active_city_routes >= 4,
                        source_hint: Some("在「城镇仓库与城邦」开通 4 条商路".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {}/16", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 16,
                        source_hint: Some("在「城镇科技」研发 16 项科技".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金币 {earned_s}/600k"),
                        met: earned >= 600_000.0,
                        source_hint: Some("累计商埠金币收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "scripting".to_string(),
                tab_name: "极客脚本中心".to_string(),
                unlocked: has("scripting"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("蒸汽厂 {}/6", m.steam_factories_installed),
                        met: m.steam_factories_installed >= 6,
                        source_hint: Some("在「煤炭与蒸汽工厂」装机 6 座工厂".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("银行定存 {}/2", m.bank_term_settlements),
                        met: m.bank_term_settlements >= 2,
                        source_hint: Some("在「商会银行与债券」完成 2 次定存结算".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {}/24", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 24,
                        source_hint: Some("在「城镇科技」研发 24 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "guilds_notables".to_string(),
                tab_name: "六大行会与名士".to_string(),
                unlocked: has("guilds_notables"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("市民 {pop}/1,500"),
                        met: pop >= 1_500,
                        source_hint: Some("在城区网格扩建市民住宅".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("城区 {}/9×9", m.grid_size),
                        met: m.grid_size >= 9,
                        source_hint: Some("在「城区网格与地价」扩建至 9×9（需自来水厂）".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("新增金币 {earned_s}/1.8M"),
                        met: earned >= 1_800_000.0,
                        source_hint: Some("累计商埠金币收入".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "print_luxury".to_string(),
                tab_name: "印刷报社与精密奢品".to_string(),
                unlocked: has("print_luxury"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("3级行会 {}/2", m.guilds_lv3_count),
                        met: m.guilds_lv3_count >= 2,
                        source_hint: Some("在「六大行会与名士」交付订单升至 3 级".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("礼聘名士 {}/4", m.hired_notables_count),
                        met: m.hired_notables_count >= 4,
                        source_hint: Some("在「六大行会与名士」礼聘 4 位名士".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("已研科技 {}/40", m.unlocked_techs_count),
                        met: m.unlocked_techs_count >= 40,
                        source_hint: Some("在「城镇科技」研发 40 项科技".to_string()),
                    },
                ],
            },
            UnlockRoadmapItemDto {
                tab_id: "army_council".to_string(),
                tab_name: "正规军团与市政议会".to_string(),
                unlocked: has("army_council"),
                conditions: vec![
                    UnlockConditionDto {
                        label: format!("文化 {:.0}/5,000", m.total_culture_earned),
                        met: m.total_culture_earned >= 5_000.0,
                        source_hint: Some("在「印刷报社与精密奢品」发行刊物".to_string()),
                    },
                    UnlockConditionDto {
                        label: format!("市民 {pop}/2,200"),
                        met: pop >= 2_200,
                        source_hint: Some("在城区网格扩建市民住宅".to_string()),
                    },
                    UnlockConditionDto {
                        label: "自来水厂".to_string(),
                        met: m.has_waterworks,
                        source_hint: Some("在「城区网格与地价」建造自来水厂".to_string()),
                    },
                    UnlockConditionDto {
                        label: "巡捕房".to_string(),
                        met: m.has_police_station,
                        source_hint: Some("在「城区网格与地价」建造巡捕房".to_string()),
                    },
                ],
            },
        ]
    }

    pub fn next_unlock_hint(&self) -> Option<String> {
        if !self.unlocked {
            return None;
        }
        self.unlock_roadmap()
            .into_iter()
            .find(|item| !item.unlocked)
            .map(|item| {
                let conds: Vec<String> = item
                    .conditions
                    .iter()
                    .map(|c| format!("{} {}", c.label, if c.met { "✓" } else { "✗" }))
                    .collect();
                format!("需{} 解锁「{}」", conds.join(" · "), item.tab_name)
            })
    }

    pub fn secondary_gates(&self) -> Era4SecondaryGates {
        let m = &self.unlock_metrics;
        let pop = self.workforce.total_capacity;
        Era4SecondaryGates {
            grid_9x9_ready: pop >= 1_500 && m.has_waterworks,
            grid_10x10_ready: pop >= 3_000 && m.guilds_lv6_count >= 2,
            high_pressure_ready: m.high_pressure_unlocked,
            extreme_pressure_ready: m.extreme_pressure_unlocked,
            all_8_cities_ready: m.caravan_arbitrage_trips >= 30,
            bank_48h_leverage_ready: m.bank_term_settlements >= 5 && m.guilds_lv6_count >= 1,
            council_6_slots_ready: pop >= 2_500 && m.total_culture_earned >= 20_000.0,
            morale_300_ready: m.has_waterworks && m.has_police_station && m.grid_buildings_built >= 16,
            founding_expo_ready: pop >= 3_500
                && m.unlocked_techs_count >= 100
                && m.expedition_stage_cleared >= 60
                && m.prestige_count >= 1
                && m.guilds_lv6_count >= 6
                && self.guild_gold.to_f64_clamped() >= 5_000_000.0,
        }
    }

    pub fn estimated_guild_gold_per_sec(&self) -> f64 {
        if !self.unlocked {
            return 0.0;
        }
        let eval = self.grid.evaluate();
        let worker_factor = 1.0 + (self.workforce.allocated_total() as f64) * 0.01;
        let overclock_mult = if self.steam_overclock_secs > 0.0 { 2.0 } else { 1.0 };
        eval.total_tax_per_sec * worker_factor * overclock_mult
    }

    pub fn step_era4(&mut self, dt_secs: f64, focus_mult: f64, focus_energy: f64, is_winter: bool) {
        if !self.unlocked || dt_secs <= 0.0 {
            return;
        }
        if self.steam_overclock_secs > 0.0 {
            self.steam_overclock_secs = (self.steam_overclock_secs - dt_secs).max(0.0);
        }
        if self.expedition_volley_secs > 0.0 {
            self.expedition_volley_secs = (self.expedition_volley_secs - dt_secs).max(0.0);
        }
        let eval = self.grid.evaluate();
        let worker_factor = 1.0 + (self.workforce.allocated_total() as f64) * 0.01;
        let overclock_mult = if self.steam_overclock_secs > 0.0 { 2.0 } else { 1.0 };
        let civic_met = eval.net_pollution <= 0
            && self.unlock_metrics.has_waterworks
            && self.unlock_metrics.has_police_station;
        let morale_mult = self
            .print_luxury
            .morale_multiplier(eval.morale_penalty_pct, civic_met);
        let notable_mult = self.notables.output_multiplier();
        let eco_port_mult = self
            .military_council
            .model_eco_port_multiplier(eval.net_pollution);
        let faction_mult = self.military_council.faction_bonus_multiplier();
        let prog_mult = self.progression.tech_output_multiplier()
            * self.progression.compendium_multiplier()
            * self.progression.trial_output_multiplier();
        let gold_gain = eval.total_tax_per_sec
            * worker_factor
            * overclock_mult
            * morale_mult
            * notable_mult
            * eco_port_mult
            * faction_mult
            * prog_mult
            * focus_mult
            * dt_secs;
        let culture_gain = eval.total_culture_per_sec * focus_mult * dt_secs;
        self.add_guild_gold(gold_gain);
        self.add_culture(culture_gain);

        let steam_workers = self.workforce.allocated_on("steam_worker");
        let caravan_crew = self.workforce.allocated_on("caravan_crew");
        let printers = self.workforce.allocated_on("printer");
        let artisans = self.workforce.allocated_on("precision_artisan");
        let soldiers = self.workforce.allocated_on("soldier");
        self.steam
            .step(dt_secs, steam_workers, focus_energy, self.steam_overclock_secs);
        self.trade.step(dt_secs, caravan_crew, focus_energy);
        self.bank.step(dt_secs, focus_energy);
        self.guilds.step(dt_secs);
        self.military_council
            .step(dt_secs, soldiers, self.expedition_volley_secs > 0.0);
        let print_culture = self
            .print_luxury
            .step(dt_secs, printers, artisans, focus_energy);
        self.add_culture(print_culture);
        self.sync_m2_metrics();
        self.sync_m4_metrics();
        self.sync_m5_metrics();

        let ctx = self.build_script_eval_context(focus_energy, is_winter);
        let actions = self.scripting.evaluate_and_collect_actions(dt_secs, &ctx);
        for act_id in actions {
            self.execute_script_action(&act_id, focus_energy);
        }
    }

    pub fn preview_legacy_points(&self) -> f64 {
        self.prestige.preview_legacy_points(
            self.era4_total_guild_gold_earned.to_f64_clamped(),
            self.workforce.total_capacity,
            self.unlock_metrics.unlocked_techs_count,
            self.unlock_metrics.expedition_stage_cleared,
        )
    }

    pub fn unlock_blueprint_node(&mut self, node_id: &str) -> Result<String, String> {
        self.prestige
            .unlock_blueprint_node(node_id, &mut self.legacy_points)
    }

    pub fn expand_script_slot(&mut self) -> Result<usize, String> {
        let Some(cost) = self.scripting.next_slot_cost() else {
            return Err("极客脚本基础并发槽位已扩至上限 12 槽".to_string());
        };
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，扩建脚本槽位需要 {cost:.0} 金币"));
        }
        self.scripting.unlocked_slots += 1;
        Ok(self.scripting.max_slots())
    }

    pub fn build_script_eval_context(&self, focus_energy: f64, is_winter: bool) -> ScriptEvalContext {
        let eval = self.grid.evaluate();
        let total_goods: u64 = self.goods.values().copied().sum();
        let min_sat = self
            .trade
            .saturation_by_good
            .values()
            .copied()
            .min()
            .unwrap_or(100) as f64;
        let supply = self.steam.steam_bar_supply() as f64;
        let demand = self.steam.steam_bar_demand() as f64;
        let pressure_pct = match self.steam.boiler_tier_id.as_str() {
            "overclock_120_150" => 140.0,
            "extreme_160" => 160.0,
            _ => 100.0,
        };
        let overheat_risk = if self.steam.auto_relief_valve && self.steam.cooling_tower {
            0.0
        } else if pressure_pct > 100.0 {
            25.0
        } else {
            0.0
        };
        let salt = self
            .trade
            .cities
            .get("salt_lake")
            .map(|c| c.price_index_pct as f64)
            .unwrap_or(100.0);
        let anvil = self
            .trade
            .cities
            .get("anvil_fort")
            .map(|c| c.price_index_pct as f64)
            .unwrap_or(100.0);
        let silk = self
            .trade
            .cities
            .get("silk_port")
            .map(|c| c.price_index_pct as f64)
            .unwrap_or(100.0);
        let max_price = self
            .trade
            .cities
            .values()
            .filter(|c| c.unlocked)
            .map(|c| c.price_index_pct)
            .max()
            .unwrap_or(100) as f64;
        let min_price = self
            .trade
            .cities
            .values()
            .filter(|c| c.unlocked)
            .map(|c| c.price_index_pct)
            .min()
            .unwrap_or(100) as f64;
        let all_idle = !self.trade.caravans.values().any(|c| c.owned && c.active);

        ScriptEvalContext {
            warehouse_fill_pct: ((total_goods as f64) / 100.0 * 100.0).min(100.0),
            min_saturation_pct: min_sat,
            coal_stock: self.steam.coal_stock,
            boiler_pressure_pct: pressure_pct,
            boiler_overheat_risk_pct: overheat_risk,
            steam_bar_margin: supply - demand,
            salt_lake_price_pct: salt,
            anvil_fort_price_pct: anvil,
            silk_port_price_pct: silk,
            max_city_spread_pct: (max_price - min_price).max(0.0),
            all_caravans_idle: all_idle,
            guild_gold: self.guild_gold.to_f64_clamped(),
            bank_demand_rate_pct: 0.4,
            any_term_matured: self.bank.term_deposits.iter().any(|d| d.matured),
            loan_cleared: self.bank.active_loan.is_none(),
            citizen_morale_pct: (100.0 - eval.morale_penalty_pct).max(0.0),
            city_pollution: eval.net_pollution.max(0) as f64,
            civic_all_compliant: eval.net_pollution <= 0
                && self.unlock_metrics.has_waterworks
                && self.unlock_metrics.has_police_station,
            is_winter,
            focus_energy,
            overclock_energy: self.overclock_energy,
            expedition_loss_pct: 0.0,
            expedition_stalled: false,
            preview_legacy_points: self.preview_legacy_points(),
            culture_points: self.culture_points,
            ..Default::default()
        }
    }

    fn execute_script_action(&mut self, action_id: &str, focus_energy: f64) {
        match action_id {
            "act_01" => {
                let _ = self.sell_all_warehouse_overflow();
            }
            "act_02" => {
                self.trade.auto_lock_orders = !self.trade.auto_lock_orders;
            }
            "act_03" | "act_04" => {
                let _ = self.set_boiler_tier("standard_100");
            }
            "act_05" => {
                let _ = self.set_boiler_tier("overclock_120_150");
            }
            "act_06" => {
                let _ = self.set_boiler_tier("extreme_160");
            }
            "act_07" => {
                let _ = self.focus_steam_overclock();
            }
            "act_10" => {
                let _ = self.focus_caravan_warp();
            }
            "act_11" => {
                let _ = self.bank_claim_matured_and_dividends();
            }
            "act_12" => {
                let amt = (self.guild_gold.to_f64_clamped() * 0.25).floor();
                if amt >= 10_000.0 {
                    let _ = self.bank_open_term_deposit("term_12h", amt);
                }
            }
            "act_13" => {
                let amt = (self.guild_gold.to_f64_clamped() * 0.25).floor();
                if amt >= 10_000.0 {
                    let _ = self.bank_open_term_deposit("term_24h", amt);
                }
            }
            "act_14" => {
                let _ = self.focus_bank_time_warp(focus_energy);
            }
            "act_16" => {
                let _ = self.print_luxury.set_public_opinion("tech_special");
            }
            "act_17" => {
                let _ = self.print_luxury.set_public_opinion("finance_express");
            }
            "act_18" => {
                let _ = self.print_luxury.set_public_opinion("civic_supplement");
            }
            "act_19" => {
                let _ = self.print_luxury.set_public_opinion("recruitment_notice");
            }
            "act_20" => {
                let _ = self.apply_citizen_preset("industrial");
            }
            "act_21" => {
                let _ = self.apply_citizen_preset("commerce");
            }
            "act_23" => {
                let _ = self.focus_expedition_volley();
            }
            "act_24" => {
                let pts = self.preview_legacy_points();
                self.scripting.last_alert_message =
                    Some(format!("薪火传承已就绪：预计可获 {pts:.0} 传承蓝图点"));
            }
            _ => {}
        }
    }

    pub fn sync_m2_metrics(&mut self) {
        self.unlock_metrics.steam_batches_completed = self.steam.total_batches_completed;
        self.unlock_metrics.steam_factories_installed = self.steam.installed_count();
        self.unlock_metrics.high_pressure_unlocked =
            self.steam.auto_relief_valve && self.steam.cooling_tower;
        self.unlock_metrics.extreme_pressure_unlocked = self.steam.extreme_overclock_unlocked
            && self.steam.auto_relief_valve
            && self.steam.cooling_tower;
        self.unlock_metrics.caravan_arbitrage_trips = self.trade.total_arbitrage_trips;
        self.unlock_metrics.active_city_routes = self.trade.active_city_routes_count();
        self.unlock_metrics.bank_term_settlements = self.bank.term_settlements_count;
    }

    pub fn sync_m4_metrics(&mut self) {
        self.unlock_metrics.guilds_lv3_count = self.guilds.guilds_at_least_level(3);
        self.unlock_metrics.guilds_lv6_count = self.guilds.guilds_at_least_level(6);
        self.unlock_metrics.hired_notables_count = self.notables.hired_count();
    }

    pub fn sync_m5_metrics(&mut self) {
        self.unlock_metrics.unlocked_techs_count = self.progression.unlocked_techs.len();
        self.unlock_metrics.discovered_compendium_count =
            self.progression.discovered_compendium.len();
        self.unlock_metrics.expedition_stage_cleared = self.military_council.max_stage_cleared;
        self.unlock_metrics.founding_expo_completed = self.progression.founding_expo_completed;
    }

    pub fn recruit_army_unit(&mut self, unit_id: &str) -> Result<String, String> {
        let (name, cost) = self.military_council.validate_recruit_unit(unit_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，招募「{name}」需要 {cost:.0} 金币"));
        }
        self.military_council.commit_recruit_unit(unit_id);
        Ok(name)
    }

    pub fn set_formation_slot(&mut self, slot: usize, unit_id: Option<String>) -> Result<(), String> {
        self.military_council.set_formation_slot(slot, unit_id)
    }

    pub fn toggle_auto_expedition(&mut self, enabled: bool) {
        self.military_council.auto_expedition = enabled;
    }

    pub fn set_expedition_stage(&mut self, stage: u32) {
        self.military_council.target_stage = stage.clamp(1, 60);
    }

    pub fn claim_battle_loot(&mut self) -> f64 {
        let gold = self.military_council.claim_battle_loot();
        if gold > 0.0 {
            self.add_guild_gold(gold);
        }
        gold
    }

    pub fn build_civic_facility(&mut self, facility_id: &str) -> Result<String, String> {
        let (name, cost) = self.military_council.validate_build_civic(facility_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，修建「{name}」需要 {cost:.0} 金币"));
        }
        self.military_council.commit_build_civic(facility_id);
        Ok(name)
    }

    pub fn set_council_law(&mut self, slot: usize, law_id: Option<String>) -> Result<String, String> {
        let unlocked_slots = if self.secondary_gates().council_6_slots_ready {
            6
        } else {
            3
        };
        self.military_council
            .set_law_slot(slot, law_id, unlocked_slots, &mut self.culture_points)
    }

    pub fn focus_expedition_volley(&mut self) -> Result<(), String> {
        if self.overclock_energy + 1e-6 < 25.0 {
            return Err("超频商机不足 25 点".to_string());
        }
        self.overclock_energy = (self.overclock_energy - 25.0).max(0.0);
        self.expedition_volley_secs = 1_200.0;
        Ok(())
    }

    pub fn unlock_tech(&mut self, tech_id: &str, science_points: &mut f64) -> Result<String, String> {
        let gold_avail = self.guild_gold.to_f64_clamped();
        let (name, gold_cost) = self.progression.unlock_tech(
            tech_id,
            science_points,
            &mut self.culture_points,
            gold_avail,
        )?;
        let _ = self.spend_guild_gold(gold_cost);
        self.sync_m5_metrics();
        Ok(name)
    }

    pub fn claim_milestone(&mut self, milestone_id: &str) -> Result<(String, f64), String> {
        let (name, gold) = self.progression.claim_milestone(milestone_id)?;
        self.add_guild_gold(gold);
        Ok((name, gold))
    }

    pub fn use_clue(&mut self, clue_id: &str) -> Result<(Option<String>, f64, f64), String> {
        let (discovered_name, overflow_gold, overflow_culture) =
            self.progression.use_clue(clue_id, &mut self.clues)?;
        if overflow_gold > 0.0 {
            self.add_guild_gold(overflow_gold);
        }
        if overflow_culture > 0.0 {
            self.add_culture(overflow_culture);
        }
        Ok((discovered_name, overflow_gold, overflow_culture))
    }

    pub fn complete_trial(&mut self, trial_id: &str) -> Result<String, String> {
        self.progression.complete_trial(trial_id)
    }

    pub fn complete_founding_expo(&mut self) -> Result<(), String> {
        if self.progression.founding_expo_completed {
            return Err("立国大考【万商云集博览会与立国玉玺】已通关".to_string());
        }
        let checks = self.progression.founding_expo_checks(
            self.workforce.total_capacity,
            self.military_council.max_stage_cleared,
            self.military_council.has_jade_seal_fragment,
            self.prestige.reincarnation_count,
            self.guilds.average_guild_level(),
            self.guild_gold.to_f64_clamped(),
        );
        if let Some(failed) = checks.iter().find(|c| !c.met) {
            return Err(format!(
                "尚未满足立国大考条件：{}（当前 {}/{}）",
                failed.label, failed.current, failed.target
            ));
        }
        if !self.spend_guild_gold(FOUNDING_EXPO_GOLD_COST) {
            return Err("立国筹备商埠金币不足 5,000,000".to_string());
        }
        self.progression.founding_expo_completed = true;
        self.sync_m5_metrics();
        Ok(())
    }

    pub fn fulfill_guild_order(&mut self, order_id: &str) -> Result<(f64, u64, u8), String> {
        let (gold, rep, lv) = self.guilds.fulfill_order(order_id, &mut self.goods)?;
        self.add_guild_gold(gold);
        self.sync_m4_metrics();
        Ok((gold, rep, lv))
    }

    pub fn unlock_master_recipe(&mut self, recipe_id: &str) -> Result<String, String> {
        let (name, cost) = self.guilds.validate_unlock_master_recipe(recipe_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，兑换大师秘方「{name}」需要 {cost:.0} 金币"));
        }
        self.guilds.commit_unlock_master_recipe(recipe_id);
        Ok(name)
    }

    pub fn craft_master_recipe(
        &mut self,
        recipe_id: &str,
        era2_vintage_available: bool,
    ) -> Result<(String, f64), String> {
        self.guilds
            .craft_master_recipe(recipe_id, &mut self.goods, era2_vintage_available)
    }

    pub fn hire_notable(&mut self, notable_id: &str) -> Result<String, String> {
        let (name, cost) = self.notables.validate_hire(notable_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，礼聘「{name}」需要 {cost:.0} 金币"));
        }
        self.notables.commit_hire(notable_id);
        self.sync_m4_metrics();
        Ok(name)
    }

    pub fn station_notable(&mut self, notable_id: &str, stationed: bool) -> Result<String, String> {
        self.notables.station_notable(notable_id, stationed)
    }

    pub fn equip_notable_item(
        &mut self,
        notable_id: &str,
        slot: usize,
        item_name: String,
    ) -> Result<String, String> {
        self.notables.equip_item(notable_id, slot, item_name)
    }

    pub fn publish_edition(&mut self, pub_id: &str) -> Result<String, String> {
        self.print_luxury
            .publish_edition(pub_id, &mut self.culture_points)
    }

    pub fn set_public_opinion(&mut self, opinion_id: &str) -> Result<String, String> {
        self.print_luxury.set_public_opinion(opinion_id)
    }

    pub fn set_luxury_queue(&mut self, queue_idx: usize, recipe_id: &str) -> Result<String, String> {
        self.print_luxury.set_luxury_queue(queue_idx, recipe_id)
    }

    pub fn collect_luxury_outputs(&mut self) -> u64 {
        self.print_luxury.collect_luxury_outputs(&mut self.goods)
    }

    pub fn supply_tier4_luxury(&mut self) -> Result<u64, String> {
        self.print_luxury.supply_tier4_luxury(&mut self.goods)
    }

    pub fn focus_notable_epiphany(&mut self, notable_id: &str) -> Result<(String, u8), String> {
        if self.overclock_energy + 1e-6 < 25.0 {
            return Err("超频商机不足 25 点".to_string());
        }
        let (name, lv) = self.notables.grant_exp(notable_id, 2_000.0)?;
        self.overclock_energy = (self.overclock_energy - 25.0).max(0.0);
        self.guilds.refresh_orders();
        Ok((name, lv))
    }

    pub fn build_steam_factory(&mut self, factory_id: &str) -> Result<String, String> {
        let (name, cost) = self.steam.validate_build_factory(factory_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，建造「{name}」需要 {cost:.0} 金币"));
        }
        self.steam.commit_build_factory(factory_id);
        self.sync_m2_metrics();
        Ok(name)
    }

    pub fn upgrade_steam_factory_queues(&mut self, factory_id: &str) -> Result<(String, u8), String> {
        let (name, next_q, cost) = self.steam.validate_upgrade_queues(factory_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!(
                "商埠金币不足，扩建「{name}」第 {next_q} 队列需要 {cost:.0} 金币"
            ));
        }
        self.steam.commit_upgrade_queues(factory_id);
        self.sync_m2_metrics();
        Ok((name, next_q))
    }

    pub fn build_steam_safety(&mut self, kind: &str) -> Result<String, String> {
        match kind {
            "relief_valve" => {
                if self.steam.auto_relief_valve {
                    return Err("【自动泄压阀】已建成".to_string());
                }
                if !self.spend_guild_gold(RELIEF_VALVE_COST) {
                    return Err(format!("商埠金币不足，建造【自动泄压阀】需要 {RELIEF_VALVE_COST:.0} 金币"));
                }
                self.steam.auto_relief_valve = true;
                self.sync_m2_metrics();
                Ok("自动泄压阀".to_string())
            }
            "cooling_tower" => {
                if self.steam.cooling_tower {
                    return Err("【冷却塔】已建成".to_string());
                }
                if !self.spend_guild_gold(COOLING_TOWER_COST) {
                    return Err(format!("商埠金币不足，建造【冷却塔】需要 {COOLING_TOWER_COST:.0} 金币"));
                }
                self.steam.cooling_tower = true;
                self.sync_m2_metrics();
                Ok("冷却塔".to_string())
            }
            _ => Err(format!("未知安全设施：{kind}")),
        }
    }

    pub fn set_boiler_tier(&mut self, tier_id: &str) -> Result<String, String> {
        self.steam.set_boiler_tier(tier_id)
    }

    pub fn collect_steam_outputs(&mut self) -> u64 {
        self.steam.collect_all(&mut self.goods)
    }

    pub fn unlock_city_state(&mut self, city_id: &str) -> Result<String, String> {
        let (name, cost) = self.trade.validate_unlock_city(city_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，开通「{name}」商路需要 {cost:.0} 金币"));
        }
        self.trade.commit_unlock_city(city_id);
        self.sync_m2_metrics();
        Ok(name)
    }

    pub fn buy_caravan(&mut self, caravan_id: &str) -> Result<String, String> {
        let (name, cost) = self.trade.validate_buy_caravan(caravan_id)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，购置「{name}」需要 {cost:.0} 金币"));
        }
        self.trade.commit_buy_caravan(caravan_id);
        Ok(name)
    }

    pub fn assign_caravan_route(
        &mut self,
        caravan_id: &str,
        origin_city_id: &str,
        target_city_id: &str,
        insured: bool,
    ) -> Result<String, String> {
        self.trade
            .assign_caravan_route(caravan_id, origin_city_id, target_city_id, insured)
    }

    pub fn unlock_city_tech(&mut self, tech_id: &str) -> Result<String, String> {
        self.trade.unlock_city_tech(tech_id)
    }

    pub fn set_warehouse_auto_lock(&mut self, enabled: bool) {
        self.trade.auto_lock_orders = enabled;
    }

    pub fn sell_all_warehouse_overflow(&mut self) -> (u64, f64) {
        let (qty, gold) = self.trade.sell_all_overflow(&mut self.goods);
        if gold > 0.0 {
            self.add_guild_gold(gold);
        }
        (qty, gold)
    }

    pub fn collect_caravan_profits(&mut self) -> f64 {
        let gold = self.trade.collect_caravan_profits();
        if gold > 0.0 {
            self.add_guild_gold(gold);
        }
        self.sync_m2_metrics();
        gold
    }

    pub fn bank_deposit_demand(&mut self, amount: f64) -> Result<(), String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("存入金额必须大于 0".to_string());
        }
        if !self.spend_guild_gold(amount) {
            return Err(format!("商埠金币不足，无法存入 {amount:.0} 金币"));
        }
        self.bank.deposit_demand(amount)
    }

    pub fn bank_withdraw_demand(&mut self, amount: f64) -> Result<(f64, f64), String> {
        let (principal_out, interest_out) = self.bank.withdraw_demand(amount)?;
        // 本金返还不计入 era4_total_guild_gold_earned，仅真实复利利息计入！
        self.add_starting_guild_gold(principal_out);
        self.add_guild_gold(interest_out);
        Ok((principal_out, interest_out))
    }

    pub fn bank_open_term_deposit(&mut self, tier_id: &str, amount: f64) -> Result<u64, String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("定存本金必须大于 0".to_string());
        }
        if self.guild_gold.to_f64_clamped() + 1e-6 < amount {
            return Err(format!("商埠金币不足，无法办理 {amount:.0} 金币定存"));
        }
        let unlocked_48h = self.secondary_gates().bank_48h_leverage_ready;
        let id = self.bank.open_term_deposit(tier_id, amount, unlocked_48h)?;
        let _ = self.spend_guild_gold(amount);
        Ok(id)
    }

    pub fn bank_claim_matured_and_dividends(&mut self) -> (f64, f64, u64) {
        let (principal_out, interest_out, settled) = self.bank.claim_matured_and_dividends();
        // 定存本金返还不计入解锁门槛，仅复利利息与债券分红计入！
        self.add_starting_guild_gold(principal_out);
        self.add_guild_gold(interest_out);
        self.sync_m2_metrics();
        (principal_out, interest_out, settled)
    }

    pub fn bank_buy_city_bond(&mut self, city_id: &str, units: u32) -> Result<(String, f64), String> {
        let (name, cost) = self.bank.validate_buy_city_bond(city_id, units)?;
        if !self.spend_guild_gold(cost) {
            return Err(format!("商埠金币不足，认购 {units} 份「{name}」债券需要 {cost:.0} 金币"));
        }
        self.bank.commit_buy_city_bond(city_id, units);
        Ok((name, cost))
    }

    pub fn bank_take_leverage_loan(&mut self) -> Result<f64, String> {
        let hourly_income = (self.estimated_guild_gold_per_sec() * 3600.0).max(10_000.0);
        let unlocked = self.secondary_gates().bank_48h_leverage_ready;
        let principal = self.bank.take_leverage_loan(hourly_income, unlocked)?;
        // 贷款本金不计入解锁门槛！
        self.add_starting_guild_gold(principal);
        Ok(principal)
    }

    pub fn bank_repay_loan(&mut self) -> Result<(f64, bool), String> {
        let avail = self.guild_gold.to_f64_clamped();
        let (paid, cleared) = self.bank.repay_loan(avail)?;
        let _ = self.spend_guild_gold(paid);
        Ok((paid, cleared))
    }

    pub fn focus_steam_overclock(&mut self) -> Result<(), String> {
        if self.overclock_energy + 1e-6 < 35.0 {
            return Err("超频商机不足 35 点".to_string());
        }
        self.overclock_energy = (self.overclock_energy - 35.0).max(0.0);
        self.steam_overclock_secs = 900.0;
        Ok(())
    }

    pub fn focus_caravan_warp(&mut self) -> Result<(usize, f64), String> {
        if self.overclock_energy + 1e-6 < 30.0 {
            return Err("超频商机不足 30 点".to_string());
        }
        self.overclock_energy = (self.overclock_energy - 30.0).max(0.0);
        let res = self.trade.instant_arbitrage_warp();
        self.sync_m2_metrics();
        Ok(res)
    }

    pub fn focus_bank_time_warp(&mut self, focus_energy: f64) -> Result<(), String> {
        if self.overclock_energy + 1e-6 < 35.0 {
            return Err("超频商机不足 35 点".to_string());
        }
        self.overclock_energy = (self.overclock_energy - 35.0).max(0.0);
        self.bank.time_warp_4h(focus_energy);
        Ok(())
    }

    pub fn workforce_overview(&self) -> WorkforceOverviewDto {
        let cat = grid_buildings_civic_catalog();
        let allocations = cat
            .citizen_professions
            .iter()
            .map(|p| WorkforceAllocationDto {
                node_id: p.id.clone(),
                label: p.name.clone(),
                allocated: self.workforce.allocated_on(&p.id),
                cap: p.default_cap.min(self.workforce.total_capacity),
            })
            .collect();
        WorkforceOverviewDto {
            pool_id: self.workforce.pool_id.clone(),
            display_name: self.workforce.display_name.clone(),
            housing_level: self.grid.size as u32,
            housing_name: format!("{}×{} 商业城镇", self.grid.size, self.grid.size),
            total_capacity: self.workforce.total_capacity,
            allocated_total: self.workforce.allocated_total(),
            idle_count: self.workforce.idle_count(),
            next_housing_name: if self.grid.size < 9 {
                Some("9×9 城区扩建".to_string())
            } else if self.grid.size < 10 {
                Some("10×10 城区扩建".to_string())
            } else {
                None
            },
            next_housing_capacity: None,
            next_housing_cost: if self.grid.size < 9 {
                Some(50_000)
            } else if self.grid.size < 10 {
                Some(500_000)
            } else {
                None
            },
            morale_ration_enabled: self.workforce.morale_ration_enabled,
            morale_active: false,
            allocations,
        }
    }

    pub fn overview_panel_dto(&self) -> Era4OverviewPanelDto {
        let eval = self.grid.evaluate();
        Era4OverviewPanelDto {
            unlocked: self.unlocked,
            guild_gold_display: self.guild_gold.format_short(),
            guild_gold_raw: self.guild_gold.to_f64_clamped(),
            era4_earned_display: self.era4_total_guild_gold_earned.format_short(),
            era4_rate_display: format!("{}/s", BigNumber::from_f64(self.estimated_guild_gold_per_sec()).format_short()),
            culture_points: self.culture_points,
            total_culture_earned: self.total_culture_earned,
            legacy_points: self.legacy_points,
            overclock_energy: self.overclock_energy.floor() as u32,
            overclock_energy_max: MAX_OVERCLOCK_ENERGY as u32,
            steam_overclock_secs: self.steam_overclock_secs.ceil() as u32,
            expedition_volley_secs: self.expedition_volley_secs.ceil() as u32,
            active_preset: self.active_preset.clone(),
            grid_size: self.grid.size,
            grid_buildings_built: eval.built_count,
            grid_net_pollution: eval.net_pollution,
            workforce: self.workforce_overview(),
            unlocked_tabs: self.unlocked_tabs(),
            next_unlock_hint: self.next_unlock_hint(),
            secondary_gates: self.secondary_gates(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::catalog::{
        guilds_specialists_combat_catalog, scripting_prestige_catalog,
        steam_luxury_chains_catalog, tech_compendium_catalog, trade_bank_print_catalog,
    };

    #[test]
    fn all_six_era4_catalogs_load_with_expected_counts() {
        let g = grid_buildings_civic_catalog();
        assert_eq!(g.zones.len(), 6);
        assert_eq!(g.buildings.len(), 32);
        assert_eq!(g.synergy_rules.len(), 24);
        assert_eq!(g.civic_facilities.len(), 10);
        assert_eq!(g.council_factions.len(), 4);
        assert_eq!(g.council_laws.len(), 36);
        assert_eq!(g.citizen_professions.len(), 6);
        assert_eq!(g.workforce_presets.len(), 4);

        let sp = scripting_prestige_catalog();
        assert_eq!(sp.conditions.len(), 30);
        assert_eq!(sp.actions.len(), 24);
        assert_eq!(sp.blueprint_nodes.len(), 48);
        assert_eq!(sp.relocation_terrains.len(), 6);

        let sl = steam_luxury_chains_catalog();
        assert_eq!(sl.steam_factories.len(), 18);
        assert_eq!(sl.boiler_tiers.len(), 3);
        assert_eq!(sl.luxury_recipes.len(), 60);

        let tb = trade_bank_print_catalog();
        assert_eq!(tb.city_states.len(), 8);
        assert_eq!(tb.caravans.len(), 16);
        assert_eq!(tb.city_techs.len(), 16);
        assert_eq!(tb.bank_tiers.len(), 4);
        assert_eq!(tb.publications.len(), 24);
        assert_eq!(tb.public_opinions.len(), 4);

        let gc = guilds_specialists_combat_catalog();
        assert_eq!(gc.guilds.len(), 6);
        assert_eq!(gc.master_recipes.len(), 36);
        assert_eq!(gc.notables.len(), 24);
        assert!(gc.notables.iter().all(|n| n.workforce_cost == 0));
        assert_eq!(gc.notable_synergies.len(), 16);
        assert_eq!(gc.army_units.len(), 8);
        assert_eq!(gc.expedition_stages.len(), 60);

        let tc = tech_compendium_catalog();
        assert_eq!(tc.techs.len(), 200);
        assert_eq!(tc.inspirations.len(), 40);
        assert_eq!(tc.milestones.len(), 180);
        assert_eq!(tc.clues.len(), 5);
        assert!(tc.compendium.len() >= 600);
        assert_eq!(tc.trials.len(), 3);
    }

    #[test]
    fn city_grid_synergies_pollution_park_isolation_and_refund_work() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(500_000.0);

        // Positive synergy: commerce_plaza next to clock_tower
        s.place_building(0, 0, "commerce_plaza").unwrap();
        let eval1 = s.grid.evaluate();
        let base_land = eval1.tile_evals[0].land_value_mult;
        s.place_building(0, 1, "clock_tower").unwrap();
        let eval2 = s.grid.evaluate();
        let plaza_eval = eval2
            .tile_evals
            .iter()
            .find(|t| t.building_id == "commerce_plaza")
            .unwrap();
        assert!(plaza_eval.land_value_mult > base_land);

        // Negative pollution: coking_plant next to citizen_tenement
        s.place_building(3, 3, "citizen_tenement").unwrap();
        s.place_building(3, 4, "coking_plant").unwrap();
        let eval3 = s.grid.evaluate();
        assert!(eval3.morale_penalty_pct > 0.0);

        // Park isolation suppresses negative morale penalty
        s.place_building(2, 3, "central_park").unwrap();
        let eval4 = s.grid.evaluate();
        let res_eval = eval4
            .tile_evals
            .iter()
            .find(|t| t.building_id == "citizen_tenement")
            .unwrap();
        assert!(res_eval.park_isolated);
        assert_eq!(res_eval.morale_penalty_pct, 0.0);

        // Demolish refund does NOT inflate era4_total_guild_gold_earned
        assert_eq!(s.era4_total_guild_gold_earned.to_f64_clamped(), 0.0);
        let (_, refund50) = s.demolish_building(0, 0).unwrap();
        assert!(refund50 > 0.0);
        assert_eq!(s.era4_total_guild_gold_earned.to_f64_clamped(), 0.0);

        // Full refund when unlocked
        s.grid.full_refund_unlocked = true;
        let cost_clock = grid_buildings_civic_catalog()
            .buildings
            .iter()
            .find(|b| b.id == "clock_tower")
            .unwrap()
            .cost_guild_gold;
        let (_, refund100) = s.demolish_building(0, 1).unwrap();
        assert!((refund100 - cost_clock).abs() < 1e-6);

        // Presets save/apply
        s.save_grid_preset(0, "测试布局".to_string()).unwrap();
        s.demolish_building(3, 3).unwrap();
        let (_, restored) = s.apply_grid_preset(0).unwrap();
        assert!(restored >= 3);
    }

    #[test]
    fn city_grid_expansion_gates_enforce_requirements() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(2_000_000.0);
        assert!(s.expand_grid().is_err());

        // Add waterworks + enough population for 9x9 (1500)
        s.place_building(0, 0, "waterworks").unwrap();
        for x in 1..=6 {
            s.place_building(x, 0, "citizen_tenement").unwrap();
            s.upgrade_building(x, 0).unwrap();
            s.upgrade_building(x, 0).unwrap();
        }
        assert!(s.workforce.total_capacity >= 1_500);
        let sz = s.expand_grid().unwrap();
        assert_eq!(sz, 9);

        // 10x10 requires pop >= 3000 AND 2 guilds lv6
        assert!(s.expand_grid().is_err());
        s.unlock_metrics.guilds_lv6_count = 2;
        for x in 0..=8 {
            s.place_building(x, 1, "luxury_apartment").unwrap();
        }
        assert!(s.workforce.total_capacity >= 3_000);
        let sz2 = s.expand_grid().unwrap();
        assert_eq!(sz2, 10);
    }

    #[test]
    fn citizen_presets_leave_zero_idle_villagers() {
        let mut s = Era4State::default();
        s.unlocked = true;
        for cap in [500_u32, 1_500, 3_000, 5_000] {
            s.workforce.total_capacity = cap;
            for pid in ["balanced", "industrial", "commerce", "expedition"] {
                s.apply_citizen_preset(pid).expect("preset");
                assert_eq!(
                    s.workforce.idle_count(),
                    0,
                    "preset {pid} at capacity {cap} left idle citizens"
                );
            }
        }
    }

    #[test]
    fn strict_section_2_5_and_gated_tabs_and_starting_gold_isolation() {
        let mut s = Era4State::default();
        s.unlocked = true;
        assert_eq!(
            s.unlocked_tabs(),
            vec![
                "city_grid".to_string(),
                "trade_warehouse".to_string(),
                "e4_compendium".to_string()
            ]
        );

        // Starting gold does NOT count toward unlock thresholds
        s.add_starting_guild_gold(1_000_000.0);
        s.unlock_metrics.grid_buildings_built = 10;
        s.workforce.total_capacity = 700;
        assert!(!s.unlocked_tabs().contains(&"steam_factories".to_string()));

        // Earned guild gold satisfies the AND gate
        s.add_guild_gold(30_000.0);
        assert!(s.unlocked_tabs().contains(&"steam_factories".to_string()));

        // e4_tech requires steam_batches >= 40 AND caravan_arbitrage_trips >= 5 AND earned >= 15,000
        s.unlock_metrics.steam_batches_completed = 40;
        assert!(!s.unlocked_tabs().contains(&"e4_tech".to_string()));
        s.unlock_metrics.caravan_arbitrage_trips = 5;
        assert!(s.unlocked_tabs().contains(&"e4_tech".to_string()));
    }

    #[test]
    fn era4_steam_factories_queues_boiler_gates_and_era1_fertilizer_feedback() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(500_000.0);

        // Build coal shaft, watt engine, and steam_fertilizer
        s.build_steam_factory("steam_coal_shaft").unwrap();
        s.build_steam_factory("steam_watt_engine").unwrap();
        assert_eq!(s.steam.era1_farm_feedback_multiplier(), 1.0);
        s.build_steam_factory("steam_fertilizer").unwrap();
        assert_eq!(s.steam.era1_farm_feedback_multiplier(), 10.0);

        // Upgrade queues 1 -> 2 -> 3
        let (_, q2) = s.upgrade_steam_factory_queues("steam_fertilizer").unwrap();
        assert_eq!(q2, 2);
        let (_, q3) = s.upgrade_steam_factory_queues("steam_fertilizer").unwrap();
        assert_eq!(q3, 3);
        assert!(s.upgrade_steam_factory_queues("steam_fertilizer").is_err());

        // Boiler overclock gates
        assert!(s.set_boiler_tier("overclock_120_150").is_err());
        s.build_steam_safety("relief_valve").unwrap();
        assert!(s.set_boiler_tier("overclock_120_150").is_err());
        s.build_steam_safety("cooling_tower").unwrap();
        assert!(s.set_boiler_tier("overclock_120_150").is_ok());
        assert!(s.set_boiler_tier("extreme_160").is_err());
        s.steam.extreme_overclock_unlocked = true;
        assert!(s.set_boiler_tier("extreme_160").is_ok());

        // Step & collect outputs into goods
        s.step_era4(180.0, 1.0, 50.0, false);
        let collected = s.collect_steam_outputs();
        assert!(collected > 0);
        assert!(s.goods.get("steam_fertilizer").copied().unwrap_or(0) > 0);
        assert!(s.unlock_metrics.steam_batches_completed > 0);
    }

    #[test]
    fn era4_trade_warehouse_saturation_autolock_caravans_and_city_techs() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(200_000.0);
        s.trade.ensure_starter_cities();
        assert_eq!(s.trade.active_city_routes_count(), 2);

        // Buy caravan & assign route between salt_lake and anvil_fort
        s.buy_caravan("caravan_01").unwrap();
        s.assign_caravan_route("caravan_01", "salt_lake", "anvil_fort", false)
            .unwrap();
        s.step_era4(950.0, 1.0, 50.0, false);
        assert!(s.trade.quote_epoch >= 2);
        assert!(s.trade.total_arbitrage_trips >= 1);
        let profit = s.collect_caravan_profits();
        assert!(profit > 0.0);
        assert!(s.era4_total_guild_gold_earned.to_f64_clamped() > 0.0);

        // City tech unlocks once affinity reaches 50
        s.trade.cities.get_mut("salt_lake").unwrap().affinity = 50;
        assert!(s.unlock_city_tech("ctech_salt_lake_1").is_ok());

        // Warehouse auto-lock keeps 5 units & skips sluggish items
        s.goods.insert("steam_fertilizer".to_string(), 20);
        s.goods.insert("steam_coker".to_string(), 10);
        s.trade.saturation_by_good.insert("steam_coker".to_string(), 50); // sluggish <= 60%
        let (qty, gold) = s.sell_all_warehouse_overflow();
        assert_eq!(qty, 15);
        assert!(gold > 0.0);
        assert_eq!(s.goods.get("steam_fertilizer").copied().unwrap_or(0), 5);
        assert_eq!(s.goods.get("steam_coker").copied().unwrap_or(0), 10);
    }

    #[test]
    fn era4_bank_compound_offline_bonds_leverage_and_principal_isolation() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(1_000_000.0);

        // Demand deposit & withdraw: principal NEVER inflates era4_total_guild_gold_earned
        s.bank_deposit_demand(100_000.0).unwrap();
        s.bank.step(3600.0 * 10.0, 80.0);
        let earned_before = s.era4_total_guild_gold_earned.to_f64_clamped();
        let (p_out, i_out) = s.bank_withdraw_demand(50_000.0).unwrap();
        assert!(i_out > 0.0);
        assert!((p_out + i_out - 50_000.0).abs() < 1e-6);
        let earned_after = s.era4_total_guild_gold_earned.to_f64_clamped();
        assert!((earned_after - earned_before - i_out).abs() < 1e-6);

        // 12h term deposit matures after 4h warp + 8h step
        s.bank_open_term_deposit("term_12h", 100_000.0).unwrap();
        s.overclock_energy = 100.0;
        s.focus_bank_time_warp(80.0).unwrap();
        s.bank.step(3600.0 * 8.0, 80.0);
        let earned_before_term = s.era4_total_guild_gold_earned.to_f64_clamped();
        let (tp, ti, settled) = s.bank_claim_matured_and_dividends();
        assert_eq!(settled, 1);
        assert!((tp - 100_000.0).abs() < 1e-6);
        assert!(ti > 0.0);
        let earned_after_term = s.era4_total_guild_gold_earned.to_f64_clamped();
        assert!((earned_after_term - earned_before_term - ti).abs() < 1e-6);

        // City bond dividends & 48h/leverage gate
        s.bank_buy_city_bond("salt_lake", 2).unwrap();
        s.bank.step(3600.0 * 4.0, 50.0);
        let (_, bond_div, _) = s.bank_claim_matured_and_dividends();
        assert!(bond_div > 0.0);

        // Unlock 48h & leverage: 5 settlements + 1 lv6 guild
        s.bank.term_settlements_count = 5;
        s.unlock_metrics.guilds_lv6_count = 1;
        s.sync_m2_metrics();
        let earned_before_loan = s.era4_total_guild_gold_earned.to_f64_clamped();
        let loan = s.bank_take_leverage_loan().unwrap();
        assert!(loan >= 50_000.0);
        assert!((s.era4_total_guild_gold_earned.to_f64_clamped() - earned_before_loan).abs() < 1e-6);
        let (paid, cleared) = s.bank_repay_loan().unwrap();
        assert!(cleared);
        assert!(paid > loan);
    }

    #[test]
    fn era4_scripting_rules_poll_throttle_and_text_import_export() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(200_000.0);

        // Expand slot 4 -> 5
        assert_eq!(s.scripting.max_slots(), 4);
        let new_max = s.expand_script_slot().unwrap();
        assert_eq!(new_max, 5);

        // Set rule: IF coal_stock >= 10 AND guild_gold >= 1000 THEN act_01 (sell overflow)
        s.scripting
            .set_rule(
                0,
                "自动清仓".to_string(),
                true,
                "cond_04".to_string(),
                10.0,
                Some(scripting::LogicOp::And),
                Some("cond_16".to_string()),
                1_000.0,
                "act_01".to_string(),
            )
            .unwrap();
        s.goods.insert("steam_fertilizer".to_string(), 15);
        s.step_era4(1.0, 1.0, 50.0, false);
        assert_eq!(s.scripting.total_triggers, 1);
        assert_eq!(s.goods.get("steam_fertilizer").copied().unwrap_or(0), 5);

        // Cooldown prevents immediate re-trigger on next 1s tick
        s.goods.insert("steam_fertilizer".to_string(), 15);
        s.step_era4(1.0, 1.0, 50.0, false);
        assert_eq!(s.scripting.total_triggers, 1);
        assert_eq!(s.goods.get("steam_fertilizer").copied().unwrap_or(0), 15);

        // Export & re-import round-trip
        let code = s.scripting.export_text_code();
        assert!(code.starts_with("G1E4S:"));
        let mut s2 = ScriptingState::default();
        let imported = s2.import_text_code(&code).unwrap();
        assert_eq!(imported, 1);
        assert_eq!(s2.slots[0].action_id, "act_01");
    }

    #[test]
    fn era4_guilds_6_reputation_orders_and_36_master_recipes() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(500_000.0);
        s.guilds.ensure_initialized();
        assert_eq!(s.guilds.panel_dto().guilds.len(), 6);
        assert_eq!(s.guilds.panel_dto().master_recipes.len(), 36);

        let ord = s.guilds.active_orders[0].clone();
        s.goods.insert(ord.item_id.clone(), ord.required_qty + 2);
        let (gold, rep, _) = s.fulfill_guild_order(&ord.order_id).unwrap();
        assert!(gold > 0.0);
        assert!(rep > 0);
        assert_eq!(s.guilds.total_orders_completed, 1);

        // Raise agri_trade to lv.2 & unlock + craft first master recipe
        s.guilds.guilds.get_mut("agri_trade").unwrap().level = 10;
        let first_recipe_id = guilds_specialists_combat_catalog().master_recipes[0]
            .id
            .clone();
        assert!(s.unlock_master_recipe(&first_recipe_id).is_ok());
        let (_, val) = s.craft_master_recipe(&first_recipe_id, true).unwrap();
        assert!(val > 0.0);
        assert!(s.goods.get(&first_recipe_id).copied().unwrap_or(0) >= 1);
    }

    #[test]
    fn era4_notables_24_zero_workforce_and_16_synergies() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(500_000.0);
        let idle_before = s.workforce.idle_count();

        // Hire & station 3 industry_core notables -> activates nsyn_01 & nsyn_02
        for id in ["notable_01", "notable_02", "notable_03"] {
            s.hire_notable(id).unwrap();
        }
        assert_eq!(s.workforce.idle_count(), idle_before);
        let np = s.notables.panel_dto();
        assert_eq!(np.notables.len(), 24);
        assert_eq!(np.synergies.len(), 16);
        assert!(np.active_synergies_count >= 2);
        assert!(np.output_multiplier > 1.5);

        // Level up to >= 15 & equip item
        s.overclock_energy = 100.0;
        for _ in 0..3 {
            let _ = s.focus_notable_epiphany("notable_01").unwrap();
        }
        s.equip_notable_item("notable_01", 0, "精密怀表".to_string())
            .unwrap();
        let n1 = s
            .notables
            .panel_dto()
            .notables
            .into_iter()
            .find(|n| n.id == "notable_01")
            .unwrap();
        assert!(n1.level >= 2);
        assert_eq!(n1.equip_slots, vec!["精密怀表".to_string()]);
    }

    #[test]
    fn era4_print_24_publications_4_opinions_60_luxuries_and_300_morale_cap() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_culture(5_000.0);

        s.set_public_opinion("civic_supplement").unwrap();
        let first_pub = super::catalog::trade_bank_print_catalog().publications[0]
            .id
            .clone();
        s.publish_edition(&first_pub).unwrap();
        assert_eq!(s.print_luxury.published_ids.len(), 1);

        // Craft luxury goods & supply Tier-4 luxury
        s.step_era4(600.0, 1.0, 80.0, false);
        let crafted = s.collect_luxury_outputs();
        assert!(crafted > 0);
        // Ensure a luxury_good item is in stock and supply it
        s.goods.insert("lux_good_01".to_string(), 2);
        s.supply_tier4_luxury().unwrap();

        let p_250 = s.print_luxury.panel_dto(0.0, false);
        assert_eq!(p_250.morale_cap_pct, 250.0);
        let p_300 = s.print_luxury.panel_dto(0.0, true);
        assert_eq!(p_300.morale_cap_pct, 300.0);
        assert!(p_300.effective_morale_pct > 200.0);
    }

    #[test]
    fn era4_military_3x3_expedition_60_stages_civic_eco_port_and_council_6_slots() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(5_000_000.0);
        s.add_culture(25_000.0);
        s.workforce.total_capacity = 2_600;
        s.military_council.ensure_initialized();

        // Recruit front/mid/back units -> 3-row synergy + clear stage 1
        for uid in ["heavy_shield", "flintlock_musketeer", "siege_mortar"] {
            for _ in 0..3 {
                s.recruit_army_unit(uid).unwrap();
            }
        }
        s.toggle_auto_expedition(true);
        s.step_era4(25.0, 1.0, 50.0, false);
        assert!(s.military_council.max_stage_cleared >= 1);
        assert!(s.claim_battle_loot() > 0.0);

        // Zero-loss hospital recovery when facing stage 60 under-powered
        s.set_expedition_stage(60);
        s.step_era4(25.0, 1.0, 50.0, false);
        assert!(s.military_council.hospital_recoveries >= 1);
        assert_eq!(
            s.military_council.recruited_units.get("heavy_shield").copied().unwrap_or(0),
            3
        );

        // Build civic facilities to reach net_pollution == 0, hygiene >= 100, order >= 100 -> +60% eco port
        for fid in [
            "civic_drainage",
            "civic_waterworks",
            "civic_gas_lamps",
            "civic_hospital",
            "civic_police",
            "civic_park",
            "civic_bathhouse",
        ] {
            let _ = s.build_civic_facility(fid);
        }
        let mp = s.military_council.panel_dto(0, 0, false, true);
        assert!(mp.model_eco_port_active);
        assert_eq!(mp.unlocked_council_slots, 6);

        // Enact council law in slot 5 (6th slot)
        let first_law = grid_buildings_civic_catalog().council_laws[0].id.clone();
        assert!(s.set_council_law(5, Some(first_law)).is_ok());
    }

    #[test]
    fn era4_progression_200_techs_608_compendium_clues_trials_and_founding_expo() {
        let mut s = Era4State::default();
        s.unlocked = true;
        s.add_starting_guild_gold(10_000_000.0);
        s.add_culture(50_000.0);
        let mut science = 50_000.0;

        // Unlock tech consuming science + culture + gold
        let first_tech = super::catalog::tech_compendium_catalog().techs[0]
            .id
            .clone();
        s.unlock_tech(&first_tech, &mut science).unwrap();
        assert_eq!(s.progression.unlocked_techs.len(), 1);

        // Use clue prioritizing unknown compendium entry
        s.clues.insert("steam_blueprint_scrap".to_string(), 1);
        let (hinted, _, _) = s.use_clue("steam_blueprint_scrap").unwrap();
        assert!(hinted.is_some());
        assert_eq!(s.progression.hinted_compendium.len(), 1);

        // Claim milestone & complete trial
        let first_ms = super::catalog::tech_compendium_catalog().milestones[0]
            .id
            .clone();
        assert!(s.claim_milestone(&first_ms).is_ok());
        assert!(s.complete_trial("trade_blockade").is_ok());

        // Founding expo requires all 6 strict checks
        assert!(s.complete_founding_expo().is_err());
        s.workforce.total_capacity = 3_600;
        for t in super::catalog::tech_compendium_catalog().techs.iter().take(100) {
            if !s.progression.unlocked_techs.contains(&t.id) {
                s.progression.unlocked_techs.push(t.id.clone());
            }
        }
        s.military_council.max_stage_cleared = 60;
        s.military_council.has_jade_seal_fragment = true;
        s.prestige.reincarnation_count = 1;
        s.guilds.ensure_initialized();
        for g in s.guilds.guilds.values_mut() {
            g.level = 6;
        }
        assert!(s.complete_founding_expo().is_ok());
        assert!(s.progression.founding_expo_completed);
    }
}
