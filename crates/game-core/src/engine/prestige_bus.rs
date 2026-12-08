use super::prelude::*;

/// Shared Era 1-4 permanent compendium, relic, badge, and discovery whitelist
/// preserved across both Tier-1 (Era 4) and Tier-2 (Era 6) reincarnations.
struct Era1To4PermanentWhitelist {
    e1_discovered_fish: Vec<String>,
    e1_discovered_forage: Vec<String>,
    e2_traits: Vec<String>,
    e2_shinies: Vec<String>,
    e2_species_mastery: std::collections::HashMap<String, u32>,
    e2_dishes: Vec<String>,
    e2_dyes: Vec<String>,
    e2_hinted: Vec<String>,
    e3_repaired_relics: Vec<String>,
    e3_fragments_total: u64,
    e3_comp_disc: Vec<String>,
    e3_comp_hint: Vec<String>,
    e4_terrain_badges: Vec<String>,
    e4_notables: std::collections::HashMap<String, crate::era4::notables::NotableRuntime>,
    e4_comp_disc: Vec<String>,
    e4_comp_hint: Vec<String>,
}

impl Era1To4PermanentWhitelist {
    fn capture(engine: &GameEngine) -> Self {
        Self {
            e1_discovered_fish: engine.fishing.discovered_fish.clone(),
            e1_discovered_forage: engine.foraging.discovered_items.clone(),
            e2_traits: engine.era2.livestock.discovered_traits.clone(),
            e2_shinies: engine.era2.livestock.discovered_shinies.clone(),
            e2_species_mastery: engine.era2.livestock.species_mastery.clone(),
            e2_dishes: engine.era2.kitchen.discovered_dishes.clone(),
            e2_dyes: engine.era2.crafts.unlocked_dyes.clone(),
            e2_hinted: engine.era2.progression.hinted_entries.clone(),
            e3_repaired_relics: engine.era3.research.repaired_relics.clone(),
            e3_fragments_total: engine.era3.research.fragments_total,
            e3_comp_disc: engine.era3.progression.discovered_compendium.clone(),
            e3_comp_hint: engine.era3.progression.hinted_compendium.clone(),
            e4_terrain_badges: engine.era4.prestige.completed_terrain_badges.clone(),
            e4_notables: engine.era4.notables.notables.clone(),
            e4_comp_disc: engine.era4.progression.discovered_compendium.clone(),
            e4_comp_hint: engine.era4.progression.hinted_compendium.clone(),
        }
    }

    fn reset_and_restore_era1_to_3(&self, engine: &mut GameEngine) {
        // Era 1 run state reset (preserving genetics, mastery, compendium_state, discovered_crops, heirlooms, chronicles, companion_lineages, and fish/forage discoveries)
        engine.plots = starter_plots();
        engine.resources.clear();
        engine.resources.insert("coin".to_string(), BigNumber::zero());
        engine.resources.insert("wheat".to_string(), BigNumber::zero());
        engine.inventory = InventoryState::default();
        engine.workforce = WorkforcePool::default();
        engine.total_harvests = 0;
        engine.completed_tasks = 0;
        engine.lifetime_coins_earned = 0.0;
        engine.unlocked_techs.clear();
        engine.endgame = EndgameState::default();
        engine.tools = ToolsState::default();
        engine.totem_grid = TotemGridState::default();
        engine.tea = TeaState::default();
        engine.irrigation_tier = 0;
        engine.reclaim_queue = ReclaimQueueState::default();
        engine.events_state = EventsState::default();
        engine.active_tasks.clear();
        engine.foraging = ForagingState::default();
        engine.foraging.discovered_items = self.e1_discovered_forage.clone();
        engine.fishing = FishingState::default();
        engine.fishing.discovered_fish = self.e1_discovered_fish.clone();

        // Era 2 reset & whitelist restore
        engine.era2 = Era2State::default();
        engine.era2.livestock.discovered_traits = self.e2_traits.clone();
        engine.era2.livestock.discovered_shinies = self.e2_shinies.clone();
        engine.era2.livestock.species_mastery = self.e2_species_mastery.clone();
        engine.era2.kitchen.discovered_dishes = self.e2_dishes.clone();
        engine.era2.crafts.unlocked_dyes = self.e2_dyes.clone();
        engine.era2.progression.hinted_entries = self.e2_hinted.clone();

        // Era 3 reset & whitelist restore
        engine.era3 = Era3State::default();
        engine.era3.research.repaired_relics = self.e3_repaired_relics.clone();
        engine.era3.research.fragments_total = self.e3_fragments_total;
        engine.era3.progression.discovered_compendium = self.e3_comp_disc.clone();
        engine.era3.progression.hinted_compendium = self.e3_comp_hint.clone();
    }

