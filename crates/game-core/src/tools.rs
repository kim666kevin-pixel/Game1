use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const MAX_TOOL_TIER: u8 = 4;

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
    pub locked_affixes: Vec<String>,
}

impl Default for ToolProgress {
    fn default() -> Self {
        Self {
            id: "hoe".to_string(),
            tier: 0,
            sharpness: 80.0,
            affixes: Vec::new(),
            locked_affixes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ActiveForge {
    pub tool_id: String,
    pub target_tier: u8,
    pub elapsed_secs: f64,
    pub duration_secs: f64,
}

impl Default for ActiveForge {
    fn default() -> Self {
        Self {
            tool_id: "hoe".to_string(),
            target_tier: 1,
            elapsed_secs: 0.0,
            duration_secs: 120.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ToolsState {
    pub tools: Vec<ToolProgress>,
    pub active_forge: Option<ActiveForge>,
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
                    locked_affixes: Vec::new(),
                })
                .collect(),
            active_forge: None,
        }
    }
}

pub fn tool_tier_label(tier: u8) -> &'static str {
    match tier {
        0 => "木制",
        1 => "石制",
        2 => "铜制",
        3 => "铁制",
        _ => "精钢",
    }
}

pub fn tool_tier_multiplier(tier: u8) -> f64 {
    match tier {
        0 => 1.0,
        1 => 1.15,
        2 => 1.30,
        3 => 1.48,
        _ => 1.68,
    }
}

pub fn tool_upgrade_cost(tier: u8) -> Option<u64> {
    match tier {
        0 => Some(400),
        1 => Some(1_800),
        2 => Some(8_000),
        3 => Some(30_000),
        _ => None,
    }
}

pub fn tool_forge_duration_secs(tier: u8) -> f64 {
    match tier {
        0 => 120.0,
        1 => 300.0,
        2 => 600.0,
        3 => 900.0,
        _ => 0.0,
    }
}

pub fn tool_reforge_cost(tier: u8) -> u64 {
    150u64.saturating_mul((tier as u64) + 1)
}

pub fn tool_affix_slots(tier: u8) -> usize {
    match tier {
        0..=1 => 1,
        2 => 2,
        _ => 3,
    }
}

pub fn default_tools() -> Vec<ToolDef> {
    vec![
        ToolDef { id: "hoe".into(), name: "开荒农锄".into(), role: "farming".into(), desc: "提升农田综合产速、开垦能力锁与翻土效率".into() },
        ToolDef { id: "sickle".into(), name: "丰收弯镰".into(), role: "farming".into(), desc: "提升作物收割与耕作产出".into() },
        ToolDef { id: "pickaxe".into(), name: "药锄".into(), role: "foraging".into(), desc: "提升山壁草药与珍稀菌菇采集效率".into() },
        ToolDef { id: "fishing_rod".into(), name: "竹节钓竿".into(), role: "fishing".into(), desc: "提升溪畔抛竿速率与钓点能力锁".into() },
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
                    locked_affixes: Vec::new(),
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

    pub fn toggle_lock_affix(&mut self, tool_id: &str, affix_id: &str) -> Result<bool, String> {
        let prog = self
            .tools
            .iter_mut()
            .find(|t| t.id == tool_id)
            .ok_or_else(|| "未知工具".to_string())?;
        if !prog.affixes.iter().any(|a| a == affix_id) {
            return Err("该工具尚未洗出此词条".to_string());
        }
        if let Some(pos) = prog.locked_affixes.iter().position(|a| a == affix_id) {
            prog.locked_affixes.remove(pos);
            Ok(false)
        } else {
            let max_locks = tool_affix_slots(prog.tier).saturating_sub(1);
            if max_locks == 0 {
                return Err("需铜制及以上（≥2 词条槽）才可锁定词条".to_string());
            }
            if prog.locked_affixes.len() >= max_locks {
                return Err(format!("最多同时锁定 {max_locks} 条词条"));
            }
            prog.locked_affixes.push(affix_id.to_string());
            Ok(true)
        }
    }

    pub fn reforge_tool(
        &mut self,
        tool_id: &str,
        affixes: &[AffixDef],
        rng: &mut ChaCha8Rng,
    ) -> Option<Vec<String>> {
        let prog = self.tools.iter_mut().find(|t| t.id == tool_id)?;
        let slots = tool_affix_slots(prog.tier);
        let mut chosen_ids: Vec<String> = prog
            .affixes
            .iter()
            .filter(|id| prog.locked_affixes.contains(id))
            .take(slots)
            .cloned()
            .collect();
        let mut chosen_names: Vec<String> = chosen_ids
            .iter()
            .filter_map(|id| affixes.iter().find(|a| &a.id == id).map(|a| a.name.clone()))
            .collect();
        while chosen_ids.len() < slots {
            let mut picked = false;
            for _attempt in 0..16 {
                let idx = (rng.next_u32() as usize) % affixes.len();
                let aff = &affixes[idx];
                if !chosen_ids.contains(&aff.id) {
                    chosen_ids.push(aff.id.clone());
                    chosen_names.push(aff.name.clone());
                    picked = true;
                    break;
                }
            }
            if !picked {
                break;
            }
        }
        prog.affixes = chosen_ids;
        Some(chosen_names)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgeViewDto {
    pub tool_id: String,
    pub tool_name: String,
    pub target_tier: u8,
    pub progress_pct: u8,
    pub remaining_secs: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolViewDto {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub tier: u8,
    pub tier_label: String,
    pub upgrade_cost: Option<u64>,
    pub forge_duration_secs: Option<u32>,
    pub reforge_cost: u64,
    pub sharpness_pct: u8,
    pub affix_ids: Vec<String>,
    pub affix_names: Vec<String>,
    pub locked_affixes: Vec<String>,
    pub affix_slots: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsPanelDto {
    pub farming_bonus_pct: u32,
    pub fishing_bonus_pct: u32,
    pub foraging_bonus_pct: u32,
    pub active_forge: Option<ForgeViewDto>,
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
        state.tools[0].tier = 3;
        let rolled = state.reforge_tool("hoe", &affixes, &mut rng).unwrap();
        assert_eq!(rolled.len(), 3);
        let first_id = state.tools[0].affixes[0].clone();
        assert!(state.toggle_lock_affix("hoe", &first_id).unwrap());
        let rolled2 = state.reforge_tool("hoe", &affixes, &mut rng).unwrap();
        assert_eq!(rolled2.len(), 3);
        assert!(state.tools[0].affixes.contains(&first_id));
        assert!(state.farming_multiplier(&affixes) > 1.2);
    }
}
