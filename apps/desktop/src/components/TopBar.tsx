import { Globe, Smartphone, Cpu, Settings, Plug, Download } from "lucide-react";
import type { Platform, SessionInfo } from "../types";

interface TopBarProps {
  activeSession: SessionInfo | null;
  platformFilter: Platform;
  onPlatformChange: (p: Platform) => void;
  onOpenConnect: () => void;
  onOpenMcp: () => void;
  onOpenSettings: () => void;
  onExportReport: () => void;
  tauriActive: boolean;
}

export function TopBar({
  activeSession,
  platformFilter,
  onPlatformChange,
  onOpenConnect,
  onOpenMcp,
  onOpenSettings,
  onExportReport,
  tauriActive
}: TopBarProps) {
  return (
    <header className="h-11 bg-graphite-900 border-b border-graphite-700 px-3 flex items-center justify-between select-none shrink-0">
      <div className="flex items-center gap-3">
        <div className="flex items-center gap-2">
          <div className="w-6 h-6 rounded bg-accent-600/20 border border-accent-500/50 flex items-center justify-center text-accent-400 font-mono font-bold text-xs">
            OC
          </div>
          <span className="font-semibold tracking-tight text-slate-100">OpenCritiq</span>
          <span className="text-[10px] font-mono text-slate-500 hidden sm:inline">
            See. Inspect. Understand. Interact.
          </span>
        </div>

        <div className="h-4 w-px bg-graphite-700 mx-1" />

        <div className="flex items-center bg-graphite-950 border border-graphite-700 rounded p-0.5">
          <button
            onClick={() => onPlatformChange("web")}
            className={`flex items-center gap-1 px-2 py-0.5 rounded text-[11px] transition ${
              platformFilter === "web"
                ? "bg-accent-600 text-white"
                : "text-slate-400 hover:text-slate-200"
            }`}
          >
            <Globe className="w-3 h-3" /> Web
          </button>
          <button
            onClick={() => onPlatformChange("android")}
            className={`flex items-center gap-1 px-2 py-0.5 rounded text-[11px] transition ${
              platformFilter === "android"
                ? "bg-accent-600 text-white"
                : "text-slate-400 hover:text-slate-200"
            }`}
          >
            <Smartphone className="w-3 h-3" /> Android
          </button>
        </div>

        <div className="flex items-center gap-1.5 text-[11px]">
          <span
            className={`w-2 h-2 rounded-full ${
              activeSession ? "bg-emerald-400" : "bg-slate-600"
            }`}
          />
          <span className="text-slate-300 font-mono">
            {activeSession
              ? `${activeSession.label}${activeSession.isMock ? " [MOCK]" : ""}`
              : "No active session"}
          </span>
        </div>
      </div>

      <div className="flex items-center gap-2">
        <span
          className={`hidden md:inline-flex items-center gap-1 px-2 py-0.5 rounded border text-[10px] font-mono ${
            tauriActive
              ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
              : "border-amber-500/30 bg-amber-500/10 text-amber-300"
          }`}
        >
          <Cpu className="w-3 h-3" />
          {tauriActive ? "MCP Localhost :7331" : "UI Preview Mode"}
        </span>

        <button
          onClick={onOpenConnect}
          className="px-2.5 py-1 rounded bg-accent-600 hover:bg-accent-500 text-white text-[11px] font-medium transition"
        >
          + New Session
        </button>
        <button
          onClick={onOpenMcp}
          className="p-1.5 rounded border border-graphite-700 hover:bg-graphite-800 text-slate-300"
          title="MCP Server Configuration"
        >
          <Plug className="w-3.5 h-3.5" />
        </button>
        {activeSession && (
          <button
            onClick={onExportReport}
            className="p-1.5 rounded border border-graphite-700 hover:bg-graphite-800 text-slate-300"
            title="Export JSON Inspection Report"
          >
            <Download className="w-3.5 h-3.5" />
          </button>
        )}
        <button
          onClick={onOpenSettings}
          className="p-1.5 rounded border border-graphite-700 hover:bg-graphite-800 text-slate-300"
          title="Environment Diagnostics & Settings"
        >
          <Settings className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
}
