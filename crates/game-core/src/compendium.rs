use serde::{Deserialize, Serialize};

use crate::bignum::softcap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompendiumCategoryDto {
    pub id: String,
    pub name: String,
    pub discovered: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompendiumPanelDto {
    pub discovered_total: usize,
    pub total_entries: usize,
    pub bonus_mult_pct: u32,
    pub categories: Vec<CompendiumCategoryDto>,
}

pub fn compendium_bonus_multiplier(discovered_total: usize) -> f64 {
    1.0 + softcap((discovered_total as f64) * 0.004, 0.50, 0.65)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compendium_multiplier_scales_smoothly() {
        assert!((compendium_bonus_multiplier(0) - 1.0).abs() < 1e-6);
        assert!(compendium_bonus_multiplier(100) > 1.35);
    }
}
