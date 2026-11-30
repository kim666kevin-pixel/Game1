use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

pub const BREEDING_DURATION_SECS: f64 = 600.0;
pub const GRAFT_COST: u64 = 5_000;
pub const MAX_GRAFTS: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraftedTree {
    pub id: String,
    pub tree_a: String,
    pub tree_b: String,
    pub name: String,
    pub bonus_pct: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneDef {
    pub id: String,
    pub name: String,
    pub desc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ActiveBreeding {
    pub parent_a: String,
    pub parent_b: String,
    pub progress_secs: f64,
    pub duration_secs: f64,
}

impl Default for ActiveBreeding {
    fn default() -> Self {
        Self {
            parent_a: "wheat".to_string(),
            parent_b: "soybean".to_string(),
            progress_secs: 0.0,
            duration_secs: BREEDING_DURATION_SECS,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneticsState {
    pub active: Option<ActiveBreeding>,
    pub unlocked_genes: Vec<String>,
    pub total_breeds: u64,
    pub grafts: Vec<GraftedTree>,
}

impl GeneticsState {
    pub fn bonus_multiplier(&self) -> f64 {
        let gene_bonus = (self.unlocked_genes.len() as f64) * 0.025;
        let graft_bonus: f64 = self.grafts.iter().map(|g| (g.bonus_pct as f64) / 100.0).sum();
        1.0 + softcap(gene_bonus + graft_bonus, 0.55, 0.65)
    }
}

/// 24 Era 1 crop genetic traits.
pub fn default_genes() -> Vec<GeneDef> {
    let raw = [
        ("g_cold_hardy", "耐寒基因", "低温节气下仍保持稳健生长"),
        ("g_drought_res", "抗旱基因", "减少土壤水分蒸发损耗"),
        ("g_double_ear", "双倍穗粒", "谷物成熟时额外结出饱满双穗"),
        ("g_early_mature", "早熟基因", "缩短发芽到拔节的前期周期"),
        ("g_high_sugar", "高糖分", "果蔬与根茎甜度提升，售价更高"),
        ("g_nitrogen_fix", "固氮强根", "非豆科作物亦可温和维稳肥力"),
        ("g_pest_guard", "防虫绒毛", "叶片绒毛减少极端天气损伤"),
        ("g_juicy", "丰沛汁水", "瓜果饱满多汁，提升单次产量"),
        ("g_glow_vein", "夜光叶脉", "夜间微光下仍可高效进行光合作物"),
        ("g_wind_dwarf", "抗风矮秆", "大风天气稳如磐石不倒伏"),
        ("g_fog_dew", "浓雾吸露", "浓雾天气自动吸收空气水分"),
        ("g_long_life", "长寿木质", "多年生果树树龄复利进一步放大"),
        ("g_abundant", "硕果累累", "单株挂果密度提升"),
        ("g_golden_hue", "黄金色泽", "品相极佳，集市收购溢价"),
        ("g_herb_potent", "药效浓缩", "草药晒茶有效成分提升"),
        ("g_deep_root", "深根汲水", "深入底土汲取养分与水分"),
        ("g_rotation_fit", "轮作亲和", "跨类轮作时更快进入最佳状态"),
        ("g_evergreen", "四季常青", "减轻冬季生长减缓幅度"),
        ("g_frost_sweet", "霜打愈甜", "霜冻糖化暴击效果更加稳定"),
        ("g_bee_scent", "异香引蜂", "吸引蜜蜂与蝴蝶协助传粉"),
        ("g_stone_bond", "奇石共生", "砾石土壤下根系依然发达"),
        ("g_fast_sprout", "极速发芽", "播种后瞬间破土而出"),
        ("g_spring_dew", "灵泉滋润", "露水凝结加速细胞分裂"),
        ("g_bumper_gene", "丰年基因", "全作物通用高产显性基因"),
    ];
    raw.into_iter()
        .map(|(id, name, desc)| GeneDef {
            id: id.to_string(),
            name: name.to_string(),
            desc: desc.to_string(),
        })
        .collect()
}

pub fn advance_genetics(state: &mut GeneticsState, focus_pct: f64, dt_secs: f64) {
    if let Some(active) = &mut state.active {
        let focus_mult = 1.0 + 0.5 * (focus_pct / 100.0);
        active.progress_secs = (active.progress_secs + dt_secs * focus_mult).min(active.duration_secs);
    }
}

pub fn claim_breeding(
    state: &mut GeneticsState,
    genes: &[GeneDef],
    rng: &mut ChaCha8Rng,
) -> Option<(GeneDef, bool)> {
    let active = state.active.as_ref()?;
    if active.progress_secs < active.duration_secs {
        return None;
    }
    state.active = None;
    state.total_breeds += 1;

    let locked: Vec<&GeneDef> = genes
        .iter()
        .filter(|g| !state.unlocked_genes.contains(&g.id))
        .collect();
    let chosen = if !locked.is_empty() && (rng.next_u32() % 100) < 80 {
        locked[(rng.next_u32() as usize) % locked.len()].clone()
    } else {
        genes[(rng.next_u32() as usize) % genes.len()].clone()
    };

    let newly = if !state.unlocked_genes.contains(&chosen.id) {
        state.unlocked_genes.push(chosen.id.clone());
        true
    } else {
        false
    };
    Some((chosen, newly))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneViewDto {
    pub id: String,
    pub name: String,
    pub desc: String,
    pub unlocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneticsPanelDto {
    pub active_parent_a: Option<String>,
    pub active_parent_b: Option<String>,
    pub progress_pct: u8,
    pub ready_to_claim: bool,
    pub unlocked_count: usize,
    pub total_count: usize,
    pub bonus_mult_pct: u32,
    pub total_breeds: u64,
    pub grafts: Vec<GraftedTree>,
    pub graft_cost: u64,
    pub max_grafts: usize,
    pub genes: Vec<GeneViewDto>,
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn genetics_has_24_genes_and_completes_breeding() {
        let genes = default_genes();
        assert_eq!(genes.len(), 24);

        let mut state = GeneticsState {
            active: Some(ActiveBreeding {
                parent_a: "wheat".into(),
                parent_b: "corn".into(),
                progress_secs: 0.0,
                duration_secs: 600.0,
            }),
            ..Default::default()
        };
        advance_genetics(&mut state, 100.0, 500.0);
        let mut rng = ChaCha8Rng::from_seed([12u8; 32]);
        let (gene, newly) = claim_breeding(&mut state, &genes, &mut rng).unwrap();
        assert!(newly);
        assert_eq!(state.unlocked_genes, vec![gene.id]);
        assert!(state.bonus_multiplier() > 1.0);
    }
}
