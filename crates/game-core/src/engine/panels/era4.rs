use super::super::prelude::*;

impl GameEngine {
    pub fn era4_overview_panel(&self) -> Era4OverviewPanelDto {
        self.era4.overview_panel_dto()
    }

    pub fn era4_grid_panel(&self) -> CityGridPanelDto {
        self.era4.grid.panel_dto(
            self.era4.workforce.total_capacity,
            self.era4.unlock_metrics.guilds_lv6_count,
        )
    }

    pub fn era4_steam_panel(&self) -> Era4SteamPanelDto {
        self.era4.steam.panel_dto()
    }

    pub fn era4_trade_panel(&self) -> Era4TradePanelDto {
        self.era4.trade.panel_dto(&self.era4.goods)
    }

    pub fn era4_bank_panel(&self) -> Era4BankPanelDto {
        let hourly = (self.era4.estimated_guild_gold_per_sec() * 3600.0).max(10_000.0);
        let unlocked_48h = self.era4.secondary_gates().bank_48h_leverage_ready;
        self.era4.bank.panel_dto(hourly, unlocked_48h)
    }

    pub fn era4_prestige_panel(&self) -> Era4PrestigePanelDto {
        let preview = self.era4.preview_legacy_points();
        self.era4
            .prestige
            .panel_dto(self.era4.legacy_points, preview)
    }

    pub fn era4_scripting_panel(&self) -> Era4ScriptingPanelDto {
        self.era4.scripting.panel_dto()
    }

    pub fn era4_guilds_panel(&self) -> Era4GuildsPanelDto {
        self.era4.guilds.panel_dto()
    }

    pub fn era4_notables_panel(&self) -> Era4NotablesPanelDto {
        self.era4.notables.panel_dto()
    }

    pub fn era4_print_luxury_panel(&self) -> Era4PrintLuxuryPanelDto {
        let eval = self.era4.grid.evaluate();
        let civic_met = eval.net_pollution <= 0
            && self.era4.unlock_metrics.has_waterworks
            && self.era4.unlock_metrics.has_police_station;
        self.era4
            .print_luxury
            .panel_dto(eval.morale_penalty_pct, civic_met)
    }

    pub fn era4_military_council_panel(&self) -> Era4MilitaryCouncilPanelDto {
        let eval = self.era4.grid.evaluate();
        let soldiers = self.era4.workforce.allocated_on("soldier");
        let volley = self.era4.expedition_volley_secs > 0.0;
        let council_6 = self.era4.secondary_gates().council_6_slots_ready;
        self.era4
            .military_council
            .panel_dto(eval.net_pollution, soldiers, volley, council_6)
    }

    pub fn era4_progression_panel(&self) -> Era4ProgressionPanelDto {
        self.era4.progression.panel_dto(
            self.era4.workforce.total_capacity,
            self.era4.military_council.max_stage_cleared,
            self.era4.military_council.has_jade_seal_fragment,
            self.era4.prestige.reincarnation_count,
            self.era4.guilds.average_guild_level(),
            self.era4.guild_gold.to_f64_clamped(),
            &self.era4.clues,
        )
    }
}
