use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::catalog::trade_bank_print_catalog;

pub const BASE_DEMAND_HOURLY_RATE: f64 = 0.004;
pub const CITY_BOND_UNIT_COST: f64 = 25_000.0;
pub const CITY_BOND_HOURLY_YIELD: f64 = 0.008;
pub const LEVERAGE_LOAN_INTEREST: f64 = 0.05;
pub const BANK_WARP_SECS: f64 = 14_400.0;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BankDepositRecord {
    pub id: u64,
    pub tier_id: String,
    pub principal: f64,
    pub accrued_interest: f64,
    pub elapsed_secs: f64,
    pub lock_secs: f64,
    pub rate_mult: f64,
    pub matured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CityBondHolding {
    pub city_id: String,
    pub units: u32,
    pub total_invested: f64,
    pub pending_dividend: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ActiveLoan {
    pub principal: f64,
    pub remaining: f64,
    pub interest_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BankState {
    pub demand_balance: f64,
    pub demand_accrued_interest: f64,
    pub term_deposits: Vec<BankDepositRecord>,
    pub next_deposit_id: u64,
    pub term_settlements_count: u64,
    pub bonds: HashMap<String, CityBondHolding>,
    pub active_loan: Option<ActiveLoan>,
    pub total_interest_earned: f64,
}

impl Default for BankState {
    fn default() -> Self {
        Self {
            demand_balance: 0.0,
            demand_accrued_interest: 0.0,
            term_deposits: Vec::new(),
            next_deposit_id: 1,
            term_settlements_count: 0,
            bonds: HashMap::new(),
            active_loan: None,
            total_interest_earned: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4BankDepositDto {
    pub id: u64,
    pub tier_id: String,
    pub tier_name: String,
    pub principal: f64,
    pub accrued_interest: f64,
    pub progress_pct: f64,
    pub remaining_secs: u32,
    pub rate_mult: f64,
    pub matured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4CityBondDto {
    pub city_id: String,
    pub city_name: String,
    pub unit_cost: f64,
    pub units: u32,
    pub total_invested: f64,
    pub pending_dividend: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Era4BankPanelDto {
    pub demand_balance: f64,
    pub demand_accrued_interest: f64,
    pub term_settlements_count: u64,
    pub total_interest_earned: f64,
    pub unlocked_48h_and_leverage: bool,
    pub max_loan_limit: f64,
    pub active_loan: Option<ActiveLoan>,
    pub term_deposits: Vec<Era4BankDepositDto>,
    pub bonds: Vec<Era4CityBondDto>,
}

impl BankState {
    pub fn max_loan_limit(hourly_income: f64) -> f64 {
        (hourly_income * 3.0).max(50_000.0)
    }

    pub fn deposit_demand(&mut self, amount: f64) -> Result<(), String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("存入金额必须大于 0".to_string());
        }
        self.demand_balance += amount;
        Ok(())
    }

    pub fn withdraw_demand(&mut self, amount: f64) -> Result<(f64, f64), String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("支取金额必须大于 0".to_string());
        }
        let total_avail = self.demand_balance + self.demand_accrued_interest;
        if total_avail + 1e-6 < amount {
            return Err(format!("活期金库余额不足（当前可用 {total_avail:.0}）"));
        }
        let take_interest = amount.min(self.demand_accrued_interest);
        self.demand_accrued_interest = (self.demand_accrued_interest - take_interest).max(0.0);
        let take_principal = (amount - take_interest).min(self.demand_balance);
        self.demand_balance = (self.demand_balance - take_principal).max(0.0);
        self.total_interest_earned += take_interest;
        Ok((take_principal, take_interest))
    }

    pub fn open_term_deposit(
        &mut self,
        tier_id: &str,
        amount: f64,
        unlocked_48h: bool,
    ) -> Result<u64, String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("定存本金必须大于 0".to_string());
        }
        if tier_id == "demand" {
            return Err("请使用活期存入接口".to_string());
        }
        let def = trade_bank_print_catalog()
            .bank_tiers
            .iter()
            .find(|t| t.id == tier_id)
            .ok_or_else(|| format!("未知定期档位：{tier_id}"))?;
        if tier_id == "term_48h" && !unlocked_48h {
            return Err("48h 定期金库需先完成 ≥ 5 次银行定存结算且任意行会达 6 级".to_string());
        }
        let id = self.next_deposit_id;
        self.next_deposit_id += 1;
        self.term_deposits.push(BankDepositRecord {
            id,
            tier_id: def.id.clone(),
            principal: amount,
            accrued_interest: 0.0,
            elapsed_secs: 0.0,
            lock_secs: (def.lock_hours as f64) * 3600.0,
            rate_mult: def.rate_mult,
            matured: false,
        });
        Ok(id)
    }

    pub fn claim_matured_and_dividends(&mut self) -> (f64, f64, u64) {
        let mut principal_out = 0.0;
        let mut interest_out = 0.0;
        let mut settled = 0u64;

        let mut remaining = Vec::with_capacity(self.term_deposits.len());
        for rec in self.term_deposits.drain(..) {
            if rec.matured {
                principal_out += rec.principal;
                interest_out += rec.accrued_interest;
                settled += 1;
            } else {
                remaining.push(rec);
            }
        }
        self.term_deposits = remaining;
        self.term_settlements_count += settled;

        for bond in self.bonds.values_mut() {
            if bond.pending_dividend > 0.0 {
                interest_out += bond.pending_dividend;
                bond.pending_dividend = 0.0;
            }
        }
        self.total_interest_earned += interest_out;
        (principal_out, interest_out, settled)
    }

    pub fn validate_buy_city_bond(&self, city_id: &str, units: u32) -> Result<(String, f64), String> {
        if units == 0 {
            return Err("认购份数至少为 1".to_string());
        }
        let def = trade_bank_print_catalog()
            .city_states
            .iter()
            .find(|c| c.id == city_id)
            .ok_or_else(|| format!("未知城邦：{city_id}"))?;
        Ok((def.name.clone(), CITY_BOND_UNIT_COST * (units as f64)))
    }

    pub fn commit_buy_city_bond(&mut self, city_id: &str, units: u32) {
        let entry = self
            .bonds
            .entry(city_id.to_string())
            .or_insert_with(|| CityBondHolding {
                city_id: city_id.to_string(),
                units: 0,
                total_invested: 0.0,
                pending_dividend: 0.0,
            });
        entry.units = entry.units.saturating_add(units);
        entry.total_invested += CITY_BOND_UNIT_COST * (units as f64);
    }

    pub fn take_leverage_loan(
        &mut self,
        hourly_income: f64,
        unlocked_leverage: bool,
    ) -> Result<f64, String> {
        if !unlocked_leverage {
            return Err("3 倍低息杠杆贷款需先完成 ≥ 5 次银行定存结算且任意行会达 6 级".to_string());
        }
        if self.active_loan.is_some() {
            return Err("当前尚有未结清的信用贷款，请先还清后再借".to_string());
        }
        let principal = Self::max_loan_limit(hourly_income);
        self.active_loan = Some(ActiveLoan {
            principal,
            remaining: principal * (1.0 + LEVERAGE_LOAN_INTEREST),
            interest_rate: LEVERAGE_LOAN_INTEREST,
        });
        Ok(principal)
    }

    pub fn repay_loan(&mut self, available_gold: f64) -> Result<(f64, bool), String> {
        let Some(loan) = self.active_loan.as_mut() else {
            return Err("当前没有待偿还的信用贷款".to_string());
        };
        if available_gold <= 0.0 {
            return Err("商埠金币不足以偿还贷款".to_string());
        }
        let pay = available_gold.min(loan.remaining);
        loan.remaining = (loan.remaining - pay).max(0.0);
        let cleared = loan.remaining <= 1e-4;
        if cleared {
            self.active_loan = None;
        }
        Ok((pay, cleared))
    }

    pub fn step(&mut self, dt_secs: f64, focus_energy: f64) {
        if dt_secs <= 0.0 {
            return;
        }
        let focus_bonus = if focus_energy >= 70.0 { 1.25 } else { 1.0 };
        let hours = dt_secs / 3600.0;

        if self.demand_balance > 0.0 {
            let base = self.demand_balance + self.demand_accrued_interest;
            let factor = (1.0 + BASE_DEMAND_HOURLY_RATE * focus_bonus).powf(hours) - 1.0;
            self.demand_accrued_interest += base * factor.max(0.0);
        }

        for rec in &mut self.term_deposits {
            if rec.matured {
                continue;
            }
            let rem_secs = (rec.lock_secs - rec.elapsed_secs).max(0.0);
            let eff_dt = dt_secs.min(rem_secs);
            if eff_dt > 0.0 {
                let eff_hours = eff_dt / 3600.0;
                let base = rec.principal + rec.accrued_interest;
                let factor =
                    (1.0 + BASE_DEMAND_HOURLY_RATE * rec.rate_mult * focus_bonus).powf(eff_hours)
                        - 1.0;
                rec.accrued_interest += base * factor.max(0.0);
                rec.elapsed_secs += eff_dt;
            }
            if rec.elapsed_secs + 1e-6 >= rec.lock_secs {
                rec.matured = true;
            }
        }

        for bond in self.bonds.values_mut() {
            if bond.units > 0 {
                bond.pending_dividend +=
                    bond.total_invested * CITY_BOND_HOURLY_YIELD * focus_bonus * hours;
            }
        }

        if let Some(loan) = self.active_loan.as_mut() {
            let factor = (1.0 + 0.005_f64).powf(hours) - 1.0;
            loan.remaining += loan.remaining * factor.max(0.0);
        }
    }

    pub fn time_warp_4h(&mut self, focus_energy: f64) {
        self.step(BANK_WARP_SECS, focus_energy);
    }

    pub fn panel_dto(&self, hourly_income: f64, unlocked_48h_and_leverage: bool) -> Era4BankPanelDto {
        let cat = trade_bank_print_catalog();
        let term_deposits = self
            .term_deposits
            .iter()
            .map(|r| {
                let tier_name = cat
                    .bank_tiers
                    .iter()
                    .find(|t| t.id == r.tier_id)
                    .map(|t| t.name.clone())
                    .unwrap_or_else(|| r.tier_id.clone());
                let progress_pct = if r.lock_secs > 0.0 {
                    (r.elapsed_secs / r.lock_secs * 100.0).clamp(0.0, 100.0)
                } else {
                    100.0
                };
                Era4BankDepositDto {
                    id: r.id,
                    tier_id: r.tier_id.clone(),
                    tier_name,
                    principal: r.principal,
                    accrued_interest: r.accrued_interest,
                    progress_pct,
                    remaining_secs: (r.lock_secs - r.elapsed_secs).max(0.0).ceil() as u32,
                    rate_mult: r.rate_mult,
                    matured: r.matured,
                }
            })
            .collect();

        let bonds = cat
            .city_states
            .iter()
            .map(|c| {
                let h = self.bonds.get(&c.id);
                Era4CityBondDto {
                    city_id: c.id.clone(),
                    city_name: c.name.clone(),
                    unit_cost: CITY_BOND_UNIT_COST,
                    units: h.map(|x| x.units).unwrap_or(0),
                    total_invested: h.map(|x| x.total_invested).unwrap_or(0.0),
                    pending_dividend: h.map(|x| x.pending_dividend).unwrap_or(0.0),
                }
            })
            .collect();

        Era4BankPanelDto {
            demand_balance: self.demand_balance,
            demand_accrued_interest: self.demand_accrued_interest,
            term_settlements_count: self.term_settlements_count,
            total_interest_earned: self.total_interest_earned,
            unlocked_48h_and_leverage,
            max_loan_limit: Self::max_loan_limit(hourly_income),
            active_loan: self.active_loan.clone(),
            term_deposits,
            bonds,
        }
    }
}
