import { invoke } from "@tauri-apps/api/core";
import type {
  ActionResult,
  AgentEvent,
  DependencyStatus,
  DeviceInfo,
  LiveFrame,
  Platform,
  SessionInfo,
  UiTreeSnapshot
} from "./types";

export const isTauriRuntime = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export async function listSessions(): Promise<SessionInfo[]> {
  if (!isTauriRuntime()) return [];
  return invoke<SessionInfo[]>("list_sessions");
}

export async function connectSession(params: {
  platform: Platform;
  target?: string;
  endpoint?: string;
  label?: string;
  headless?: boolean;
  useMock?: boolean;
}): Promise<SessionInfo> {
  if (!isTauriRuntime()) {
    throw new Error("Tauri desktop runtime is not active. Run `npm run tauri:dev` to connect to real sessions.");
  }
  return invoke<SessionInfo>("connect_session", { req: params });
}

export async function closeSession(sessionId: string): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("close_session", { sessionId });
}

export async function navigateToUrl(sessionId: string, url: string): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("navigate_to_url", { sessionId, url });
}

export async function getUiTree(sessionId: string): Promise<UiTreeSnapshot> {
  if (!isTauriRuntime()) {
    throw new Error("Unavailable outside Tauri runtime");
  }
  return invoke<UiTreeSnapshot>("get_ui_tree", { sessionId });
}

export async function getLiveFrame(sessionId: string): Promise<LiveFrame> {
  return invoke<LiveFrame>("get_live_frame", { sessionId });
}

export async function highlightElement(sessionId: string, elementId: string): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("highlight_element", { sessionId, elementId });
}

export async function performAction(req: {
  sessionId: string;
  action: string;
  elementId?: string;
  text?: string;
  confirmed?: boolean;
}): Promise<ActionResult> {
  return invoke<ActionResult>("perform_action", { req });
}

export async function getRecentEvents(sessionId?: string): Promise<AgentEvent[]> {
  if (!isTauriRuntime()) return [];
  return invoke<AgentEvent[]>("get_recent_events", { sessionId: sessionId ?? null, limit: 150 });
}

export async function getDiagnostics(): Promise<DependencyStatus[]> {
  if (!isTauriRuntime()) {
    return [
      {
        name: "Tauri Desktop Host",
        installed: false,
        guidance: "Running in standalone browser preview. Launch with `npm run tauri:dev` for Rust backend access."
      }
    ];
  }
  return invoke<DependencyStatus[]>("get_diagnostics");
}

export async function listAndroidDevices(): Promise<DeviceInfo[]> {
  if (!isTauriRuntime()) return [];
  return invoke<DeviceInfo[]>("list_android_devices");
}

export async function exportReport(sessionId: string): Promise<unknown> {
  return invoke("export_report", { sessionId });
}
