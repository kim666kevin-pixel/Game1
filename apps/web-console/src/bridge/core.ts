import { invoke } from "@tauri-apps/api/core";
import type {
  CommandResult,
  DrawerQuickDto,
  FocusSensorMode,
  GameCommand,
  HeirloomChroniclePanelDto,
  HudSummary,
  SaveStatusDto,
} from "./types";

const TOKEN_STORAGE_KEY = "game1_l3_session_token";

function initSessionToken(): string | null {
  if (typeof window === "undefined") return null;
  const hash = window.location.hash;
  const qIdx = hash.indexOf("?");
  if (qIdx >= 0) {
    const params = new URLSearchParams(hash.slice(qIdx + 1));
    const tok = params.get("token");
    if (tok) {
      sessionStorage.setItem(TOKEN_STORAGE_KEY, tok);
      const cleanHash = hash.slice(0, qIdx);
      window.history.replaceState(null, "", `${window.location.pathname}${cleanHash}`);
      return tok;
    }
  }
  return sessionStorage.getItem(TOKEN_STORAGE_KEY);
}

const SESSION_TOKEN = initSessionToken();

let authErrorFlag = !isTauriRuntime() && !SESSION_TOKEN;
const authErrorListeners = new Set<() => void>();

function notifyAuthError() {
  if (!authErrorFlag) {
    authErrorFlag = true;
    authErrorListeners.forEach((fn) => fn());
  }
}

export function hasAuthError(): boolean {
  return !isTauriRuntime() && (authErrorFlag || !SESSION_TOKEN);
}

export function subscribeAuthError(listener: () => void): () => void {
  authErrorListeners.add(listener);
  return () => {
    authErrorListeners.delete(listener);
  };
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function invokeCommand<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return invoke<T>(cmd, args);
}

export async function httpJson<T>(path: string, init?: RequestInit): Promise<T | null> {
  if (!SESSION_TOKEN) {
    notifyAuthError();
    return null;
  }
  const res = await fetch(path, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      "X-Game1-Token": SESSION_TOKEN,
      ...(init?.headers ?? {}),
    },
  });
  if (!res.ok) {
    if (res.status === 401) {
      notifyAuthError();
    }
    let detailMsg = `HTTP ${res.status}`;
    try {
      const errBody = (await res.json()) as {
        error?: string;
        detail?: string;
        message?: string;
      };
      const parts = [errBody?.error, errBody?.detail, errBody?.message].filter(Boolean);
      if (parts.length > 0) {
        detailMsg = parts.join("：");
      }
    } catch {
      // ignore non-JSON error body
    }
    throw new Error(detailMsg);
  }
  return (await res.json()) as T;
}

export async function fetchPanel<T>(
  tauriCmd: string,
  httpPath: string,
): Promise<T | null> {
  try {
    if (isTauriRuntime()) return await invokeCommand<T>(tauriCmd);
    return await httpJson<T>(httpPath);
  } catch {
    return null;
  }
}

export async function fetchHudSummary(): Promise<HudSummary | null> {
  return fetchPanel<HudSummary>("get_hud_summary", "/api/hud");
}

export async function fetchDrawerQuick(): Promise<DrawerQuickDto | null> {
  return fetchPanel<DrawerQuickDto>("get_drawer_quick", "/api/drawer");
}

export async function fetchSaveStatus(): Promise<SaveStatusDto | null> {
  return fetchPanel<SaveStatusDto>("get_save_status", "/api/save_status");
}

export async function fetchHeirloomChroniclePanel(): Promise<HeirloomChroniclePanelDto | null> {
  return fetchPanel<HeirloomChroniclePanelDto>(
    "get_heirloom_chronicle_panel",
    "/api/panel/heirloom_chronicle",
  );
}

export async function sendGameCommand(cmd: GameCommand): Promise<CommandResult> {
  try {
    if (isTauriRuntime()) {
      return await invokeCommand<CommandResult>("dispatch_command", { cmd });
    }
    if (!SESSION_TOKEN) {
      notifyAuthError();
      return {
        ok: false,
        message: "缺少会话令牌，请通过桌面浮条或托盘重新打开控制台",
      } as CommandResult;
    }
    const res = await httpJson<CommandResult>("/api/command", {
      method: "POST",
      body: JSON.stringify(cmd),
    });
    if (!res) {
      return { ok: false, message: "指令未收到响应" } as CommandResult;
    }
    return res;
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    return {
      ok: false,
      message: message || "指令执行失败",
    } as CommandResult;
  }
}

export async function fetchSensorMode(): Promise<FocusSensorMode | null> {
  try {
    if (isTauriRuntime()) return await invokeCommand<FocusSensorMode>("get_sensor_mode");
    const res = await httpJson<{ mode: FocusSensorMode }>("/api/sensor");
    return res?.mode ?? null;
  } catch {
    return null;
  }
}

export async function setSensorMode(mode: FocusSensorMode): Promise<FocusSensorMode | null> {
  const next = isTauriRuntime()
    ? await invokeCommand<FocusSensorMode>("set_sensor_mode", { mode })
    : (
        await httpJson<{ mode: FocusSensorMode }>("/api/sensor", {
          method: "POST",
          body: JSON.stringify({ mode }),
        })
      )?.mode ?? null;
  await sendGameCommand({ cmd: "set_focus_sensor_mode", mode });
  return next;
}

export async function setCaptureExcluded(excluded: boolean): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("set_capture_excluded", { excluded });
}

export async function getL1Position(): Promise<[number, number] | null> {
  if (!isTauriRuntime()) return null;
  return invokeCommand<[number, number]>("get_l1_position");
}

export async function moveL1To(x: number, y: number): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("move_l1_to", { x, y });
}

export async function snapL1ToEdge(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("snap_l1_to_edge");
}

export async function toggleL2Drawer(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("toggle_l2_drawer");
}

export async function hideL2Drawer(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("hide_l2_drawer");
}

export async function toggleBossKey(): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("toggle_boss_key");
}

export async function openL3Console(era?: string, tab?: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invokeCommand("open_l3_console", { era, tab });
}
