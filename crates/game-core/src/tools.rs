use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const MAX_TOOL_TIER: u8 = 3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffixDef {
    pub id: String,
    pub name: String,
    pub target: String,
    pub bonus_pct: u32,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolProgress {
    pub id: String,
    pub tier: u8,
    pub sharpness: f64,
    pub affixes: Vec<String>,
}

impl Default for ToolProgress {
    fn default() -> Self {
        Self {
            id: "hoe".to_string(),
            tier: 0,
            sharpness: 80.0,
            affixes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolsState {
    pub tools: Vec<ToolProgress>,
}

impl Default for ToolsState {
    fn default() -> Self {
        Self {
            tools: default_tools()
                .into_iter()
                .map(|t| ToolProgress {
                    id: t.id,
                    tier: 0,
                    sharpness: 80.0,
                    affixes: Vec::new(),
                })
                .collect(),
        }
    }
}

pub fn tool_tier_label(tier: u8) -> &'static str {
    match tier {
        0 => "木制",
        1 => "石制",
        2 => "铁制",
        _ => "精钢",
    }
}

pub fn tool_tier_multiplier(tier: u8) -> f64 {
    match tier {
        0 => 1.0,
        1 => 1.15,
        2 => 1.35,
        _ => 1.60,
    }
}

pub fn tool_upgrade_cost(tier: u8) -> Option<u64> {
    match tier {
        0 => Some(400),
        1 => Some(3_500),
        2 => Some(25_000),
        _ => None,
    }
}

pub fn tool_reforge_cost(tier: u8) -> u64 {
    150u64.saturating_mul((tier as u64) + 1)
}

pub fn tool_affix_slots(tier: u8) -> usize {
    if tier >= 2 {
        2
    } else {
        1
    }
}

pub fn default_tools() -> Vec<ToolDef> {
    vec![
        ToolDef { id: "hoe".into(), name: "开荒农锄".into(), role: "farming".into(), desc: "提升农田综合产速与翻土效率".into() },
        ToolDef { id: "sickle".into(), name: "丰收弯镰".into(), role: "farming".into(), desc: "提升作物收割与耕作产出".into() },
        ToolDef { id: "pickaxe".into(), name: "探矿短镐".into(), role: "foraging".into(), desc: "提升碎石滩采集与矿石搜寻效率".into() },
        ToolDef { id: "fishing_rod".into(), name: "竹节钓竿".into(), role: "fishing".into(), desc: "提升溪畔抛竿速率与韧性".into() },
        ToolDef { id: "basket".into(), name: "藤编背篓".into(), role: "foraging".into(), desc: "提升荒野六区采集速度与装载".into() },
        ToolDef { id: "watering_can".into(), name: "铜嘴水壶".into(), role: "farming".into(), desc: "协同灌溉与水肥转化，提升农田产速".into() },
    ]
}

/// 24 Era 1 tool affixes for reforging.
pub fn default_affixes() -> Vec<AffixDef> {
    let raw = [
        ("aff_1", "精工开刃", "farming", 8, "农田产速 +8%"),
        ("aff_2", "顺手省力", "farming", 10, "农田产速 +10%"),
        ("aff_3", "深翻松土", "farming", 12, "农田产速 +12%"),
        ("aff_4", "丰年吉兆", "farming", 15, "农田产速 +15%"),
        ("aff_5", "沃土亲和", "farming", 18, "农田产速 +18%"),
        ("aff_6", "神农遗韵", "farming", 20, "农田产速 +20%"),
        ("aff_7", "静水沉钩", "fishing", 8, "垂钓速度 +8%"),
        ("aff_8", "柔韧竹丝", "fishing", 10, "垂钓速度 +10%"),
        ("aff_9", "急流稳竿", "fishing", 12, "垂钓速度 +12%"),
        ("aff_10", "鱼群感应", "fishing", 15, "垂钓速度 +15%"),
        ("aff_11", "星辉夜钓", "fishing", 18, "垂钓速度 +18%"),
        ("aff_12", "太公心法", "fishing", 20, "垂钓速度 +20%"),
        ("aff_13", "轻步踏林", "foraging", 8, "荒野采集速度 +8%"),
        ("aff_14", "辨草识药", "foraging", 10, "荒野采集速度 +10%"),
        ("aff_15", "寻菌嗅觉", "foraging", 12, "荒野采集速度 +12%"),
        ("aff_16", "石隙探宝", "foraging", 15, "荒野采集速度 +15%"),
        ("aff_17", "山神庇佑", "foraging", 18, "荒野采集速度 +18%"),
        ("aff_18", "百草灵犀", "foraging", 20, "荒野采集速度 +20%"),
        ("aff_19", "心流共鸣", "focus", 8, "专注协同农田 +8%"),
        ("aff_20", "匠心磨砺", "focus", 12, "专注协同农田 +12%"),
        ("aff_21", "聚精会神", "focus", 16, "专注协同农田 +16%"),
        ("aff_22", "集市议价", "coin", 8, "综合产出 +8%"),
        ("aff_23", "精打细算", "coin", 12, "综合产出 +12%"),
        ("aff_24", "货通四方", "coin", 16, "综合产出 +16%"),
    ];
    raw.into_iter()
        .map(|(id, name, target, bonus_pct, desc)| AffixDef {
            id: id.to_string(),
            name: name.to_string(),
            target: target.to_string(),
            bonus_pct,
            desc: desc.to_string(),
        })
        .collect()
}

impl ToolsState {
    pub fn ensure_all(&mut self) {
        for def in default_tools() {
            if !self.tools.iter().any(|t| t.id == def.id) {
                self.tools.push(ToolProgress {
                    id: def.id,
                    tier: 0,
                    sharpness: 80.0,
                    affixes: Vec::new(),
                });
            }
        }
    }

    pub fn advance_sharpness(&mut self, focus_pct: f64, dt_secs: f64) {
        for tool in &mut self.tools {
            if focus_pct >= 20.0 {
                tool.sharpness = (tool.sharpness + 0.5 * dt_secs).min(100.0);
            } else {
                tool.sharpness = (tool.sharpness - 0.05 * dt_secs).max(30.0);
            }
        }
    }

    fn role_bonus(&self, role: &str, affixes: &[AffixDef]) -> f64 {
        let defs = default_tools();
        let mut raw_bonus = 0.0;
        for prog in &self.tools {
            let sharpness_factor = 0.8 + 0.2 * (prog.sharpness / 100.0);
            if defs.iter().any(|d| d.id == prog.id && d.role == role) {
                raw_bonus += (tool_tier_multiplier(prog.tier) - 1.0) * sharpness_factor;
            }
            for aid in &prog.affixes {
                if let Some(aff) = affixes.iter().find(|a| &a.id == aid) {
                    if aff.target == role || aff.target == "coin" || (role == "farming" && aff.target == "focus") {
                        raw_bonus += (aff.bonus_pct as f64) / 100.0;
                    }
                }
            }
        }
        1.0 + softcap(raw_bonus, 0.70, 0.60)
    }

    pub fn farming_multiplier(&self, affixes: &[AffixDef]) -> f64 {
        self.role_bonus("farming", affixes)
    }

    pub fn fishing_multiplier(&self, affixes: &[AffixDef]) -> f64 {
        self.role_bonus("fishing", affixes)
    }

    pub fn foraging_multiplier(&self, affixes: &[AffixDef]) -> f64 {
        self.role_bonus("foraging", affixes)
    }

    pub fn reforge_tool(
        &mut self,
        tool_id: &str,
        affixes: &[AffixDef],
        rng: &mut ChaCha8Rng,
    ) -> Option<Vec<String>> {
        let prog = self.tools.iter_mut().find(|t| t.id == tool_id)?;
        let slots = tool_affix_slots(prog.tier);
        let mut chosen_ids = Vec::with_capacity(slots);
        let mut chosen_names = Vec::with_capacity(slots);
        for _ in 0..slots {
            for _attempt in 0..10 {
                let idx = (rng.next_u32() as usize) % affixes.len();
                let aff = &affixes[idx];
                if !chosen_ids.contains(&aff.id) {
                    chosen_ids.push(aff.id.clone());
                    chosen_names.push(aff.name.clone());
                    break;
                }
            }
        }
        prog.affixes = chosen_ids;
        Some(chosen_names)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolViewDto {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub tier: u8,
    pub tier_label: String,
    pub upgrade_cost: Option<u64>,
    pub reforge_cost: u64,
    pub sharpness_pct: u8,
    pub affix_names: Vec<String>,
    pub affix_slots: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsPanelDto {
    pub farming_bonus_pct: u32,
    pub fishing_bonus_pct: u32,
    pub foraging_bonus_pct: u32,
    pub tools: Vec<ToolViewDto>,
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn tools_and_affixes_reforge_and_sharpness_work() {
        assert_eq!(default_tools().len(), 6);
        assert_eq!(default_affixes().len(), 24);

        let mut state = ToolsState::default();
        let affixes = default_affixes();
        let mut rng = ChaCha8Rng::from_seed([8u8; 32]);
        state.tools[0].tier = 2;
        let rolled = state.reforge_tool("hoe", &affixes, &mut rng).unwrap();
        assert_eq!(rolled.len(), 2);
        assert!(state.farming_multiplier(&affixes) > 1.2);
    }
}
