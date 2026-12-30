import { useState } from "react";
import { MousePointerClick, ShieldAlert } from "lucide-react";
import type { UiNode } from "../types";

interface InspectorPanelProps {
  node: UiNode | null;
  onAction: (action: string, elementId: string, text?: string) => void;
}

export function InspectorPanel({ node, onAction }: InspectorPanelProps) {
  const [textInput, setTextInput] = useState("");

  if (!node) {
    return (
      <aside className="w-80 bg-graphite-900 border-l border-graphite-700 p-4 text-slate-500 text-xs shrink-0">
        Select an element from the UI tree or viewport to inspect its properties, accessibility info,
        bounds, and computed styles.
      </aside>
    );
  }

  return (
    <aside className="w-80 bg-graphite-900 border-l border-graphite-700 flex flex-col shrink-0 min-h-0 overflow-y-auto">
      <div className="p-3 border-b border-graphite-700">
        <div className="flex items-center justify-between mb-1">
          <span className="font-mono text-xs text-accent-400">{node.id}</span>
          <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-graphite-800 border border-graphite-700 text-slate-300">
            {node.source}
          </span>
        </div>
        <div className="text-sm font-medium text-slate-100 truncate">
          {node.name || node.role}
        </div>
        {node.redacted && (
          <div className="mt-1.5 flex items-center gap-1 text-[10px] text-amber-300 bg-amber-500/10 border border-amber-500/30 rounded px-2 py-0.5">
            <ShieldAlert className="w-3 h-3" /> Sensitive value redacted
          </div>
        )}
      </div>

      <div className="p-3 border-b border-graphite-700 space-y-2">
        <div className="text-[10px] uppercase tracking-wider text-slate-500">Quick Interaction</div>
        <div className="flex gap-1.5">
          <button
            onClick={() => onAction(node.platform === "web" ? "click" : "tap", node.id)}
            className="flex-1 flex items-center justify-center gap-1 py-1 rounded bg-accent-600 hover:bg-accent-500 text-white text-[11px]"
          >
            <MousePointerClick className="w-3 h-3" />
            {node.platform === "web" ? "Click" : "Tap"}
          </button>
          <button
            onClick={() => onAction("focus", node.id)}
            className="px-2.5 py-1 rounded border border-graphite-700 hover:bg-graphite-800 text-slate-300 text-[11px]"
          >
            Focus
          </button>
        </div>
        {(node.role === "textbox" || node.inputType) && (
          <form
            className="flex gap-1"
            onSubmit={(e) => {
              e.preventDefault();
              onAction("type_text", node.id, textInput);
              setTextInput("");
            }}
          >
            <input
              value={textInput}
              onChange={(e) => setTextInput(e.target.value)}
              placeholder="Type text..."
              className="flex-1 bg-graphite-950 border border-graphite-700 rounded px-2 py-1 text-[11px]"
            />
            <button className="px-2 py-1 rounded bg-graphite-800 border border-graphite-700 text-slate-200 text-[11px]">
              Send
            </button>
          </form>
        )}
      </div>

      <Section title="Identity">
        <Row label="Role" value={node.role} />
        <Row label="Platform" value={node.platform} />
        <Row label="Class / Tag" value={node.nativeClass ?? "—"} />
        <Row label="Locator" value={node.locator ?? "—"} mono />
        <Row label="Text" value={node.text || "—"} />
        {node.value !== undefined && node.value !== null && (
          <Row label="Value" value={node.value} mono />
        )}
        <Row label="Confidence" value={`${Math.round(node.confidence * 100)}%`} />
      </Section>

      <Section title="Bounds">
        <div className="grid grid-cols-2 gap-1 font-mono text-[11px]">
          <Row label="X" value={`${node.bounds.x}px`} />
          <Row label="Y" value={`${node.bounds.y}px`} />
          <Row label="W" value={`${node.bounds.width}px`} />
          <Row label="H" value={`${node.bounds.height}px`} />
        </div>
      </Section>

      <Section title="State">
        <div className="flex flex-wrap gap-1">
          {Object.entries(node.state).map(([k, v]) => (
            <span
              key={k}
              className={`px-1.5 py-0.5 rounded text-[10px] font-mono border ${
                v
                  ? "bg-emerald-500/10 border-emerald-500/30 text-emerald-300"
                  : "bg-graphite-950 border-graphite-700 text-slate-500"
              }`}
            >
              {k}
            </span>
          ))}
        </div>
      </Section>

      {Object.keys(node.styles).length > 0 && (
        <Section title="Computed Styles">
          {Object.entries(node.styles).map(([k, v]) => (
            <Row key={k} label={k} value={v} mono />
          ))}
        </Section>
      )}
    </aside>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div className="p-3 border-b border-graphite-700 space-y-1.5">
      <div className="text-[10px] uppercase tracking-wider text-slate-500">{title}</div>
      {children}
    </div>
  );
}

function Row({ label, value, mono }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="flex items-start justify-between gap-2 text-[11px]">
      <span className="text-slate-500 shrink-0">{label}</span>
      <span className={`text-slate-200 text-right break-all ${mono ? "font-mono text-[10.5px]" : ""}`}>
        {value}
      </span>
    </div>
  );
}
