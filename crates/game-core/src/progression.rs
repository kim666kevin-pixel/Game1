use std::collections::HashMap;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;
use crate::modifier::{Modifier, ModifierOp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechDef {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub cost: u64,
    pub target_tag: String,
    pub op: ModifierOp,
    pub value: f64,
    pub desc: String,
    pub asset_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniTaskKind {
    HarvestCount,
    FishCount,
    IrrigateCount,
    OpenBottleCount,
    UnlockTechCount,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveTaskState {
    pub task_id: String,
    pub title: String,
    pub kind: MiniTaskKind,
    pub progress: u32,
    pub target: u32,
    pub reward_coins: u64,
    pub reward_xp: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct MasteryState {
    pub item_xp: HashMap<String, f64>,
    pub global_pool_xp: f64,
}

impl MasteryState {
    pub fn add_xp(&mut self, item_id: &str, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        let entry = self.item_xp.entry(item_id.to_string()).or_insert(0.0);
        *entry += amount;
        self.global_pool_xp += amount * 0.25;
    }

    pub fn global_level(&self) -> u32 {
        mastery_level(self.global_pool_xp)
    }

    pub fn global_multiplier(&self) -> f64 {
        let lv = self.global_level().saturating_sub(1) as f64;
        1.0 + softcap(lv * 0.02, 1.0, 0.6)
    }
}

pub fn mastery_level(xp: f64) -> u32 {
    if xp <= 0.0 {
        return 1;
    }
    (1.0 + (xp / 800.0).powf(0.45).floor()).min(99.0) as u32
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskViewDto {
    pub task_id: String,
    pub title: String,
    pub progress: u32,
    pub target: u32,
    pub reward_coins: u64,
    pub claimable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechViewDto {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub cost: u64,
    pub desc: String,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressionPanelDto {
    pub mastery_global_level: u32,
    pub mastery_global_mult_pct: u32,
    pub unlocked_tech_count: usize,
    pub total_tech_count: usize,
    pub tasks: Vec<TaskViewDto>,
    pub techs: Vec<TechViewDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TasksPanelDto {
    pub tasks: Vec<TaskViewDto>,
    pub completed_count: u64,
    pub claimable_count: usize,
    pub mastery_global_level: u32,
    pub mastery_global_mult_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechPanelDto {
    pub unlocked_tech_count: usize,
    pub total_tech_count: usize,
    pub mastery_global_level: u32,
    pub mastery_global_mult_pct: u32,
    pub techs: Vec<TechViewDto>,
}

pub fn default_techs() -> Vec<TechDef> {
    let specs = [
        ("t_farm_1", "精耕细作 I", "farming", 80, "farming", ModifierOp::AddMul, 0.30, "农田基础产率 +30%"),
        ("t_farm_2", "精耕细作 II", "farming", 600, "farming", ModifierOp::AddMul, 0.45, "农田基础产率 +45%"),
        ("t_farm_3", "良种选育 I", "farming", 5_000, "farming", ModifierOp::Mul, 1.60, "农田总产率 x1.60"),
        ("t_farm_4", "良种选育 II", "farming", 45_000, "farming", ModifierOp::Mul, 1.80, "农田总产率 x1.80"),
        ("t_farm_5", "复种集约 I", "farming", 400_000, "farming", ModifierOp::Mul, 2.00, "农田总产率 x2.00"),
        ("t_farm_6", "丰收农学纲要", "farming", 3_500_000, "farming", ModifierOp::Mul, 2.40, "农田总产率 x2.40"),

        ("t_soil_1", "堆肥技术", "soil", 100, "farming", ModifierOp::Add, 1.2, "农田基础底值 +1.2/s"),
        ("t_soil_2", "豆科固氮", "soil", 800, "farming", ModifierOp::AddMul, 0.35, "轮作基础产率 +35%"),
        ("t_soil_3", "深翻蓄水", "soil", 6_500, "farming", ModifierOp::Mul, 1.50, "水土协同 x1.50"),
        ("t_soil_4", "节气农谚", "soil", 55_000, "farming", ModifierOp::Mul, 1.65, "节气适应性 x1.65"),
        ("t_soil_5", "微地形改造", "soil", 500_000, "farming", ModifierOp::Mul, 1.85, "沃土加成 x1.85"),
        ("t_soil_6", "天时地利", "soil", 4_500_000, "farming", ModifierOp::Mul, 2.20, "天时地利总乘 x2.20"),

        ("t_fish_1", "竹竿改良", "fishing", 120, "fishing", ModifierOp::AddMul, 0.25, "垂钓速率 +25%"),
        ("t_fish_2", "自制鱼饵", "fishing", 950, "fishing", ModifierOp::AddMul, 0.35, "垂钓速率 +35%"),
        ("t_fish_3", "双钩并行", "fishing", 7_500, "fishing", ModifierOp::Mul, 1.35, "垂钓效率 x1.35"),
        ("t_fish_4", "深水浮漂", "fishing", 65_000, "fishing", ModifierOp::Mul, 1.45, "垂钓效率 x1.45"),
        ("t_fish_5", "夜钓探灯", "fishing", 600_000, "fishing", ModifierOp::Mul, 1.60, "垂钓效率 x1.60"),
        ("t_fish_6", "溪畔渔圣", "fishing", 5_000_000, "fishing", ModifierOp::Mul, 1.80, "垂钓效率 x1.80"),

        ("t_focus_1", "摸鱼心流 I", "focus", 150, "focus", ModifierOp::AddMul, 0.25, "专注倍率 +25%"),
        ("t_focus_2", "摸鱼心流 II", "focus", 1_200, "focus", ModifierOp::AddMul, 0.35, "专注倍率 +35%"),
        ("t_focus_3", "极简快捷键", "focus", 9_000, "focus", ModifierOp::Mul, 1.30, "专注协同 x1.30"),
        ("t_focus_4", "高效排班", "focus", 80_000, "focus", ModifierOp::Mul, 1.40, "专注协同 x1.40"),
        ("t_focus_5", "时间沙漏共振", "focus", 750_000, "focus", ModifierOp::Mul, 1.55, "专注协同 x1.55"),
        ("t_focus_6", "无我心流", "focus", 6_000_000, "focus", ModifierOp::Mul, 1.80, "专注协同 x1.80"),
    ];
    specs
        .into_iter()
        .map(|(id, name, branch, cost, target_tag, op, value, desc)| TechDef {
            id: id.into(),
            name: name.into(),
            branch: branch.into(),
            cost,
            target_tag: target_tag.into(),
            op,
            value,
            desc: desc.into(),
            asset_key: format!("tech/{id}"),
        })
        .collect()
}

pub fn tech_to_modifier(tech: &TechDef) -> Modifier {
    Modifier {
        id: tech.id.clone(),
        target_tag: tech.target_tag.clone(),
        op: tech.op,
        value: tech.value,
    }
}

pub fn roll_task(seq: u64, rng: &mut ChaCha8Rng) -> ActiveTaskState {
    // 20 rolling task templates across 5 action kinds
    let templates = [
        ("田间勤收 I", MiniTaskKind::HarvestCount, 2, 35, 30.0),
        ("田间勤收 II", MiniTaskKind::HarvestCount, 4, 80, 60.0),
        ("田间勤收 III", MiniTaskKind::HarvestCount, 6, 150, 90.0),
        ("丰收快手", MiniTaskKind::HarvestCount, 8, 260, 140.0),
        ("溪畔垂钓 I", MiniTaskKind::FishCount, 2, 40, 35.0),
        ("溪畔垂钓 II", MiniTaskKind::FishCount, 5, 110, 75.0),
        ("溪畔垂钓 III", MiniTaskKind::FishCount, 8, 240, 130.0),
        ("渔获满仓", MiniTaskKind::FishCount, 12, 420, 200.0),
        ("引水润田 I", MiniTaskKind::IrrigateCount, 1, 30, 25.0),
        ("引水润田 II", MiniTaskKind::IrrigateCount, 2, 70, 50.0),
        ("引水润田 III", MiniTaskKind::IrrigateCount, 3, 120, 80.0),
        ("水润沃土", MiniTaskKind::IrrigateCount, 4, 200, 120.0),
        ("打捞漂流瓶 I", MiniTaskKind::OpenBottleCount, 1, 90, 70.0),
        ("打捞漂流瓶 II", MiniTaskKind::OpenBottleCount, 2, 220, 150.0),
        ("漂流手记寻踪", MiniTaskKind::OpenBottleCount, 3, 380, 220.0),
        ("海内存知己", MiniTaskKind::OpenBottleCount, 4, 550, 300.0),
        ("格物致知 I", MiniTaskKind::UnlockTechCount, 1, 60, 50.0),
        ("格物致知 II", MiniTaskKind::UnlockTechCount, 2, 180, 110.0),
        ("农学精进", MiniTaskKind::UnlockTechCount, 3, 360, 180.0),
        ("科技兴农", MiniTaskKind::UnlockTechCount, 4, 600, 280.0),
    ];
    let idx = (rng.next_u32() as usize) % templates.len();
    let (title, kind, target, reward_coins, reward_xp) = templates[idx];
    ActiveTaskState {
        task_id: format!("task_{seq}"),
        title: title.to_string(),
        kind,
        progress: 0,
        target,
        reward_coins,
        reward_xp,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mastery_spills_25_percent_to_global_pool() {
        let mut m = MasteryState::default();
        m.add_xp("wheat", 3200.0);
        assert!((m.global_pool_xp - 800.0).abs() < 1e-6);
        assert_eq!(m.global_level(), 2);
        assert!(m.global_multiplier() > 1.0);
    }

    #[test]
    fn tech_catalog_has_24_entries() {
        assert_eq!(default_techs().len(), 24);
    }
}
