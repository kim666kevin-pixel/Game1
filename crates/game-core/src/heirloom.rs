use serde::{Deserialize, Serialize};

pub const MAX_HEIRLOOMS: usize = 24;
pub const MAX_CHRONICLES: usize = 200;
pub const HEIRLOOM_MANOR_COMFORT_PER_E1: u32 = 25;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct HeirloomSlot {
    pub slot_id: String,
    pub era: u8,
    pub custom_name: String,
    pub sealed_at_ts: i64,
    pub metadata_summary: String,
    pub resonance_tags: Vec<String>,
}

impl Default for HeirloomSlot {
    fn default() -> Self {
        Self {
            slot_id: String::new(),
            era: 1,
            custom_name: String::new(),
            sealed_at_ts: 0,
            metadata_summary: String::new(),
            resonance_tags: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ChronicleEntry {
    pub ts_ms: i64,
    pub era: u8,
    pub tag: String,
    pub text: String,
}

impl Default for ChronicleEntry {
    fn default() -> Self {
        Self {
            ts_ms: 0,
            era: 1,
            tag: "milestone".to_string(),
            text: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CompanionLineage {
    pub companion_id: String,
    pub family_name: String,
    pub generation: u8,
}

impl Default for CompanionLineage {
    fn default() -> Self {
        Self {
            companion_id: "dog".to_string(),
            family_name: "大黄".to_string(),
            generation: 1,
        }
    }
}

pub fn default_lineages() -> Vec<CompanionLineage> {
    vec![
        CompanionLineage {
            companion_id: "dog".to_string(),
            family_name: "大黄".to_string(),
            generation: 1,
        },
        CompanionLineage {
            companion_id: "cat".to_string(),
            family_name: "花花".to_string(),
            generation: 1,
        },
        CompanionLineage {
            companion_id: "pigeon".to_string(),
            family_name: "黑羽".to_string(),
            generation: 1,
        },
    ]
}

pub fn normalize_lineages(lineages: &mut Vec<CompanionLineage>) {
    let defaults = default_lineages();
    for def in defaults {
        if !lineages.iter().any(|l| l.companion_id == def.companion_id) {
            lineages.push(def);
        }
    }
}

pub fn push_chronicle(list: &mut Vec<ChronicleEntry>, entry: ChronicleEntry) {
    if entry.text.trim().is_empty() {
        return;
    }
    list.push(entry);
    if list.len() > MAX_CHRONICLES {
        let excess = list.len() - MAX_CHRONICLES;
        list.drain(0..excess);
    }
}

pub fn era_gen_label(gen: u8) -> &'static str {
    match gen {
        1 => "初代",
        2 => "二世",
        3 => "三世",
        4 => "四世",
        5 => "五世",
        _ => "六世",
    }
}

pub fn advance_lineages_for_era(
    lineages: &mut Vec<CompanionLineage>,
    new_era: u8,
    ts_ms: i64,
    chronicles: &mut Vec<ChronicleEntry>,
) {
    normalize_lineages(lineages);
    let era_name = match new_era {
        2 => "时代 2·自给家园",
        3 => "时代 3·繁荣村庄",
        4 => "时代 4·商业城镇",
        5 => "时代 5·铁血邦国",
        6 => "时代 6·人类文明",
        _ => "新时代",
    };
    let mut advanced_names = Vec::new();
    for l in lineages.iter_mut() {
        if l.generation < new_era {
            l.generation = new_era;
            advanced_names.push(format!("{}{}", l.family_name, era_gen_label(new_era)));
        }
    }
    if !advanced_names.is_empty() {
        push_chronicle(
            chronicles,
            ChronicleEntry {
                ts_ms,
                era: new_era,
                tag: "lineage".to_string(),
                text: format!(
                    "{era_name}：{} 接过祖辈的铜铃与信物，开启新一世陪伴。",
                    advanced_names.join("、")
                ),
            },
        );
    }
}

#[derive(Debug, Clone)]
pub struct HeirloomDef {
    pub slot_id: &'static str,
    pub era: u8,
    pub title: &'static str,
    pub default_name: &'static str,
    pub condition_desc: &'static str,
    pub resonance_tags: &'static [&'static str],
}

pub fn heirloom_catalog() -> &'static [HeirloomDef] {
    &[
        // Era 1 (4)
        HeirloomDef {
            slot_id: "e1_bonsai",
            era: 1,
            title: "初代传世盆景",
            default_name: "案头古松",
            condition_desc: "时代 1 微型盆景达 4 阶「古木」以上",
            resonance_tags: &["time_friend"],
        },
        HeirloomDef {
            slot_id: "e1_companion",
            era: 1,
            title: "初代田园伴侣信物",
            default_name: "大黄的铜铃",
            condition_desc: "在时代 1 领养任意 1 位田园伴侣",
            resonance_tags: &["dahuang_expedition"],
        },
        HeirloomDef {
            slot_id: "e1_fish_king",
            era: 1,
            title: "季节鱼王标本",
            default_name: "溪畔金鳞",
            condition_desc: "时代 1 鱼类图鉴点亮 ≥ 10 种",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e1_dual_gold_crop",
            era: 1,
            title: "首株双金基因良种",
            default_name: "初号金萝卜",
            condition_desc: "在杂交实验室完成 ≥ 1 次基因育种",
            resonance_tags: &["radish_to_tower"],
        },
        // Era 2 (4)
        HeirloomDef {
            slot_id: "e2_vintage_168h",
            era: 2,
            title: "首桶 168h 传世孤品酒",
            default_name: "加班救命冰酒",
            condition_desc: "地下酒窖出窖 ≥ 1 桶 7 阶传世孤品",
            resonance_tags: &["time_friend"],
        },
        HeirloomDef {
            slot_id: "e2_pure_mutant",
            era: 2,
            title: "闪光名畜纯血谱牒",
            default_name: "雪绒羔羊谱",
            condition_desc: "牧场育出 ≥ 1 种闪光异色亚种",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e2_gold_craft",
            era: 2,
            title: "双金顶奢工艺品",
            default_name: "鎏金织锦屏",
            condition_desc: "工艺坊完成 ≥ 1 件词条铭刻工艺品",
            resonance_tags: &["craft_soul"],
        },
        HeirloomDef {
            slot_id: "e2_grand_lord",
            era: 2,
            title: "庄园大领主牌匾",
            default_name: "金秋博览金匾",
            condition_desc: "通关时代 2 终局大考【金秋庄园博览会】",
            resonance_tags: &[],
        },
        // Era 3 (4)
        HeirloomDef {
            slot_id: "e3_relic_set",
            era: 3,
            title: "完整远古圣物组",
            default_name: "先民星象仪",
            condition_desc: "时代 3 学堂考古修复 ≥ 6 件远古圣物",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e3_steel_gear",
            era: 3,
            title: "百炼精钢神兵",
            default_name: "水锤百炼剑",
            condition_desc: "铁匠铺锻造出 ≥ 1 件金色精钢装备",
            resonance_tags: &["craft_soul"],
        },
        HeirloomDef {
            slot_id: "e3_pleasure_boat",
            era: 3,
            title: "双层景致画舫模型",
            default_name: "青溪画舫模型",
            condition_desc: "船坞建成画舫或累计拥有 ≥ 6 艘内河船",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e3_town_medal",
            era: 3,
            title: "繁荣建镇勋章",
            default_name: "黑石峰通关印",
            condition_desc: "民兵清剿首通第 40 关",
            resonance_tags: &[],
        },
        // Era 4 (4)
        HeirloomDef {
            slot_id: "e4_guild_box",
            era: 4,
            title: "皇家典藏礼盒",
            default_name: "六行会秘宝匣",
            condition_desc: "时代 4 合成跨时代行会秘方",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e4_script_stele",
            era: 4,
            title: "传世极客脚本石碑",
            default_name: "初代 IF-THEN 碑",
            condition_desc: "时代 4 单条脚本触发破万次",
            resonance_tags: &["order_herald"],
        },
        HeirloomDef {
            slot_id: "e4_capital_seal",
            era: 4,
            title: "首次迁都纪念印",
            default_name: "薪火迁都玉印",
            condition_desc: "时代 4 完成首次薪火传承迁都",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e4_jade_seal",
            era: 4,
            title: "立国玉玺残片",
            default_name: "商埠立国玺",
            condition_desc: "时代 4 首通第 60 关",
            resonance_tags: &[],
        },
        // Era 5 (4)
        HeirloomDef {
            slot_id: "e5_peace_treaty",
            era: 5,
            title: "和平同化国书",
            default_name: "礼乐归心国书",
            condition_desc: "时代 5 靠文化软实力和平同化 1 邻国",
            resonance_tags: &["order_herald"],
        },
        HeirloomDef {
            slot_id: "e5_gold_compass",
            era: 5,
            title: "迷雾禁海黄金舰罗盘",
            default_name: "黄金舰六分仪",
            condition_desc: "时代 5 探索禁海奇遇岛",
            resonance_tags: &["dahuang_expedition"],
        },
        HeirloomDef {
            slot_id: "e5_wonder_stone",
            era: 5,
            title: "世界奇观奠基石",
            default_name: "穹顶奠基石",
            condition_desc: "时代 5 建成世界奇观",
            resonance_tags: &["human_stars"],
        },
        HeirloomDef {
            slot_id: "e5_empire_badge",
            era: 5,
            title: "帝国统一徽章",
            default_name: "百关平疆徽章",
            condition_desc: "时代 5 首通 100 关",
            resonance_tags: &[],
        },
        // Era 6 (4)
        HeirloomDef {
            slot_id: "e6_future_crop",
            era: 6,
            title: "6 词条未来基因作物",
            default_name: "星海翡翠稻",
            condition_desc: "时代 6 培育出 6 史诗词条作物",
            resonance_tags: &["radish_to_tower"],
        },
        HeirloomDef {
            slot_id: "e6_zero_carbon",
            era: 6,
            title: "零碳乌托邦纪念碑",
            default_name: "蔚蓝净零碑",
            condition_desc: "时代 6 达成净碳排 ≤ 0",
            resonance_tags: &[],
        },
        HeirloomDef {
            slot_id: "e6_spark_tower",
            era: 6,
            title: "文明火种塔封顶铭牌",
            default_name: "启明星火种牌",
            condition_desc: "时代 6 火种塔 12 阶封顶",
            resonance_tags: &["human_stars"],
        },
        HeirloomDef {
            slot_id: "e6_multiverse_dial",
            era: 6,
            title: "多元宇宙初译坐标盘",
            default_name: "零号时间线盘",
            condition_desc: "时代 6 首通 150 关禁区",
            resonance_tags: &[],
        },
    ]
}

pub fn find_heirloom_def(slot_id: &str) -> Option<&'static HeirloomDef> {
    heirloom_catalog().iter().find(|d| d.slot_id == slot_id)
}

pub struct ResonanceDef {
    pub id: &'static str,
    pub name: &'static str,
    pub inscription: &'static str,
    pub effect_desc: &'static str,
    pub required_slot_ids: [&'static str; 2],
}

pub fn resonance_catalog() -> &'static [ResonanceDef] {
    &[
        ResonanceDef {
            id: "radish_to_tower",
            name: "《从一粒萝卜到百层生态塔》",
            inscription: "亿万亩摩天农场，始于那颗 0 铜钱的小萝卜。",
            effect_desc: "全农牧与基因产率 +5%",
            required_slot_ids: ["e1_dual_gold_crop", "e6_future_crop"],
        },
        ResonanceDef {
            id: "time_friend",
            name: "《时间的朋友》",
            inscription: "陪伴与沉淀，是比算法更长久的复利。",
            effect_desc: "全离线挂机与时间沙漏效率 +5%",
            required_slot_ids: ["e1_bonsai", "e2_vintage_168h"],
        },
        ResonanceDef {
            id: "dahuang_expedition",
            name: "《大黄家族的远征》",
            inscription: "从田埂草甸到迷雾禁海，忠诚从未缺席。",
            effect_desc: "全探索、远洋与远征掉落 +5%",
            required_slot_ids: ["e1_companion", "e5_gold_compass"],
        },
        ResonanceDef {
            id: "craft_soul",
            name: "《匠魂永续》",
            inscription: "锤火千年不熄，手工的温度刻进了精钢。",
            effect_desc: "全加工、冶金与重工产率 +5%",
            required_slot_ids: ["e2_gold_craft", "e3_steel_gear"],
        },
        ResonanceDef {
            id: "order_herald",
            name: "《秩序与先声》",
            inscription: "最初写下的那句 IF-THEN，最终教会了世界和平共处。",
            effect_desc: "科研、文化与算力 +5%",
            required_slot_ids: ["e4_script_stele", "e5_peace_treaty"],
        },
        ResonanceDef {
            id: "human_stars",
            name: "《人类群星闪耀时》",
            inscription: "一亩荒田终成星海火种。",
            effect_desc: "全文明最终产率 +5%",
            required_slot_ids: ["e5_wonder_stone", "e6_spark_tower"],
        },
    ]
}

pub fn active_resonance_count(sealed: &[HeirloomSlot]) -> usize {
    resonance_catalog()
        .iter()
        .filter(|r| {
            r.required_slot_ids
                .iter()
                .all(|req| sealed.iter().any(|s| s.slot_id == *req))
        })
        .count()
}

pub fn warm_multiplier(sealed: &[HeirloomSlot]) -> f64 {
    let active = active_resonance_count(sealed).min(6);
    1.0 + 0.05 * (active as f64)
}

pub fn era1_manor_comfort_bonus(sealed: &[HeirloomSlot]) -> u32 {
    let cnt = sealed.iter().filter(|s| s.era == 1).count() as u32;
    cnt * HEIRLOOM_MANOR_COMFORT_PER_E1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeirloomSlotViewDto {
    pub slot_id: String,
    pub era: u8,
    pub title: String,
    pub default_name: String,
    pub condition_desc: String,
    pub status: String,
    pub custom_name: Option<String>,
    pub sealed_at_ts: Option<i64>,
    pub metadata_summary: Option<String>,
    pub resonance_tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeirloomResonanceViewDto {
    pub id: String,
    pub name: String,
    pub inscription: String,
    pub effect_desc: String,
    pub required_slot_ids: Vec<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeirloomChroniclePanelDto {
    pub slots: Vec<HeirloomSlotViewDto>,
    pub resonances: Vec<HeirloomResonanceViewDto>,
    pub active_resonance_count: usize,
    pub warm_bonus_pct: u32,
    pub manor_comfort_bonus: u32,
    pub ready_to_seal_count: usize,
    pub lineages: Vec<CompanionLineage>,
    pub chronicles: Vec<ChronicleEntry>,
}
