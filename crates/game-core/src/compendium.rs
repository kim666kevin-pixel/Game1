use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::bignum::unified_compendium_multiplier;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompendiumEntryState {
    Fog,
    Hinted,
    Discovered,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClueDef {
    pub id: String,
    pub name: String,
    pub source_desc: String,
    pub target_category: String,
}

pub fn default_clue_defs() -> Vec<ClueDef> {
    vec![
        ClueDef {
            id: "clue_farm".into(),
            name: "《残破农谚纸条》".into(),
            source_desc: "耕种收获翻土掉落，优先揭示未知作物/果树".into(),
            target_category: "crop".into(),
        },
        ClueDef {
            id: "clue_fish".into(),
            name: "《老渔夫的褪色笔记》".into(),
            source_desc: "垂钓与拆漂流瓶掉落，优先揭示未知鱼类/奇物".into(),
            target_category: "fish".into(),
        },
        ClueDef {
            id: "clue_forage".into(),
            name: "《山野草药图残页》".into(),
            source_desc: "荒野采集与大黄寻宝掉落，优先揭示未知山货/草药".into(),
            target_category: "forage".into(),
        },
        ClueDef {
            id: "clue_traveler".into(),
            name: "《过路旅人随口提点》".into(),
            source_desc: "接待过路旅人赠送，优先揭示未知茶饮/昆虫".into(),
            target_category: "insect_tea".into(),
        },
        ClueDef {
            id: "clue_slate".into(),
            name: "《神秘石板拓片》".into(),
            source_desc: "暗河与里程碑掉落，优先揭示全图鉴任意未知条目".into(),
            target_category: "any".into(),
        },
    ]
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CompendiumState {
    pub hinted_entries: Vec<String>,
    pub clues: HashMap<String, u32>,
    pub total_clues_used: u64,
}

#[derive(Debug, Clone)]
pub enum ClueRevealOutcome {
    Revealed {
        entry_id: String,
        entry_name: String,
        hint_text: String,
    },
    OverflowConverted {
        coins: u64,
    },
}

impl CompendiumState {
    pub fn add_clue(&mut self, clue_id: &str, qty: u32) {
        if qty == 0 {
            return;
        }
        let e = self.clues.entry(clue_id.to_string()).or_insert(0);
        *e = e.saturating_add(qty);
    }

    pub fn clue_count(&self, clue_id: &str) -> u32 {
        self.clues.get(clue_id).copied().unwrap_or(0)
    }

    /// Consumes 1 clue and 100% prioritizes revealing an unhinted, undiscovered entry.
    /// Candidate tuple: `(entry_id, category_key, entry_name, hint_text)`.
    pub fn use_clue_reveal(
        &mut self,
        clue_id: &str,
        candidates: &[(String, String, String, String)],
        discovered_set: &[String],
    ) -> Result<ClueRevealOutcome, String> {
        let cnt = self.clues.get(clue_id).copied().unwrap_or(0);
        if cnt == 0 {
            return Err("该类线索道具库存不足".to_string());
        }
        let defs = default_clue_defs();
        let target_cat = defs
            .iter()
            .find(|d| d.id == clue_id)
            .map(|d| d.target_category.as_str())
            .unwrap_or("any");

        let is_unknown = |id: &String| -> bool {
            !discovered_set.contains(id) && !self.hinted_entries.contains(id)
        };

        // Prioritize category match first, then fallback to any unknown entry.
        let picked = candidates
            .iter()
            .find(|(id, cat, _, _)| {
                is_unknown(id)
                    && (target_cat == "any"
                        || cat == target_cat
                        || (target_cat == "insect_tea" && (cat == "insect" || cat == "tea")))
            })
            .or_else(|| candidates.iter().find(|(id, _, _, _)| is_unknown(id)));

        if let Some(entry) = self.clues.get_mut(clue_id) {
            *entry = entry.saturating_sub(1);
        }
        self.total_clues_used += 1;

        if let Some((entry_id, _, entry_name, hint_text)) = picked {
            self.hinted_entries.push(entry_id.clone());
            Ok(ClueRevealOutcome::Revealed {
                entry_id: entry_id.clone(),
                entry_name: entry_name.clone(),
                hint_text: hint_text.clone(),
            })
        } else {
            Ok(ClueRevealOutcome::OverflowConverted { coins: 250 })
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompendiumCategoryDto {
    pub id: String,
    pub name: String,
    pub discovered: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClueItemViewDto {
    pub id: String,
    pub name: String,
    pub source_desc: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompendiumEntryViewDto {
    pub id: String,
    pub category: String,
    pub category_label: String,
    pub state: CompendiumEntryState,
    pub display_name: String,
    pub hint_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompendiumPanelDto {
    pub discovered_total: usize,
    pub hinted_total: usize,
    pub total_entries: usize,
    pub bonus_mult_pct: u32,
    pub categories: Vec<CompendiumCategoryDto>,
    pub clues: Vec<ClueItemViewDto>,
    pub entries: Vec<CompendiumEntryViewDto>,
}

pub fn compendium_bonus_multiplier(discovered_total: usize) -> f64 {
    unified_compendium_multiplier(discovered_total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compendium_multiplier_scales_smoothly() {
        assert!((compendium_bonus_multiplier(0) - 1.0).abs() < 1e-6);
        assert!(compendium_bonus_multiplier(100) > 1.35);
    }

    #[test]
    fn clue_prioritizes_unknown_entries_then_converts_overflow() {
        let mut state = CompendiumState::default();
        state.add_clue("clue_farm", 3);
        let candidates = vec![
            (
                "crop:radish".to_string(),
                "crop".to_string(),
                "小萝卜".to_string(),
                "开局即解锁".to_string(),
            ),
            (
                "crop:tomato".to_string(),
                "crop".to_string(),
                "番茄".to_string(),
                "种植藤蔓瓜果类获得".to_string(),
            ),
        ];
        let discovered = vec!["crop:radish".to_string()];

        let r1 = state
            .use_clue_reveal("clue_farm", &candidates, &discovered)
            .unwrap();
        assert!(matches!(r1, ClueRevealOutcome::Revealed { .. }));
        assert_eq!(state.hinted_entries, vec!["crop:tomato"]);

        let r2 = state
            .use_clue_reveal("clue_farm", &candidates, &discovered)
            .unwrap();
        assert!(matches!(
            r2,
            ClueRevealOutcome::OverflowConverted { coins: 250 }
        ));
    }
}
