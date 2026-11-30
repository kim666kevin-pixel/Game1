use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const INSECT_TRAP_COST: u64 = 800;
pub const INSECT_TRAP_INTERVAL_SECS: f64 = 120.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InsectRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl InsectRarity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "常见",
            Self::Uncommon => "少见",
            Self::Rare => "珍稀",
            Self::Epic => "奇虫",
        }
    }

    pub fn weight(self) -> u32 {
        match self {
            Self::Common => 50,
            Self::Uncommon => 30,
            Self::Rare => 15,
            Self::Epic => 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsectDef {
    pub id: String,
    pub name: String,
    pub rarity: InsectRarity,
    pub desc: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EcologyState {
    pub discovered_insects: Vec<String>,
    pub total_insects_found: u64,
    pub rice_fish_harvests: u64,
    pub understory_mushroom_harvests: u64,
    pub trap_lamp_built: bool,
    pub trap_progress_secs: f64,
    pub aura_slots: [Option<String>; 4],
}

impl EcologyState {
    pub fn bonus_multiplier(&self) -> f64 {
        1.0 + softcap((self.discovered_insects.len() as f64) * 0.015, 0.40, 0.65)
    }

    pub fn aura_bonus_multiplier(&self) -> f64 {
        let mut bonus = 0.0;
        for slot in &self.aura_slots {
            if let Some(id) = slot {
                bonus += match id.as_str() {
                    "firefly" => 0.25,
                    "rhinoceros_beetle" => 0.20,
                    "ladybug" => 0.15,
                    "earthworm" => 0.12,
                    _ => 0.06,
                };
            }
        }
        1.0 + softcap(bonus, 0.45, 0.60)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsectViewDto {
    pub id: String,
    pub name: String,
    pub rarity_label: String,
    pub desc: String,
    pub discovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcologyPanelDto {
    pub discovered_count: usize,
    pub total_count: usize,
    pub total_found: u64,
    pub bonus_mult_pct: u32,
    pub rice_fish_harvests: u64,
    pub understory_mushroom_harvests: u64,
    pub trap_lamp_built: bool,
    pub trap_cost: u64,
    pub aura_slots: Vec<Option<String>>,
    pub aura_bonus_pct: u32,
    pub insects: Vec<InsectViewDto>,
}

pub fn default_insects() -> Vec<InsectDef> {
    let raw = [
        ("earthworm", "蚯蚓", InsectRarity::Common, "松土通气，提升土壤微生物活性"),
        ("ladybug", "七星瓢虫", InsectRarity::Common, "田间益虫，捕食蚜虫护苗"),
        ("mantis", "中华大刀螳", InsectRarity::Common, "守望菜畦的绿色猎手"),
        ("dragonfly", "红蜻蜓", InsectRarity::Common, "低空巡游捕蚊，水田常见"),
        ("firefly", "流萤", InsectRarity::Uncommon, "夜色微光，可强化萤火虫光环"),
        ("rhinoceros_beetle", "独角仙", InsectRarity::Rare, "栖息于果树老根下的甲虫"),
        ("stag_beetle", "锹形虫", InsectRarity::Rare, "林下腐殖层中的硬壳武士"),
        ("swallowtail", "玉带凤蝶", InsectRarity::Common, "协助瓜果与茶花传粉"),
        ("chafer", "铜绿金龟", InsectRarity::Common, "雨后常见于草丛间"),
        ("cricket", "油葫芦蟋蟀", InsectRarity::Common, "秋夜田埂鸣虫"),
        ("katydid", "纺织娘", InsectRarity::Common, "夏秋夜鸣于豆架之上"),
        ("honeybee", "中华蜜蜂", InsectRarity::Common, "高效授粉，果园丰产功臣"),
        ("bumblebee", "熊蜂", InsectRarity::Uncommon, "耐寒勤勉，低温天气仍可授粉"),
        ("tiger_swallowtail", "柑橘凤蝶", InsectRarity::Uncommon, "偏爱柑橘与柠檬嫩叶"),
        ("stick_insect", "竹节虫", InsectRarity::Uncommon, "拟态枝条的林间隐士"),
        ("cicada", "夏蝉", InsectRarity::Common, "大暑时节树梢长鸣"),
        ("lacewing", "中华草蛉", InsectRarity::Uncommon, "透明翠翼，田园生防能手"),
        ("hoverfly", "食蚜蝇", InsectRarity::Common, "悬停花间，兼顾授粉与除虫"),
        ("ground_beetle", "步甲虫", InsectRarity::Common, "夜间巡逻地表捕食害虫"),
        ("tiger_beetle", "斑蝥", InsectRarity::Uncommon, "沙砾滩常见的高速猎虫"),
        ("water_strider", "水黾", InsectRarity::Common, "轻踏水田表面而不沉"),
        ("diving_beetle", "龙虱", InsectRarity::Uncommon, "稻田养鱼水域的原生水虫"),
        ("damselfly", "豆娘", InsectRarity::Common, "细腰点水，湿润稻田常客"),
        ("morpho", "蓝闪蝶", InsectRarity::Rare, "阳光下折射宝石蓝光"),
        ("leaf_butterfly", "枯叶蝶", InsectRarity::Rare, "合翅如枯叶，常见于密林边缘"),
        ("orchid_mantis", "兰花螳螂", InsectRarity::Epic, "拟态花朵的稀世奇虫"),
        ("golden_tortoise_beetle", "黄金龟甲", InsectRarity::Rare, "背甲如鎏金般闪耀"),
        ("jade_locust", "碧玉蝗", InsectRarity::Uncommon, "通体翠绿，草叶间一跃而过"),
        ("amber_ant", "琥珀蚁", InsectRarity::Rare, "常在老树树脂旁筑巢"),
        ("moon_moth", "月光蛾", InsectRarity::Rare, "夜晚受茶花幽香吸引而来"),
        ("silver_moth", "银纹夜蛾", InsectRarity::Uncommon, "翅带银斑的夜间访客"),
        ("emerald_longhorn", "翠绿天牛", InsectRarity::Uncommon, "栖息于桑树与核桃林"),
        ("painted_bug", "彩翼椿象", InsectRarity::Common, "背负天然几何彩纹"),
        ("red_pierid", "红点粉蝶", InsectRarity::Common, "春风起时成群飞过菜田"),
        ("purple_danaid", "紫斑蝶", InsectRarity::Uncommon, "随季风迁徙的紫翅蝶"),
        ("frost_mayfly", "霜翼蜉蝣", InsectRarity::Rare, "霜降前后现身于水畔"),
        ("winter_cicada", "寒蝉", InsectRarity::Uncommon, "深秋初冬仍在枝头低鸣"),
        ("crystal_beetle", "琉璃甲虫", InsectRarity::Epic, "冰晶折射般的罕见甲虫"),
        ("spring_spider", "灵泉水蛛", InsectRarity::Rare, "在水下织出银色气泡巢"),
        ("golden_cicada", "稻花金蝉", InsectRarity::Epic, "传说只在丰收稻浪间现身"),
    ];
    raw.into_iter()
        .map(|(id, name, rarity, desc)| InsectDef {
            id: id.to_string(),
            name: name.to_string(),
            rarity,
            desc: desc.to_string(),
        })
        .collect()
}

pub fn try_discover_insect(
    state: &mut EcologyState,
    insects: &[InsectDef],
    is_jingzhe: bool,
    has_firefly: bool,
    rng: &mut ChaCha8Rng,
) -> Option<(InsectDef, bool)> {
    let mut chance_pct = 24u32;
    if is_jingzhe {
        chance_pct += 26;
    }
    if has_firefly {
        chance_pct += 25;
    }
    if (rng.next_u32() % 100) >= chance_pct.min(95) {
        return None;
    }

    let total_weight: u32 = insects.iter().map(|i| i.rarity.weight()).sum();
    if total_weight == 0 {
        return None;
    }
    let mut pick = rng.next_u32() % total_weight;
    let mut chosen = &insects[0];
    for ins in insects {
        let w = ins.rarity.weight();
        if pick < w {
            chosen = ins;
            break;
        }
        pick -= w;
    }

    state.total_insects_found = state.total_insects_found.saturating_add(1);
    let newly = if !state.discovered_insects.contains(&chosen.id) {
        state.discovered_insects.push(chosen.id.clone());
        true
    } else {
        false
    };
    Some((chosen.clone(), newly))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand_core::SeedableRng;

    #[test]
    fn insect_catalog_has_40_entries_and_discovers_deterministically() {
        let insects = default_insects();
        assert_eq!(insects.len(), 40);

        let mut state = EcologyState::default();
        let mut rng = ChaCha8Rng::from_seed([9u8; 32]);
        for _ in 0..30 {
            let _ = try_discover_insect(&mut state, &insects, true, true, &mut rng);
        }
        assert!(state.total_insects_found > 0);
        assert!(!state.discovered_insects.is_empty());
        assert!(state.bonus_multiplier() > 1.0);
    }
}
