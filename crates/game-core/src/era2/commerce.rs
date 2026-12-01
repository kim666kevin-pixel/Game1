use std::collections::HashMap;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

pub const MASTER_ACCOUNTANT_UNLOCK_COST: u64 = 5_500;
pub const ORDER_REFRESH_SECS: f64 = 1_800.0; // 30m
pub const NOBLE_REFRESH_SECS: f64 = 14_400.0; // 4h
pub const SALON_COOLDOWN_SECS: f64 = 14_400.0; // 4h
pub const AUCTION_COOLDOWN_SECS: f64 = 14_400.0; // 4h
pub const FAME_BUFF_DURATION_SECS: f64 = 7_200.0; // 2h

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderTemplateDef {
    pub id: String,
    pub title: String,
    pub req_qty: u64,
    pub base_silver: u64,
    pub base_rep: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NobleOrderDef {
    pub id: String,
    pub title: String,
    pub tier_label: String,
    pub vip_id: String,
    pub silver_reward: u64,
    pub rep_reward: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VipBuyerDef {
    pub id: String,
    pub name: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveOrder {
    pub order_id: String,
    pub title: String,
    pub is_urgent: bool,
    pub req_qty: u64,
    pub silver_reward: u64,
    pub rep_reward: u64,
    pub remaining_secs: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveNobleOrder {
    pub order_id: String,
    pub title: String,
    pub vip_id: String,
    pub tier_label: String,
    pub silver_reward: u64,
    pub rep_reward: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CommerceState {
    pub order_seq: u64,
    pub order_refresh_accum_secs: f64,
    pub active_orders: Vec<ActiveOrder>,
    pub noble_refresh_accum_secs: f64,
    pub active_noble_orders: Vec<ActiveNobleOrder>,
    pub vip_affinity: HashMap<String, u8>,
    pub salon_accum_secs: f64,
    pub salon_ready: bool,
    pub salon_theme_idx: usize,
    pub fame_buff_secs: f64,
    pub salons_completed: u64,
    pub last_salon_result: Option<String>,
    pub auction_accum_secs: f64,
    pub auction_ready: bool,
    pub auction_theme_idx: usize,
    pub auctions_completed: u64,
    pub last_auction_log: Vec<String>,
    pub master_accountant_unlocked: bool,
    pub master_accountant_enabled: bool,
    pub total_orders_completed: u64,
    pub total_noble_orders_completed: u64,
    pub max_auction_mult: u32,
}

impl Default for CommerceState {
    fn default() -> Self {
        Self {
            order_seq: 1,
            order_refresh_accum_secs: 0.0,
            active_orders: vec![
                ActiveOrder {
                    order_id: "ord_init_1".into(),
                    title: "庄园鲜蛋采购单".into(),
                    is_urgent: false,
                    req_qty: 10,
                    silver_reward: 320,
                    rep_reward: 15,
                    remaining_secs: 7_200.0,
                },
                ActiveOrder {
                    order_id: "ord_init_2".into(),
                    title: "石磨精粉加急单".into(),
                    is_urgent: true,
                    req_qty: 15,
                    silver_reward: 680,
                    rep_reward: 30,
                    remaining_secs: 7_200.0,
                },
            ],
            noble_refresh_accum_secs: 0.0,
            active_noble_orders: vec![ActiveNobleOrder {
                order_id: "nob_01".into(),
                title: "男爵庄园早茶专供".into(),
                vip_id: "vip_01".into(),
                tier_label: "男爵".into(),
                silver_reward: 2_400,
                rep_reward: 120,
            }],
            vip_affinity: HashMap::new(),
            salon_accum_secs: 0.0,
            salon_ready: true,
            salon_theme_idx: 0,
            fame_buff_secs: 0.0,
            salons_completed: 0,
            last_salon_result: None,
            auction_accum_secs: 0.0,
            auction_ready: true,
            auction_theme_idx: 0,
            auctions_completed: 0,
            last_auction_log: Vec::new(),
            master_accountant_unlocked: false,
            master_accountant_enabled: false,
            total_orders_completed: 0,
            total_noble_orders_completed: 0,
            max_auction_mult: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VipStatusDto {
    pub id: String,
    pub name: String,
    pub role: String,
    pub affinity: u8,
    pub bonus_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommercePanelDto {
    pub active_orders: Vec<ActiveOrder>,
    pub active_noble_orders: Vec<ActiveNobleOrder>,
    pub vips: Vec<VipStatusDto>,
    pub vip_maxed_count: usize,
    pub salon_ready: bool,
    pub salon_theme_name: String,
    pub salon_countdown_secs: u32,
    pub fame_buff_secs: u32,
    pub salons_completed: u64,
    pub last_salon_result: Option<String>,
    pub auction_ready: bool,
    pub auction_theme_name: String,
    pub auction_countdown_secs: u32,
    pub auctions_completed: u64,
    pub last_auction_log: Vec<String>,
    pub master_accountant_unlocked: bool,
    pub master_accountant_enabled: bool,
    pub master_accountant_cost: u64,
    pub total_orders_completed: u64,
    pub total_noble_orders_completed: u64,
}

pub fn default_order_templates() -> Vec<OrderTemplateDef> {
    let prefixes = [
        "晨曦集市", "驿站商队", "镇长府邸", "港口补给", "行商急单",
        "乡绅家宴", "教会膳食", "学院食堂", "工坊团餐", "冬日储备",
    ];
    let items = [
        "农畜鲜货", "精磨谷粉", "冷榨油品", "醇香奶酪", "烟熏腊味",
        "陈酿果酒", "庄园料理", "手染丝缎", "红木木艺", "沙龙香氛",
        "温室珍果", "百花蜜品",
    ];
    let mut out = Vec::with_capacity(120);
    for (p_idx, p) in prefixes.iter().enumerate() {
        for (i_idx, item) in items.iter().enumerate() {
            let idx = p_idx * 12 + i_idx + 1;
            out.push(OrderTemplateDef {
                id: format!("ord_tpl_{:03}", idx),
                title: format!("{p}·{item}单"),
                req_qty: 8 + ((idx % 5) as u64) * 4,
                base_silver: 250 + (idx as u64) * 25,
                base_rep: 12 + (idx as u64 % 6) * 5,
            });
        }
    }
    out
}

pub fn default_vips() -> Vec<VipBuyerDef> {
    let raw = [
        ("vip_01", "奥古斯特男爵", "庄园老饕"),
        ("vip_02", "艾琳娜夫人", "香水调香师"),
        ("vip_03", "罗兰大师", "古董收藏家"),
        ("vip_04", "沈万三掌柜", "丝绸大商"),
        ("vip_05", "亚瑟爵士", "王室管家"),
        ("vip_06", "林博士", "皇家植物学家"),
        ("vip_07", "克劳德主厨", "美食评论家"),
        ("vip_08", "索菲亚伯爵夫人", "沙龙女主人"),
        ("vip_09", "巴克船长", "远洋贸易商"),
        ("vip_10", "维克多公爵", "猎场领主"),
        ("vip_11", "伊莎贝拉", "皇室画师"),
        ("vip_12", "格雷戈里主教", "修道院院长"),
    ];
    raw.iter()
        .map(|(id, name, role)| VipBuyerDef {
            id: (*id).into(),
            name: (*name).into(),
            role: (*role).into(),
        })
        .collect()
}

pub fn default_noble_orders() -> Vec<NobleOrderDef> {
    let tiers = [
        ("男爵", 2_000, 100),
        ("子爵", 5_500, 180),
        ("伯爵", 14_000, 300),
        ("侯爵", 35_000, 480),
        ("公爵", 85_000, 750),
        ("王室特供", 200_000, 1_200),
    ];
    let themes = [
        "狩猎庆功宴", "香氛舞会", "冬日暖冬单", "圣餐陈酿单", "丝绸礼服单", "珍品博览单",
    ];
    let mut out = Vec::with_capacity(36);
    for (t_idx, (tier_label, silver, rep)) in tiers.iter().enumerate() {
        for (h_idx, theme) in themes.iter().enumerate() {
            let idx = t_idx * 6 + h_idx + 1;
            let vip_idx = (idx % 12) + 1;
            out.push(NobleOrderDef {
                id: format!("nob_{:02}", idx),
                title: format!("{tier_label}{theme}"),
                tier_label: (*tier_label).into(),
                vip_id: format!("vip_{:02}", vip_idx),
                silver_reward: *silver + (h_idx as u64) * (*silver / 10),
                rep_reward: *rep + (h_idx as u64) * 15,
            });
        }
    }
    out
}

pub fn default_salon_themes() -> Vec<&'static str> {
    vec![
        "春季茶酒品鉴会",
        "夏季鲜果冰饮节",
        "秋季庄园美食节",
        "冬季暖锅陈酿赛",
        "织物印染风尚展",
        "沙龙香氛品鉴会",
        "名畜纯血选美赛",
        "温室奇花珍草展",
    ]
}

pub fn default_auction_themes() -> Vec<&'static str> {
    vec![
        "传世年份酒专场", "闪光异色名畜专场", "顶奢丝绸刺绣专场", "红木雕花家具专场",
        "孤品沙龙香水专场", "珍稀草药药材专场", "百年奶酪拼盘专场", "孔雀羽饰工艺专场",
        "冰酒与蜜露专场", "皇室皮具骨雕专场", "墨兰雪莲花卉专场", "大领主珍藏综合拍",
    ]
}

pub fn run_tasting_salon(
    commerce: &mut CommerceState,
    reputation: &mut u64,
    rng: &mut ChaCha8Rng,
) -> Result<(f64, String), String> {
    if !commerce.salon_ready {
        return Err("品鉴沙龙正在筹备中（每 4 小时刷新 1 场）".to_string());
    }
    commerce.salon_ready = false;
    commerce.salon_accum_secs = 0.0;
    let themes = default_salon_themes();
    let theme = themes[commerce.salon_theme_idx % themes.len()];
    commerce.salon_theme_idx = (commerce.salon_theme_idx + 1) % themes.len();

    let roll = rng.next_u32() % 100;
    let (grade, mult, rep_gain) = if roll < 25 {
        ("SSS", 4.0, 180_u64)
    } else if roll < 70 {
        ("S", 2.5, 110_u64)
    } else {
        ("A", 1.5, 60_u64)
    };
    let silver = 1_800.0 * mult;
    *reputation += rep_gain;
    commerce.salons_completed += 1;
    if grade == "S" || grade == "SSS" {
        commerce.fame_buff_secs = FAME_BUFF_DURATION_SECS;
    }
    let summary = format!(
        "【{theme}】获 {grade} 级评价！+{silver:.0} 银币，口碑 +{rep_gain}{}",
        if grade == "S" || grade == "SSS" { "（触发 2h 名声大噪：订单银币 ×2）" } else { "" }
    );
    commerce.last_salon_result = Some(summary.clone());
    Ok((silver, summary))
}

pub fn run_private_auction(
    commerce: &mut CommerceState,
    reputation: &mut u64,
    rng: &mut ChaCha8Rng,
) -> Result<(f64, String), String> {
    run_private_auction_with_mult(commerce, reputation, rng, 1.0)
}

pub fn run_private_auction_with_mult(
    commerce: &mut CommerceState,
    reputation: &mut u64,
    rng: &mut ChaCha8Rng,
    price_mult: f64,
) -> Result<(f64, String), String> {
    if !commerce.auction_ready {
        return Err("私密拍卖正在筹备中（每 4 小时刷新 1 场）".to_string());
    }
    commerce.auction_ready = false;
    commerce.auction_accum_secs = 0.0;
    let themes = default_auction_themes();
    let theme = themes[commerce.auction_theme_idx % themes.len()];
    commerce.auction_theme_idx = (commerce.auction_theme_idx + 1) % themes.len();

    let base_bid = 3_500.0 + (commerce.auctions_completed as f64) * 800.0;
    let rival_jackpot = (rng.next_u32() % 100) < 25;
    let mult = if rival_jackpot {
        5 + (rng.next_u32() % 4) // 5x..=8x
    } else {
        2 + (rng.next_u32() % 2) // 2x..=3x
    };
    if mult > commerce.max_auction_mult {
        commerce.max_auction_mult = mult;
    }
    let final_price = base_bid * (mult as f64) * price_mult.max(1.0);
    let rep_gain = 90 + (mult as u64) * 20;
    *reputation += rep_gain;
    commerce.auctions_completed += 1;

    commerce.last_auction_log = vec![
        format!("开拍：【{theme}】起拍价 {base_bid:.0} 银币"),
        format!("富豪甲举牌至 {:.0} 银币", base_bid * 1.6),
        if rival_jackpot {
            format!("🔥 宿敌富豪互抬！一路竞价飙升至 {mult}x 天价！")
        } else {
            format!("富豪乙加价跟拍，稳定成交于 {mult}x")
        },
        format!("成交：落槌 {final_price:.0} 银币（口碑 +{rep_gain}）"),
    ];
    let msg = format!("【{theme}】{mult}x 落槌成交！+{final_price:.0} 银币，口碑 +{rep_gain}");
    Ok((final_price, msg))
}

pub fn advance_commerce(
    commerce: &mut CommerceState,
    raw_craft_pool: &mut f64,
    silver_coins: &mut f64,
    reputation: &mut u64,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) {
    advance_commerce_with_mult(
        commerce,
        raw_craft_pool,
        silver_coins,
        reputation,
        dt_secs,
        rng,
        1.0,
    );
}

pub fn advance_commerce_with_mult(
    commerce: &mut CommerceState,
    raw_craft_pool: &mut f64,
    silver_coins: &mut f64,
    reputation: &mut u64,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
    order_silver_mult: f64,
) {
    if dt_secs <= 0.0 {
        return;
    }
    if commerce.fame_buff_secs > 0.0 {
        commerce.fame_buff_secs = (commerce.fame_buff_secs - dt_secs).max(0.0);
    }

    // Refresh daily orders every 30m
    for ord in &mut commerce.active_orders {
        if ord.is_urgent {
            ord.remaining_secs = (ord.remaining_secs - dt_secs).max(0.0);
        }
    }
    commerce.active_orders.retain(|o| !o.is_urgent || o.remaining_secs > 0.0);
    commerce.order_refresh_accum_secs += dt_secs;
    if commerce.order_refresh_accum_secs >= ORDER_REFRESH_SECS {
        commerce.order_refresh_accum_secs %= ORDER_REFRESH_SECS;
        let templates = default_order_templates();
        while commerce.active_orders.len() < 4 {
            let tpl = &templates[(rng.next_u32() as usize) % templates.len()];
            let is_urgent = (rng.next_u32() % 100) < 30;
            commerce.order_seq += 1;
            commerce.active_orders.push(ActiveOrder {
                order_id: format!("ord_{}", commerce.order_seq),
                title: if is_urgent {
                    format!("【加急】{}", tpl.title)
                } else {
                    tpl.title.clone()
                },
                is_urgent,
                req_qty: tpl.req_qty,
                silver_reward: if is_urgent { tpl.base_silver * 2 } else { tpl.base_silver },
                rep_reward: if is_urgent { tpl.base_rep * 2 } else { tpl.base_rep },
                remaining_secs: 7_200.0,
            });
        }
    }

    // Refresh noble orders every 4h (max 2)
    commerce.noble_refresh_accum_secs += dt_secs;
    if commerce.noble_refresh_accum_secs >= NOBLE_REFRESH_SECS {
        commerce.noble_refresh_accum_secs %= NOBLE_REFRESH_SECS;
        if commerce.active_noble_orders.len() < 2 {
            let nobles = default_noble_orders();
            let pick = &nobles[(rng.next_u32() as usize) % nobles.len()];
            commerce.order_seq += 1;
            commerce.active_noble_orders.push(ActiveNobleOrder {
                order_id: format!("nob_{}", commerce.order_seq),
                title: pick.title.clone(),
                vip_id: pick.vip_id.clone(),
                tier_label: pick.tier_label.clone(),
                silver_reward: pick.silver_reward,
                rep_reward: pick.rep_reward,
            });
        }
    }

    // Periodic Salon & Auction (every 4h, max 1 stored)
    if !commerce.salon_ready {
        commerce.salon_accum_secs += dt_secs;
        if commerce.salon_accum_secs >= SALON_COOLDOWN_SECS {
            commerce.salon_accum_secs = 0.0;
            commerce.salon_ready = true;
        }
    }
    if !commerce.auction_ready {
        commerce.auction_accum_secs += dt_secs;
        if commerce.auction_accum_secs >= AUCTION_COOLDOWN_SECS {
            commerce.auction_accum_secs = 0.0;
            commerce.auction_ready = true;
        }
    }

    // Master Accountant auto-fulfills 1 daily order if raw supply covers it
    if commerce.master_accountant_enabled && !commerce.active_orders.is_empty() {
        let req = commerce.active_orders[0].req_qty as f64;
        if *raw_craft_pool >= req {
            *raw_craft_pool -= req;
            let ord = commerce.active_orders.remove(0);
            let fame_mult = if commerce.fame_buff_secs > 0.0 { 2.0 } else { 1.0 };
            *silver_coins += (ord.silver_reward as f64) * fame_mult * order_silver_mult.max(1.0);
            *reputation += ord.rep_reward;
            commerce.total_orders_completed += 1;
        }
    }
}
