import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export interface HudSummary {
  skin_id: string;
  season_label: string;
  rate_display: string;
  focus_pct: number;
  pending_count: number;
  coin_display: string;
}

export interface EventLogItem {
  ts_ms: number;
  text: string;
  fx_event?: string | null;
}

export interface DrawerQuickDto {
  hud: HudSummary;
  recent_events: EventLogItem[];
  auto_replant: boolean;
  boss_hidden: boolean;
}

export type GameCommand =
  | { cmd: "harvest_all"; node_group: string }
  | { cmd: "pulse_focus"; active_secs: number }
  | { cmd: "toggle_auto_replant" }
  | { cmd: "activate_focus_overdrive" }
  | { cmd: "toggle_disguise_skin"; skin_id: string }
  | { cmd: "set_boss_hidden"; hidden: boolean };

export interface CommandResult {
  ok: boolean;
  message: string;
  hud: HudSummary;
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function fetchHudSummary(): Promise<HudSummary | null> {
  if (!isTauriRuntime()) return null;
  return invoke<HudSummary>("get_hud_summary");
}

export async function fetchDrawerQuick(): Promise<DrawerQuickDto | null> {
  if (!isTauriRuntime()) return null;
  return invoke<DrawerQuickDto>("get_drawer_quick");
}

export async function sendGameCommand(cmd: GameCommand): Promise<CommandResult | null> {
  if (!isTauriRuntime()) return null;
  return invoke<CommandResult>("dispatch_command", { cmd });
}

export async function setCaptureExcluded(excluded: boolean): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_capture_excluded", { excluded });
}

export async function startL1DragAndSnap(): Promise<void> {
  if (!isTauriRuntime()) return;
  await getCurrentWindow().startDragging();
  await invoke("snap_l1_to_edge");
}

export async function toggleL2Drawer(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("toggle_l2_drawer");
}

export async function hideL2Drawer(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("hide_l2_drawer");
}

export async function toggleBossKey(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("toggle_boss_key");
}