    fn restore_era4_common(&self, engine: &mut GameEngine) {
        engine.era4.prestige.completed_terrain_badges = self.e4_terrain_badges.clone();
        engine.era4.notables.notables = self.e4_notables.clone();
        engine.era4.progression.discovered_compendium = self.e4_comp_disc.clone();
        engine.era4.progression.hinted_compendium = self.e4_comp_hint.clone();
    }
}

impl GameEngine {
    pub fn execute_era6_reincarnation(&mut self, doctrine_id: &str) -> Result<String, String> {
        if !self.era6.unlocked {
            return Err("尚未解锁时代 6，无法执行【文明纪元重演】".to_string());
        }
        let cat = crate::era6::catalog::prestige_challenges_timelines_catalog();
        let doctrine = cat
            .civilization_doctrines
            .iter()
            .find(|d| d.id == doctrine_id)
            .ok_or_else(|| format!("未知文明流派：{doctrine_id}"))?;
        let preview_genes = self.era6.prestige_timelines.preview_genes(
            self.era6.era6_total_credits_earned.to_f64_clamped(),
            self.era6.unlock_metrics.expedition_stage_cleared,
            self.era6.unlock_metrics.completed_total_wonders_count,
        );
        if preview_genes == 0 {
            return Err("当前时代 6 累计信用点尚未达到【文明纪元重演】结算门槛".to_string());
        }

        // 1. Settle genes, challenges, doctrine, and reincarnation count
        self.era6.civilization_genes += preview_genes;
        self.era6.prestige_timelines.total_genes_earned += preview_genes;
        self.era6.prestige_timelines.reincarnation_count += 1;
        let settled_challenges = self.era6.prestige_timelines.settle_active_challenges();
        self.era6.prestige_timelines.speedrun_elapsed_secs = 0.0;
        self.era6.prestige_timelines.speedrun_failed = false;
        self.era6.prestige_timelines.active_doctrine_id = Some(doctrine.id.clone());
        if !self
            .era6
            .prestige_timelines
            .completed_doctrines
            .contains(&doctrine.id)
        {
            self.era6
                .prestige_timelines
                .completed_doctrines
                .push(doctrine.id.clone());
        }

        // 2. Whitelist snapshots from Era 1-5
        let e1_4_whitelist = Era1To4PermanentWhitelist::capture(self);
        let e5_wonders = self.era5.wonders.wonders.clone();
        let e5_notables = self.era5.cabinet_diplomacy.hired_notables.clone();
        let e5_comp_states = self.era5.progression.compendium_states.clone();

        // Whitelist snapshots from Era 6
        self.era6.wonders_spark.sync_blueprints();
        let preserved_wonder_blueprints = self.era6.wonders_spark.blueprint_unlocked_wonders.clone();
        let preserved_prestige_timelines = self.era6.prestige_timelines.clone();
        let preserved_genes = self.era6.civilization_genes;
        let preserved_total_wonders = self.era6.unlock_metrics.completed_total_wonders_count;
        let preserved_mid_final_wonders = self.era6.unlock_metrics.completed_mid_final_wonders_count;
        let preserved_mid_wonders = self.era6.unlock_metrics.completed_mid_wonders_count;

        // 3. Reset Era 1-5 conventional progress + Era 4 Tier-1 prestige (genetics, compendium_state, heirlooms, chronicles, lineages remain on GameEngine)
        e1_4_whitelist.reset_and_restore_era1_to_3(self);

        self.era4 = Era4State::default();
        e1_4_whitelist.restore_era4_common(self);

        self.era5 = Era5State::default();
        self.era5.wonders.wonders = e5_wonders;
        self.era5.cabinet_diplomacy.hired_notables = e5_notables;
        self.era5.progression.compendium_states = e5_comp_states;

        // 4. Reset Era 6 run state & restore Tier-2 whitelist (blueprints & counts preserved; entity wonder yields reset)
        self.era6 = Era6State::default();
        self.era6.unlocked = true;
        self.era6.wonders_spark.blueprint_unlocked_wonders = preserved_wonder_blueprints;
        self.era6.prestige_timelines = preserved_prestige_timelines;
        self.era6.civilization_genes = preserved_genes;
        self.era6.unlock_metrics.completed_total_wonders_count = preserved_total_wonders;
        self.era6.unlock_metrics.completed_mid_final_wonders_count = preserved_mid_final_wonders;
        self.era6.unlock_metrics.completed_mid_wonders_count = preserved_mid_wonders;
        self.era6.add_starting_credits(ERA6_STARTING_CREDITS_CAP);
        let orchard_units = self.era1_orchard_carbon_units();
        self.era6.sync_metrics(orchard_units);

        let challenge_note = if settled_challenges.is_empty() {
            String::new()
        } else {
            format!("，并结算 {} 项挑战星级", settled_challenges.len())
        };
        let msg = format!(
            "完成第 {} 次二层大转生【文明纪元重演】！选择流派「{}」，结算 +{preview_genes} 文明基因{challenge_note}！",
            self.era6.prestige_timelines.reincarnation_count, doctrine.name
        );
        self.push_event(msg.clone(), Some("fx_unlock"));
        push_chronicle(
            &mut self.chronicles,
            ChronicleEntry {
                ts_ms: self.last_tick_ms,
                era: 6,
                tag: "reincarnation".to_string(),
                text: format!(
                    "文明纪元重演第 {} 轮：流派「{}」，结算 +{preview_genes} 文明基因。",
                    self.era6.prestige_timelines.reincarnation_count, doctrine.name
                ),
            },
        );
        Ok(msg)
    }

