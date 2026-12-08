use super::super::prelude::*;

impl GameEngine {
    pub fn era5_overview_panel(&self) -> Era5OverviewPanelDto {
        self.era5.overview_panel()
    }

    pub fn era1_orchard_carbon_units(&self) -> u32 {
        let perennial_plots = self
            .plots
            .iter()
            .filter(|p| {
                find_crop(&self.crops, &p.crop_id)
                    .map(|c| c.category == CropCategory::Perennial)
                    .unwrap_or(false)
            })
            .count() as u32;
        perennial_plots * 5 + self.bonsai.stage * 2
    }

    pub fn era5_provinces_panel(&self) -> Era5ProvincesPanelDto {
        self.era5.provinces_panel()
    }

    pub fn era5_futures_warehouse_panel(&self) -> Era5FuturesWarehousePanelDto {
        let eff_focus = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .effective_focus(self.focus_energy);
        self.era5.futures_warehouse_panel(eff_focus)
    }

    pub fn era5_heavy_industry_panel(&self) -> Era5HeavyIndustryPanelDto {
        self.era5.heavy_industry_panel()
    }

    pub fn era5_museum_counts(&self) -> CrossEraMuseumCounts {
        CrossEraMuseumCounts {
            era1_fish_count: self.fishing.discovered_fish.len(),
            era1_insect_count: self.ecology.discovered_insects.len(),
            era2_vintage_count: self.era2.cellar.legendary_uncorked as usize,
            era3_relics_count: self.era3.research.repaired_relics.len(),
            era4_luxury_count: self.era4.print_luxury.total_luxury_crafted as usize,
            era5_voyage_count: self.era5.voyage_frontier.discovered_islands.len(),
            era5_frontier_count: self.era5.unlock_metrics.frontier_stage_cleared as usize,
            era5_wonder_count: self.era5.unlock_metrics.completed_wonders_count,
        }
    }

    pub fn era5_railways_governors_panel(&self) -> Era5RailwaysGovernorsPanelDto {
        self.era5.railways_governors_panel()
    }

    pub fn era5_cabinet_policy_panel(&self) -> Era5CabinetPolicyPanelDto {
        self.era5.cabinet_policy_panel()
    }

    pub fn era5_diplomacy_museum_panel(&self) -> Era5DiplomacyMuseumPanelDto {
        self.era5.diplomacy_museum_panel(self.era5_museum_counts())
    }

    pub fn era5_ocean_voyage_panel(&self) -> Era5OceanVoyagePanelDto {
        self.era5.ocean_voyage_panel()
    }

    pub fn era5_frontier_panel(&self) -> Era5FrontierPanelDto {
        let eff_focus = self
            .era6
            .prestige_timelines
            .active_modifiers()
            .effective_focus(self.focus_energy);
        self.era5.frontier_panel(eff_focus)
    }

    pub fn era5_wonders_panel(&self) -> Era5WondersPanelDto {
        self.era5.wonders_panel()
    }

    pub fn era5_tech_panel(&self) -> Era5TechPanelDto {
        self.era5.tech_panel()
    }

    pub fn era5_compendium_panel(&self) -> Era5CompendiumPanelDto {
        self.era5.compendium_panel()
    }

}
