use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// Fixed evaluation order: Effective = (Base + Add) * (1 + AdditiveMul) * MultiplicativeMul ^ Exp
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModifierOp {
    Add,
    AddMul,
    Mul,
    Exp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modifier {
    pub id: String,
    pub target_tag: String,
    pub op: ModifierOp,
    pub value: f64,
}

#[derive(Debug, Clone, Copy)]
struct AggregatedStat {
    add: f64,
    add_mul: f64,
    mul: f64,
    exp: f64,
}

impl Default for AggregatedStat {
    fn default() -> Self {
        Self {
            add: 0.0,
            add_mul: 0.0,
            mul: 1.0,
            exp: 1.0,
        }
    }
}

/// Dirty-tag invalidation cache for O(1) stat lookup during ticks and 60s offline steps.
#[derive(Debug, Default)]
pub struct StatCache {
    modifiers: Vec<Modifier>,
    dirty_tags: HashSet<String>,
    cached: HashMap<String, AggregatedStat>,
}

impl StatCache {
    pub fn upsert_modifier(&mut self, modifier: Modifier) {
        self.dirty_tags.insert(modifier.target_tag.clone());
        if let Some(existing) = self.modifiers.iter_mut().find(|m| m.id == modifier.id) {
            self.dirty_tags.insert(existing.target_tag.clone());
            *existing = modifier;
        } else {
            self.modifiers.push(modifier);
        }
    }

    pub fn remove_modifier(&mut self, id: &str) {
        if let Some(pos) = self.modifiers.iter().position(|m| m.id == id) {
            let removed = self.modifiers.remove(pos);
            self.dirty_tags.insert(removed.target_tag);
        }
    }

    pub fn evaluate(&mut self, tag: &str, base: f64) -> f64 {
        if self.dirty_tags.contains(tag) || !self.cached.contains_key(tag) {
            self.recompute_tag(tag);
        }
        let agg = self.cached.get(tag).copied().unwrap_or_default();
        let linear = (base + agg.add) * (1.0 + agg.add_mul) * agg.mul;
        if linear <= 0.0 {
            0.0
        } else {
            linear.powf(agg.exp)
        }
    }

    fn recompute_tag(&mut self, tag: &str) {
        let mut agg = AggregatedStat::default();
        for m in self.modifiers.iter().filter(|m| m.target_tag == tag) {
            match m.op {
                ModifierOp::Add => agg.add += m.value,
                ModifierOp::AddMul => agg.add_mul += m.value,
                ModifierOp::Mul => agg.mul *= m.value,
                ModifierOp::Exp => agg.exp *= m.value,
            }
        }
        self.cached.insert(tag.to_string(), agg);
        self.dirty_tags.remove(tag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifier_evaluation_order_and_cache() {
        let mut cache = StatCache::default();
        cache.upsert_modifier(Modifier {
            id: "m1".into(),
            target_tag: "farming".into(),
            op: ModifierOp::Add,
            value: 5.0,
        });
        cache.upsert_modifier(Modifier {
            id: "m2".into(),
            target_tag: "farming".into(),
            op: ModifierOp::AddMul,
            value: 0.5,
        });
        cache.upsert_modifier(Modifier {
            id: "m3".into(),
            target_tag: "farming".into(),
            op: ModifierOp::Mul,
            value: 2.0,
        });
        // (10 + 5) * (1 + 0.5) * 2 = 45.0
        assert!((cache.evaluate("farming", 10.0) - 45.0).abs() < 1e-6);
    }
}
