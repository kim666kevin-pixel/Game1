use super::super::prelude::*;

impl GameEngine {
    pub fn era6_overview_panel(&self) -> Era6OverviewPanelDto {
        self.era6.overview_panel()
    }

    pub fn era6_grid_compute_panel(&self) -> Era6GridComputePanelDto {
        self.era6
            .grid_compute_panel(self.era1_orchard_carbon_units())
    }

    pub fn era6_bank_warehouse_panel(
        &self,
        category_filter: Option<&str>,
    ) -> Era6CentralBankWarehousePanelDto {
        self.era6.bank_warehouse_panel(category_filter)
    }

    pub fn era6_farm_university_panel(&self) -> Era6FarmUniversityPanelDto {
        self.era6.farm_university_panel()
    }

    pub fn era6_prestige_timelines_panel(&self) -> Era6PrestigeTimelinesPanelDto {
        self.era6.prestige_timelines_panel()
    }

    pub fn era6_council_expedition_panel(&self) -> Era6CouncilExpeditionPanelDto {
        self.era6.council_expedition_panel()
    }

    pub fn era6_wonders_spark_panel(&self) -> Era6WondersSparkPanelDto {
        self.era6.wonders_spark_panel()
    }

    pub fn era6_tech_panel(&self) -> Era6TechPanelDto {
        self.era6.tech_panel(self.era1_orchard_carbon_units())
    }

    pub fn era6_compendium_panel(&self) -> Era6CompendiumPanelDto {
        self.era6
            .compendium_panel(self.total_game_compendium_count())
    }

    pub fn total_game_compendium_count(&self) -> usize {
        self.discovered_crops.len()
            + self.fishing.discovered_fish.len()
            + self.ecology.discovered_insects.len()
            + self.era2_compendium_counts().0
            + self.era3.progression.discovered_compendium.len()
            + self.era4.progression.discovered_compendium.len()
            + self
                .era5
                .progression
                .compendium_states
                .values()
                .filter(|s| **s == CompendiumEntryState::Discovered)
                .count()
            + self.era6.progression.compendium_counts().0
    }
}
