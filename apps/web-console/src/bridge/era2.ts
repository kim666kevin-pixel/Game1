import { fetchPanel } from "./core";
import type {
  CellarPanelDto,
  CommercePanelDto,
  CraftsPanelDto,
  Era2CompendiumPanelDto,
  Era2OverviewPanelDto,
  Era2TechPanelDto,
  Era2WarehousePanelDto,
  GreenhousePanelDto,
  KitchenPanelDto,
  LivestockPanelDto,
  ManorPanelDto,
  TrusteeshipPanelDto,
  WorkshopsPanelDto,
} from "./types";

export async function fetchEra2OverviewPanel(): Promise<Era2OverviewPanelDto | null> {
  return fetchPanel<Era2OverviewPanelDto>("get_era2_overview_panel", "/api/panel/era2_overview");
}

export async function fetchEra2TrusteeshipPanel(): Promise<TrusteeshipPanelDto | null> {
  return fetchPanel<TrusteeshipPanelDto>(
    "get_era2_trusteeship_panel",
    "/api/panel/era2_trusteeship",
  );
}

export async function fetchEra2LivestockPanel(): Promise<LivestockPanelDto | null> {
  return fetchPanel<LivestockPanelDto>("get_era2_livestock_panel", "/api/panel/era2_livestock");
}

export async function fetchEra2WorkshopsPanel(): Promise<WorkshopsPanelDto | null> {
  return fetchPanel<WorkshopsPanelDto>("get_era2_workshops_panel", "/api/panel/era2_workshops");
}

export async function fetchEra2CellarPanel(): Promise<CellarPanelDto | null> {
  return fetchPanel<CellarPanelDto>("get_era2_cellar_panel", "/api/panel/era2_cellar");
}

export async function fetchEra2KitchenPanel(): Promise<KitchenPanelDto | null> {
  return fetchPanel<KitchenPanelDto>("get_era2_kitchen_panel", "/api/panel/era2_kitchen");
}

export async function fetchEra2CraftsPanel(): Promise<CraftsPanelDto | null> {
  return fetchPanel<CraftsPanelDto>("get_era2_crafts_panel", "/api/panel/era2_crafts");
}

export async function fetchEra2GreenhousePanel(): Promise<GreenhousePanelDto | null> {
  return fetchPanel<GreenhousePanelDto>("get_era2_greenhouse_panel", "/api/panel/era2_greenhouse");
}

export async function fetchEra2WarehousePanel(): Promise<Era2WarehousePanelDto | null> {
  return fetchPanel<Era2WarehousePanelDto>("get_era2_warehouse_panel", "/api/panel/era2_warehouse");
}

export async function fetchEra2CommercePanel(): Promise<CommercePanelDto | null> {
  return fetchPanel<CommercePanelDto>("get_era2_commerce_panel", "/api/panel/era2_commerce");
}

export async function fetchEra2ManorPanel(): Promise<ManorPanelDto | null> {
  return fetchPanel<ManorPanelDto>("get_era2_manor_panel", "/api/panel/era2_manor");
}

export async function fetchEra2TechPanel(): Promise<Era2TechPanelDto | null> {
  return fetchPanel<Era2TechPanelDto>("get_era2_tech_panel", "/api/panel/era2_tech");
}

export async function fetchEra2CompendiumPanel(): Promise<Era2CompendiumPanelDto | null> {
  return fetchPanel<Era2CompendiumPanelDto>("get_era2_compendium_panel", "/api/panel/era2_compendium");
}
