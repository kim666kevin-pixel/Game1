use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub const MAX_WORKFORCE_CAPACITY: u32 = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HousingTierDef {
    pub level: u32,
    pub name: String,
    pub capacity: u32,
    pub cost: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkforceNodeMeta {
    pub node_id: String,
    pub label: String,
    pub default_cap: u32,
}

pub fn housing_tiers() -> Vec<HousingTierDef> {
    vec![
        HousingTierDef { level: 0, name: "荒野草窝".into(), capacity: 1, cost: 0 },
        HousingTierDef { level: 1, name: "茅草棚 · 一进".into(), capacity: 2, cost: 180 },
        HousingTierDef { level: 2, name: "茅草棚 · 扩建".into(), capacity: 3, cost: 650 },
        HousingTierDef { level: 3, name: "木屋工棚 · 一进".into(), capacity: 4, cost: 2_000 },
        HousingTierDef { level: 4, name: "木屋工棚 · 扩建".into(), capacity: 5, cost: 5_500 },
        HousingTierDef { level: 5, name: "木屋工棚 · 满编".into(), capacity: 6, cost: 14_000 },
        HousingTierDef { level: 6, name: "青砖农舍 · 一进".into(), capacity: 7, cost: 32_000 },
        HousingTierDef { level: 7, name: "青砖农舍 · 扩建".into(), capacity: 8, cost: 75_000 },
        HousingTierDef { level: 8, name: "青砖农舍 · 厢房".into(), capacity: 9, cost: 160_000 },
        HousingTierDef { level: 9, name: "青砖农舍 · 满编".into(), capacity: 10, cost: 320_000 },
        HousingTierDef { level: 10, name: "丰收大院（筹备礼成）".into(), capacity: MAX_WORKFORCE_CAPACITY, cost: 650_000 },
    ]
}

pub fn default_workforce_nodes() -> Vec<WorkforceNodeMeta> {
    vec![
        WorkforceNodeMeta { node_id: "farming".into(), label: "农田耕作".into(), default_cap: 16 },
        WorkforceNodeMeta { node_id: "fishing".into(), label: "溪畔垂钓".into(), default_cap: 7 },
        WorkforceNodeMeta { node_id: "foraging".into(), label: "荒野采集".into(), default_cap: 6 },
        WorkforceNodeMeta { node_id: "reclaim".into(), label: "土地开垦".into(), default_cap: 2 },
        WorkforceNodeMeta { node_id: "forging".into(), label: "农具锻造".into(), default_cap: 2 },
        WorkforceNodeMeta { node_id: "breeding".into(), label: "杂交育种".into(), default_cap: 2 },
    ]
}

/// Integer counting-pool primitive for mutually exclusive workforce allocation.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkforcePool {
    pub pool_id: String,
    pub display_name: String,
    pub housing_level: u32,
    pub total_capacity: u32,
    pub allocations: HashMap<String, u32>,
    pub morale_ration_enabled: bool,
}

impl Default for WorkforcePool {
    fn default() -> Self {
        Self {
            pool_id: "era1_labor".to_string(),
            display_name: "垦荒人力".to_string(),
            housing_level: 0,
            total_capacity: 1,
            allocations: HashMap::new(),
            morale_ration_enabled: false,
        }
    }
}

impl WorkforcePool {
    pub fn allocated_total(&self) -> u32 {
        self.allocations.values().copied().sum()
    }

    pub fn idle_count(&self) -> u32 {
        self.total_capacity.saturating_sub(self.allocated_total())
    }

    pub fn allocated_on(&self, node_id: &str) -> u32 {
        self.allocations.get(node_id).copied().unwrap_or(0)
    }

    /// Enforces `sum(allocations) <= total_capacity` deterministically by sorted key order.
    pub fn enforce_invariant(&mut self) {
        if self.total_capacity == 0 {
            self.total_capacity = 1;
        }
        let mut excess = self.allocated_total().saturating_sub(self.total_capacity);
        if excess == 0 {
            return;
        }
        let mut keys: Vec<String> = self.allocations.keys().cloned().collect();
        keys.sort();
        for key in keys.into_iter().rev() {
            if excess == 0 {
                break;
            }
            if let Some(count) = self.allocations.get_mut(&key) {
                let take = (*count).min(excess);
                *count -= take;
                excess -= take;
            }
        }
        self.allocations.retain(|_, v| *v > 0);
    }

    pub fn allocate_delta(
        &mut self,
        node_id: &str,
        delta: i32,
        node_cap: u32,
    ) -> Result<u32, String> {
        self.enforce_invariant();
        let current = self.allocated_on(node_id);
        if delta == 0 {
            return Ok(current);
        }
        if delta > 0 {
            let want = delta as u32;
            let idle = self.idle_count();
            if idle == 0 {
                return Err("暂无空闲人口，请先从其他岗位撤回或扩建居所".to_string());
            }
            let room = node_cap.saturating_sub(current);
            if room == 0 {
                return Err("该岗位已达编制上限".to_string());
            }
            let add = want.min(idle).min(room);
            let next = current + add;
            self.allocations.insert(node_id.to_string(), next);
            Ok(next)
        } else {
            let sub = delta.unsigned_abs();
            let next = current.saturating_sub(sub);
            if next == 0 {
                self.allocations.remove(node_id);
            } else {
                self.allocations.insert(node_id.to_string(), next);
            }
            Ok(next)
        }
    }

