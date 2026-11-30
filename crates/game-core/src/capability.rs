use serde::{Deserialize, Serialize};

use crate::tools::ToolsState;

/// Non-consuming capability gate evaluated against permanent engine progression.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CapabilityGate {
    None,
    ToolTier { tool_id: String, min_tier: u8 },
    TechUnlocked { tech_id: String },
    CompendiumCount { min_count: usize },
    PlotsCount { min_plots: usize },
    HousingLevel { min_level: u32 },
    All(Vec<CapabilityGate>),
}

pub struct CapabilityContext<'a> {
    pub tools: &'a ToolsState,
    pub unlocked_techs: &'a [String],
    pub compendium_count: usize,
    pub plots_count: usize,
    pub housing_level: u32,
}

impl CapabilityGate {
    pub fn is_met(&self, ctx: &CapabilityContext<'_>) -> bool {
        match self {
            Self::None => true,
            Self::ToolTier { tool_id, min_tier } => ctx
                .tools
                .tools
                .iter()
                .find(|t| t.id == *tool_id)
                .map(|t| t.tier >= *min_tier)
                .unwrap_or(false),
            Self::TechUnlocked { tech_id } => ctx.unlocked_techs.iter().any(|id| id == tech_id),
            Self::CompendiumCount { min_count } => ctx.compendium_count >= *min_count,
            Self::PlotsCount { min_plots } => ctx.plots_count >= *min_plots,
            Self::HousingLevel { min_level } => ctx.housing_level >= *min_level,
            Self::All(gates) => gates.iter().all(|g| g.is_met(ctx)),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Self::None => "无前置门槛".to_string(),
            Self::ToolTier { tool_id, min_tier } => {
                format!("需要工具 {tool_id} 达到 {min_tier} 阶（不消耗）")
            }
            Self::TechUnlocked { tech_id } => format!("需要已研发科技 {tech_id}（不消耗）"),
            Self::CompendiumCount { min_count } => format!("需要图鉴点亮 ≥ {min_count} 项"),
            Self::PlotsCount { min_plots } => format!("需要已开垦农田 ≥ {min_plots} 块"),
            Self::HousingLevel { min_level } => format!("需要居所达到 Lv.{min_level}"),
            Self::All(gates) => gates
                .iter()
                .map(|g| g.describe())
                .collect::<Vec<_>>()
                .join(" 且 "),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_gate_evaluates_without_consuming_resources() {
        let mut tools = ToolsState::default();
        tools.tools[0].tier = 2;
        let techs = vec!["deep_plowing".to_string()];
        let ctx = CapabilityContext {
            tools: &tools,
            unlocked_techs: &techs,
            compendium_count: 35,
            plots_count: 5,
            housing_level: 3,
        };

        let gate = CapabilityGate::All(vec![
            CapabilityGate::ToolTier {
                tool_id: "hoe".into(),
                min_tier: 2,
            },
            CapabilityGate::TechUnlocked {
                tech_id: "deep_plowing".into(),
            },
            CapabilityGate::CompendiumCount { min_count: 30 },
        ]);
        assert!(gate.is_met(&ctx));

        let locked = CapabilityGate::HousingLevel { min_level: 4 };
        assert!(!locked.is_met(&ctx));
    }
}
