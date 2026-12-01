use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomDef {
    pub id: String,
    pub name: String,
    pub silver_cost: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleSetDef {
    pub id: String,
    pub name: String,
    pub bonus_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FurnitureDef {
    pub id: String,
    pub name: String,
    pub room_id: String,
    pub style_id: String,
    pub silver_cost: u64,
    pub comfort_points: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRuleDef {
    pub id: String,
    pub master_id: String,
    pub master_name: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartnerSynergyDef {
    pub id: String,
    pub name: String,
    pub master_a: String,
    pub master_b: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ManorState {
    pub unlocked_rooms: Vec<String>,
    pub owned_furniture: Vec<String>,
    pub master_ranks: HashMap<String, u8>,
    pub enabled_rules: Vec<String>,
}

impl Default for ManorState {
    fn default() -> Self {
        Self {
            unlocked_rooms: vec!["room_01".to_string()],
            owned_furniture: Vec::new(),
            master_ranks: HashMap::new(),
            enabled_rules: Vec::new(),
        }
    }
}

pub fn cached_furniture() -> &'static [FurnitureDef] {
    static CACHE: OnceLock<Vec<FurnitureDef>> = OnceLock::new();
    CACHE.get_or_init(default_furniture)
}

impl ManorState {
    pub fn comfort_total(&self) -> u32 {
        let defs = cached_furniture();
        self.owned_furniture
            .iter()
            .filter_map(|fid| defs.iter().find(|d| &d.id == fid))
            .map(|d| d.comfort_points)
            .sum()
    }

    pub fn comfort_total_with_aura(&self, has_aura_10: bool) -> u32 {
        let base = self.comfort_total();
        if has_aura_10 {
            ((base as f64) * 1.15).round() as u32
        } else {
            base
        }
    }

    pub fn active_style_sets(&self) -> Vec<String> {
        let defs = cached_furniture();
        let mut counts: HashMap<String, usize> = HashMap::new();
        for fid in &self.owned_furniture {
            if let Some(d) = defs.iter().find(|d| &d.id == fid) {
                *counts.entry(d.style_id.clone()).or_insert(0) += 1;
            }
        }
        counts
            .into_iter()
            .filter(|(_, c)| *c >= 4)
            .map(|(k, _)| k)
            .collect()
    }

    pub fn has_style_set(&self, style_id: &str) -> bool {
        let defs = cached_furniture();
        let count = self
            .owned_furniture
            .iter()
            .filter(|fid| defs.iter().any(|d| d.id == **fid && d.style_id == style_id))
            .count();
        count >= 4
    }

    pub fn comfort_worker_multiplier(&self) -> f64 {
        self.comfort_worker_multiplier_with_aura(false)
    }

    pub fn comfort_worker_multiplier_with_aura(&self, has_aura_10: bool) -> f64 {
        let base = 1.0 + ((self.comfort_total_with_aura(has_aura_10) / 100) as f64) * 0.05;
        let rules_bonus = self.rules_efficiency_multiplier();
        base * rules_bonus
    }

    pub fn comfort_flux_multiplier(&self) -> f64 {
        1.0 + ((self.comfort_total() / 100) as f64) * 0.08
    }

    pub fn rules_efficiency_multiplier(&self) -> f64 {
        1.0 + (self.enabled_rules.len().min(48) as f64) * 0.01
    }

    pub fn synergy_efficiency_multiplier(active_synergies_count: usize) -> f64 {
        1.0 + (active_synergies_count as f64) * 0.03
    }

    pub fn master_rank(&self, master_id: &str) -> u8 {
        self.master_ranks.get(master_id).copied().unwrap_or(0)
    }

    pub fn all_masters_grandmaster(&self) -> bool {
        ["aniu", "brewer", "chef", "embroiderer", "florist", "accountant"]
            .iter()
            .all(|m| self.master_rank(m) >= 2)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterRankViewDto {
    pub master_id: String,
    pub name: String,
    pub rank: u8,
    pub rank_label: String,
    pub next_promote_cost: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManorPanelDto {
    pub rooms: Vec<RoomDef>,
    pub unlocked_rooms: Vec<String>,
    pub style_sets: Vec<StyleSetDef>,
    pub active_style_sets: Vec<String>,
    pub furniture: Vec<FurnitureDef>,
    pub owned_furniture: Vec<String>,
    pub comfort_total: u32,
    pub worker_bonus_pct: u32,
    pub flux_bonus_pct: u32,
    pub masters: Vec<MasterRankViewDto>,
    pub rules: Vec<AutomationRuleDef>,
    pub enabled_rules: Vec<String>,
    pub partner_synergies: Vec<PartnerSynergyDef>,
    pub active_synergies: Vec<String>,
}

pub fn default_rooms() -> Vec<RoomDef> {
    let raw = [
        ("room_01", "庄园主卧", 0),
        ("room_02", "静谧书房", 500),
        ("room_03", "贵族会客室", 2_000),
        ("room_04", "长桌餐厅", 5_000),
        ("room_05", "景观阳台", 12_000),
        ("room_06", "酒窖收藏室", 28_000),
        ("room_07", "工坊休息室", 60_000),
        ("room_08", "私家陈列室", 120_000),
    ];
    raw.iter()
        .map(|(id, name, cost)| RoomDef {
            id: (*id).into(),
            name: (*name).into(),
            silver_cost: *cost,
        })
        .collect()
}

pub fn default_style_sets() -> Vec<StyleSetDef> {
    let raw = [
        ("style_01", "田园乡村套", "农牧基础产出 +12%"),
        ("style_02", "复古哥特套", "酒窖陈酿价值 +12%"),
        ("style_03", "中式古典套", "茶饮与料理 Buff 时长 +12%"),
        ("style_04", "简约现代套", "专注槽凝结速率 +12%"),
        ("style_05", "皇家奢华套", "贵族订单与拍卖溢价 +12%"),
        ("style_06", "植物学家套", "温室与蜂场产率 +12%"),
        ("style_07", "猎人木屋套", "皮具与畜牧词条率 +12%"),
        ("style_08", "大师工坊套", "全作坊加工速度 +12%"),
    ];
    raw.iter()
        .map(|(id, name, desc)| StyleSetDef {
            id: (*id).into(),
            name: (*name).into(),
            bonus_desc: (*desc).into(),
        })
        .collect()
}

pub fn default_furniture() -> Vec<FurnitureDef> {
    let names: [&str; 52] = [
        "田园松木四柱床", "哥特雕花立柜", "红木八仙方桌", "极简橡木长凳", "金丝绒贵妃榻", "琉璃标本展示柜", "鹿角壁炉挂饰", "黄铜工具陈列架",
        "碎花布艺摇椅", "黑铁烛台长镜", "紫檀博古多宝格", "胡桃木悬浮书桌", "宫廷镀金穿衣镜", "铁艺多肉花架", "原木皮质狩猎椅", "实木蓝图工作台",
        "手工拼布地毯", "彩绘玫瑰玻璃窗", "青花瓷大口花瓶", "亚麻无框装饰画", "水晶流苏大吊灯", "藤编干花挂篮", "粗麻编织壁毯", "铸铁齿轮壁钟",
        "乡土陶瓷茶具架", "暗红天鹅绒帷幔", "竹编灯笼落地灯", "白蜡木极简书架", "大理石餐边矮柜", "古法草本压花框", "兽皮软垫脚凳", "铜制精密天平摆件",
        "实木长条乡村餐桌", "古铜铆钉皮箱", "楠木太师圈椅", "折叠铝框落地灯", "丝绸绣花长餐巾", "玻璃恒温小花房", "橡木酒桶边几", "红木雕刻收纳盒",
        "麦穗风干装饰束", "石雕石像鬼书档", "宣纸山水屏风", "灰呢懒人单人沙发", "波斯羊绒长地毯", "香薰干果玻璃罐", "松木枪架装饰柜", "匠心大师荣誉徽章墙",
        "田园风情落地钟", "复古银质烛台组", "中式红木茶海", "现代极简香薰灯",
    ];
    let mut list = Vec::with_capacity(52);
    for (i, name) in names.iter().enumerate() {
        let room_idx = (i % 8) + 1;
        let style_idx = (i % 8) + 1;
        list.push(FurnitureDef {
            id: format!("furn_{:02}", i + 1),
            name: (*name).to_string(),
            room_id: format!("room_{:02}", room_idx),
            style_id: format!("style_{:02}", style_idx),
            silver_cost: 350 + (i as u64) * 280,
            comfort_points: 12 + ((i % 6) as u32) * 4,
        });
    }
    list
}

pub fn default_automation_rules() -> Vec<AutomationRuleDef> {
    let masters: [(&str, &str, [&str; 8]); 6] = [
        (
            "aniu",
            "牧童阿牛",
            [
                "满产自动收牧", "自动补充精饲料", "厩肥优先回流农田", "幼崽满格自动领",
                "夜间节能巡检", "低库存切换催产料", "词条苗优先留种", "牧舍空位自动补栏",
            ],
        ),
        (
            "brewer",
            "老酿酒师",
            [
                "达标自动出窖", "空桶自动装填", "孤品7阶自动锁桶", "优先选用橡木桶",
                "高价值陈酿优先", "原料充足连酿", "风味词条优选", "出窖自动入账",
            ],
        ),
        (
            "chef",
            "灶台大厨",
            [
                " Buff 到期自动续餐", "优先凑齐羁绊套餐", "余料自动转烹饪", "优先消耗临期肉蛋",
                "高产速料理优先", "茶饮料理协同检查", "成品库存保留10份", "循环研发未解锁菜",
            ],
        ),
        (
            "embroiderer",
            "巧手绣娘",
            [
                "三线循环自动制", "有铭刻点自动附魔", "优先选用高阶染料", "羽绒毛皮直供绣坊",
                "高溢价奢品优先", "库存满20自动售", "木工红木联动调度", "低饱和度品类优先",
            ],
        ),
        (
            "florist",
            "温室花匠",
            [
                "自动续购温室燃料", "成熟珍品自动收获", "咖啡豆保底留存5份", "蜂场自动收蜜",
                "香氛坊自动蒸馏", "冷链溢价优先直售", "相邻光环智能巡检", "高单价珍草优先",
            ],
        ),
        (
            "accountant",
            "账房先生",
            [
                "自动交付日常订单", "加急双倍单优先", "高口碑贵族单提醒", "低饱和度商品抛售",
                "沙龙就绪自动备货", "拍卖底价精准核算", "每日银币流水复核", "多余原料智能调配",
            ],
        ),
    ];
    let mut list = Vec::with_capacity(48);
    for (mid, mname, labels) in masters {
        for (r, label) in labels.iter().enumerate() {
            list.push(AutomationRuleDef {
                id: format!("rule_{mid}_{}", r + 1),
                master_id: mid.into(),
                master_name: mname.into(),
                label: format!("{mname}·{label}"),
            });
        }
    }
    list
}

pub fn default_partner_synergies() -> Vec<PartnerSynergyDef> {
    vec![
        PartnerSynergyDef { id: "syn_01".into(), name: "牧乳联动".into(), master_a: "aniu".into(), master_b: "chef".into(), desc: "鲜奶自动直供灶台，料理耗时 -15%".into() },
        PartnerSynergyDef { id: "syn_02".into(), name: "醉香相融".into(), master_a: "brewer".into(), master_b: "chef".into(), desc: "酒烹搭配激活，料理银币加成 +20%".into() },
        PartnerSynergyDef { id: "syn_03".into(), name: "花蜜酿造".into(), master_a: "florist".into(), master_b: "brewer".into(), desc: "蜂场蜜露直供酒窖，露酒升阶 +15%".into() },
        PartnerSynergyDef { id: "syn_04".into(), name: "绒羽锦绣".into(), master_a: "aniu".into(), master_b: "embroiderer".into(), desc: "毛皮羽饰免损耗直供绣坊".into() },
        PartnerSynergyDef { id: "syn_05".into(), name: "天然染香".into(), master_a: "florist".into(), master_b: "embroiderer".into(), desc: "花卉染料与香氛染布溢价 +20%".into() },
        PartnerSynergyDef { id: "syn_06".into(), name: "精准核算".into(), master_a: "accountant".into(), master_b: "brewer".into(), desc: "贵族陈酿订单额外 +15% 银币".into() },
        PartnerSynergyDef { id: "syn_07".into(), name: "奢品拍场".into(), master_a: "accountant".into(), master_b: "embroiderer".into(), desc: "工艺品拍卖底价 +20%".into() },
        PartnerSynergyDef { id: "syn_08".into(), name: "珍馐采买".into(), master_a: "accountant".into(), master_b: "chef".into(), desc: "品鉴沙龙评分权重 +15%".into() },
        PartnerSynergyDef { id: "syn_09".into(), name: "温室牧草".into(), master_a: "aniu".into(), master_b: "florist".into(), desc: "温室副产反哺牧场，异色率 +15%".into() },
    ]
}

pub fn master_promote_cost(current_rank: u8) -> Option<u64> {
    match current_rank {
        0 => Some(5_000),
        1 => Some(25_000),
        _ => None,
    }
}

pub fn master_rank_label(rank: u8) -> &'static str {
    match rank {
        0 => "学徒",
        1 => "熟练匠",
        _ => "大师总管",
    }
}