    pub fn execute_era4_reincarnation(&mut self, terrain_id: &str) -> Result<String, String> {
        if !self.era4.unlocked {
            return Err("尚未解锁时代 4，无法执行【薪火传承】".to_string());
        }
        if self.era5.unlocked || self.era6.unlocked {
            return Err("已解锁时代 5 或时代 6，禁止反向执行时代 4【薪火传承】".to_string());
        }
        if self.era4.bank.active_loan.is_some() {
            return Err("当前尚有未结清的商会银行贷款，请先还清后再执行【薪火传承】".to_string());
        }
        let preview = self.era4.preview_legacy_points();
        if preview <= 0.0 {
            return Err("当前累计商埠金币尚未达到【薪火传承】结算门槛".to_string());
        }
        let terrain_name = self
            .era4
            .prestige
            .record_reincarnation(terrain_id, preview)?;
        self.era4.legacy_points += preview;

        // 1. Whitelist snapshots from Era 1-4
        let e1_4_whitelist = Era1To4PermanentWhitelist::capture(self);

        // 2. Whitelist snapshots from Era 4 Tier-1 specific state
        let preserved_prestige = self.era4.prestige.clone();
        let preserved_scripting = self.era4.scripting.clone();
        let preserved_legacy_pts = self.era4.legacy_points;
        let starting_gold_bonus =
            2_000.0 * (1.0 + preserved_prestige.blueprint_bonus("starting_gold_mult"));

        // 3. Reset Era 1-3 & restore shared whitelist
        e1_4_whitelist.reset_and_restore_era1_to_3(self);

        // 4. Reset Era 4 run & restore prestige + scripting + notables + compendium + legacy points
        self.era4 = Era4State::default();
        self.era4.unlocked = true;
        self.era4.prestige = preserved_prestige;
        self.era4.scripting = preserved_scripting;
        e1_4_whitelist.restore_era4_common(self);
        self.era4.legacy_points = preserved_legacy_pts;
        self.era4.unlock_metrics.prestige_count = self.era4.prestige.reincarnation_count;
        self.era4.trade.ensure_starter_cities();
        self.era4.guilds.ensure_initialized();
        self.era4.military_council.ensure_initialized();
        self.era4.add_starting_guild_gold(starting_gold_bonus);
        self.era4.sync_grid_metrics();
        self.era4.sync_m2_metrics();
        self.era4.sync_m4_metrics();
        self.era4.sync_m5_metrics();

        let msg = format!(
            "完成第 {} 次【薪火传承 · 迁都拓荒】！迁往「{terrain_name}」，获得 +{preview:.0} 传承蓝图点，全部基因/血统/精通/图鉴/圣物/传家宝/脚本 100% 永久保留！",
            self.era4.prestige.reincarnation_count
        );
        self.push_event(msg.clone(), Some("fx_unlock"));
        push_chronicle(
            &mut self.chronicles,
            ChronicleEntry {
                ts_ms: self.last_tick_ms,
                era: 4,
                tag: "prestige".to_string(),
                text: format!(
                    "薪火传承第 {} 轮：迁都「{terrain_name}」，结算 +{preview:.0} 传承蓝图点。",
                    self.era4.prestige.reincarnation_count
                ),
            },
        );
        Ok(msg)
    }

}
