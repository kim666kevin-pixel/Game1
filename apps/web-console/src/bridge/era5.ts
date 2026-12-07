import { fetchPanel } from "./core";
import type {
  Era5CabinetPolicyPanelDto,
  Era5CompendiumPanelDto,
  Era5DiplomacyMuseumPanelDto,
  Era5FrontierPanelDto,
  Era5FuturesWarehousePanelDto,
  Era5HeavyIndustryPanelDto,
  Era5OceanVoyagePanelDto,
  Era5OverviewPanelDto,
  Era5ProvincesPanelDto,
  Era5RailwaysGovernorsPanelDto,
  Era5TechPanelDto,
  Era5WondersPanelDto,
} from "./types";

export async function fetchEra5OverviewPanel(): Promise<Era5OverviewPanelDto | null> {
  return fetchPanel<Era5OverviewPanelDto>("get_era5_overview_panel", "/api/panel/era5_overview");
}

export async function fetchEra5ProvincesPanel(): Promise<Era5ProvincesPanelDto | null> {
  return fetchPanel<Era5ProvincesPanelDto>(
    "get_era5_provinces_panel",
    "/api/panel/era5_provinces",
  );
}

export async function fetchEra5FuturesWarehousePanel(): Promise<Era5FuturesWarehousePanelDto | null> {
  return fetchPanel<Era5FuturesWarehousePanelDto>(
    "get_era5_futures_warehouse_panel",
    "/api/panel/era5_futures_warehouse",
  );
}

export async function fetchEra5HeavyIndustryPanel(): Promise<Era5HeavyIndustryPanelDto | null> {
  return fetchPanel<Era5HeavyIndustryPanelDto>(
    "get_era5_heavy_industry_panel",
    "/api/panel/era5_heavy_industry",
  );
}

export async function fetchEra5RailwaysGovernorsPanel(): Promise<Era5RailwaysGovernorsPanelDto | null> {
  return fetchPanel<Era5RailwaysGovernorsPanelDto>(
    "get_era5_railways_governors_panel",
    "/api/panel/era5_railways_governors",
  );
}

export async function fetchEra5CabinetPolicyPanel(): Promise<Era5CabinetPolicyPanelDto | null> {
  return fetchPanel<Era5CabinetPolicyPanelDto>(
    "get_era5_cabinet_policy_panel",
    "/api/panel/era5_cabinet_policy",
  );
}

export async function fetchEra5DiplomacyMuseumPanel(): Promise<Era5DiplomacyMuseumPanelDto | null> {
  return fetchPanel<Era5DiplomacyMuseumPanelDto>(
    "get_era5_diplomacy_museum_panel",
    "/api/panel/era5_diplomacy_museum",
  );
}

export async function fetchEra5OceanVoyagePanel(): Promise<Era5OceanVoyagePanelDto | null> {
  return fetchPanel<Era5OceanVoyagePanelDto>(
    "get_era5_ocean_voyage_panel",
    "/api/panel/era5_ocean_voyage",
  );
}

export async function fetchEra5FrontierPanel(): Promise<Era5FrontierPanelDto | null> {
  return fetchPanel<Era5FrontierPanelDto>("get_era5_frontier_panel", "/api/panel/era5_frontier");
}

export async function fetchEra5WondersPanel(): Promise<Era5WondersPanelDto | null> {
  return fetchPanel<Era5WondersPanelDto>("get_era5_wonders_panel", "/api/panel/era5_wonders");
}

export async function fetchEra5TechPanel(): Promise<Era5TechPanelDto | null> {
  return fetchPanel<Era5TechPanelDto>("get_era5_tech_panel", "/api/panel/era5_tech");
}

export async function fetchEra5CompendiumPanel(): Promise<Era5CompendiumPanelDto | null> {
  return fetchPanel<Era5CompendiumPanelDto>(
    "get_era5_compendium_panel",
    "/api/panel/era5_compendium",
  );
}
