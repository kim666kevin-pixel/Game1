use serde::{Deserialize, Serialize};

use crate::era3::catalog::automation_tech_compendium_catalog;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GovernanceState {
    pub master_enabled: bool,
    pub enabled_rules: Vec<String>,
    pub total_auto_actions: u64,
    pub stable_run_secs: f64,
}

impl Default for GovernanceState {
    fn default() -> Self {
        Self {
            master_enabled: true,
            enabled_rules: Vec::new(),
            total_auto_actions: 0,
            stable_run_secs: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3GovernanceRuleViewDto {
    pub id: String,
    pub group: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era3GovernancePanelDto {
    pub master_enabled: bool,
    pub enabled_rules: Vec<String>,
    pub total_rules_count: usize,
    pub total_auto_actions: u64,
    pub stable_run_secs: f64,
    pub rules: Vec<Era3GovernanceRuleViewDto>,
}

impl GovernanceState {
    pub fn toggle_rule(&mut self, rule_id: &str) -> Result<bool, String> {
        let exists = automation_tech_compendium_catalog()
            .automation_rules
            .iter()
            .any(|r| r.id == rule_id);
        if !exists {
            return Err(format!("未知政务联动规则：{rule_id}"));
        }
        if let Some(pos) = self.enabled_rules.iter().position(|r| r == rule_id) {
            self.enabled_rules.remove(pos);
            Ok(false)
        } else {
            self.enabled_rules.push(rule_id.to_string());
            Ok(true)
        }
    }

    pub fn has_group_rule(&self, group: &str) -> bool {
        if !self.master_enabled || self.enabled_rules.is_empty() {
            return false;
        }
        let cat = automation_tech_compendium_catalog();
        self.enabled_rules.iter().any(|rid| {
            cat.automation_rules
                .iter()
                .find(|r| &r.id == rid)
                .is_some_and(|r| r.group == group)
        })
    }

    pub fn panel_dto(&self) -> Era3GovernancePanelDto {
        let cat = automation_tech_compendium_catalog();
        let rules = cat
            .automation_rules
            .iter()
            .map(|r| Era3GovernanceRuleViewDto {
                id: r.id.clone(),
                group: r.group.clone(),
                name: r.name.clone(),
                enabled: self.enabled_rules.iter().any(|er| er == &r.id),
            })
            .collect();
        Era3GovernancePanelDto {
            master_enabled: self.master_enabled,
            enabled_rules: self.enabled_rules.clone(),
            total_rules_count: cat.automation_rules.len(),
            total_auto_actions: self.total_auto_actions,
            stable_run_secs: self.stable_run_secs,
            rules,
        }
    }
}
