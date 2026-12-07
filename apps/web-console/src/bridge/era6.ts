import { fetchPanel, httpJson, invokeCommand, isTauriRuntime } from "./core";
import type {
  Era6CentralBankWarehousePanelDto,
  Era6CompendiumPanelDto,
  Era6CouncilExpeditionPanelDto,
  Era6FarmUniversityPanelDto,
  Era6GridComputePanelDto,
  Era6OverviewPanelDto,
  Era6PrestigeTimelinesPanelDto,
  Era6TechPanelDto,
  Era6WondersSparkPanelDto,
} from "./types";

export async function fetchEra6OverviewPanel(): Promise<Era6OverviewPanelDto | null> {
  return fetchPanel<Era6OverviewPanelDto>("get_era6_overview_panel", "/api/panel/era6_overview");
}

export async function fetchEra6GridComputePanel(): Promise<Era6GridComputePanelDto | null> {
  return fetchPanel<Era6GridComputePanelDto>(
    "get_era6_grid_compute_panel",
    "/api/panel/era6_grid_compute",
  );
}

export async function fetchEra6BankWarehousePanel(
  categoryFilter?: string,
): Promise<Era6CentralBankWarehousePanelDto | null> {
  if (isTauriRuntime()) {
    return invokeCommand<Era6CentralBankWarehousePanelDto>("get_era6_bank_warehouse_panel", {
      categoryFilter: categoryFilter ?? null,
    });
  }
  const q = categoryFilter ? `?category=${encodeURIComponent(categoryFilter)}` : "";
  return httpJson<Era6CentralBankWarehousePanelDto>(`/api/panel/era6_bank_warehouse${q}`);
}

export async function fetchEra6FarmUniversityPanel(): Promise<Era6FarmUniversityPanelDto | null> {
  return fetchPanel<Era6FarmUniversityPanelDto>(
    "get_era6_farm_university_panel",
    "/api/panel/era6_farm_university",
  );
}

export async function fetchEra6PrestigeTimelinesPanel(): Promise<Era6PrestigeTimelinesPanelDto | null> {
  return fetchPanel<Era6PrestigeTimelinesPanelDto>(
    "get_era6_prestige_timelines_panel",
    "/api/panel/era6_prestige_timelines",
  );
}

export async function fetchEra6CouncilExpeditionPanel(): Promise<Era6CouncilExpeditionPanelDto | null> {
  return fetchPanel<Era6CouncilExpeditionPanelDto>(
    "get_era6_council_expedition_panel",
    "/api/panel/era6_council_expedition",
  );
}

export async function fetchEra6WondersSparkPanel(): Promise<Era6WondersSparkPanelDto | null> {
  return fetchPanel<Era6WondersSparkPanelDto>(
    "get_era6_wonders_spark_panel",
    "/api/panel/era6_wonders_spark",
  );
}

export async function fetchEra6TechPanel(): Promise<Era6TechPanelDto | null> {
  return fetchPanel<Era6TechPanelDto>("get_era6_tech_panel", "/api/panel/era6_tech");
}

export async function fetchEra6CompendiumPanel(): Promise<Era6CompendiumPanelDto | null> {
  return fetchPanel<Era6CompendiumPanelDto>(
    "get_era6_compendium_panel",
    "/api/panel/era6_compendium",
  );
}
