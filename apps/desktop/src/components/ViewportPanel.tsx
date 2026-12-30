import { useState } from "react";
import { ZoomIn, ZoomOut, RotateCw, AlertTriangle } from "lucide-react";
import type { LiveFrame, UiNode, UiTreeSnapshot } from "../types";

interface ViewportPanelProps {
  snapshot: UiTreeSnapshot | null;
  frame: LiveFrame | null;
  selectedNode: UiNode | null;
  onSelectNode: (node: UiNode) => void;
  onNavigate: (url: string) => void;
  onRefresh: () => void;
}

export function ViewportPanel({
  snapshot,
  frame,
  selectedNode,
  onSelectNode,
  onNavigate,
  onRefresh
}: ViewportPanelProps) {
  const [zoom, setZoom] = useState(1);
  const [urlInput, setUrlInput] = useState("");

  if (!snapshot) {
    return (
      <main className="flex-1 bg-graphite-950 flex items-center justify-center text-slate-500 text-xs">
        No live viewport attached. Connect a Web or Android session to begin inspecting.
      </main>
    );
  }

  const vw = snapshot.viewportWidth || 1280;
  const vh = snapshot.viewportHeight || 720;

  return (
    <main className="flex-1 bg-graphite-950 flex flex-col min-w-0 min-h-0">
      <div className="h-9 border-b border-graphite-700 bg-graphite-900 px-2 flex items-center gap-2 shrink-0">
        {snapshot.platform === "web" && (
          <form
            className="flex-1 flex items-center gap-1"
            onSubmit={(e) => {
              e.preventDefault();
              if (urlInput.trim()) onNavigate(urlInput.trim());
            }}
          >
            <input
              value={urlInput}
              onChange={(e) => setUrlInput(e.target.value)}
              placeholder={snapshot.urlOrActivity ?? "https://example.com"}
              className="flex-1 bg-graphite-950 border border-graphite-700 rounded px-2 py-0.5 text-[11px] font-mono text-slate-200 focus:outline-none focus:border-accent-500"
            />
          </form>
        )}
        {snapshot.platform === "android" && (
          <div className="flex-1 text-[11px] font-mono text-slate-400 truncate">
            {snapshot.urlOrActivity ?? "Android Device Viewport"}
          </div>
        )}
        <div className="flex items-center gap-1">
          <button
            onClick={() => setZoom((z) => Math.max(0.25, z - 0.15))}
            className="p-1 rounded hover:bg-graphite-800 text-slate-400"
            title="Zoom out"
          >
            <ZoomOut className="w-3.5 h-3.5" />
          </button>
          <span className="text-[10px] font-mono text-slate-400 w-10 text-center">
            {Math.round(zoom * 100)}%
          </span>
          <button
            onClick={() => setZoom((z) => Math.min(2, z + 0.15))}
            className="p-1 rounded hover:bg-graphite-800 text-slate-400"
            title="Zoom in"
          >
            <ZoomIn className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={onRefresh}
            className="p-1 rounded hover:bg-graphite-800 text-slate-400"
            title="Refresh viewport"
          >
            <RotateCw className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {snapshot.accessibilityWarning && (
        <div className="bg-amber-500/10 border-b border-amber-500/30 px-3 py-1 text-[11px] text-amber-300 flex items-center gap-2">
          <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
          {snapshot.accessibilityWarning}
        </div>
      )}

      <div className="flex-1 overflow-auto flex items-center justify-center p-4">
        <div
          className="relative bg-graphite-900 border border-graphite-700 shadow-xl overflow-hidden"
          style={{
            width: `${Math.min(vw, 900) * zoom}px`,
            aspectRatio: `${vw} / ${vh}`
          }}
        >
          {frame && frame.width > 1 ? (
            <img
              src={`data:${frame.mimeType};base64,${frame.dataBase64}`}
              alt="Live Application Viewport"
              className="w-full h-full object-contain pointer-events-none select-none"
            />
          ) : (
            <div className="w-full h-full flex items-center justify-center text-[11px] text-slate-600 font-mono">
              Live Geometry Overlay ({Math.round(vw)}×{Math.round(vh)})
            </div>
          )}

          {snapshot.nodes
            .filter((n) => n.state.visible && n.bounds.width > 0 && n.bounds.height > 0)
            .map((node) => {
              const isSelected = selectedNode?.id === node.id;
              return (
                <div
                  key={node.id}
                  onClick={() => onSelectNode(node)}
                  title={`${node.role}: ${node.name}`}
                  style={{
                    left: `${(node.bounds.x / vw) * 100}%`,
                    top: `${(node.bounds.y / vh) * 100}%`,
                    width: `${(node.bounds.width / vw) * 100}%`,
                    height: `${(node.bounds.height / vh) * 100}%`
                  }}
                  className={`absolute cursor-pointer transition ${
                    isSelected
                      ? "border-2 border-accent-500 bg-accent-500/20 z-20"
                      : "border border-slate-500/20 hover:border-accent-400/70 hover:bg-accent-500/10 z-10"
                  }`}
                >
                  {isSelected && (
                    <span className="absolute -top-5 left-0 bg-accent-600 text-white text-[9px] font-mono px-1.5 py-0.5 rounded whitespace-nowrap">
                      {node.role} · {node.id}
                    </span>
                  )}
                </div>
              );
            })}
        </div>
      </div>
    </main>
  );
}
