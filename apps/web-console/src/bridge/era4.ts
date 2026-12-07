import { fetchPanel } from "./core";
import type {
  CityGridPanelDto,
  Era4BankPanelDto,
  Era4GuildsPanelDto,
  Era4MilitaryCouncilPanelDto,
  Era4NotablesPanelDto,
  Era4OverviewPanelDto,
  Era4PrestigePanelDto,
  Era4PrintLuxuryPanelDto,
  Era4ProgressionPanelDto,
  Era4ScriptingPanelDto,
  Era4SteamPanelDto,
  Era4TradePanelDto,
} from "./types";

export async function fetchEra4OverviewPanel(): Promise<Era4OverviewPanelDto | null> {
  return fetchPanel<Era4OverviewPanelDto>("get_era4_overview_panel", "/api/panel/era4_overview");
}

export async function fetchEra4GridPanel(): Promise<CityGridPanelDto | null> {
  return fetchPanel<CityGridPanelDto>("get_era4_grid_panel", "/api/panel/era4_grid");
}

export async function fetchEra4SteamPanel(): Promise<Era4SteamPanelDto | null> {
  return fetchPanel<Era4SteamPanelDto>("get_era4_steam_panel", "/api/panel/era4_steam");
}

export async function fetchEra4TradePanel(): Promise<Era4TradePanelDto | null> {
  return fetchPanel<Era4TradePanelDto>("get_era4_trade_panel", "/api/panel/era4_trade");
}

export async function fetchEra4BankPanel(): Promise<Era4BankPanelDto | null> {
  return fetchPanel<Era4BankPanelDto>("get_era4_bank_panel", "/api/panel/era4_bank");
}

export async function fetchEra4PrestigePanel(): Promise<Era4PrestigePanelDto | null> {
  return fetchPanel<Era4PrestigePanelDto>("get_era4_prestige_panel", "/api/panel/era4_prestige");
}

export async function fetchEra4ScriptingPanel(): Promise<Era4ScriptingPanelDto | null> {
  return fetchPanel<Era4ScriptingPanelDto>("get_era4_scripting_panel", "/api/panel/era4_scripting");
}

export async function fetchEra4GuildsPanel(): Promise<Era4GuildsPanelDto | null> {
  return fetchPanel<Era4GuildsPanelDto>("get_era4_guilds_panel", "/api/panel/era4_guilds");
}

export async function fetchEra4NotablesPanel(): Promise<Era4NotablesPanelDto | null> {
  return fetchPanel<Era4NotablesPanelDto>("get_era4_notables_panel", "/api/panel/era4_notables");
}

export async function fetchEra4PrintLuxuryPanel(): Promise<Era4PrintLuxuryPanelDto | null> {
  return fetchPanel<Era4PrintLuxuryPanelDto>(
    "get_era4_print_luxury_panel",
    "/api/panel/era4_print_luxury",
  );
}

export async function fetchEra4MilitaryCouncilPanel(): Promise<Era4MilitaryCouncilPanelDto | null> {
  return fetchPanel<Era4MilitaryCouncilPanelDto>(
    "get_era4_military_council_panel",
    "/api/panel/era4_military_council",
  );
}

export async function fetchEra4ProgressionPanel(): Promise<Era4ProgressionPanelDto | null> {
  return fetchPanel<Era4ProgressionPanelDto>(
    "get_era4_progression_panel",
    "/api/panel/era4_progression",
  );
}
