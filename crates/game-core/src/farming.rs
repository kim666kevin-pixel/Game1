use serde::{Deserialize, Serialize};

pub const SOLAR_TERM_DURATION_SECS: f64 = 240.0;
pub const MAX_PLOTS: usize = 9;
const MAX_ROTATION_STREAK: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CropCategory {
    FastVeg,
    Grain,
    Root,
    Legume,
    Perennial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CropDef {
    pub id: String,
    pub name: String,
    pub category: CropCategory,
    pub grow_secs: f64,
    pub base_yield: f64,
    pub base_price: f64,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolarTermDef {
    pub index: usize,
    pub name: String,
    pub season: String,
    pub effect_desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotState {
    pub plot_id: u32,
    pub crop_id: String,
    pub progress_secs: f64,
    pub ready_count: u32,
    pub fertility: f64,
    pub moisture: f64,
    pub last_category: Option<CropCategory>,
    pub rotation_streak: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CropCatalogItemDto {
    pub id: String,
    pub name: String,
    pub category: CropCategory,
    pub grow_secs: f64,
    pub base_yield: f64,
    pub base_price: f64,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlotViewDto {
    pub plot_id: u32,
    pub crop_id: String,
    pub crop_name: String,
    pub category: CropCategory,
    pub progress_pct: u8,
    pub ready_count: u32,
    pub fertility_pct: u8,
    pub moisture_pct: u8,
    pub rotation_streak: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FarmingPanelDto {
    pub solar_term: String,
    pub season: String,
    pub solar_effect: String,
    pub unlock_cost: u64,
    pub can_unlock_more: bool,
    pub plots: Vec<PlotViewDto>,
    pub catalog: Vec<CropCatalogItemDto>,
}

pub fn default_crops() -> Vec<CropDef> {
    vec![
        CropDef { id: "radish".into(), name: "小萝卜".into(), category: CropCategory::FastVeg, grow_secs: 15.0, base_yield: 6.0, base_price: 2.0, asset_key: "farming/crop_radish".into() },
        CropDef { id: "bokchoy".into(), name: "青菜".into(), category: CropCategory::FastVeg, grow_secs: 25.0, base_yield: 9.0, base_price: 3.0, asset_key: "farming/crop_bokchoy".into() },
        CropDef { id: "spinach".into(), name: "菠菜".into(), category: CropCategory::FastVeg, grow_secs: 40.0, base_yield: 14.0, base_price: 4.0, asset_key: "farming/crop_spinach".into() },
        CropDef { id: "wheat".into(), name: "小麦".into(), category: CropCategory::Grain, grow_secs: 30.0, base_yield: 12.0, base_price: 4.0, asset_key: "farming/crop_wheat".into() },
        CropDef { id: "early_rice".into(), name: "早稻".into(), category: CropCategory::Grain, grow_secs: 45.0, base_yield: 18.0, base_price: 5.0, asset_key: "farming/crop_early_rice".into() },
        CropDef { id: "corn".into(), name: "玉米".into(), category: CropCategory::Grain, grow_secs: 60.0, base_yield: 26.0, base_price: 6.0, asset_key: "farming/crop_corn".into() },
        CropDef { id: "potato".into(), name: "马铃薯".into(), category: CropCategory::Root, grow_secs: 50.0, base_yield: 20.0, base_price: 6.0, asset_key: "farming/crop_potato".into() },
        CropDef { id: "sweet_potato".into(), name: "红薯".into(), category: CropCategory::Root, grow_secs: 70.0, base_yield: 30.0, base_price: 7.0, asset_key: "farming/crop_sweet_potato".into() },
        CropDef { id: "soybean".into(), name: "黄豆".into(), category: CropCategory::Legume, grow_secs: 45.0, base_yield: 14.0, base_price: 5.0, asset_key: "farming/crop_soybean".into() },
        CropDef { id: "mungbean".into(), name: "绿豆".into(), category: CropCategory::Legume, grow_secs: 55.0, base_yield: 18.0, base_price: 6.0, asset_key: "farming/crop_mungbean".into() },
        CropDef { id: "apple_tree".into(), name: "苹果树".into(), category: CropCategory::Perennial, grow_secs: 1800.0, base_yield: 420.0, base_price: 12.0, asset_key: "farming/tree_apple".into() },
        CropDef { id: "tea_tree".into(), name: "茶树".into(), category: CropCategory::Perennial, grow_secs: 2400.0, base_yield: 650.0, base_price: 15.0, asset_key: "farming/tree_tea".into() },
    ]
}

pub fn default_solar_terms() -> Vec<SolarTermDef> {
    let items = [
        ("立春", "春", "发芽加速 +15%"),
        ("雨水", "春", "湿度自然回升"),
        ("惊蛰", "春", "全作物产速 +10%"),
        ("春分", "春", "均衡生长 +10%"),
        ("清明", "春", "多年生茶果 +30%"),
        ("谷雨", "春", "全地块自动补湿"),
        ("立夏", "夏", "瓜菜生长 +15%"),
        ("小满", "夏", "谷物产速 +20%"),
        ("芒种", "夏", "收割收益 +15%"),
        ("夏至", "夏", "日照充足 +15%"),
        ("小暑", "夏", "水分蒸发略增"),
        ("大暑", "夏", "果树糖分 +25%"),
        ("立秋", "秋", "谷物成熟 +15%"),
        ("处暑", "秋", "轮作效率 +15%"),
        ("白露", "秋", "茶树品质 +25%"),
        ("秋分", "秋", "全作物均衡 +10%"),
        ("寒露", "秋", "根茎类蓄糖 +20%"),
        ("霜降", "秋", "根茎售价 x2.0"),
        ("立冬", "冬", "常规菜略缓"),
        ("小雪", "冬", "根茎耐寒 +15%"),
        ("大雪", "冬", "蓄水保墒"),
        ("冬至", "冬", "离线沙漏蓄能 +10%"),
        ("小寒", "冬", "果树休眠蓄力"),
        ("大寒", "冬", "迎春蓄势 +10%"),
    ];
    items
        .into_iter()
        .enumerate()
        .map(|(index, (name, season, effect_desc))| SolarTermDef {
            index,
            name: name.to_string(),
            season: season.to_string(),
            effect_desc: effect_desc.to_string(),
        })
        .collect()
}

pub fn starter_plots() -> Vec<PlotState> {
    vec![
        PlotState {
            plot_id: 1,
            crop_id: "radish".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 90.0,
            moisture: 85.0,
            last_category: Some(CropCategory::FastVeg),
            rotation_streak: 0,
        },
        PlotState {
            plot_id: 2,
            crop_id: "wheat".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 85.0,
            moisture: 80.0,
            last_category: Some(CropCategory::Grain),
            rotation_streak: 0,
        },
        PlotState {
            plot_id: 3,
            crop_id: "soybean".into(),
            progress_secs: 0.0,
            ready_count: 0,
            fertility: 80.0,
            moisture: 85.0,
            last_category: Some(CropCategory::Legume),
            rotation_streak: 0,
        },
    ]
}

pub fn current_solar_term(world_time_secs: f64, terms: &[SolarTermDef]) -> &SolarTermDef {
    let idx = ((world_time_secs.max(0.0) / SOLAR_TERM_DURATION_SECS).floor() as usize) % terms.len();
    &terms[idx]
}

pub fn find_crop<'a>(crops: &'a [CropDef], crop_id: &str) -> Option<&'a CropDef> {
    crops.iter().find(|c| c.id == crop_id)
}

pub fn switch_plot_crop(plot: &mut PlotState, new_crop: &CropDef) {
    if plot.crop_id == new_crop.id {
        return;
    }
    if let Some(prev) = plot.last_category {
        if prev != new_crop.category {
            plot.rotation_streak = (plot.rotation_streak + 1).min(MAX_ROTATION_STREAK);
        } else if new_crop.category != CropCategory::Perennial {
            plot.rotation_streak = 0;
        }
    }
    plot.last_category = Some(new_crop.category);
    plot.crop_id = new_crop.id.clone();
    plot.progress_secs = 0.0;
}

pub fn advance_plot(
    plot: &mut PlotState,
    crop: &CropDef,
    term: &SolarTermDef,
    speed_mult: f64,
    dt_secs: f64,
) {
    // Solar term moisture effects
    if term.name == "谷雨" || term.name == "雨水" {
        plot.moisture = (plot.moisture + 0.3 * dt_secs).min(100.0);
    } else {
        let evap = if term.name == "小暑" || term.name == "大暑" {
            0.08
        } else {
            0.04
        };
        plot.moisture = (plot.moisture - evap * dt_secs).max(15.0);
    }

    let term_mult = match (term.name.as_str(), crop.category) {
        ("立春", _) => 1.15,
        ("清明", CropCategory::Perennial) => 1.30,
        ("小满", CropCategory::Grain) => 1.20,
        ("霜降", CropCategory::Root) => 1.50,
        _ => 1.0,
    };

    let fertility_mult = 0.5 + 0.5 * (plot.fertility / 100.0);
    let moisture_mult = 0.5 + 0.5 * (plot.moisture / 100.0);
    let rotation_mult = 1.0 + 0.15 * (plot.rotation_streak.min(MAX_ROTATION_STREAK) as f64);

    let effective_dt =
        dt_secs * speed_mult * term_mult * fertility_mult * moisture_mult * rotation_mult;
    plot.progress_secs += effective_dt;

    while plot.progress_secs >= crop.grow_secs {
        plot.progress_secs -= crop.grow_secs;
        plot.ready_count = plot.ready_count.saturating_add(1);
        if crop.category == CropCategory::Legume {
            plot.fertility = (plot.fertility + 22.0).min(100.0);
        } else {
            plot.fertility = (plot.fertility - 6.0).max(20.0);
        }
    }
}

pub fn next_plot_unlock_cost(current_plot_count: usize) -> u64 {
    if current_plot_count < 3 {
        return 150;
    }
    let exp = (current_plot_count - 3).min(8) as u32;
    150u64.saturating_mul(4u64.pow(exp))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solar_term_rotates_every_240_secs() {
        let terms = default_solar_terms();
        assert_eq!(current_solar_term(0.0, &terms).name, "立春");
        assert_eq!(current_solar_term(240.0, &terms).name, "雨水");
        assert_eq!(current_solar_term(24.0 * 240.0, &terms).name, "立春");
    }

    #[test]
    fn legume_restores_fertility_and_rotation_increases_streak() {
        let crops = default_crops();
        let terms = default_solar_terms();
        let wheat = find_crop(&crops, "wheat").unwrap();
        let soybean = find_crop(&crops, "soybean").unwrap();

        let mut plot = starter_plots()[0].clone();
        plot.fertility = 40.0;
        switch_plot_crop(&mut plot, wheat);
        assert_eq!(plot.rotation_streak, 1);

        switch_plot_crop(&mut plot, soybean);
        assert_eq!(plot.rotation_streak, 2);

        advance_plot(&mut plot, soybean, &terms[0], 1.0, 60.0);
        assert!(plot.ready_count >= 1);
        assert!(plot.fertility > 50.0);
    }

    #[test]
    fn plot_grows_and_harvests_yield() {
        let crops = default_crops();
        let terms = default_solar_terms();
        let radish = find_crop(&crops, "radish").unwrap();
        let mut plot = starter_plots()[0].clone();
        advance_plot(&mut plot, radish, &terms[0], 1.0, 30.0);
        assert!(plot.ready_count >= 1);
    }
}
