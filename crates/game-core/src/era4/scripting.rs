use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::catalog::{
    scripting_prestige_catalog, E4ScriptActionDef, E4ScriptConditionDef,
};

pub const BASE_SCRIPT_SLOTS: usize = 4;
pub const MAX_BASE_SCRIPT_SLOTS: usize = 12;
pub const INSPIRATION_BONUS_SLOTS: usize = 2;
pub const SCRIPT_POLL_INTERVAL_SECS: f64 = 1.0;
pub const SCRIPT_CODE_PREFIX: &str = "G1E4S:";
pub const MAX_SCRIPT_CODE_BYTES: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogicOp {
    And,
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptRuleSlot {
    pub slot_idx: usize,
    pub name: String,
    pub enabled: bool,
    pub cond_a_id: String,
    pub cond_a_threshold: f64,
    pub logic_op: Option<LogicOp>,
    pub cond_b_id: Option<String>,
    pub cond_b_threshold: f64,
    pub action_id: String,
    pub cooldown_remaining_secs: f64,
    pub trigger_count: u64,
}

impl Default for ScriptRuleSlot {
    fn default() -> Self {
        Self {
            slot_idx: 0,
            name: "未命名规则".to_string(),
            enabled: false,
            cond_a_id: "cond_01".to_string(),
            cond_a_threshold: 80.0,
            logic_op: None,
            cond_b_id: None,
            cond_b_threshold: 0.0,
            action_id: "act_01".to_string(),
            cooldown_remaining_secs: 0.0,
            trigger_count: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptingState {
    pub master_enabled: bool,
    pub unlocked_slots: usize,
    pub inspiration_bonus_slots: bool,
    pub poll_accum_secs: f64,
    pub slots: Vec<ScriptRuleSlot>,
    pub total_triggers: u64,
    pub last_alert_message: Option<String>,
}

impl Default for ScriptingState {
    fn default() -> Self {
        Self {
            master_enabled: true,
            unlocked_slots: BASE_SCRIPT_SLOTS,
            inspiration_bonus_slots: false,
            poll_accum_secs: 0.0,
            slots: Vec::new(),
            total_triggers: 0,
            last_alert_message: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ScriptEvalContext {
    pub warehouse_fill_pct: f64,
    pub min_saturation_pct: f64,
    pub coal_stock: f64,
    pub boiler_pressure_pct: f64,
    pub boiler_overheat_risk_pct: f64,
    pub steam_bar_margin: f64,
    pub salt_lake_price_pct: f64,
    pub anvil_fort_price_pct: f64,
    pub silk_port_price_pct: f64,
    pub max_city_spread_pct: f64,
    pub all_caravans_idle: bool,
    pub guild_gold: f64,
    pub bank_demand_rate_pct: f64,
    pub any_term_matured: bool,
    pub loan_cleared: bool,
    pub citizen_morale_pct: f64,
    pub city_pollution: f64,
    pub civic_all_compliant: bool,
    pub is_winter: bool,
    pub focus_energy: f64,
    pub overclock_energy: f64,
    pub expedition_loss_pct: f64,
    pub expedition_stalled: bool,
    pub preview_legacy_points: f64,
    pub culture_points: f64,
    // Cross-era Era 5 futures telemetry
    pub futures_price_pct: f64,
    pub futures_insider_hint_dir: i8,
    pub futures_unrealized_pnl_pct: f64,
    pub futures_margin_ratio_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4ScriptingPanelDto {
    pub master_enabled: bool,
    pub unlocked_slots: usize,
    pub max_slots: usize,
    pub next_slot_cost: Option<f64>,
    pub total_triggers: u64,
    pub last_alert_message: Option<String>,
    pub exported_code: String,
    pub slots: Vec<ScriptRuleSlot>,
    pub conditions: Vec<E4ScriptConditionDef>,
    pub actions: Vec<E4ScriptActionDef>,
}

impl ScriptingState {
    pub fn max_slots(&self) -> usize {
        self.unlocked_slots
            + if self.inspiration_bonus_slots {
                INSPIRATION_BONUS_SLOTS
            } else {
                0
            }
    }

    pub fn next_slot_cost(&self) -> Option<f64> {
        if self.unlocked_slots >= MAX_BASE_SCRIPT_SLOTS {
            None
        } else {
            let step = (self.unlocked_slots.saturating_sub(3)) as f64;
            Some(25_000.0 * step * step)
        }
    }

    pub fn set_rule(
        &mut self,
        slot_idx: usize,
        name: String,
        enabled: bool,
        cond_a_id: String,
        cond_a_threshold: f64,
        logic_op: Option<LogicOp>,
        cond_b_id: Option<String>,
        cond_b_threshold: f64,
        action_id: String,
    ) -> Result<String, String> {
        if slot_idx >= self.max_slots() {
            return Err(format!(
                "脚本槽位 {} 尚未解锁（当前上限 {}）",
                slot_idx + 1,
                self.max_slots()
            ));
        }
        if !cond_a_threshold.is_finite() || !cond_b_threshold.is_finite() {
            return Err("脚本条件阈值必须为有限数值".to_string());
        }
        let conds = Self::all_conditions();
        let acts = Self::all_actions();
        if !conds.iter().any(|c| c.id == cond_a_id) {
            return Err(format!("未知条件原语：{cond_a_id}"));
        }
        if let Some(ref cb) = cond_b_id {
            if !conds.iter().any(|c| c.id == *cb) {
                return Err(format!("未知条件原语：{cb}"));
            }
        }
        if !acts.iter().any(|a| a.id == action_id) {
            return Err(format!("未知动作原语：{action_id}"));
        }
        let clean_name = if name.trim().is_empty() {
            format!("自动化脚本 #{}", slot_idx + 1)
        } else {
            name.trim().replace(['|', ';'], "_")
        };
        let rule = ScriptRuleSlot {
            slot_idx,
            name: clean_name.clone(),
            enabled,
            cond_a_id,
            cond_a_threshold,
            logic_op,
            cond_b_id,
            cond_b_threshold,
            action_id,
            cooldown_remaining_secs: 0.0,
            trigger_count: 0,
        };
        if let Some(existing) = self.slots.iter_mut().find(|s| s.slot_idx == slot_idx) {
            *existing = rule;
        } else {
            self.slots.push(rule);
            self.slots.sort_by_key(|s| s.slot_idx);
        }
        Ok(clean_name)
    }

    pub fn export_text_code(&self) -> String {
        let parts: Vec<String> = self
            .slots
            .iter()
            .map(|s| {
                let op_s = match s.logic_op {
                    Some(LogicOp::And) => "AND",
                    Some(LogicOp::Or) => "OR",
                    None => "",
                };
                let cb_s = s.cond_b_id.as_deref().unwrap_or("");
                format!(
                    "{}|{}|{}|{}|{}|{}|{}|{}|{}",
                    s.slot_idx,
                    if s.enabled { 1 } else { 0 },
                    s.name.replace(['|', ';'], "_"),
                    s.cond_a_id,
                    s.cond_a_threshold,
                    op_s,
                    cb_s,
                    s.cond_b_threshold,
                    s.action_id
                )
            })
            .collect();
        format!("{SCRIPT_CODE_PREFIX}{}", parts.join(";"))
    }

    pub fn import_text_code(&mut self, code: &str) -> Result<usize, String> {
        let trimmed = code.trim();
        if trimmed.len() > MAX_SCRIPT_CODE_BYTES {
            return Err(format!(
                "脚本码长度超过 {MAX_SCRIPT_CODE_BYTES} 字节上限"
            ));
        }
        let body = trimmed
            .strip_prefix(SCRIPT_CODE_PREFIX)
            .ok_or_else(|| format!("无效脚本码，需以 {SCRIPT_CODE_PREFIX} 开头"))?;
        if body.is_empty() {
            return Err("脚本码内容为空".to_string());
        }
        let conds = Self::all_conditions();
        let acts = Self::all_actions();
        let max_s = self.max_slots();
        let mut seen_slots = HashSet::new();
        let mut parsed_rules = Vec::new();
        for chunk in body.split(';').filter(|s| !s.is_empty()) {
            if parsed_rules.len() >= max_s {
                return Err(format!("脚本码规则数量超过当前上限 {max_s}"));
            }
            let cols: Vec<&str> = chunk.split('|').collect();
            if cols.len() != 9 {
                return Err("脚本码格式错误：字段数不为 9".to_string());
            }
            let slot_idx: usize = cols[0]
                .parse()
                .map_err(|_| "脚本码槽位编号无效".to_string())?;
            if slot_idx >= max_s {
                return Err(format!(
                    "脚本码包含槽位 {}，超出当前已解锁上限 {max_s}",
                    slot_idx + 1
                ));
            }
            if !seen_slots.insert(slot_idx) {
                return Err(format!("脚本码包含重复槽位：{}", slot_idx + 1));
            }
            let enabled = cols[1] == "1";
            let name = cols[2].to_string();
            let cond_a_id = cols[3].to_string();
            if !conds.iter().any(|c| c.id == cond_a_id) {
                return Err(format!("脚本码包含未知条件：{cond_a_id}"));
            }
            let cond_a_threshold: f64 = cols[4]
                .parse()
                .map_err(|_| "脚本码条件阈值 A 无效".to_string())?;
            if !cond_a_threshold.is_finite() {
                return Err("脚本码条件阈值 A 必须为有限数值".to_string());
            }
            let logic_op = match cols[5] {
                "AND" => Some(LogicOp::And),
                "OR" => Some(LogicOp::Or),
                "" => None,
                other => return Err(format!("脚本码逻辑运算符无效：{other}")),
            };
            let cond_b_id = if cols[6].is_empty() {
                None
            } else {
                let id = cols[6].to_string();
                if !conds.iter().any(|c| c.id == id) {
                    return Err(format!("脚本码包含未知条件 B：{id}"));
                }
                Some(id)
            };
            let cond_b_threshold: f64 = cols[7]
                .parse()
                .map_err(|_| "脚本码条件阈值 B 无效".to_string())?;
            if !cond_b_threshold.is_finite() {
                return Err("脚本码条件阈值 B 必须为有限数值".to_string());
            }
            let action_id = cols[8].to_string();
            if !acts.iter().any(|a| a.id == action_id) {
                return Err(format!("脚本码包含未知动作：{action_id}"));
            }
            parsed_rules.push(ScriptRuleSlot {
                slot_idx,
                name,
                enabled,
                cond_a_id,
                cond_a_threshold,
                logic_op,
                cond_b_id,
                cond_b_threshold,
                action_id,
                cooldown_remaining_secs: 0.0,
                trigger_count: 0,
            });
        }
        let count = parsed_rules.len();
        self.slots = parsed_rules;
        self.slots.sort_by_key(|s| s.slot_idx);
        Ok(count)
    }

    pub fn eval_condition(cond_id: &str, threshold: f64, ctx: &ScriptEvalContext) -> bool {
        match cond_id {
            "cond_01" => ctx.warehouse_fill_pct >= threshold,
            "cond_02" => ctx.warehouse_fill_pct <= threshold,
            "cond_03" => ctx.min_saturation_pct <= threshold,
            "cond_04" => ctx.coal_stock >= threshold,
            "cond_05" => ctx.coal_stock <= threshold,
            "cond_06" => ctx.boiler_pressure_pct >= threshold,
            "cond_07" => ctx.boiler_pressure_pct <= threshold,
            "cond_08" => ctx.boiler_overheat_risk_pct >= threshold,
            "cond_09" => ctx.steam_bar_margin >= threshold,
            "cond_10" => ctx.steam_bar_margin <= threshold,
            "cond_11" => ctx.salt_lake_price_pct <= threshold,
            "cond_12" => ctx.anvil_fort_price_pct >= threshold,
            "cond_13" => ctx.silk_port_price_pct >= threshold,
            "cond_14" => ctx.max_city_spread_pct >= threshold,
            "cond_15" => ctx.all_caravans_idle,
            "cond_16" => ctx.guild_gold >= threshold,
            "cond_17" => ctx.bank_demand_rate_pct >= threshold,
            "cond_18" => ctx.any_term_matured,
            "cond_19" => ctx.loan_cleared,
            "cond_20" => ctx.citizen_morale_pct >= threshold,
            "cond_21" => ctx.citizen_morale_pct <= threshold,
            "cond_22" => ctx.city_pollution >= threshold,
            "cond_23" => ctx.civic_all_compliant,
            "cond_24" => ctx.is_winter,
            "cond_25" => ctx.focus_energy >= threshold,
            "cond_26" => ctx.overclock_energy >= threshold,
            "cond_27" => ctx.expedition_loss_pct >= threshold,
            "cond_28" => ctx.expedition_stalled,
            "cond_29" => ctx.preview_legacy_points >= threshold,
            "cond_30" => ctx.culture_points >= threshold,
            "cond_e5_futures_price_low" => ctx.futures_price_pct <= threshold,
            "cond_e5_futures_price_high" => ctx.futures_price_pct >= threshold,
            "cond_e5_insider_bullish" => ctx.futures_insider_hint_dir > 0,
            "cond_e5_insider_bearish" => ctx.futures_insider_hint_dir < 0,
            "cond_e5_futures_pnl_above" => ctx.futures_unrealized_pnl_pct >= threshold,
            "cond_e5_futures_margin_below" => ctx.futures_margin_ratio_pct <= threshold,
            _ => false,
        }
    }

    pub fn all_conditions() -> Vec<E4ScriptConditionDef> {
        let mut list = scripting_prestige_catalog().conditions.clone();
        list.extend([
            E4ScriptConditionDef {
                id: "cond_e5_futures_price_low".into(),
                name: "E5 期货现价百分位 ≤ 阈值%".into(),
                category: "era5_futures".into(),
                value_unit: "%".into(),
            },
            E4ScriptConditionDef {
                id: "cond_e5_futures_price_high".into(),
                name: "E5 期货现价百分位 ≥ 阈值%".into(),
                category: "era5_futures".into(),
                value_unit: "%".into(),
            },
            E4ScriptConditionDef {
                id: "cond_e5_insider_bullish".into(),
                name: "E5 内幕方向提示看涨".into(),
                category: "era5_futures".into(),
                value_unit: "".into(),
            },
            E4ScriptConditionDef {
                id: "cond_e5_insider_bearish".into(),
                name: "E5 内幕方向提示看跌".into(),
                category: "era5_futures".into(),
                value_unit: "".into(),
            },
            E4ScriptConditionDef {
                id: "cond_e5_futures_pnl_above".into(),
                name: "E5 期货在途盈亏率 ≥ 阈值%".into(),
                category: "era5_futures".into(),
                value_unit: "%".into(),
            },
            E4ScriptConditionDef {
                id: "cond_e5_futures_margin_below".into(),
                name: "E5 期货保证金占比 ≤ 阈值%".into(),
                category: "era5_futures".into(),
                value_unit: "%".into(),
            },
        ]);
        list
    }

    pub fn all_actions() -> Vec<E4ScriptActionDef> {
        let mut list = scripting_prestige_catalog().actions.clone();
        list.extend([
            E4ScriptActionDef {
                id: "act_e5_futures_open_long".into(),
                name: "E5 期货按脚本开多（10% 仓位）".into(),
                category: "era5_futures".into(),
                cooldown_secs: 60,
            },
            E4ScriptActionDef {
                id: "act_e5_futures_open_short".into(),
                name: "E5 期货按脚本开空（10% 仓位）".into(),
                category: "era5_futures".into(),
                cooldown_secs: 60,
            },
            E4ScriptActionDef {
                id: "act_e5_futures_take_profit".into(),
                name: "E5 期货盈利持仓自动止盈平仓".into(),
                category: "era5_futures".into(),
                cooldown_secs: 30,
            },
        ]);
        list
    }

    pub fn evaluate_and_collect_actions(
        &mut self,
        dt_secs: f64,
        ctx: &ScriptEvalContext,
    ) -> Vec<String> {
        if !self.master_enabled || dt_secs <= 0.0 {
            return Vec::new();
        }
        for s in &mut self.slots {
            if s.cooldown_remaining_secs > 0.0 {
                s.cooldown_remaining_secs = (s.cooldown_remaining_secs - dt_secs).max(0.0);
            }
        }
        self.poll_accum_secs += dt_secs;
        if self.poll_accum_secs < SCRIPT_POLL_INTERVAL_SECS {
            return Vec::new();
        }
        self.poll_accum_secs %= SCRIPT_POLL_INTERVAL_SECS;

        let acts = Self::all_actions();
        let mut triggered = Vec::new();
        for s in &mut self.slots {
            if !s.enabled || s.cooldown_remaining_secs > 0.0 {
                continue;
            }
            let cond_a = Self::eval_condition(&s.cond_a_id, s.cond_a_threshold, ctx);
            let matched = match (&s.logic_op, &s.cond_b_id) {
                (Some(LogicOp::And), Some(cb)) => {
                    cond_a && Self::eval_condition(cb, s.cond_b_threshold, ctx)
                }
                (Some(LogicOp::Or), Some(cb)) => {
                    cond_a || Self::eval_condition(cb, s.cond_b_threshold, ctx)
                }
                _ => cond_a,
            };
            if matched {
                let cd = acts
                    .iter()
                    .find(|a| a.id == s.action_id)
                    .map(|a| a.cooldown_secs.max(10) as f64)
                    .unwrap_or(30.0);
                s.cooldown_remaining_secs = cd;
                s.trigger_count += 1;
                self.total_triggers += 1;
                triggered.push(s.action_id.clone());
            }
        }
        triggered
    }

    pub fn panel_dto(&self) -> Era4ScriptingPanelDto {
        Era4ScriptingPanelDto {
            master_enabled: self.master_enabled,
            unlocked_slots: self.unlocked_slots,
            max_slots: self.max_slots(),
            next_slot_cost: self.next_slot_cost(),
            total_triggers: self.total_triggers,
            last_alert_message: self.last_alert_message.clone(),
            exported_code: self.export_text_code(),
            slots: self.slots.clone(),
            conditions: Self::all_conditions(),
            actions: Self::all_actions(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e4_script_import_dedup_and_finite_guard() {
        let mut s = ScriptingState::default();

        // 1. set_rule rejects NaN/Inf
        assert!(s
            .set_rule(
                0,
                "bad".into(),
                true,
                "cond_01".into(),
                f64::NAN,
                None,
                None,
                0.0,
                "act_01".into()
            )
            .is_err());
        assert!(s
            .set_rule(
                0,
                "bad".into(),
                true,
                "cond_01".into(),
                50.0,
                None,
                None,
                f64::INFINITY,
                "act_01".into()
            )
            .is_err());

        // 2. Duplicate slot_idx in import_text_code is rejected
        let dup_code = "G1E4S:0|1|r1|cond_01|50|||0|act_01;0|1|r2|cond_01|60|||0|act_01";
        assert!(s.import_text_code(dup_code).is_err());

        // 3. NaN / inf thresholds in import_text_code are rejected
        let nan_code = "G1E4S:0|1|r1|cond_01|NaN|||0|act_01";
        assert!(s.import_text_code(nan_code).is_err());
        let inf_code = "G1E4S:0|1|r1|cond_01|50|||inf|act_01";
        assert!(s.import_text_code(inf_code).is_err());

        // 4. Oversized (> 8192 bytes) script code is rejected
        let big_name = "a".repeat(8200);
        let big_code = format!("G1E4S:0|1|{big_name}|cond_01|50|||0|act_01");
        assert!(s.import_text_code(&big_code).is_err());

        // 5. Valid script code imports cleanly and preserves order
        let valid_code = "G1E4S:1|1|r2|cond_01|70|||0|act_01;0|1|r1|cond_01|50|||0|act_01";
        assert_eq!(s.import_text_code(valid_code).unwrap(), 2);
        assert_eq!(s.slots.len(), 2);
        assert_eq!(s.slots[0].slot_idx, 0);
        assert_eq!(s.slots[1].slot_idx, 1);
    }

    #[test]
    fn e4_script_era5_futures_primitives_evaluate_and_trigger() {
        let mut s = ScriptingState::default();
        s.set_rule(
            0,
            "E5 Bullish Long".into(),
            true,
            "cond_e5_futures_price_low".into(),
            90.0,
            Some(LogicOp::And),
            Some("cond_e5_insider_bullish".into()),
            0.0,
            "act_e5_futures_open_long".into(),
        )
        .unwrap();
        s.set_rule(
            1,
            "E5 Take Profit".into(),
            true,
            "cond_e5_futures_pnl_above".into(),
            20.0,
            None,
            None,
            0.0,
            "act_e5_futures_take_profit".into(),
        )
        .unwrap();

        let ctx = ScriptEvalContext {
            futures_price_pct: 85.0,
            futures_insider_hint_dir: 1,
            futures_unrealized_pnl_pct: 25.0,
            futures_margin_ratio_pct: 5.0,
            ..Default::default()
        };
        let acts = s.evaluate_and_collect_actions(1.0, &ctx);
        assert_eq!(acts.len(), 2);
        assert!(acts.contains(&"act_e5_futures_open_long".to_string()));
        assert!(acts.contains(&"act_e5_futures_take_profit".to_string()));
    }
}
