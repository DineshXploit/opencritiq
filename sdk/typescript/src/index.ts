export type Platform = "web" | "android";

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

export class OpenCritiqClient {
  private readonly baseUrl: string;

  constructor(baseUrl = "http://127.0.0.1:7331") {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  async callTool<T = unknown>(name: string, args: Record<string, unknown> = {}): Promise<T> {
    const res = await fetch(`${this.baseUrl}/api/tools/${encodeURIComponent(name)}`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(args),
    });
    if (!res.ok) {
      const body = await res.json().catch(() => ({ error: res.statusText }));
      throw new Error(`OpenCritiq tool '${name}' failed: ${body.error ?? res.statusText}`);
    }
    return (await res.json()) as T;
  }

  async listSessions() {
    return this.callTool("list_sessions");
  }

  async getUiTree(sessionId: string): Promise<UiTreeSnapshot> {
    return this.callTool<UiTreeSnapshot>("get_ui_tree", { sessionId });
  }

  async clickElement(sessionId: string, elementId: string, confirmed = false) {
    return this.callTool("click_element", { sessionId, elementId, confirmed });
  }

  async typeText(sessionId: string, elementId: string, text: string) {
    return this.callTool("type_text", { sessionId, elementId, text });
  }
}
