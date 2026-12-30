import { useState } from "react";
import { X, CheckCircle2, XCircle } from "lucide-react";
import type { DependencyStatus, DeviceInfo, Platform } from "../types";

export function ModalShell({
  title,
  onClose,
  children
}: {
  title: string;
  onClose: () => void;
  children: React.ReactNode;
}) {
  return (
    <div className="fixed inset-0 z-50 bg-black/60 flex items-center justify-center p-4">
      <div className="w-full max-w-lg bg-graphite-900 border border-graphite-700 rounded-lg shadow-2xl overflow-hidden">
        <div className="px-4 py-2.5 border-b border-graphite-700 flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-100">{title}</h2>
          <button onClick={onClose} className="text-slate-400 hover:text-slate-100">
            <X className="w-4 h-4" />
          </button>
        </div>
        <div className="p-4 space-y-3 text-xs">{children}</div>
      </div>
    </div>
  );
}

export function ConnectModal({
  defaultPlatform,
  androidDevices,
  onClose,
  onConnect
}: {
  defaultPlatform: Platform;
  androidDevices: DeviceInfo[];
  onClose: () => void;
  onConnect: (params: {
    platform: Platform;
    target?: string;
    endpoint?: string;
    useMock?: boolean;
  }) => void;
}) {
  const [platform, setPlatform] = useState<Platform>(defaultPlatform);
  const [target, setTarget] = useState(defaultPlatform === "web" ? "https://example.com" : "");
  const [endpoint, setEndpoint] = useState("");
  const [useMock, setUseMock] = useState(false);

  return (
    <ModalShell title="Connect New Session" onClose={onClose}>
      <div className="flex gap-2">
        {(["web", "android"] as Platform[]).map((p) => (
          <button
            key={p}
            onClick={() => {
              setPlatform(p);
              setTarget(p === "web" ? "https://example.com" : "");
            }}
            className={`flex-1 py-1.5 rounded border capitalize ${
              platform === p
                ? "bg-accent-600/20 border-accent-500 text-accent-300"
                : "border-graphite-700 text-slate-400"
            }`}
          >
            {p}
          </button>
        ))}
      </div>

      <div>
        <label className="block text-slate-400 mb-1">
          {platform === "web" ? "Initial URL" : "Android Package Name (optional)"}
        </label>
        <input
          value={target}
          onChange={(e) => setTarget(e.target.value)}
          className="w-full bg-graphite-950 border border-graphite-700 rounded px-2.5 py-1.5 font-mono"
        />
      </div>

      <div>
        <label className="block text-slate-400 mb-1">
          {platform === "web" ? "Existing CDP WebSocket URL (optional)" : "ADB Device Serial"}
        </label>
        <input
          value={endpoint}
          onChange={(e) => setEndpoint(e.target.value)}
          placeholder={
            platform === "web"
              ? "Leave blank to launch isolated Chromium"
              : androidDevices[0]?.serial ?? "emulator-5554"
          }
          className="w-full bg-graphite-950 border border-graphite-700 rounded px-2.5 py-1.5 font-mono"
        />
      </div>

      <label className="flex items-center gap-2 text-slate-300 cursor-pointer">
        <input
          type="checkbox"
          checked={useMock}
          onChange={(e) => setUseMock(e.target.checked)}
        />
        Use Mock Adapter (explicit CI/demo mode without browser or phone)
      </label>

      <div className="flex justify-end gap-2 pt-2">
        <button
          onClick={onClose}
          className="px-3 py-1.5 rounded border border-graphite-700 text-slate-300"
        >
          Cancel
        </button>
        <button
          onClick={() => onConnect({ platform, target, endpoint: endpoint || undefined, useMock })}
          className="px-3 py-1.5 rounded bg-accent-600 hover:bg-accent-500 text-white font-medium"
        >
          Connect
        </button>
      </div>
    </ModalShell>
  );
}

export function DiagnosticsModal({
  deps,
  onClose
}: {
  deps: DependencyStatus[];
  onClose: () => void;
}) {
  return (
    <ModalShell title="Environment Diagnostics & Settings" onClose={onClose}>
      <div className="space-y-2">
        {deps.map((d) => (
          <div
            key={d.name}
            className="p-2.5 rounded border border-graphite-700 bg-graphite-950 flex items-start gap-2.5"
          >
            {d.installed ? (
              <CheckCircle2 className="w-4 h-4 text-emerald-400 shrink-0 mt-0.5" />
            ) : (
              <XCircle className="w-4 h-4 text-amber-400 shrink-0 mt-0.5" />
            )}
            <div className="min-w-0">
              <div className="font-medium text-slate-200">{d.name}</div>
              {d.version && <div className="text-[11px] font-mono text-slate-400">{d.version}</div>}
              {d.guidance && <div className="text-[11px] text-amber-300 mt-0.5">{d.guidance}</div>}
            </div>
          </div>
        ))}
      </div>
    </ModalShell>
  );
}

export function McpModal({ onClose }: { onClose: () => void }) {
  const snippet = JSON.stringify(
    {
      mcpServers: {
        opencritiq: {
          command: "opencritiq-mcp",
          args: ["stdio"]
        }
      }
    },
    null,
    2
  );
  return (
    <ModalShell title="MCP Server Configuration" onClose={onClose}>
      <p className="text-slate-400">
        Connect external AI agents via stdio MCP transport or localhost HTTP/WebSocket on{" "}
        <code className="text-accent-300">http://127.0.0.1:7331</code>.
      </p>
      <pre className="p-3 rounded bg-graphite-950 border border-graphite-700 font-mono text-[11px] text-slate-200 overflow-x-auto">
        {snippet}
      </pre>
    </ModalShell>
  );
}
