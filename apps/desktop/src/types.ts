export type Platform = "web" | "android";

export type SessionStatus =
  | "connecting"
  | "connected"
  | "loading"
  | "disconnected"
  | "error"
  | "closed";

export interface Bounds {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface ElementState {
  visible: boolean;
  enabled: boolean;
  clickable: boolean;
  focusable: boolean;
  focused: boolean;
  scrollable: boolean;
  selected: boolean;
  checked: boolean;
  obscured: boolean;
}

export interface UiNode {
  id: string;
  platform: Platform;
  type: string;
  role: string;
  name: string;
  text: string;
  parentId: string | null;
  children: string[];
  bounds: Bounds;
  state: ElementState;
  locator?: string | null;
  nativeClass?: string | null;
  description?: string | null;
  inputType?: string | null;
  value?: string | null;
  redacted: boolean;
  source: "dom_accessibility" | "android_accessibility" | "visual_fallback";
  confidence: number;
  styles: Record<string, string>;
  attributes: Record<string, string>;
  version: number;
  customRendered: boolean;
}

export interface UiTreeSnapshot {
  sessionId: string;
  platform: Platform;
  rootId: string | null;
  nodes: UiNode[];
  viewportWidth: number;
  viewportHeight: number;
  urlOrActivity?: string | null;
  loading: boolean;
  accessibilityWarning?: string | null;
  capturedAt: string;
  snapshotId: number;
}

export interface SessionInfo {
  id: string;
  label: string;
  platform: Platform;
  status: SessionStatus;
  target?: string | null;
  title?: string | null;
  createdAt: string;
  updatedAt: string;
  isMock: boolean;
}

export interface AgentEvent {
  id: number;
  timestamp: string;
  sessionId?: string | null;
  category: string;
  severity: "debug" | "info" | "warn" | "error";
  eventType: string;
  message: string;
}

export interface DependencyStatus {
  name: string;
  installed: boolean;
  version?: string | null;
  path?: string | null;
  guidance?: string | null;
}

export interface DeviceInfo {
  serial: string;
  state: string;
  model?: string | null;
  isEmulator: boolean;
}

export interface LiveFrame {
  sessionId: string;
  platform: Platform;
  mimeType: string;
  dataBase64: string;
  width: number;
  height: number;
  capturedAt: string;
}

export interface ActionResult {
  success: boolean;
  action: string;
  elementId?: string | null;
  message: string;
  stateChanged: boolean;
  elapsedMs: number;
}
