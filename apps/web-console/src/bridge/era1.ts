import { fetchPanel } from "./core";
import type {
  CompanionsPanelDto,
  CompendiumEndgamePanelDto,
  CraftPanelDto,
  EcologyPanelDto,
  FarmingPanelDto,
  FishingPanelDto,
  ForagingPanelDto,
  InventoryPanelDto,
  ProgressionPanelDto,
  TasksPanelDto,
  TechPanelDto,
  WonderPanelDto,
} from "./types";

export async function fetchFarmingPanel(): Promise<FarmingPanelDto | null> {
  return fetchPanel<FarmingPanelDto>("get_farming_panel", "/api/panel/farming");
}

export async function fetchFishingPanel(): Promise<FishingPanelDto | null> {
  return fetchPanel<FishingPanelDto>("get_fishing_panel", "/api/panel/fishing");
}

export async function fetchProgressionPanel(): Promise<ProgressionPanelDto | null> {
  return fetchPanel<ProgressionPanelDto>("get_progression_panel", "/api/panel/progression");
}

export async function fetchInventoryPanel(): Promise<InventoryPanelDto | null> {
  return fetchPanel<InventoryPanelDto>("get_inventory_panel", "/api/panel/inventory");
}

export async function fetchTasksPanel(): Promise<TasksPanelDto | null> {
  return fetchPanel<TasksPanelDto>("get_tasks_panel", "/api/panel/tasks");
}

export async function fetchTechPanel(): Promise<TechPanelDto | null> {
  return fetchPanel<TechPanelDto>("get_tech_panel", "/api/panel/tech");
}

export async function fetchEcologyPanel(): Promise<EcologyPanelDto | null> {
  return fetchPanel<EcologyPanelDto>("get_ecology_panel", "/api/panel/ecology");
}

export async function fetchForagingPanel(): Promise<ForagingPanelDto | null> {
  return fetchPanel<ForagingPanelDto>("get_foraging_panel", "/api/panel/foraging");
}

export async function fetchCompanionsPanel(): Promise<CompanionsPanelDto | null> {
  return fetchPanel<CompanionsPanelDto>("get_companions_panel", "/api/panel/companions");
}

export async function fetchCraftPanel(): Promise<CraftPanelDto | null> {
  return fetchPanel<CraftPanelDto>("get_craft_panel", "/api/panel/craft");
}

export async function fetchWonderPanel(): Promise<WonderPanelDto | null> {
  return fetchPanel<WonderPanelDto>("get_wonder_panel", "/api/panel/wonder");
}

export async function fetchCompendiumPanel(): Promise<CompendiumEndgamePanelDto | null> {
  return fetchPanel<CompendiumEndgamePanelDto>("get_compendium_panel", "/api/panel/compendium");
}