    pub fn fill_node(&mut self, node_id: &str, node_cap: u32) -> u32 {
        self.enforce_invariant();
        let current = self.allocated_on(node_id);
        let idle = self.idle_count();
        let room = node_cap.saturating_sub(current);
        let add = idle.min(room);
        let next = current + add;
        if next > 0 {
            self.allocations.insert(node_id.to_string(), next);
        }
        next
    }

    pub fn reclaim_all(&mut self) -> u32 {
        let released = self.allocated_total();
        self.allocations.clear();
        released
    }

    pub fn current_housing_name(&self) -> String {
        housing_tiers()
            .into_iter()
            .find(|t| t.level == self.housing_level)
            .map(|t| t.name)
            .unwrap_or_else(|| "荒野草窝".to_string())
    }

    pub fn next_housing_tier(&self) -> Option<HousingTierDef> {
        housing_tiers()
            .into_iter()
            .find(|t| t.level == self.housing_level + 1)
    }

    pub fn apply_housing_upgrade(&mut self, tier: &HousingTierDef) {
        self.housing_level = tier.level;
        self.total_capacity = self.total_capacity.max(tier.capacity);
        self.enforce_invariant();
    }

    /// Diminishing marginal cooperative speed formula: `1 + 0.6 * (n - 1)`.
    pub fn coop_speed_multiplier(n: u32) -> f64 {
        if n == 0 {
            0.0
        } else {
            1.0 + 0.6 * (n - 1) as f64
        }
    }

    pub fn morale_multiplier(&self, has_supply: bool) -> f64 {
        if self.morale_ration_enabled && has_supply {
            1.25
        } else {
            1.0
        }
    }

    pub fn to_overview(&self, has_supply: bool) -> WorkforceOverviewDto {
        let next = self.next_housing_tier();
        let nodes = default_workforce_nodes()
            .into_iter()
            .map(|meta| {
                let allocated = self.allocated_on(&meta.node_id);
                WorkforceAllocationDto {
                    node_id: meta.node_id,
                    label: meta.label,
                    allocated,
                    cap: meta.default_cap,
                }
            })
            .collect();
        WorkforceOverviewDto {
            pool_id: self.pool_id.clone(),
            display_name: self.display_name.clone(),
            housing_level: self.housing_level,
            housing_name: self.current_housing_name(),
            total_capacity: self.total_capacity,
            allocated_total: self.allocated_total(),
            idle_count: self.idle_count(),
            next_housing_name: next.as_ref().map(|t| t.name.clone()),
            next_housing_capacity: next.as_ref().map(|t| t.capacity),
            next_housing_cost: next.as_ref().map(|t| t.cost),
            morale_ration_enabled: self.morale_ration_enabled,
            morale_active: self.morale_ration_enabled && has_supply,
            allocations: nodes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkforceAllocationDto {
    pub node_id: String,
    pub label: String,
    pub allocated: u32,
    pub cap: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkforceOverviewDto {
    pub pool_id: String,
    pub display_name: String,
    pub housing_level: u32,
    pub housing_name: String,
    pub total_capacity: u32,
    pub allocated_total: u32,
    pub idle_count: u32,
    pub next_housing_name: Option<String>,
    pub next_housing_capacity: Option<u32>,
    pub next_housing_cost: Option<u64>,
    pub morale_ration_enabled: bool,
    pub morale_active: bool,
    pub allocations: Vec<WorkforceAllocationDto>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workforce_mutual_exclusion_and_fill_reclaim() {
        let mut pool = WorkforcePool::default();
        assert_eq!(pool.total_capacity, 1);
        assert_eq!(pool.idle_count(), 1);

        assert_eq!(pool.allocate_delta("farming", 1, 16).unwrap(), 1);
        assert_eq!(pool.idle_count(), 0);
        assert!(pool.allocate_delta("fishing", 1, 7).is_err());

        let next_tier = pool.next_housing_tier().unwrap();
        assert_eq!(next_tier.capacity, 2);
        pool.apply_housing_upgrade(&next_tier);
        assert_eq!(pool.idle_count(), 1);

        assert_eq!(pool.fill_node("fishing", 7), 1);
        assert_eq!(pool.allocated_total(), 2);
        assert_eq!(pool.idle_count(), 0);

        assert_eq!(pool.reclaim_all(), 2);
        assert_eq!(pool.idle_count(), 2);
    }

    #[test]
    fn coop_multiplier_and_housing_progression_match_spec() {
        assert_eq!(WorkforcePool::coop_speed_multiplier(0), 0.0);
        assert!((WorkforcePool::coop_speed_multiplier(1) - 1.0).abs() < 1e-6);
        assert!((WorkforcePool::coop_speed_multiplier(2) - 1.6).abs() < 1e-6);

        let tiers = housing_tiers();
        assert_eq!(tiers.first().unwrap().capacity, 1);
        assert_eq!(tiers.last().unwrap().capacity, MAX_WORKFORCE_CAPACITY);
    }
}
