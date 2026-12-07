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
    #[serde(default)]
    pub prereq_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspirationDef {
    pub id: String,
    pub name: String,
    pub condition_desc: String,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MilestoneMetric {
    HarvestCount,
    FishCatches,
    ForageCount,
    ItemsSold,
    TechsUnlocked,
    TasksCompleted,
    CompendiumCount,
    WonderActivity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneDef {
    pub id: String,
    pub title: String,
    pub metric: MilestoneMetric,
    pub target: u64,
    pub reward_coins: u64,
    pub reward_xp: f64,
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

pub fn inspiration_multiplier(unlocked_count: usize) -> f64 {
    1.0 + softcap((unlocked_count as f64) * 0.04, 0.50, 0.65)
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
pub struct MilestoneViewDto {
    pub id: String,
    pub title: String,
    pub progress: u64,
    pub target: u64,
    pub reward_coins: u64,
    pub claimable: bool,
    pub claimed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechViewDto {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub cost: u64,
    pub desc: String,
    pub unlocked: bool,
    #[serde(default)]
    pub prereq_id: Option<String>,
    #[serde(default)]
    pub prereq_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspirationViewDto {
    pub id: String,
    pub name: String,
    pub condition_desc: String,
    pub effect_desc: String,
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
    pub milestones: Vec<MilestoneViewDto>,
    pub claimable_milestones: usize,
    pub claimed_milestones_count: usize,
    #[serde(default)]
    pub total_milestones_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechPanelDto {
    pub unlocked_tech_count: usize,
    pub total_tech_count: usize,
    pub mastery_global_level: u32,
    pub mastery_global_mult_pct: u32,
    pub techs: Vec<TechViewDto>,
    pub inspirations: Vec<InspirationViewDto>,
    pub unlocked_inspirations_count: usize,
}

/// 80 Era 1 regular technologies across 6 branches (preserving all 24 v0.1 IDs).
pub fn default_techs() -> Vec<TechDef> {
    let mut specs: Vec<(&str, &str, &str, u64, &str, ModifierOp, f64, &str, Option<&str>)> = vec![
        // Original 24 core techs (kept unchanged for save compatibility)
        ("t_farm_1", "精耕细作 I", "farming", 80, "farming", ModifierOp::AddMul, 0.30, "农田基础产率 +30%（同阶加法叠加）", None),
        ("t_farm_2", "精耕细作 II", "farming", 600, "farming", ModifierOp::AddMul, 0.45, "农田基础产率 +45%（与 I 阶加法叠加至 +75%）", Some("t_farm_1")),
        ("t_farm_3", "良种选育 I", "farming", 5_000, "farming", ModifierOp::Mul, 1.60, "农田总产率 ×1.60（独立乘算）", Some("t_farm_2")),
        ("t_farm_4", "良种选育 II", "farming", 45_000, "farming", ModifierOp::Mul, 1.80, "农田总产率 ×1.80（独立乘算）", Some("t_farm_3")),
        ("t_farm_5", "复种集约 I", "farming", 400_000, "farming", ModifierOp::Mul, 2.00, "农田总产率 ×2.00（独立乘算）", Some("t_farm_4")),
        ("t_farm_6", "丰收农学纲要", "farming", 3_500_000, "farming", ModifierOp::Mul, 2.40, "农田总产率 ×2.40（独立乘算）", Some("t_farm_5")),

        ("t_soil_1", "堆肥技术", "soil", 100, "farming", ModifierOp::Add, 1.2, "农田基础底值 +1.2/s", None),
        ("t_soil_2", "豆科固氮", "soil", 800, "farming", ModifierOp::AddMul, 0.35, "轮作基础产率 +35%（加法叠加）", Some("t_soil_1")),
        ("t_soil_3", "深翻蓄水", "soil", 6_500, "farming", ModifierOp::Mul, 1.50, "水土协同 ×1.50（独立乘算）", Some("t_soil_2")),
        ("t_soil_4", "节气农谚", "soil", 55_000, "farming", ModifierOp::Mul, 1.65, "节气适应性 ×1.65（独立乘算）", Some("t_soil_3")),
        ("t_soil_5", "微地形改造", "soil", 500_000, "farming", ModifierOp::Mul, 1.85, "沃土加成 ×1.85（独立乘算）", Some("t_soil_4")),
        ("t_soil_6", "天时地利", "soil", 4_500_000, "farming", ModifierOp::Mul, 2.20, "天时地利总乘 ×2.20（独立乘算）", Some("t_soil_5")),

        ("t_fish_1", "竹竿改良", "fishing", 120, "fishing", ModifierOp::AddMul, 0.25, "垂钓速率 +25%（加法叠加）", None),
        ("t_fish_2", "自制鱼饵", "fishing", 950, "fishing", ModifierOp::AddMul, 0.35, "垂钓速率 +35%（与前阶加法叠加至 +60%）", Some("t_fish_1")),
        ("t_fish_3", "双钩并行", "fishing", 7_500, "fishing", ModifierOp::Mul, 1.35, "垂钓效率 ×1.35（独立乘算）", Some("t_fish_2")),
        ("t_fish_4", "深水浮漂", "fishing", 65_000, "fishing", ModifierOp::Mul, 1.45, "垂钓效率 ×1.45（独立乘算）", Some("t_fish_3")),
        ("t_fish_5", "夜钓探灯", "fishing", 600_000, "fishing", ModifierOp::Mul, 1.60, "垂钓效率 ×1.60（独立乘算）", Some("t_fish_4")),
        ("t_fish_6", "溪畔渔圣", "fishing", 5_000_000, "fishing", ModifierOp::Mul, 1.80, "垂钓效率 ×1.80（独立乘算）", Some("t_fish_5")),

        ("t_focus_1", "摸鱼心流 I", "focus", 150, "focus", ModifierOp::AddMul, 0.25, "专注倍率 +25%（加法叠加）", None),
        ("t_focus_2", "摸鱼心流 II", "focus", 1_200, "focus", ModifierOp::AddMul, 0.35, "专注倍率 +35%（与 I 阶加法叠加至 +60%）", Some("t_focus_1")),
        ("t_focus_3", "极简快捷键", "focus", 9_000, "focus", ModifierOp::Mul, 1.30, "专注协同 ×1.30（独立乘算）", Some("t_focus_2")),
        ("t_focus_4", "高效排班", "focus", 80_000, "focus", ModifierOp::Mul, 1.40, "专注协同 ×1.40（独立乘算）", Some("t_focus_3")),
        ("t_focus_5", "时间沙漏共振", "focus", 750_000, "focus", ModifierOp::Mul, 1.55, "专注协同 ×1.55（独立乘算）", Some("t_focus_4")),
        ("t_focus_6", "无我心流", "focus", 6_000_000, "focus", ModifierOp::Mul, 1.80, "专注协同 ×1.80（独立乘算）", Some("t_focus_5")),
    ];

    // Add 56 Era 1 extended techs (total 80) across 6 branches with controlled AddMul/Add scaling
    let extra_branches: [(&str, &str, &str, usize, u64, Option<&str>); 6] = [
        ("farming", "farming", "田间集约农法", 10, 120_000, Some("t_farm_3")),
        ("soil", "farming", "四维生态养护", 8, 160_000, Some("t_soil_3")),
        ("fishing", "fishing", "深潭暗河渔技", 8, 220_000, Some("t_fish_3")),
        ("foraging", "farming", "荒野采集与伴侣", 12, 95_000, None),
        ("craft", "farming", "农具图腾与晒茶", 12, 140_000, None),
        ("focus", "focus", "心流与时间统筹", 6, 260_000, Some("t_focus_3")),
    ];

    let mut out: Vec<TechDef> = specs
        .drain(..)
        .map(|(id, name, branch, cost, target_tag, op, value, desc, prereq_id)| TechDef {
            id: id.into(),
            name: name.into(),
            branch: branch.into(),
            cost,
            target_tag: target_tag.into(),
            op,
            value,
            desc: desc.into(),
            asset_key: format!("tech/{id}"),
            prereq_id: prereq_id.map(|s| s.to_string()),
        })
        .collect();

    for (branch, target_tag, title_prefix, count, base_cost, root_prereq) in extra_branches {
        for idx in 1..=count {
            let id = format!("t_ext_{branch}_{idx}");
            let prereq_id = if idx == 1 {
                root_prereq.map(|s| s.to_string())
            } else {
                Some(format!("t_ext_{branch}_{}", idx - 1))
            };
            let cost = base_cost
                .saturating_mul(idx as u64)
                .saturating_mul(idx as u64)
                .saturating_mul((idx as u64).max(1));
            let pct = 5 + (idx as u32);
            let op = ModifierOp::AddMul;
            let value = (pct as f64) / 100.0;
            let desc = format!("{title_prefix} {idx} 阶（基础加成 +{pct}%，加法叠加）");
            out.push(TechDef {
                id: id.clone(),
                name: format!("{title_prefix} {idx}"),
                branch: branch.to_string(),
                cost,
                target_tag: target_tag.to_string(),
                op,
                value,
                desc,
                asset_key: format!("tech/{id}"),
                prereq_id,
            });
        }
    }

    out
}

/// 20 hidden behavioral inspiration technologies.
pub fn default_inspirations() -> Vec<InspirationDef> {
    let raw = [
        ("insp_first_harvest", "《粒粒皆辛苦》", "完成首次农田收割", "全局产率 +4%"),
        ("insp_plots_9", "《九顷良田》", "开垦全部 9 块农田", "全局产率 +4%"),
        ("insp_rice_fish", "《稻花香里说丰年》", "触发稻田养鱼立体套种收获", "立体共生与农田产率 +4%"),
        ("insp_mushroom", "《林下寻珍》", "触发林下菌菇立体套种收获", "林下菌菇与农田产率 +4%"),
        ("insp_bagua", "《九宫八卦田》", "九宫格激活中心八卦阵眼共鸣", "图腾阵眼共鸣 +4%"),
        ("insp_all_crops", "《百草尝遍》", "点亮至少 15 种作物与果树图鉴", "全局育种与产率 +4%"),
        ("insp_winter_bonsai", "《岁寒三友》", "案头盆景触发冬季抗寒护佑", "全局抗寒与产率 +4%"),
        ("insp_travelers", "《广结善缘》", "累计接待至少 5 次过路旅人", "旅人奇遇与全局产率 +4%"),
        ("insp_tasks", "《极速微操王》", "累计完成至少 10 个滚动迷你任务", "任务效率与全局产率 +4%"),
        ("insp_abyss_slate", "《暗河低语》", "在地下暗河口钓起神秘石板", "科研探索与全局产率 +4%"),
        ("insp_fish_100", "《溪畔常客》", "累计垂钓渔获达到 100 次", "渔获与全局产率 +4%"),
        ("insp_forage_50", "《山林行者》", "累计荒野采集达到 50 次", "采集与全局产率 +4%"),
        ("insp_tool_steel", "《百炼成钢》", "任意农具升阶至铁制或精钢", "农具锋利与全局产率 +4%"),
        ("insp_tea_5", "《茶香四溢》", "累计冲泡茶饮达到 3 次", "茶道禅意与全局产率 +4%"),
        ("insp_gene_5", "《良种传薪》", "解锁至少 3 种作物杂交基因", "基因良种与全局产率 +4%"),
        ("insp_guess_3", "《看云识天》", "成功命中至少 1 次农谚气象竞猜", "气象洞察与全局产率 +4%"),
        ("insp_warehouse_up", "《高筑广积粮》", "至少扩容 1 次背包仓库", "仓储调度与全局产率 +4%"),
        ("insp_insects_10", "《虫鸣鸟语》", "发现至少 8 种田间昆虫", "生态共鸣与全局产率 +4%"),
        ("insp_journal_ch3", "《荒野手记》", "拼齐至少 1 章荒野手记", "手记传承与全局产率 +4%"),
        ("insp_comp_all", "《万物归档》", "全收集手账总条目达到 40 项", "手账博物与全局产率 +4%"),
    ];
    raw.into_iter()
        .map(|(id, name, cond, eff)| InspirationDef {
            id: id.to_string(),
            name: name.to_string(),
            condition_desc: cond.to_string(),
            effect_desc: eff.to_string(),
        })
        .collect()
}

/// 80 Era 1 milestone definitions (8 metrics × 10 tiers).
pub fn default_milestones() -> Vec<MilestoneDef> {
    let groups = [
        ("m_harvest", "农田收割", MilestoneMetric::HarvestCount, [1, 5, 15, 35, 80, 150, 300, 600, 1200, 2500]),
        ("m_fish", "溪畔渔获", MilestoneMetric::FishCatches, [5, 25, 80, 200, 500, 1200, 3000, 7000, 15000, 30000]),
        ("m_forage", "荒野采集", MilestoneMetric::ForageCount, [3, 15, 45, 120, 300, 700, 1500, 3500, 8000, 18000]),
        ("m_sell", "集市贸易", MilestoneMetric::ItemsSold, [20, 100, 350, 1000, 3000, 8000, 20000, 50000, 120000, 300000]),
        ("m_tech", "格物科研", MilestoneMetric::TechsUnlocked, [1, 4, 8, 15, 24, 35, 48, 60, 70, 80]),
        ("m_task", "勤勉日常", MilestoneMetric::TasksCompleted, [1, 3, 8, 15, 25, 40, 60, 90, 130, 180]),
        ("m_comp", "博物手账", MilestoneMetric::CompendiumCount, [5, 15, 30, 50, 75, 100, 130, 165, 200, 240]),
        ("m_wonder", "奇遇育种", MilestoneMetric::WonderActivity, [1, 3, 6, 12, 20, 32, 48, 65, 85, 110]),
    ];
    let mut out = Vec::with_capacity(80);
    for (prefix, label, metric, targets) in groups {
        for (i, target) in targets.into_iter().enumerate() {
            let tier = i + 1;
            out.push(MilestoneDef {
                id: format!("{prefix}_{tier}"),
                title: format!("{label} · 第{tier}阶"),
                metric,
                target,
                reward_coins: 40u64.saturating_mul(2u64.pow(i.min(10) as u32)),
                reward_xp: 40.0 * (tier as f64),
            });
        }
    }
    out
}

pub fn tech_to_modifier(tech: &TechDef) -> Modifier {
    Modifier {
        id: tech.id.clone(),
        target_tag: tech.target_tag.clone(),
        op: tech.op,
        value: tech.value,
    }
}

pub const ROLLING_TASK_TEMPLATE_COUNT: usize = 60;

pub fn roll_task(seq: u64, rng: &mut ChaCha8Rng) -> ActiveTaskState {
    roll_task_filtered(seq, true, true, rng)
}

pub fn roll_task_filtered(
    seq: u64,
    can_fish: bool,
    can_tech: bool,
    rng: &mut ChaCha8Rng,
) -> ActiveTaskState {
    let kinds = [
        ("田间勤收", MiniTaskKind::HarvestCount, [1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 18, 22]),
        ("溪畔垂钓", MiniTaskKind::FishCount, [2, 4, 6, 8, 10, 12, 16, 20, 25, 30, 40, 50]),
        ("引水润田", MiniTaskKind::IrrigateCount, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 15]),
        ("打捞漂流瓶", MiniTaskKind::OpenBottleCount, [1, 1, 2, 2, 3, 3, 4, 4, 5, 6, 7, 8]),
        ("格物致知", MiniTaskKind::UnlockTechCount, [1, 1, 2, 2, 3, 3, 4, 4, 5, 6, 7, 8]),
    ];
    let allowed: Vec<usize> = (0..kinds.len())
        .filter(|&k| match kinds[k].1 {
            MiniTaskKind::FishCount | MiniTaskKind::OpenBottleCount => can_fish,
            MiniTaskKind::UnlockTechCount => can_tech,
            _ => true,
        })
        .collect();
    let kind_idx = allowed[(rng.next_u32() as usize) % allowed.len()];
    let tier_idx = (rng.next_u32() as usize) % 12;
    let (prefix, kind, targets) = kinds[kind_idx];
    let target = targets[tier_idx];
    let reward_coins = 25u64 + (tier_idx as u64 + 1) * 30;
    let reward_xp = 30.0 + (tier_idx as f64 + 1.0) * 28.0;

    ActiveTaskState {
        task_id: format!("task_{seq}"),
        title: format!("{prefix} · 第{}环", tier_idx + 1),
        kind,
        progress: 0,
        target,
        reward_coins,
        reward_xp,
    }
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn tech_catalog_has_80_entries_plus_20_inspirations_and_80_milestones() {
        let techs = default_techs();
        assert_eq!(techs.len(), 80);
        assert_eq!(default_inspirations().len(), 20);
        assert_eq!(default_milestones().len(), 80);

        let mut rng = ChaCha8Rng::from_seed([1u8; 32]);
        let t = roll_task(1, &mut rng);
        assert!(t.target >= 1);
    }

    #[test]
    fn mastery_spills_25_percent_to_global_pool() {
        let mut m = MasteryState::default();
        m.add_xp("wheat", 4000.0);
        assert!((m.global_pool_xp - 1000.0).abs() < 1e-6);
        assert!(m.global_level() >= 2);
        assert!(m.global_multiplier() > 1.0);
    }
}
