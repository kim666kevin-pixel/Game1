use std::collections::HashSet;

use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForageZoneDef {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub forage_secs: f64,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForageItemDef {
    pub id: String,
    pub name: String,
    pub zone_id: String,
    pub weight: u32,
    pub value: f64,
    pub is_mushroom: bool,
    pub asset_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ForagingState {
    pub active_zone_id: String,
    pub unlocked_zones: Vec<String>,
    pub progress_secs: f64,
    pub total_forages: u64,
    pub discovered_items: Vec<String>,
}

impl Default for ForagingState {
    fn default() -> Self {
        Self {
            active_zone_id: "bushwood".to_string(),
            unlocked_zones: vec!["bushwood".to_string()],
            progress_secs: 0.0,
            total_forages: 0,
            discovered_items: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ForageDrop {
    pub item_id: String,
    pub item_name: String,
    pub qty: u64,
    pub value: f64,
    pub newly_discovered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForageZoneViewDto {
    pub id: String,
    pub name: String,
    pub unlock_cost: u64,
    pub forage_secs: f64,
    pub desc: String,
    pub unlocked: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForagingPanelDto {
    pub active_zone_id: String,
    pub progress_pct: u8,
    pub total_forages: u64,
    pub discovered_count: usize,
    pub total_item_count: usize,
    pub zones: Vec<ForageZoneViewDto>,
}

pub fn default_forage_zones() -> Vec<ForageZoneDef> {
    vec![
        ForageZoneDef { id: "bushwood".into(), name: "灌木林".into(), unlock_cost: 0, forage_secs: 35.0, desc: "常见野果、木耳与日常草药".into() },
        ForageZoneDef { id: "bamboo_stream".into(), name: "竹溪".into(), unlock_cost: 2_500, forage_secs: 50.0, desc: "鲜笋、竹荪与清凉药草".into() },
        ForageZoneDef { id: "rolling_hills".into(), name: "青翠丘陵".into(), unlock_cost: 15_000, forage_secs: 65.0, desc: "金银花、山楂与野山茶叶".into() },
        ForageZoneDef { id: "herb_valley".into(), name: "幽深药谷".into(), unlock_cost: 80_000, forage_secs: 80.0, desc: "当归、黄芪、甘草等高阶药材".into() },
        ForageZoneDef { id: "ancient_pine".into(), name: "古松林".into(), unlock_cost: 300_000, forage_secs: 95.0, desc: "松茸、茯苓与百年松脂".into() },
        ForageZoneDef { id: "shingle_beach".into(), name: "碎石滩".into(), unlock_cost: 800_000, forage_secs: 110.0, desc: "海棠果、砾石矿物与珍稀奇石".into() },
    ]
}

/// 54 mountain goods & wild herbs across 6 foraging zones (9 per zone).
pub fn default_forage_items() -> Vec<ForageItemDef> {
    let specs: [(&str, &str, &str, u32, f64, bool); 54] = [
        // 1. bushwood (9)
        ("wild_berry", "野莓", "bushwood", 25, 4.0, false),
        ("dandelion", "蒲公英", "bushwood", 22, 5.0, false),
        ("plantain_herb", "车前草", "bushwood", 18, 6.0, false),
        ("wood_ear", "黑木耳", "bushwood", 14, 9.0, true),
        ("mugwort", "艾草", "bushwood", 12, 8.0, false),
        ("haw_berry", "野山楂", "bushwood", 10, 10.0, false),
        ("chestnut", "野生板栗", "bushwood", 8, 12.0, false),
        ("shiitake", "林间香菇", "bushwood", 6, 15.0, true),
        ("wild_honeycomb", "树洞野蜜", "bushwood", 3, 28.0, false),

        // 2. bamboo_stream (9)
        ("bamboo_shoot", "春笋", "bamboo_stream", 24, 14.0, false),
        ("bamboo_leaf", "淡竹叶", "bamboo_stream", 20, 15.0, false),
        ("water_cress", "水芹菜", "bamboo_stream", 16, 18.0, false),
        ("dictyophora", "竹荪", "bamboo_stream", 12, 32.0, true),
        ("mint_wild", "溪畔野薄荷", "bamboo_stream", 12, 20.0, false),
        ("reed_root", "芦根", "bamboo_stream", 10, 22.0, false),
        ("bamboo_mushroom", "竹林鸡枞", "bamboo_stream", 7, 36.0, true),
        ("stream_moss", "石上青苔", "bamboo_stream", 6, 26.0, false),
        ("bamboo_amber", "竹节玉露", "bamboo_stream", 3, 60.0, false),

        // 3. rolling_hills (9)
        ("honeysuckle", "金银花", "rolling_hills", 22, 30.0, false),
        ("wild_tea_leaf", "野山茶", "rolling_hills", 20, 35.0, false),
        ("chrysanthemum_hill", "山野白菊", "rolling_hills", 16, 38.0, false),
        ("morel", "羊肚菌", "rolling_hills", 10, 68.0, true),
        ("sour_jujube", "酸枣仁", "rolling_hills", 12, 42.0, false),
        ("perilla", "紫苏叶", "rolling_hills", 10, 40.0, false),
        ("daylily", "忘忧萱草", "rolling_hills", 8, 48.0, false),
        ("hill_truffle", "丘陵黑菌", "rolling_hills", 5, 85.0, true),
        ("camellia_seed", "山茶果油籽", "rolling_hills", 4, 95.0, false),

        // 4. herb_valley (9)
        ("astragalus", "黄芪", "herb_valley", 22, 75.0, false),
        ("angelica", "当归", "herb_valley", 20, 85.0, false),
        ("licorice", "甘草", "herb_valley", 18, 70.0, false),
        ("goji_berry", "野生枸杞", "herb_valley", 14, 90.0, false),
        ("codonopsis", "党参", "herb_valley", 12, 110.0, false),
        ("lingzhi", "赤灵芝", "herb_valley", 7, 185.0, true),
        ("dendrobium", "石斛", "herb_valley", 6, 210.0, false),
        ("polygonatum", "黄精", "herb_valley", 6, 160.0, false),
        ("wild_ginseng", "百年野山参", "herb_valley", 2, 420.0, false),

        // 5. ancient_pine (9)
        ("pine_nut", "红松籽", "ancient_pine", 22, 160.0, false),
        ("pine_resin", "古松脂", "ancient_pine", 20, 175.0, false),
        ("poria", "云苓", "ancient_pine", 16, 220.0, true),
        ("pine_pollen", "松花粉", "ancient_pine", 14, 210.0, false),
        ("ancient_matsutake", "古松松茸", "ancient_pine", 10, 340.0, true),
        ("chanterelle", "鸡油菌", "ancient_pine", 10, 260.0, true),
        ("cypress_seed", "柏子仁", "ancient_pine", 8, 240.0, false),
        ("cordyceps_like", "松林虫草", "ancient_pine", 4, 520.0, true),
        ("millennium_amber", "松脂琥珀", "ancient_pine", 3, 680.0, false),

        // 6. shingle_beach (9)
        ("sea_buckthorn", "沙棘果", "shingle_beach", 22, 360.0, false),
        ("flint_stone", "燧石片", "shingle_beach", 20, 380.0, false),
        ("quartz_pebble", "白石英砾", "shingle_beach", 16, 420.0, false),
        ("beach_kelp", "咸水海苔", "shingle_beach", 14, 410.0, false),
        ("copper_nugget", "自然铜粒", "shingle_beach", 10, 560.0, false),
        ("iron_sand", "黑铁砂", "shingle_beach", 10, 520.0, false),
        ("agate_pebble", "红纹玛瑙砾", "shingle_beach", 6, 780.0, false),
        ("fossil_shell", "古螺化石", "shingle_beach", 4, 980.0, false),
        ("star_iron_fragment", "陨铁碎块", "shingle_beach", 2, 1600.0, false),
    ];

    specs
        .into_iter()
        .map(|(id, name, zone_id, weight, value, is_mushroom)| ForageItemDef {
            id: id.to_string(),
            name: name.to_string(),
            zone_id: zone_id.to_string(),
            weight,
            value,
            is_mushroom,
            asset_key: format!("foraging/{id}"),
        })
        .collect()
}

pub fn advance_foraging(
    state: &mut ForagingState,
    zones: &[ForageZoneDef],
    items: &[ForageItemDef],
    speed_mult: f64,
    post_rain_mushroom: bool,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Vec<ForageDrop> {
    let Some(zone) = zones.iter().find(|z| z.id == state.active_zone_id) else {
        return Vec::new();
    };
    let pool: Vec<&ForageItemDef> = items.iter().filter(|i| i.zone_id == zone.id).collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let capped_speed = softcap(speed_mult, 2.8, 0.5);
    state.progress_secs += dt_secs * capped_speed;

    let mut drops = Vec::new();
    let total_weight: u32 = pool.iter().map(|i| i.weight).sum();
    let mut known: HashSet<String> = state.discovered_items.iter().cloned().collect();

    while state.progress_secs >= zone.forage_secs {
        state.progress_secs -= zone.forage_secs;
        state.total_forages += 1;

        let mut roll = (rng.next_u32() % total_weight.max(1)) + 1;
        let mut chosen = pool[0];
        for item in &pool {
            if roll <= item.weight {
                chosen = item;
                break;
            }
            roll -= item.weight;
        }

        let qty = if post_rain_mushroom && chosen.is_mushroom {
            3
        } else {
            1
        };
        let newly_discovered = known.insert(chosen.id.clone());
        if newly_discovered {
            state.discovered_items.push(chosen.id.clone());
        }
        drops.push(ForageDrop {
            item_id: chosen.id.clone(),
            item_name: chosen.name.clone(),
            qty,
            value: chosen.value,
            newly_discovered,
        });
    }

    drops
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn foraging_has_6_zones_and_54_items() {
        assert_eq!(default_forage_zones().len(), 6);
        assert_eq!(default_forage_items().len(), 54);
    }

    #[test]
    fn advance_foraging_drops_items_deterministically() {
        let mut state = ForagingState::default();
        let zones = default_forage_zones();
        let items = default_forage_items();
        let mut rng = ChaCha8Rng::from_seed([11u8; 32]);

        let drops = advance_foraging(&mut state, &zones, &items, 1.0, false, 120.0, &mut rng);
        assert!(!drops.is_empty());
        assert_eq!(state.total_forages as usize, drops.len());
    }
}
