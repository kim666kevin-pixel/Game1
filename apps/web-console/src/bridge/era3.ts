import { fetchPanel } from "./core";
import type {
  Era3CivicPanelDto,
  Era3GovernancePanelDto,
  Era3HydroPanelDto,
  Era3MarketPanelDto,
  Era3MetallurgyPanelDto,
  Era3MilitiaPanelDto,
  Era3OverviewPanelDto,
  Era3ProgressionPanelDto,
  Era3ResearchPanelDto,
  Era3ShippingPanelDto,
  Era3WildernessPanelDto,
} from "./types";

export async function fetchEra3OverviewPanel(): Promise<Era3OverviewPanelDto | null> {
  return fetchPanel<Era3OverviewPanelDto>("get_era3_overview_panel", "/api/panel/era3_overview");
}

export async function fetchEra3WildernessPanel(): Promise<Era3WildernessPanelDto | null> {
  return fetchPanel<Era3WildernessPanelDto>(
    "get_era3_wilderness_panel",
    "/api/panel/era3_wilderness",
  );
}

export async function fetchEra3MetallurgyPanel(): Promise<Era3MetallurgyPanelDto | null> {
  return fetchPanel<Era3MetallurgyPanelDto>(
    "get_era3_metallurgy_panel",
    "/api/panel/era3_metallurgy",
  );
}

export async function fetchEra3ShippingPanel(): Promise<Era3ShippingPanelDto | null> {
  return fetchPanel<Era3ShippingPanelDto>("get_era3_shipping_panel", "/api/panel/era3_shipping");
}

export async function fetchEra3MarketPanel(): Promise<Era3MarketPanelDto | null> {
  return fetchPanel<Era3MarketPanelDto>("get_era3_market_panel", "/api/panel/era3_market");
}

export async function fetchEra3HydroPanel(): Promise<Era3HydroPanelDto | null> {
  return fetchPanel<Era3HydroPanelDto>("get_era3_hydro_panel", "/api/panel/era3_hydro");
}

export async function fetchEra3CivicPanel(): Promise<Era3CivicPanelDto | null> {
  return fetchPanel<Era3CivicPanelDto>("get_era3_civic_panel", "/api/panel/era3_civic");
}

export async function fetchEra3ResearchPanel(): Promise<Era3ResearchPanelDto | null> {
  return fetchPanel<Era3ResearchPanelDto>("get_era3_research_panel", "/api/panel/era3_research");
}

export async function fetchEra3MilitiaPanel(): Promise<Era3MilitiaPanelDto | null> {
  return fetchPanel<Era3MilitiaPanelDto>("get_era3_militia_panel", "/api/panel/era3_militia");
}

export async function fetchEra3GovernancePanel(): Promise<Era3GovernancePanelDto | null> {
  return fetchPanel<Era3GovernancePanelDto>(
    "get_era3_governance_panel",
    "/api/panel/era3_governance",
  );
}

export async function fetchEra3ProgressionPanel(): Promise<Era3ProgressionPanelDto | null> {
  return fetchPanel<Era3ProgressionPanelDto>(
    "get_era3_progression_panel",
    "/api/panel/era3_progression",
  );
}
