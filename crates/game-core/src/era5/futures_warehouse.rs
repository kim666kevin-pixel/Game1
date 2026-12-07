use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::{futures_industry_catalog, provinces_railways_catalog, E5FuturesContractDef};

pub const FUTURES_QUOTE_INTERVAL_SECS: f64 = 120.0;
pub const SLUGGISH_THRESHOLD_PCT: u32 = 60;
pub const AUTO_LOCK_RESERVE_QTY: u64 = 5;
pub const FUTURES_FEE_RATE: f64 = 0.005;
pub const INSIDER_LOCK_COST: f64 = 35.0;
pub const INSIDER_LOCK_DURATION_SECS: f64 = 600.0;
pub const MAX_OPEN_FUTURES_POSITIONS: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FuturesPosition {
    pub id: u64,
    pub contract_id: String,
    pub is_long: bool,
    pub leverage: u8,
    pub margin_pounds: f64,
    pub entry_price: f64,
    pub take_profit_pct: Option<f64>,
    pub stop_loss_pct: Option<f64>,
    pub opened_epoch: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct QuantGridRule {
    pub enabled: bool,
    pub contract_id: String,
    pub buy_below_pct: f64,
    pub sell_above_pct: f64,
    pub margin_per_trade: f64,
    pub leverage: u8,
}

impl Default for QuantGridRule {
    fn default() -> Self {
        Self {
            enabled: false,
            contract_id: "fut_wheat".to_string(),
            buy_below_pct: 95.0,
            sell_above_pct: 108.0,
            margin_per_trade: 500.0,
            leverage: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FuturesWarehouseState {
    pub auto_lock_materials: bool,
    pub saturation_by_good: HashMap<String, u32>,
    pub quote_timer_secs: f64,
    pub quote_epoch: u64,
    pub prices: HashMap<String, f64>,
    pub price_history: HashMap<String, Vec<f64>>,
    pub next_direction_hint: HashMap<String, i8>,
    pub insider_lock_secs: f64,
    pub next_position_id: u64,
    pub positions: Vec<FuturesPosition>,
    pub quant_rule: QuantGridRule,
    pub profitable_closes: u64,
    pub total_closes: u64,
    pub liquidations_count: u64,
    pub realized_net_profit: f64,
}

impl Default for FuturesWarehouseState {
    fn default() -> Self {
        Self {
            auto_lock_materials: true,
            saturation_by_good: HashMap::new(),
            quote_timer_secs: 0.0,
            quote_epoch: 1,
            prices: HashMap::new(),
            price_history: HashMap::new(),
            next_direction_hint: HashMap::new(),
            insider_lock_secs: 0.0,
            next_position_id: 1,
            positions: Vec::new(),
            quant_rule: QuantGridRule::default(),
            profitable_closes: 0,
            total_closes: 0,
            liquidations_count: 0,
            realized_net_profit: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct FuturesTickSettlement {
    pub principal_return_total: f64,
    pub net_profit_total: f64,
    pub auto_closed_count: u64,
    pub quant_opened_debit: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5WarehouseItemDto {
    pub item_id: String,
    pub name: String,
    pub category: String,
    pub quantity: u64,
    pub unit_price_pounds: f64,
    pub saturation_pct: u32,
    pub sluggish: bool,
    pub locked_qty: u64,
    pub sellable_qty: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5FuturesContractDto {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub unlocked: bool,
    pub base_price: f64,
    pub current_price: f64,
    pub history: Vec<f64>,
    pub max_leverage: u8,
    pub direction_hint: Option<i8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5FuturesPositionDto {
    pub id: u64,
    pub contract_id: String,
    pub contract_name: String,
    pub is_long: bool,
    pub leverage: u8,
    pub margin_pounds: f64,
    pub entry_price: f64,
    pub current_price: f64,
    pub unrealized_pnl: f64,
    pub take_profit_pct: Option<f64>,
    pub stop_loss_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era5FuturesWarehousePanelDto {
    pub auto_lock_materials: bool,
    pub total_warehouse_items: u64,
    pub overflow_sell_pounds: f64,
    pub quote_epoch: u64,
    pub next_quote_in_secs: u32,
    pub insider_lock_secs: u32,
    pub profitable_closes: u64,
    pub total_closes: u64,
    pub liquidations_count: u64,
    pub realized_net_profit: f64,
    pub max_allowed_leverage: u8,
    pub unlocked_contract_tier: u8,
    pub quant_rule: QuantGridRule,
    pub warehouse_items: Vec<Era5WarehouseItemDto>,
    pub contracts: Vec<Era5FuturesContractDto>,
    pub positions: Vec<Era5FuturesPositionDto>,
}

pub fn find_contract_def(contract_id: &str) -> Option<&'static E5FuturesContractDef> {
    futures_industry_catalog()
        .futures_contracts
        .iter()
        .find(|c| c.id == contract_id)
}

pub fn lookup_good_meta(good_id: &str) -> (String, String, f64) {
    let pr = provinces_railways_catalog();
    for p in &pr.provinces {
        for s in &p.specialties {
            if s.id == good_id {
                return (s.name.clone(), s.kind.clone(), s.base_price_pounds);
            }
        }
    }
    let fi = futures_industry_catalog();
    for r in fi
        .petrochemical_recipes
        .iter()
        .chain(fi.rare_metal_recipes.iter())
        .chain(fi.ordnance_recipes.iter())
    {
        if r.output_good_id == good_id {
            return (r.name.clone(), r.line.clone(), r.output_value_pounds);
        }
    }
    (good_id.to_string(), "misc".to_string(), 25.0)
}

fn deterministic_step_wave(contract_idx: usize, epoch: u64, volatility: f64) -> (f64, i8) {
    let phase = ((epoch as f64) * 0.73 + (contract_idx as f64) * 1.41).sin()
        + 0.45 * ((epoch as f64) * 1.91 + (contract_idx as f64) * 0.87).cos();
    let norm = (phase / 1.45).clamp(-1.0, 1.0);
    let next_phase = (((epoch + 1) as f64) * 0.73 + (contract_idx as f64) * 1.41).sin()
        + 0.45 * (((epoch + 1) as f64) * 1.91 + (contract_idx as f64) * 0.87).cos();
    let hint = if next_phase >= phase { 1 } else { -1 };
    (norm * volatility, hint)
}

impl FuturesWarehouseState {
    pub fn ensure_initialized(&mut self) {
        let cat = futures_industry_catalog();
        for (idx, c) in cat.futures_contracts.iter().enumerate() {
            let cur = *self.prices.entry(c.id.clone()).or_insert(c.base_price);
            self.price_history
                .entry(c.id.clone())
                .or_insert_with(|| vec![cur]);
            if !self.next_direction_hint.contains_key(&c.id) {
                let (_, hint) = deterministic_step_wave(idx, self.quote_epoch, c.volatility);
                self.next_direction_hint.insert(c.id.clone(), hint);
            }
        }
    }

    pub fn current_price(&self, contract_id: &str) -> f64 {
        self.prices
            .get(contract_id)
            .copied()
            .or_else(|| find_contract_def(contract_id).map(|c| c.base_price))
            .unwrap_or(100.0)
    }

    pub fn saturation_of(&self, good_id: &str) -> u32 {
        self.saturation_by_good
            .get(good_id)
            .copied()
            .unwrap_or(100)
            .clamp(30, 100)
    }

    pub fn sell_all_overflow(
        &mut self,
        goods: &mut HashMap<String, u64>,
        cold_chain_guard_pct: u32,
    ) -> (u64, f64) {
        let mut sold_units = 0_u64;
        let mut pounds_earned = 0.0_f64;
        let mut keys: Vec<String> = goods.keys().cloned().collect();
        keys.sort();

        for item_id in keys {
            let qty = goods.get(&item_id).copied().unwrap_or(0);
            if qty == 0 {
                continue;
            }
            let sat = self.saturation_of(&item_id);
            if sat < SLUGGISH_THRESHOLD_PCT {
                continue;
            }
            let lock_qty = if self.auto_lock_materials {
                AUTO_LOCK_RESERVE_QTY
            } else {
                0
            };
            let sell_qty = qty.saturating_sub(lock_qty);
            if sell_qty == 0 {
                continue;
            }
            let (_, _, unit_price) = lookup_good_meta(&item_id);
            let value = (sell_qty as f64) * unit_price * (sat as f64 / 100.0);
            pounds_earned += value;
            sold_units += sell_qty;

            if let Some(slot) = goods.get_mut(&item_id) {
                *slot = qty - sell_qty;
            }
            let base_drop = ((sell_qty / 5).max(2)).min(25) as u32;
            let drop = base_drop.saturating_sub(base_drop * cold_chain_guard_pct.min(60) / 100).max(1);
            let next_sat = sat.saturating_sub(drop).max(30);
            self.saturation_by_good.insert(item_id, next_sat);
        }

        (sold_units, pounds_earned)
    }

    pub fn open_position(
        &mut self,
        contract_id: &str,
        is_long: bool,
        leverage: u8,
        margin_pounds: f64,
        take_profit_pct: Option<f64>,
        stop_loss_pct: Option<f64>,
        unlocked_tier: u8,
        max_allowed_leverage: u8,
    ) -> Result<(u64, f64), String> {
        self.ensure_initialized();
        let def = find_contract_def(contract_id)
            .ok_or_else(|| format!("未知期货合约：{contract_id}"))?;
        if def.tier > unlocked_tier {
            return Err(format!(
                "期货合约「{}」需更高时代阶位解锁（当前开放至 {} 阶）",
                def.name, unlocked_tier
            ));
        }
        if margin_pounds < 50.0 || !margin_pounds.is_finite() {
            return Err("期货开仓保证金最低 50 金镑".to_string());
        }
        if self.positions.len() >= MAX_OPEN_FUTURES_POSITIONS {
            return Err(format!(
                "期货并发持仓已达上限（最多 {MAX_OPEN_FUTURES_POSITIONS} 笔）"
            ));
        }
        if let Some(tp) = take_profit_pct {
            if !tp.is_finite() || !(1.0..=1000.0).contains(&tp) {
                return Err("止盈百分比必须在 1.0% ~ 1000.0% 之间且为有限数值".to_string());
            }
        }
        if let Some(sl) = stop_loss_pct {
            if !sl.is_finite() || !(1.0..=90.0).contains(&sl) {
                return Err("止损百分比必须在 1.0% ~ 90.0% 之间且为有限数值".to_string());
            }
        }
        let eff_max_lev = def.max_leverage.min(max_allowed_leverage).max(1);
        let lev = leverage.clamp(1, eff_max_lev);
        let fee = if self.insider_lock_secs > 0.0 {
            0.0
        } else {
            margin_pounds * (lev as f64) * FUTURES_FEE_RATE
        };
        let total_debit = margin_pounds + fee;
        let entry_price = self.current_price(contract_id);
        let pos_id = self.next_position_id;
        self.next_position_id += 1;
        self.positions.push(FuturesPosition {
            id: pos_id,
            contract_id: contract_id.to_string(),
            is_long,
            leverage: lev,
            margin_pounds,
            entry_price,
            take_profit_pct,
            stop_loss_pct,
            opened_epoch: self.quote_epoch,
        });
        Ok((pos_id, total_debit))
    }

    fn compute_pnl(pos: &FuturesPosition, current_price: f64) -> f64 {
        if pos.entry_price <= 0.0 {
            return 0.0;
        }
        let dir = if pos.is_long { 1.0 } else { -1.0 };
        let pct_move = (current_price - pos.entry_price) / pos.entry_price;
        pos.margin_pounds * (pos.leverage as f64) * dir * pct_move
    }

    /// Returns `(principal_return, net_profit, is_profitable)` so caller keeps principal separate from earned pounds.
    pub fn close_position(&mut self, pos_id: u64) -> Result<(f64, f64, bool), String> {
        self.ensure_initialized();
        let idx = self
            .positions
            .iter()
            .position(|p| p.id == pos_id)
            .ok_or_else(|| format!("未找到期货持仓 #{pos_id}"))?;
        let pos = self.positions.remove(idx);
        let cur = self.current_price(&pos.contract_id);
        let raw_pnl = Self::compute_pnl(&pos, cur);
        let fee = if self.insider_lock_secs > 0.0 {
            0.0
        } else {
            pos.margin_pounds * (pos.leverage as f64) * FUTURES_FEE_RATE
        };
        let net_pnl = raw_pnl - fee;
        self.total_closes += 1;
        self.realized_net_profit += net_pnl;

        let is_profitable = net_pnl > 0.0;
        if is_profitable {
            self.profitable_closes += 1;
            Ok((pos.margin_pounds, net_pnl, true))
        } else {
            let remaining_principal = (pos.margin_pounds + net_pnl).max(0.0);
            Ok((remaining_principal, 0.0, false))
        }
    }

    pub fn activate_insider_lock(&mut self) {
        self.insider_lock_secs = INSIDER_LOCK_DURATION_SECS;
    }

    pub fn refresh_quotes(&mut self) {
        self.ensure_initialized();
        self.quote_epoch += 1;
        let cat = futures_industry_catalog();
        for (idx, c) in cat.futures_contracts.iter().enumerate() {
            let (delta_pct, hint) =
                deterministic_step_wave(idx, self.quote_epoch, c.volatility);
            let prev = self.prices.get(&c.id).copied().unwrap_or(c.base_price);
            let next = (prev * (1.0 + delta_pct))
                .clamp(c.base_price * 0.45, c.base_price * 2.25);
            self.prices.insert(c.id.clone(), next);
            self.next_direction_hint.insert(c.id.clone(), hint);
            let hist = self.price_history.entry(c.id.clone()).or_default();
            hist.push(next);
            if hist.len() > 12 {
                let excess = hist.len() - 12;
                hist.drain(0..excess);
            }
        }
        // Recover warehouse saturation +5% per quote cycle.
        for sat in self.saturation_by_good.values_mut() {
            *sat = (*sat + 5).min(100);
        }
    }

    fn settle_epoch_positions_and_quant(
        &mut self,
        unlocked_tier: u8,
        max_allowed_leverage: u8,
        available_pounds: f64,
        settlement: &mut FuturesTickSettlement,
    ) {
        // Check take-profit, stop-loss, and liquidation.
        let mut to_close: Vec<(u64, bool)> = Vec::new();
        for pos in &self.positions {
            let cur = self.current_price(&pos.contract_id);
            let pnl = Self::compute_pnl(pos, cur);
            let pnl_pct = (pnl / pos.margin_pounds.max(1.0)) * 100.0;
            if let Some(tp) = pos.take_profit_pct {
                if pnl_pct >= tp {
                    to_close.push((pos.id, false));
                    continue;
                }
            }
            if let Some(sl) = pos.stop_loss_pct {
                if pnl_pct <= -sl.abs() {
                    to_close.push((pos.id, false));
                    continue;
                }
            }
            // Margin liquidation at -90% unless insider lock protects against liquidation.
            if self.insider_lock_secs <= 0.0 && pnl_pct <= -90.0 {
                to_close.push((pos.id, true));
            }
        }

        for (pid, is_liq) in to_close {
            if is_liq {
                if let Some(idx) = self.positions.iter().position(|p| p.id == pid) {
                    let pos = self.positions.remove(idx);
                    self.liquidations_count += 1;
                    self.total_closes += 1;
                    self.realized_net_profit -= pos.margin_pounds;
                    settlement.auto_closed_count += 1;
                }
            } else if let Ok((principal, profit, _)) = self.close_position(pid) {
                settlement.principal_return_total += principal;
                settlement.net_profit_total += profit;
                settlement.auto_closed_count += 1;
            }
        }

        // Automated grid quant rule execution.
        if self.quant_rule.enabled {
            let cid = self.quant_rule.contract_id.clone();
            let already_open = self.positions.iter().any(|p| p.contract_id == cid);
            if !already_open {
                if let Some(def) = find_contract_def(&cid) {
                    let cur = self.current_price(&cid);
                    let threshold = def.base_price * (self.quant_rule.buy_below_pct / 100.0);
                    let margin = self.quant_rule.margin_per_trade.max(50.0);
                    let eff_available = (available_pounds
                        + settlement.principal_return_total
                        + settlement.net_profit_total
                        - settlement.quant_opened_debit)
                        .max(0.0);
                    if cur <= threshold && eff_available >= margin * 1.1 {
                        let tp = Some((self.quant_rule.sell_above_pct - 100.0).max(5.0));
                        let sl = Some(25.0);
                        if let Ok((_, debit)) = self.open_position(
                            &cid,
                            true,
                            self.quant_rule.leverage,
                            margin,
                            tp,
                            sl,
                            unlocked_tier,
                            max_allowed_leverage,
                        ) {
                            if debit <= eff_available {
                                settlement.quant_opened_debit += debit;
                            } else if let Some(last) = self.positions.last() {
                                let last_id = last.id;
                                self.positions.retain(|p| p.id != last_id);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn advance(
        &mut self,
        dt_secs: f64,
        unlocked_tier: u8,
        max_allowed_leverage: u8,
        available_pounds: f64,
    ) -> FuturesTickSettlement {
        if dt_secs <= 0.0 || !dt_secs.is_finite() {
            return FuturesTickSettlement::default();
        }
        self.ensure_initialized();

        let mut settlement = FuturesTickSettlement::default();
        let mut remaining = dt_secs;
        while self.quote_timer_secs + remaining >= FUTURES_QUOTE_INTERVAL_SECS {
            let step = (FUTURES_QUOTE_INTERVAL_SECS - self.quote_timer_secs).max(0.0);
            if self.insider_lock_secs > 0.0 {
                self.insider_lock_secs = (self.insider_lock_secs - step).max(0.0);
            }
            remaining -= step;
            self.quote_timer_secs = 0.0;
            self.refresh_quotes();
            self.settle_epoch_positions_and_quant(
                unlocked_tier,
                max_allowed_leverage,
                available_pounds,
                &mut settlement,
            );
        }

        if remaining > 0.0 {
            if self.insider_lock_secs > 0.0 {
                self.insider_lock_secs = (self.insider_lock_secs - remaining).max(0.0);
            }
            self.quote_timer_secs += remaining;
            self.settle_epoch_positions_and_quant(
                unlocked_tier,
                max_allowed_leverage,
                available_pounds,
                &mut settlement,
            );
        }

        settlement
    }

    pub fn panel_dto(
        &self,
        goods: &HashMap<String, u64>,
        unlocked_contract_tier: u8,
        max_allowed_leverage: u8,
        show_insider_hints: bool,
    ) -> Era5FuturesWarehousePanelDto {
        let mut keys: Vec<String> = goods.keys().cloned().collect();
        keys.sort();
        let mut total_warehouse_items = 0_u64;
        let mut overflow_sell_pounds = 0.0_f64;
        let mut warehouse_items = Vec::new();

        for item_id in keys {
            let quantity = goods.get(&item_id).copied().unwrap_or(0);
            if quantity == 0 {
                continue;
            }
            total_warehouse_items += quantity;
            let (name, category, unit_price_pounds) = lookup_good_meta(&item_id);
            let saturation_pct = self.saturation_of(&item_id);
            let sluggish = saturation_pct < SLUGGISH_THRESHOLD_PCT;
            let locked_qty = if self.auto_lock_materials {
                quantity.min(AUTO_LOCK_RESERVE_QTY)
            } else {
                0
            };
            let sellable_qty = if sluggish {
                0
            } else {
                quantity.saturating_sub(locked_qty)
            };
            overflow_sell_pounds +=
                (sellable_qty as f64) * unit_price_pounds * (saturation_pct as f64 / 100.0);

            warehouse_items.push(Era5WarehouseItemDto {
                item_id,
                name,
                category,
                quantity,
                unit_price_pounds,
                saturation_pct,
                sluggish,
                locked_qty,
                sellable_qty,
            });
        }

        let cat = futures_industry_catalog();
        let contracts = cat
            .futures_contracts
            .iter()
            .map(|c| {
                let current_price = self.current_price(&c.id);
                let history = self
                    .price_history
                    .get(&c.id)
                    .cloned()
                    .unwrap_or_else(|| vec![current_price]);
                let direction_hint = if show_insider_hints || self.insider_lock_secs > 0.0 {
                    self.next_direction_hint.get(&c.id).copied()
                } else {
                    None
                };
                Era5FuturesContractDto {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    tier: c.tier,
                    unlocked: c.tier <= unlocked_contract_tier,
                    base_price: c.base_price,
                    current_price,
                    history,
                    max_leverage: c.max_leverage.min(max_allowed_leverage),
                    direction_hint,
                }
            })
            .collect();

        let positions = self
            .positions
            .iter()
            .map(|p| {
                let cur = self.current_price(&p.contract_id);
                let cname = find_contract_def(&p.contract_id)
                    .map(|d| d.name.clone())
                    .unwrap_or_else(|| p.contract_id.clone());
                Era5FuturesPositionDto {
                    id: p.id,
                    contract_id: p.contract_id.clone(),
                    contract_name: cname,
                    is_long: p.is_long,
                    leverage: p.leverage,
                    margin_pounds: p.margin_pounds,
                    entry_price: p.entry_price,
                    current_price: cur,
                    unrealized_pnl: Self::compute_pnl(p, cur),
                    take_profit_pct: p.take_profit_pct,
                    stop_loss_pct: p.stop_loss_pct,
                }
            })
            .collect();

        Era5FuturesWarehousePanelDto {
            auto_lock_materials: self.auto_lock_materials,
            total_warehouse_items,
            overflow_sell_pounds,
            quote_epoch: self.quote_epoch,
            next_quote_in_secs: (FUTURES_QUOTE_INTERVAL_SECS - self.quote_timer_secs)
                .max(0.0)
                .ceil() as u32,
            insider_lock_secs: self.insider_lock_secs.ceil() as u32,
            profitable_closes: self.profitable_closes,
            total_closes: self.total_closes,
            liquidations_count: self.liquidations_count,
            realized_net_profit: self.realized_net_profit,
            max_allowed_leverage,
            unlocked_contract_tier,
            quant_rule: self.quant_rule.clone(),
            warehouse_items,
            contracts,
            positions,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e5_futures_per_epoch_liquidation_and_tpsl() {
        let mut fw_batch = FuturesWarehouseState::default();
        fw_batch.ensure_initialized();
        let contract_id = futures_industry_catalog().futures_contracts[0].id.clone();
        fw_batch
            .open_position(&contract_id, true, 10, 1_000.0, Some(15.0), Some(20.0), 3, 10)
            .unwrap();
        let mut fw_step = fw_batch.clone();

        let batch = fw_batch.advance(600.0, 3, 10, 100_000.0);

        let mut step_principal = 0.0;
        let mut step_profit = 0.0;
        let mut step_auto_closed = 0_u64;
        let mut avail = 100_000.0;
        for _ in 0..5 {
            let s = fw_step.advance(120.0, 3, 10, avail);
            step_principal += s.principal_return_total;
            step_profit += s.net_profit_total;
            step_auto_closed += s.auto_closed_count;
            avail += s.principal_return_total + s.net_profit_total - s.quant_opened_debit;
        }

        assert_eq!(batch.auto_closed_count, step_auto_closed);
        assert_eq!(fw_batch.liquidations_count, fw_step.liquidations_count);
        assert!((batch.principal_return_total - step_principal).abs() < 1e-6);
        assert!((batch.net_profit_total - step_profit).abs() < 1e-6);
        assert_eq!(fw_batch.positions.len(), fw_step.positions.len());
    }
}
