use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const EXPO_REQUIRED_REP: u64 = 12_000;
pub const EXPO_REQUIRED_TECHS: usize = 90;
pub const EXPO_REQUIRED_COMPENDIUM: usize = 200;
pub const EXPO_REQUIRED_TRIALS: usize = 3;
pub const EXPO_SILVER_COST: u64 = 5_000_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2TechDef {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub branch_label: String,
    pub silver_cost: u64,
    pub speed_bonus_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2InspirationDef {
    pub id: String,
    pub name: String,
    pub condition_desc: String,
    pub bonus_desc: String,
    pub bonus_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2MilestoneDef {
    pub id: String,
    pub title: String,
    pub metric: String,
    pub target: u64,
    pub reward_silver: u64,
    pub reward_rep: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2ClueDef {
    pub id: String,
    pub name: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2TrialDef {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub reward_desc: String,
    pub completed: bool,
    pub can_complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Era2ProgressionState {
    pub unlocked_techs: Vec<String>,
    pub unlocked_inspirations: Vec<String>,
    pub claimed_milestones: Vec<String>,
    pub hinted_entries: Vec<String>,
    pub clue_counts: HashMap<String, u32>,
    pub completed_trials: Vec<String>,
    pub expo_completed: bool,
    pub era3_ready: bool,
}

impl Default for Era2ProgressionState {
    fn default() -> Self {
        Self {
            unlocked_techs: Vec::new(),
            unlocked_inspirations: Vec::new(),
            claimed_milestones: Vec::new(),
            hinted_entries: Vec::new(),
            clue_counts: HashMap::new(),
            completed_trials: Vec::new(),
            expo_completed: false,
            era3_ready: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2TechViewDto {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub branch_label: String,
    pub silver_cost: u64,
    pub speed_bonus_pct: f64,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2MilestoneViewDto {
    pub id: String,
    pub title: String,
    pub progress: u64,
    pub target: u64,
    pub reward_silver: u64,
    pub reward_rep: u64,
    pub claimed: bool,
    pub claimable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2TechPanelDto {
    pub techs: Vec<Era2TechViewDto>,
    pub unlocked_tech_count: usize,
    pub total_tech_count: usize,
    pub inspirations: Vec<Era2InspirationDef>,
    pub unlocked_inspirations: Vec<String>,
    pub milestones: Vec<Era2MilestoneViewDto>,
    pub claimed_milestone_count: usize,
    pub total_milestone_count: usize,
    pub tech_speed_mult_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpoRequirementDto {
    pub label: String,
    pub current: usize,
    pub target: usize,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2CompendiumCategoryDto {
    pub id: String,
    pub name: String,
    pub discovered: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era2CompendiumPanelDto {
    pub discovered_total: usize,
    pub hinted_total: usize,
    pub total_entries: usize,
    pub bonus_pct: u32,
    pub categories: Vec<Era2CompendiumCategoryDto>,
    pub clues: Vec<Era2ClueDef>,
    pub trials: Vec<Era2TrialDef>,
    pub expo_completed: bool,
    pub can_complete_expo: bool,
    pub expo_silver_cost: u64,
    pub era3_ready: bool,
    pub requirements: Vec<ExpoRequirementDto>,
}

pub fn default_era2_techs() -> Vec<Era2TechDef> {
    let branches: [(&str, &str, [&str; 6]); 5] = [
        (
            "livestock",
            "畜牧育种",
            ["精饲配比", "牧舍温控", "血统选育", "生态放牧", "厩肥循环", "珍禽驯化"],
        ),
        (
            "workshops",
            "加工陈酿",
            ["石磨精研", "古法冷榨", "乳品发酵", "腌熏控火", "橡木陈酿", "传世窖藏"],
        ),
        (
            "crafts",
            "料理工艺",
            ["御膳火候", "百味调和", "天然草染", "丝绸织绣", "红木雕琢", "匠心铭刻"],
        ),
        (
            "logistics",
            "温室冷链",
            ["热带恒温", "高山避寒", "蜂群授粉", "香氛萃取", "冰窖冷链", "轨道物流"],
        ),
        (
            "commerce",
            "订单拍卖",
            ["行商议价", "贵族礼仪", "沙龙品鉴", "拍场博弈", "宅院美学", "总管统筹"],
        ),
    ];
    let roman = ["I", "II", "III", "IV", "V", "VI"];
    let mut out = Vec::with_capacity(180);
    for (b_idx, (bid, blabel, themes)) in branches.iter().enumerate() {
        for i in 0..36 {
            let tier = i as f64;
            let cost = (300.0 * 1.38_f64.powf(tier) * (1.0 + b_idx as f64 * 0.15)).round() as u64;
            let theme = themes[i / 6];
            let step_roman = roman[i % 6];
            out.push(Era2TechDef {
                id: format!("e2t_{bid}_{:02}", i + 1),
                name: format!("{theme} {step_roman}"),
                branch: (*bid).to_string(),
                branch_label: (*blabel).to_string(),
                silver_cost: cost.min(50_000_000),
                speed_bonus_pct: 2.0 + (i as f64) * 0.25,
            });
        }
    }
    out
}

pub fn default_era2_inspirations() -> Vec<Era2InspirationDef> {
    let specs: [(&str, &str); 40] = [
        ("肥水不流外人田", "累计完成 3 次牧场厩肥自动反哺农田"),
        ("黄金大鹅", "牧场累计收获物产 ≥ 10 次"),
        ("白马非马", "累计发现 2 种闪光异色亚种"),
        ("纯血荣耀", "完成至少 1 份三代纯血认证"),
        ("水牛深耕", "牧场同时拥有至少 2 座牧舍"),
        ("松露猎手", "发现至少 4 种《百兽血统谱》词条"),
        ("草泥马之光", "将牧舍升级至 2 阶防风砖棚以上"),
        ("孔雀东南飞", "将牧舍升级至 4 阶生态牧场"),
        ("鹿鸣呦呦", "累计发现 12 种《百兽血统谱》词条"),
        ("百兽朝宗", "解锁 12 种以上家畜物种熟练度"),
        ("时间的朋友", "地下酒窖出窖 1 桶 7 阶传世孤品"),
        ("橡木之魂", "解锁全部 6 种酒窖陈酿容器桶型"),
        ("冰火两重天", "使用酒窖 +3h 时间折跃至少 1 次"),
        ("酱醋世家", "酒窖累计出窖达 10 桶"),
        ("舌尖上的摸鱼", "研发并解锁 10 道以上庄园料理"),
        ("打工人续命水", "在温室饮用当日首杯手冲咖啡"),
        ("庖丁解牛", "灶台累计烹饪 15 次以上"),
        ("满汉全席", "研发并解锁 30 道以上庄园料理"),
        ("微醺灵感", "在灶台成功激活一次料理羁绊套餐"),
        ("磨穿铁砚", "四系加工坊累计加工达 20 批"),
        ("滴油不漏", "榨油坊累计回流油饼达 50 份"),
        ("奶酪狂人", "四系加工坊触发 3 次以上完美品质"),
        ("天工开物", "手工艺坊累计制作 20 件工艺品"),
        ("五彩斑斓", "集齐全部 16 种天然染料"),
        ("丝绸之路雏形", "为至少 1 件工艺品完成匠心双词条铭刻"),
        ("甜蜜暴击", "蜂场收集到至少 6 种蜂产品"),
        ("嗅觉大师", "香氛坊累计蒸馏 10 瓶精油/香水"),
        ("温室里的花朵", "解锁第 1 座恒温玻璃温室分区"),
        ("兰芝玉树", "解锁全部 3 大恒温玻璃温室分区"),
        ("本草纲目雏形", "温室珍品累计收获 20 次以上"),
        ("冰清玉洁", "将冰窖冷链升级至最高阶「真空珍品库」"),
        ("物流革命", "建成全部 8 种庄园内部物流设施"),
        ("点石成金手", "开启工坊超频爆发至少 1 次"),
        ("一掷千金", "在私密拍卖中触发宿敌互抬（5x 以上成交）"),
        ("安得广厦", "将庄园雇工宿舍扩建至 20 人以上"),
        ("空间美学", "解锁宅院至少 4 个主题房间并激活 1 套风格羁绊"),
        ("甩手掌柜", "6 位大师全部晋升为「大师总管」"),
        ("黄金搭档", "激活至少 3 种大师搭档羁绊"),
        ("岁寒炭火", "通关试炼 1【严冬断供演习】"),
        ("招贤纳士", "聘请全部 6 位时代 2 具名大师帮工"),
    ];
    specs
        .iter()
        .enumerate()
        .map(|(i, (name, cond))| Era2InspirationDef {
            id: format!("e2i_{:02}", i + 1),
            name: (*name).to_string(),
            condition_desc: (*cond).to_string(),
            bonus_desc: "全庄园产出与效率 +3%".to_string(),
            bonus_pct: 3.0,
        })
        .collect()
}

pub fn default_era2_milestones() -> Vec<Era2MilestoneDef> {
    let metrics = [
        ("animal_harvests", "牧场收获"),
        ("workshop_batches", "工坊加工"),
        ("cellar_uncorked", "酒窖出窖"),
        ("dishes_cooked", "灶台烹饪"),
        ("items_crafted", "工艺制作"),
        ("orders_completed", "订单交付"),
        ("reputation", "庄园口碑"),
        ("techs", "工艺科技"),
    ];
    let mut out = Vec::with_capacity(160);
    for (m_idx, (metric, label)) in metrics.iter().enumerate() {
        for step in 1..=20 {
            let target = match *metric {
                "reputation" => (step as u64) * 500,
                "techs" => (step as u64) * 8,
                _ => (step as u64) * 5,
            };
            out.push(Era2MilestoneDef {
                id: format!("e2m_{:03}", m_idx * 20 + step),
                title: format!("{label}里程碑 {step}"),
                metric: (*metric).to_string(),
                target,
                reward_silver: 120 * (step as u64) * (step as u64),
                reward_rep: if step <= 10 {
                    10 + (step as u64) * 5
                } else {
                    0
                },
            });
        }
    }
    out
}

pub fn default_era2_clues() -> Vec<(&'static str, &'static str)> {
    vec![
        ("e2_clue_vet", "《牧场兽医手记》"),
        ("e2_clue_cellar", "《百年酿酒密录》"),
        ("e2_clue_chef", "《宫廷御厨残方》"),
        ("e2_clue_dye", "《纺织染坊秘卷》"),
        ("e2_clue_salon", "《贵族沙龙密信》"),
    ]
}

impl Era2ProgressionState {
    pub fn tech_multiplier(&self) -> f64 {
        let raw = (self.unlocked_techs.len() as f64) * 0.015;
        1.0 + crate::bignum::softcap(raw, 1.2, 0.45)
    }

    pub fn compendium_multiplier(discovered: usize) -> f64 {
        crate::bignum::unified_compendium_multiplier(discovered)
    }

    pub fn inspiration_multiplier(&self) -> f64 {
        1.0 + (self.unlocked_inspirations.len() as f64) * 0.03
    }

    pub fn add_clue(&mut self, clue_id: &str, amount: u32) {
        *self.clue_counts.entry(clue_id.to_string()).or_insert(0) += amount;
    }
}
