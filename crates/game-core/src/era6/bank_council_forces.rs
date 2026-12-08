use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::central_bank_council_forces_catalog;

pub const SLUGGISH_THRESHOLD_PCT: u32 = 60;
pub const AUTO_LOCK_RESERVE_QTY: u64 = 5;
pub const DERIVATIVE_QUOTE_INTERVAL_SECS: f64 = 60.0;
pub const DERIVATIVE_FEE_RATE: f64 = 0.004;
pub const MAX_OPEN_DERIVATIVES: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Era6GoodMeta {
    pub name: String,
    pub category: String,
    pub base_price_credits: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DerivativePosition {
    pub id: u64,
    pub derivative_id: String,
    pub is_long: bool,
    pub leverage: u8,
    pub margin_credits: f64,
    pub entry_price: f64,
    pub take_profit_pct: Option<f64>,
    pub stop_loss_pct: Option<f64>,
    pub opened_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DerivativeQuantRule {
    pub enabled: bool,
    pub derivative_id: String,
    pub buy_below_pct: f64,
    pub sell_above_pct: f64,
    pub margin_per_trade: f64,
    pub leverage: u8,
    pub margin_pct_of_credits: Option<f64>,
}

impl Default for DerivativeQuantRule {
    fn default() -> Self {
        Self {
            enabled: false,
            derivative_id: "deriv_nasdaq_tech".to_string(),
            buy_below_pct: 96.0,
            sell_above_pct: 106.0,
            margin_per_trade: 2_000.0,
            leverage: 3,
            margin_pct_of_credits: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CentralBankWarehouseState {
    pub auto_lock_materials: bool,
    pub goods: HashMap<String, u64>,
    pub good_meta: HashMap<String, Era6GoodMeta>,
    pub saturation_by_good: HashMap<String, u32>,
    pub base_interest_rate_pct: f64,
    pub current_cycle_idx: usize,
    pub cycle_timer_secs: f64,
    pub quote_timer_secs: f64,
    pub quote_epoch: u64,
    pub prices: HashMap<String, f64>,
    pub price_history: HashMap<String, Vec<f64>>,
    pub next_position_id: u64,
    pub positions: Vec<DerivativePosition>,
    pub quant_rule: DerivativeQuantRule,
    pub profitable_closes: u64,
    pub total_closes: u64,
    pub realized_net_profit: f64,
}

impl Default for CentralBankWarehouseState {
    fn default() -> Self {
        Self {
            auto_lock_materials: true,
            goods: HashMap::new(),
            good_meta: HashMap::new(),
            saturation_by_good: HashMap::new(),
            base_interest_rate_pct: 2.5,
            current_cycle_idx: 0,
            cycle_timer_secs: 0.0,
            quote_timer_secs: 0.0,
            quote_epoch: 1,
            prices: HashMap::new(),
            price_history: HashMap::new(),
            next_position_id: 1,
            positions: Vec::new(),
            quant_rule: DerivativeQuantRule::default(),
            profitable_closes: 0,
            total_closes: 0,
            realized_net_profit: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct BankTickSettlement {
    pub compound_credits_earned: f64,
    pub principal_return_total: f64,
    pub net_profit_total: f64,
    pub quant_opened_debit: f64,
    pub auto_closed_count: u64,
    pub cycle_rotated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6WarehouseItemDto {
    pub item_id: String,
    pub name: String,
    pub category: String,
    pub quantity: u64,
    pub unit_price_credits: f64,
    pub saturation_pct: u32,
    pub sluggish: bool,
    pub locked_qty: u64,
    pub sellable_qty: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6DerivativeDto {
    pub id: String,
    pub name: String,
    pub current_price: f64,
    pub base_price: f64,
    pub max_leverage: u8,
    pub cycle_affinity: String,
    pub price_history: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6DerivativePositionDto {
    pub id: u64,
    pub derivative_id: String,
    pub derivative_name: String,
    pub is_long: bool,
    pub leverage: u8,
    pub margin_credits: f64,
    pub entry_price: f64,
    pub current_price: f64,
    pub unrealized_pnl: f64,
    pub take_profit_pct: Option<f64>,
    pub stop_loss_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6CentralBankWarehousePanelDto {
    pub auto_lock_materials: bool,
    pub warehouse_items: Vec<Era6WarehouseItemDto>,
    pub total_overflow_value_credits: f64,
    pub base_interest_rate_pct: f64,
    pub build_speed_multiplier: f64,
    pub compound_rate_pct_per_min: f64,
    pub current_cycle_id: String,
    pub current_cycle_name: String,
    pub cycle_remaining_secs: u32,
    pub derivatives: Vec<Era6DerivativeDto>,
    pub positions: Vec<Era6DerivativePositionDto>,
    pub quant_rule: DerivativeQuantRule,
    pub profitable_closes: u64,
    pub total_closes: u64,
    pub realized_net_profit: f64,
    pub commerce_blocked_by_challenge: bool,
}

impl CentralBankWarehouseState {
    pub fn ensure_initialized(&mut self) {
        let cat = central_bank_council_forces_catalog();
        for d in &cat.derivatives {
            self.prices.entry(d.id.clone()).or_insert(d.base_price);
            self.price_history
                .entry(d.id.clone())
                .or_insert_with(|| vec![d.base_price]);
        }
        if self.current_cycle_idx >= cat.economic_cycles.len() {
            self.current_cycle_idx = 0;
        }
    }

    pub fn add_good(
        &mut self,
        item_id: &str,
        name: &str,
        category: &str,
        base_price_credits: f64,
        qty: u64,
    ) {
        if qty == 0 {
            return;
        }
        *self.goods.entry(item_id.to_string()).or_insert(0) += qty;
        self.good_meta.insert(
            item_id.to_string(),
            Era6GoodMeta {
                name: name.to_string(),
                category: category.to_string(),
                base_price_credits,
            },
        );
        self.saturation_by_good
            .entry(item_id.to_string())
            .or_insert(100);
    }

    pub fn set_base_interest_rate(&mut self, rate_pct: f64) -> Result<f64, String> {
        let spec = &central_bank_council_forces_catalog().central_bank_spec;
        if !rate_pct.is_finite() {
            return Err("利率数值无效".to_string());
        }
        let clamped = rate_pct.clamp(spec.min_rate_pct, spec.max_rate_pct);
        let stepped = (clamped / spec.step_pct).round() * spec.step_pct;
        self.base_interest_rate_pct = stepped;
        Ok(stepped)
    }

    pub fn current_cycle(&self) -> &super::catalog::E6EconomicCycleDef {
        let cat = central_bank_council_forces_catalog();
        &cat.economic_cycles[self.current_cycle_idx % cat.economic_cycles.len()]
    }

    pub fn build_speed_multiplier(&self) -> f64 {
        let spec = &central_bank_council_forces_catalog().central_bank_spec;
        let cycle_mult = self.current_cycle().build_speed_mult;
        let low_rate_bonus = if self.base_interest_rate_pct < 5.0 {
            (5.0 - self.base_interest_rate_pct) * spec.low_rate_build_speed_bonus_per_pct
        } else {
            0.0
        };
        (1.0 + low_rate_bonus) * cycle_mult
    }

    pub fn compound_per_sec(
        &self,
        current_credits: f64,
        last_credits_rate_per_sec: f64,
        challenge_no_commerce: bool,
    ) -> f64 {
        if challenge_no_commerce || current_credits <= 0.0 || self.base_interest_rate_pct <= 2.0 {
            return 0.0;
        }
        let spec = &central_bank_council_forces_catalog().central_bank_spec;
        let effective_pct = self.base_interest_rate_pct - 2.0;
        // Anchor compound principal to max(30 minutes of real entity production, 10_000) so idle interest never outscales real economy
        let entity_anchor_cap = (last_credits_rate_per_sec.max(0.0) * 1_800.0).max(10_000.0);
        let base_cap = current_credits.min(entity_anchor_cap).min(1e12);
        (base_cap * effective_pct * spec.high_rate_treasury_compound_per_pct) / 60.0
    }

    pub fn warehouse_items(&self, category_filter: Option<&str>) -> Vec<Era6WarehouseItemDto> {
        let mut out = Vec::new();
        for (item_id, &qty) in &self.goods {
            if qty == 0 {
                continue;
            }
            let meta = self.good_meta.get(item_id);
            let category = meta
                .map(|m| m.category.clone())
                .unwrap_or_else(|| "general".to_string());
            if let Some(filter) = category_filter {
                if !filter.is_empty() && filter != "all" && category != filter {
                    continue;
                }
            }
            let name = meta
                .map(|m| m.name.clone())
                .unwrap_or_else(|| item_id.clone());
            let base_price = meta.map(|m| m.base_price_credits).unwrap_or(500.0);
            let sat = self
                .saturation_by_good
                .get(item_id)
                .copied()
                .unwrap_or(100)
                .clamp(30, 100);
            let sluggish = sat <= SLUGGISH_THRESHOLD_PCT;
            let locked_qty = if self.auto_lock_materials {
                qty.min(AUTO_LOCK_RESERVE_QTY)
            } else {
                0
            };
            let sellable_qty = if sluggish {
                0
            } else {
                qty.saturating_sub(locked_qty)
            };
            let unit_price_credits = (base_price * (sat as f64) / 100.0).max(1.0);
            out.push(Era6WarehouseItemDto {
                item_id: item_id.clone(),
                name,
                category,
                quantity: qty,
                unit_price_credits,
                saturation_pct: sat,
                sluggish,
                locked_qty,
                sellable_qty,
            });
        }
        out.sort_by(|a, b| a.item_id.cmp(&b.item_id));
        out
    }

    pub fn sell_all_overflow(
        &mut self,
        challenge_no_commerce: bool,
    ) -> Result<(f64, u64), String> {
        if challenge_no_commerce {
            return Err("【无商孤岛】挑战生效中：已禁用全球大仓贸易出售".to_string());
        }
        let items = self.warehouse_items(None);
        let mut total_credits = 0.0;
        let mut total_sold = 0_u64;
        for item in items {
            if item.sellable_qty == 0 {
                continue;
            }
            total_credits += (item.sellable_qty as f64) * item.unit_price_credits;
            total_sold += item.sellable_qty;
            if let Some(q) = self.goods.get_mut(&item.item_id) {
                *q = q.saturating_sub(item.sellable_qty);
            }
            let sat = self
                .saturation_by_good
                .entry(item.item_id.clone())
                .or_insert(100);
            let drop = ((item.sellable_qty / 5).max(2) as u32).min(20);
            *sat = sat.saturating_sub(drop).max(30);
        }
        if total_sold == 0 {
            return Err("暂无非滞销可售溢出品".to_string());
        }
        // Variety sale recovers saturation on other goods slightly
        for sat in self.saturation_by_good.values_mut() {
            if *sat < 100 {
                *sat = (*sat + 4).min(100);
            }
        }
        Ok((total_credits, total_sold))
    }

    pub fn open_derivative(
        &mut self,
        derivative_id: &str,
        is_long: bool,
        leverage: u8,
        margin_credits: f64,
        take_profit_pct: Option<f64>,
        stop_loss_pct: Option<f64>,
        current_credits: f64,
        challenge_no_commerce: bool,
    ) -> Result<(u64, f64), String> {
        if challenge_no_commerce {
            return Err("【无商孤岛】挑战生效中：已禁用外汇/股指衍生品交易".to_string());
        }
        self.ensure_initialized();
        if self.positions.len() >= MAX_OPEN_DERIVATIVES {
            return Err(format!(
                "外汇/股指衍生品并发持仓已达上限（最多 {MAX_OPEN_DERIVATIVES} 笔）"
            ));
        }
        if let Some(tp) = take_profit_pct {
            if !tp.is_finite() || !(1.0..=1000.0).contains(&tp) {
                return Err("止盈百分比须在 1.0%–1000.0% 之间".to_string());
            }
        }
        if let Some(sl) = stop_loss_pct {
            if !sl.is_finite() || !(1.0..=90.0).contains(&sl) {
                return Err("止损百分比须在 1.0%–90.0% 之间".to_string());
            }
        }
        let cat = central_bank_council_forces_catalog();
        let def = cat
            .derivatives
            .iter()
            .find(|d| d.id == derivative_id)
            .ok_or_else(|| format!("未知衍生品合约：{derivative_id}"))?;
        if leverage == 0 || leverage > def.max_leverage {
            return Err(format!(
                "「{}」杠杆范围 1x–{}x",
                def.name, def.max_leverage
            ));
        }
        if !margin_credits.is_finite() || margin_credits < 100.0 {
            return Err("衍生品保证金至少 100 信用点".to_string());
        }
        if current_credits + 1e-6 < margin_credits {
            return Err(format!("全球信用点不足，开仓需要 {margin_credits:.0} 信用点"));
        }
        let entry_price = self
            .prices
            .get(derivative_id)
            .copied()
            .unwrap_or(def.base_price);
        let id = self.next_position_id;
        self.next_position_id += 1;
        self.positions.push(DerivativePosition {
            id,
            derivative_id: derivative_id.to_string(),
            is_long,
            leverage,
            margin_credits,
            entry_price,
            take_profit_pct,
            stop_loss_pct,
            opened_epoch: self.quote_epoch,
        });
        Ok((id, margin_credits))
    }

    fn compute_position_pnl(&self, pos: &DerivativePosition) -> f64 {
        let cur = self
            .prices
            .get(&pos.derivative_id)
            .copied()
            .unwrap_or(pos.entry_price);
        let pct_move = if pos.entry_price > 0.0 {
            (cur - pos.entry_price) / pos.entry_price
        } else {
            0.0
        };
        let signed = if pos.is_long { pct_move } else { -pct_move };
        let gross = pos.margin_credits * (pos.leverage as f64) * signed;
        let fee = pos.margin_credits * (pos.leverage as f64) * DERIVATIVE_FEE_RATE;
        (gross - fee).max(-pos.margin_credits)
    }

    pub fn close_derivative(&mut self, position_id: u64) -> Result<(f64, f64, bool), String> {
        let idx = self
            .positions
            .iter()
            .position(|p| p.id == position_id)
            .ok_or_else(|| format!("未找到衍生品持仓 #{position_id}"))?;
        let pos = self.positions.remove(idx);
        let pnl = self.compute_position_pnl(&pos);
        self.total_closes += 1;
        self.realized_net_profit += pnl;
        let is_profitable = pnl > 0.0;
        if is_profitable {
            self.profitable_closes += 1;
        }
        let principal_return = if pnl >= 0.0 {
            pos.margin_credits
        } else {
            (pos.margin_credits + pnl).max(0.0)
        };
        let net_profit = pnl.max(0.0);
        Ok((principal_return, net_profit, is_profitable))
    }

    pub fn set_quant_rule(&mut self, mut rule: DerivativeQuantRule) -> Result<(), String> {
        let cat = central_bank_council_forces_catalog();
        let def = cat
            .derivatives
            .iter()
            .find(|d| d.id == rule.derivative_id)
            .ok_or_else(|| format!("未知量化合约：{}", rule.derivative_id))?;
        if rule.leverage == 0 || rule.leverage > def.max_leverage {
            return Err(format!("量化杠杆范围 1x–{}x", def.max_leverage));
        }
        if let Some(pct) = rule.margin_pct_of_credits {
            rule.margin_pct_of_credits = Some(pct.clamp(0.1, 5.0));
        }
        self.quant_rule = rule;
        Ok(())
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        current_credits: f64,
        flops_reserve: f64,
        challenge_no_commerce: bool,
    ) -> BankTickSettlement {
        self.advance_with_rate(dt_secs, current_credits, 0.0, flops_reserve, challenge_no_commerce)
    }

    pub fn advance_with_rate(
        &mut self,
        dt_secs: f64,
        current_credits: f64,
        last_credits_rate_per_sec: f64,
        flops_reserve: f64,
        challenge_no_commerce: bool,
    ) -> BankTickSettlement {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return BankTickSettlement::default();
        }
        self.ensure_initialized();
        let cat = central_bank_council_forces_catalog();
        let mut out = BankTickSettlement::default();

        // Compound interest anchored to entity production rate
        out.compound_credits_earned = self.compound_per_sec(
            current_credits,
            last_credits_rate_per_sec,
            challenge_no_commerce,
        ) * dt_secs;

        // Economic cycle rotation
        let cycle_dur = self.current_cycle().duration_secs.max(60) as f64;
        self.cycle_timer_secs += dt_secs;
        while self.cycle_timer_secs >= cycle_dur {
            self.cycle_timer_secs -= cycle_dur;
            self.current_cycle_idx = (self.current_cycle_idx + 1) % cat.economic_cycles.len();
            out.cycle_rotated = true;
            // Cycle shift slightly restores warehouse saturation
            for sat in self.saturation_by_good.values_mut() {
                *sat = (*sat + 12).min(100);
            }
        }

        // Derivative quote ticks + per-epoch TP/SL/liquidation & quant execution
        self.quote_timer_secs += dt_secs;
        let quote_ticks = (self.quote_timer_secs / DERIVATIVE_QUOTE_INTERVAL_SECS).floor() as u64;
        if quote_ticks > 0 {
            self.quote_timer_secs -= (quote_ticks as f64) * DERIVATIVE_QUOTE_INTERVAL_SECS;
            let cycle = self.current_cycle().clone();
            let mut available_credits = (current_credits + out.compound_credits_earned).max(0.0);
            for _ in 0..quote_ticks {
                self.quote_epoch += 1;
                for (d_idx, def) in cat.derivatives.iter().enumerate() {
                    let cur = self.prices.get(&def.id).copied().unwrap_or(def.base_price);
                    let wave = ((self.quote_epoch as f64) * 0.75 + (d_idx as f64) * 1.1).sin();
                    // Deterministic pseudo-random noise seeded by quote_epoch & derivative index (breaks pure sine arbitrage)
                    let mut h = self
                        .quote_epoch
                        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        .wrapping_add((d_idx as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
                    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                    h ^= h >> 31;
                    let noise = ((h as f64) / (u64::MAX as f64)) * 2.0 - 1.0;
                    let affinity_boost = if def.cycle_affinity == cycle.id {
                        cycle.drift_pct * 0.35
                    } else {
                        cycle.drift_pct * 0.1
                    };
                    let pct_change = ((wave * 0.65 + noise * 0.35) * def.volatility * 0.25
                        + affinity_boost * 0.15)
                        .clamp(-0.18, 0.18);
                    let next_p = (cur * (1.0 + pct_change)).clamp(def.base_price * 0.4, def.base_price * 3.0);
                    self.prices.insert(def.id.clone(), next_p);
                    let hist = self.price_history.entry(def.id.clone()).or_default();
                    hist.push(next_p);
                    if hist.len() > 24 {
                        hist.remove(0);
                    }
                }

                // Per-epoch auto take-profit / stop-loss / liquidation
                let mut to_close = Vec::new();
                for pos in &self.positions {
                    let pnl = self.compute_position_pnl(pos);
                    let roi_pct = if pos.margin_credits > 0.0 {
                        (pnl / pos.margin_credits) * 100.0
                    } else {
                        0.0
                    };
                    let hit_tp = pos.take_profit_pct.is_some_and(|tp| roi_pct >= tp);
                    let hit_sl = pos.stop_loss_pct.is_some_and(|sl| roi_pct <= -sl.abs());
                    let liquidated = roi_pct <= -100.0 + 1e-6;
                    if hit_tp || hit_sl || liquidated {
                        to_close.push(pos.id);
                    }
                }
                for id in to_close {
                    if let Ok((principal, net, _)) = self.close_derivative(id) {
                        out.principal_return_total += principal;
                        out.net_profit_total += net;
                        out.auto_closed_count += 1;
                        available_credits += principal + net;
                    }
                }

                // Per-epoch high-frequency quant (requires FLOPS >= 500 & !no_commerce)
                if self.quant_rule.enabled && !challenge_no_commerce && flops_reserve >= 500.0 {
                    let rule = self.quant_rule.clone();
                    if let Some(def) = cat.derivatives.iter().find(|d| d.id == rule.derivative_id) {
                        let cur = self.prices.get(&def.id).copied().unwrap_or(def.base_price);
                        let ratio_pct = (cur / def.base_price) * 100.0;
                        let effective_margin = match rule.margin_pct_of_credits {
                            Some(pct) => (available_credits * (pct.clamp(0.0, 5.0) / 100.0)).max(1.0),
                            None => rule.margin_per_trade,
                        };
                        let stop_loss_pct = if rule.margin_pct_of_credits.is_some() {
                            Some(10.0_f64.min(15.0))
                        } else {
                            Some(10.0)
                        };
                        if ratio_pct <= rule.buy_below_pct
                            && self.positions.len() < 4
                            && available_credits >= effective_margin
                        {
                            if let Ok((_, debit)) = self.open_derivative(
                                &rule.derivative_id,
                                true,
                                rule.leverage,
                                effective_margin,
                                Some(12.0),
                                stop_loss_pct,
                                available_credits,
                                challenge_no_commerce,
                            ) {
                                out.quant_opened_debit += debit;
                                available_credits = (available_credits - debit).max(0.0);
                            }
                        } else if ratio_pct >= rule.sell_above_pct {
                            let close_ids: Vec<u64> = self
                                .positions
                                .iter()
                                .filter(|p| p.derivative_id == rule.derivative_id && p.is_long)
                                .map(|p| p.id)
                                .collect();
                            for id in close_ids {
                                if let Ok((principal, net, _)) = self.close_derivative(id) {
                                    out.principal_return_total += principal;
                                    out.net_profit_total += net;
                                    out.auto_closed_count += 1;
                                    available_credits += principal + net;
                                }
                            }
                        }
                    }
                }
            }
        }

        out
    }

    pub fn panel_dto(
        &self,
        category_filter: Option<&str>,
        current_credits: f64,
        challenge_no_commerce: bool,
    ) -> Era6CentralBankWarehousePanelDto {
        self.panel_dto_with_rate(category_filter, current_credits, 0.0, challenge_no_commerce)
    }

    pub fn panel_dto_with_rate(
        &self,
        category_filter: Option<&str>,
        current_credits: f64,
        last_credits_rate_per_sec: f64,
        challenge_no_commerce: bool,
    ) -> Era6CentralBankWarehousePanelDto {
        let cat = central_bank_council_forces_catalog();
        let items = self.warehouse_items(category_filter);
        let overflow_val: f64 = items
            .iter()
            .map(|i| (i.sellable_qty as f64) * i.unit_price_credits)
            .sum();
        let cycle = self.current_cycle();
        let cycle_remaining = (cycle.duration_secs as f64 - self.cycle_timer_secs)
            .max(0.0)
            .round() as u32;

        let derivatives = cat
            .derivatives
            .iter()
            .map(|d| Era6DerivativeDto {
                id: d.id.clone(),
                name: d.name.clone(),
                current_price: self.prices.get(&d.id).copied().unwrap_or(d.base_price),
                base_price: d.base_price,
                max_leverage: d.max_leverage,
                cycle_affinity: d.cycle_affinity.clone(),
                price_history: self.price_history.get(&d.id).cloned().unwrap_or_default(),
            })
            .collect();

        let positions = self
            .positions
            .iter()
            .map(|p| {
                let name = cat
                    .derivatives
                    .iter()
                    .find(|d| d.id == p.derivative_id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| p.derivative_id.clone());
                let cur = self
                    .prices
                    .get(&p.derivative_id)
                    .copied()
                    .unwrap_or(p.entry_price);
                Era6DerivativePositionDto {
                    id: p.id,
                    derivative_id: p.derivative_id.clone(),
                    derivative_name: name,
                    is_long: p.is_long,
                    leverage: p.leverage,
                    margin_credits: p.margin_credits,
                    entry_price: p.entry_price,
                    current_price: cur,
                    unrealized_pnl: self.compute_position_pnl(p),
                    take_profit_pct: p.take_profit_pct,
                    stop_loss_pct: p.stop_loss_pct,
                }
            })
            .collect();

        let compound_per_sec = self.compound_per_sec(
            current_credits,
            last_credits_rate_per_sec,
            challenge_no_commerce,
        );
        let compound_pct_per_min = if current_credits > 0.0 {
            (compound_per_sec * 60.0 / current_credits) * 100.0
        } else {
            0.0
        };

        Era6CentralBankWarehousePanelDto {
            auto_lock_materials: self.auto_lock_materials,
            warehouse_items: items,
            total_overflow_value_credits: overflow_val,
            base_interest_rate_pct: self.base_interest_rate_pct,
            build_speed_multiplier: self.build_speed_multiplier(),
            compound_rate_pct_per_min: compound_pct_per_min,
            current_cycle_id: cycle.id.clone(),
            current_cycle_name: cycle.name.clone(),
            cycle_remaining_secs: cycle_remaining,
            derivatives,
            positions,
            quant_rule: self.quant_rule.clone(),
            profitable_closes: self.profitable_closes,
            total_closes: self.total_closes,
            realized_net_profit: self.realized_net_profit,
            commerce_blocked_by_challenge: challenge_no_commerce,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CouncilForcesState {
    pub unlocked_covenant_ids: Vec<String>,
    pub active_covenant_ids: Vec<String>,
    pub covenant_slots_expanded: bool,
    pub unit_counts: HashMap<String, u32>,
    pub expedition_push_enabled: bool,
    pub expedition_progress_secs: f64,
    pub max_stage_cleared: u32,
    pub pending_reward_credits: f64,
    pub has_multiverse_full_coords: bool,
    pub last_battle_retreated: bool,
}

impl Default for CouncilForcesState {
    fn default() -> Self {
        Self {
            unlocked_covenant_ids: Vec::new(),
            active_covenant_ids: Vec::new(),
            covenant_slots_expanded: false,
            unit_counts: HashMap::new(),
            expedition_push_enabled: false,
            expedition_progress_secs: 0.0,
            max_stage_cleared: 0,
            pending_reward_credits: 0.0,
            has_multiverse_full_coords: false,
            last_battle_retreated: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CouncilForcesTickResult {
    pub stages_cleared: u32,
    pub newly_dropped_coords: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6CovenantViewDto {
    pub id: String,
    pub name: String,
    pub category: String,
    pub soft_power_cost: f64,
    pub credits_cost: f64,
    pub bonus_key: String,
    pub bonus_val: f64,
    pub unlocked: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6DefenseUnitViewDto {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub count: u32,
    pub cost_credits: f64,
    pub attack: u64,
    pub defense: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era6CouncilExpeditionPanelDto {
    pub covenant_slots_max: u8,
    pub active_covenants_count: usize,
    pub unlocked_covenants_count: usize,
    pub covenants: Vec<Era6CovenantViewDto>,
    pub units: Vec<Era6DefenseUnitViewDto>,
    pub total_combat_power: u64,
    pub orbital_strike_active: bool,
    pub expedition_push_enabled: bool,
    pub max_stage_cleared: u32,
    pub total_stages: u32,
    pub next_stage_required_power: Option<u64>,
    pub expedition_progress_pct: u8,
    pub pending_reward_credits: f64,
    pub has_multiverse_full_coords: bool,
    pub last_battle_retreated: bool,
    pub defense_workforce: u32,
}

impl CouncilForcesState {
    pub fn max_covenant_slots(&self) -> u8 {
        let cat = central_bank_council_forces_catalog();
        if self.covenant_slots_expanded {
            cat.covenant_expanded_slots
        } else {
            cat.covenant_base_slots
        }
    }

    pub fn pass_covenant(
        &mut self,
        covenant_id: &str,
        soft_power: &mut f64,
        current_credits: f64,
    ) -> Result<(String, f64), String> {
        let cat = central_bank_council_forces_catalog();
        let def = cat
            .global_covenants
            .iter()
            .find(|c| c.id == covenant_id)
            .ok_or_else(|| format!("未知全球公约：{covenant_id}"))?;
        if self.unlocked_covenant_ids.iter().any(|id| id == covenant_id) {
            return Err(format!("全球公约「{}」已通过", def.name));
        }
        if *soft_power + 1e-6 < def.soft_power_cost {
            return Err(format!(
                "文化软实力不足，强推「{}」需要 {:.0} 软实力",
                def.name, def.soft_power_cost
            ));
        }
        if current_credits + 1e-6 < def.credits_cost {
            return Err(format!(
                "全球信用点不足，强推「{}」需要 {:.0} 信用点",
                def.name, def.credits_cost
            ));
        }
        *soft_power -= def.soft_power_cost;
        self.unlocked_covenant_ids.push(def.id.clone());
        if self.active_covenant_ids.len() < self.max_covenant_slots() as usize {
            self.active_covenant_ids.push(def.id.clone());
        }
        Ok((def.name.clone(), def.credits_cost))
    }

    pub fn equip_covenant(&mut self, covenant_id: &str, equip: bool) -> Result<(), String> {
        if !self.unlocked_covenant_ids.iter().any(|id| id == covenant_id) {
            return Err("该全球公约尚未通过".to_string());
        }
        if equip {
            if !self.active_covenant_ids.iter().any(|id| id == covenant_id) {
                let max_slots = self.max_covenant_slots() as usize;
                if self.active_covenant_ids.len() >= max_slots {
                    return Err(format!("全球理事会公约槽位已满（{max_slots}/{max_slots}）"));
                }
                self.active_covenant_ids.push(covenant_id.to_string());
            }
        } else {
            self.active_covenant_ids.retain(|id| id != covenant_id);
        }
        Ok(())
    }

    pub fn covenant_multiplier(&self, bonus_key: &str) -> f64 {
        self.covenant_multiplier_with_immunity(bonus_key, false)
    }

    pub fn covenant_multiplier_with_immunity(
        &self,
        bonus_key: &str,
        immune_negative_laws: bool,
    ) -> f64 {
        let cat = central_bank_council_forces_catalog();
        let mut add = 0.0;
        for cid in &self.active_covenant_ids {
            if let Some(def) = cat.global_covenants.iter().find(|c| &c.id == cid) {
                if def.bonus_key == bonus_key {
                    if immune_negative_laws && def.bonus_val < 0.0 {
                        continue;
                    }
                    add += def.bonus_val;
                }
            }
        }
        (1.0 + add).max(if immune_negative_laws { 1.0 } else { 0.0 })
    }

    pub fn recruit_unit(
        &mut self,
        unit_id: &str,
        current_credits: f64,
        cost_mult: f64,
    ) -> Result<(String, f64), String> {
        let cat = central_bank_council_forces_catalog();
        let def = cat
            .defense_units
            .iter()
            .find(|u| u.id == unit_id)
            .ok_or_else(|| format!("未知现代立体兵种：{unit_id}"))?;
        let cost = (def.cost_credits * cost_mult).round();
        if current_credits + 1e-6 < cost {
            return Err(format!(
                "全球信用点不足，编组「{}」需要 {cost:.0} 信用点",
                def.name
            ));
        }
        *self.unit_counts.entry(def.id.clone()).or_insert(0) += 1;
        Ok((def.name.clone(), cost))
    }

    pub fn total_combat_power(
        &self,
        defense_wf: u32,
        orbital_strike_active: bool,
        doctrine_army_mult: f64,
    ) -> u64 {
        let cat = central_bank_council_forces_catalog();
        let mut base = 0.0;
        for def in &cat.defense_units {
            let cnt = self.unit_counts.get(&def.id).copied().unwrap_or(0) as f64;
            base += cnt * ((def.attack + def.defense) as f64);
        }
        let wf_mult = 1.0 + (defense_wf as f64) * 0.04;
        let strike_mult = if orbital_strike_active { 1.75 } else { 1.0 };
        (base * wf_mult * strike_mult * doctrine_army_mult).round() as u64
    }

    pub fn collect_expedition_rewards(&mut self) -> f64 {
        let r = self.pending_reward_credits;
        self.pending_reward_credits = 0.0;
        r
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        defense_wf: u32,
        orbital_strike_active: bool,
        doctrine_army_mult: f64,
    ) -> CouncilForcesTickResult {
        if !self.expedition_push_enabled || dt_secs <= 0.0 || !dt_secs.is_finite() {
            return CouncilForcesTickResult::default();
        }
        let cat = central_bank_council_forces_catalog();
        let total_stages = cat.expedition_stages.len() as u32;
        if self.max_stage_cleared >= total_stages {
            self.expedition_push_enabled = false;
            return CouncilForcesTickResult::default();
        }
        let power = self.total_combat_power(defense_wf, orbital_strike_active, doctrine_army_mult);
        let stage_dur = 20.0;
        self.expedition_progress_secs += dt_secs;
        let mut out = CouncilForcesTickResult::default();

        while self.expedition_progress_secs >= stage_dur && self.max_stage_cleared < total_stages {
            let next_stage = self.max_stage_cleared + 1;
            let Some(def) = cat
                .expedition_stages
                .iter()
                .find(|s| s.stage == next_stage)
            else {
                break;
            };
            if power >= def.required_power {
                self.expedition_progress_secs -= stage_dur;
                self.max_stage_cleared = next_stage;
                self.pending_reward_credits += def.reward_credits;
                self.last_battle_retreated = false;
                out.stages_cleared += 1;
                if def.drops_multiverse_coords && !self.has_multiverse_full_coords {
                    self.has_multiverse_full_coords = true;
                    out.newly_dropped_coords = true;
                }
            } else {
                // Zero-loss automatic retreat & repair: units are NEVER destroyed
                self.expedition_progress_secs = 0.0;
                self.last_battle_retreated = true;
                self.expedition_push_enabled = false;
                break;
            }
        }
        out
    }

    pub fn panel_dto(
        &self,
        defense_wf: u32,
        orbital_strike_active: bool,
        doctrine_army_mult: f64,
        cost_mult: f64,
    ) -> Era6CouncilExpeditionPanelDto {
        let cat = central_bank_council_forces_catalog();
        let covenants = cat
            .global_covenants
            .iter()
            .map(|c| Era6CovenantViewDto {
                id: c.id.clone(),
                name: c.name.clone(),
                category: c.category.clone(),
                soft_power_cost: c.soft_power_cost,
                credits_cost: c.credits_cost,
                bonus_key: c.bonus_key.clone(),
                bonus_val: c.bonus_val,
                unlocked: self.unlocked_covenant_ids.iter().any(|id| id == &c.id),
                active: self.active_covenant_ids.iter().any(|id| id == &c.id),
            })
            .collect();

        let units = cat
            .defense_units
            .iter()
            .map(|u| Era6DefenseUnitViewDto {
                id: u.id.clone(),
                name: u.name.clone(),
                domain: u.domain.clone(),
                count: self.unit_counts.get(&u.id).copied().unwrap_or(0),
                cost_credits: (u.cost_credits * cost_mult).round(),
                attack: u.attack,
                defense: u.defense,
            })
            .collect();

        let next_req = cat
            .expedition_stages
            .iter()
            .find(|s| s.stage == self.max_stage_cleared + 1)
            .map(|s| s.required_power);

        Era6CouncilExpeditionPanelDto {
            covenant_slots_max: self.max_covenant_slots(),
            active_covenants_count: self.active_covenant_ids.len(),
            unlocked_covenants_count: self.unlocked_covenant_ids.len(),
            covenants,
            units,
            total_combat_power: self.total_combat_power(
                defense_wf,
                orbital_strike_active,
                doctrine_army_mult,
            ),
            orbital_strike_active,
            expedition_push_enabled: self.expedition_push_enabled,
            max_stage_cleared: self.max_stage_cleared,
            total_stages: cat.expedition_stages.len() as u32,
            next_stage_required_power: next_req,
            expedition_progress_pct: ((self.expedition_progress_secs / 20.0) * 100.0)
                .clamp(0.0, 100.0) as u8,
            pending_reward_credits: self.pending_reward_credits,
            has_multiverse_full_coords: self.has_multiverse_full_coords,
            last_battle_retreated: self.last_battle_retreated,
            defense_workforce: defense_wf,
        }
    }
}
