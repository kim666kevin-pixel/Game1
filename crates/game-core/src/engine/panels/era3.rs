use super::super::prelude::*;

impl GameEngine {
    pub fn era3_overview_panel(&self) -> Era3OverviewPanelDto {
        self.era3.overview_dto()
    }

    pub fn era3_wilderness_panel(&self) -> Era3WildernessPanelDto {
        let route_maps = self.era3.shipping.active_route_map_ids();
        self.era3.wilderness.panel_dto(&route_maps)
    }

    pub fn era3_metallurgy_panel(&self) -> Era3MetallurgyPanelDto {
        self.era3.metallurgy.panel_dto()
    }

    pub fn era3_shipping_panel(&self) -> Era3ShippingPanelDto {
        self.era3.shipping.panel_dto()
    }

    pub fn era3_market_panel(&self) -> Era3MarketPanelDto {
        self.era3.market.panel_dto(&self.era3.goods)
    }

    pub fn era3_hydro_panel(&self) -> Era3HydroPanelDto {
        let dam_unlocked = self.era3.secondary_gates().dam_flywheel_unlocked;
        self.era3.hydro.panel_dto(dam_unlocked)
    }

    pub fn era3_civic_panel(&self) -> Era3CivicPanelDto {
        self.era3.civic.panel_dto()
    }

    pub fn era3_research_panel(&self) -> Era3ResearchPanelDto {
        self.era3.research.panel_dto()
    }

    pub fn era3_militia_panel(&self) -> Era3MilitiaPanelDto {
        self.era3.militia.panel_dto(
            self.era3.workforce.allocated_on("militia"),
            self.era3.metallurgy.highest_equip_tier,
            self.era3.metallurgy.gold_gear_count,
            self.era3.militia_inspire_secs > 0.0,
            self.era3.research.has_set("set_05"),
        )
    }

    pub fn era3_governance_panel(&self) -> Era3GovernancePanelDto {
        self.era3.governance.panel_dto()
    }

    pub fn era3_progression_panel(&self) -> Era3ProgressionPanelDto {
        self.era3.progression.panel_dto(
            &self.era3.clues,
            self.era3.workforce.total_capacity,
            self.era3.militia.max_stage_cleared,
            self.era3.research.repaired_relics.len(),
            self.era3.town_coins.to_f64_clamped(),
            self.era3.hydro.effective_output_kw,
            self.era3.metallurgy.total_batches,
        )
    }

}
