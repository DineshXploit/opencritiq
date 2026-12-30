import { useState } from "react";
import { ChevronRight, ChevronDown, Search, Globe, Smartphone, X, RefreshCw } from "lucide-react";
import type { SessionInfo, UiNode } from "../types";

interface LeftPanelProps {
  sessions: SessionInfo[];
  activeSessionId: string | null;
  onSelectSession: (id: string) => void;
  onCloseSession: (id: string) => void;
  nodes: UiNode[];
  selectedNodeId: string | null;
  onSelectNode: (node: UiNode) => void;
  onRefreshTree: () => void;
}

export function LeftPanel({
  sessions,
  activeSessionId,
  onSelectSession,
  onCloseSession,
  nodes,
  selectedNodeId,
  onSelectNode,
  onRefreshTree
}: LeftPanelProps) {
  const [query, setQuery] = useState("");
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});

  const filtered = query.trim()
    ? nodes.filter((n) => {
        const q = query.toLowerCase();
        return (
          n.name.toLowerCase().includes(q) ||
          n.text.toLowerCase().includes(q) ||
          n.role.toLowerCase().includes(q) ||
          (n.locator ?? "").toLowerCase().includes(q)
        );
      })
    : nodes;

  const nodeMap = new Map(nodes.map((n) => [n.id, n]));
  const roots = filtered.filter((n) => !n.parentId || !filtered.some((f) => f.id === n.parentId));

  const renderNode = (node: UiNode, depth: number) => {
    const hasChildren = node.children.some((cid) => nodeMap.has(cid));
    const isCollapsed = Boolean(collapsed[node.id]);
    const isSelected = node.id === selectedNodeId;

    return (
      <div key={node.id}>
        <div
          onClick={() => onSelectNode(node)}
          style={{ paddingLeft: `${depth * 12 + 6}px` }}
          className={`flex items-center gap-1 py-1 pr-2 cursor-pointer text-[11px] font-mono border-l-2 transition ${
            isSelected
              ? "bg-accent-500/15 border-accent-500 text-accent-300"
              : "border-transparent hover:bg-graphite-800 text-slate-300"
          }`}
        >
          {hasChildren && !query ? (
            <button
              onClick={(e) => {
                e.stopPropagation();
                setCollapsed((prev) => ({ ...prev, [node.id]: !prev[node.id] }));
              }}
              className="text-slate-500 hover:text-slate-300"
            >
              {isCollapsed ? <ChevronRight className="w-3 h-3" /> : <ChevronDown className="w-3 h-3" />}
            </button>
          ) : (
            <span className="w-3" />
          )}
          <span className="text-sky-400">{node.role}</span>
          {node.name && node.name !== node.role && (
            <span className="text-slate-400 truncate">"{node.name}"</span>
          )}
          {node.customRendered && (
            <span className="ml-auto text-[9px] px-1 rounded bg-amber-500/20 text-amber-300">
              canvas
            </span>
          )}
        </div>
        {!query &&
          !isCollapsed &&
          node.children.map((cid) => {
            const child = nodeMap.get(cid);
            return child ? renderNode(child, depth + 1) : null;
          })}
      </div>
    );
  };

  return (
    <aside className="w-72 bg-graphite-900 border-r border-graphite-700 flex flex-col shrink-0 min-h-0">
      <div className="p-2 border-b border-graphite-700">
        <div className="flex items-center justify-between text-[10px] uppercase tracking-wider text-slate-500 mb-1.5 px-1">
          <span>Active Sessions ({sessions.length})</span>
        </div>
        {sessions.length === 0 ? (
          <div className="text-[11px] text-slate-500 px-1 py-1">No sessions connected</div>
        ) : (
          <div className="space-y-1 max-h-28 overflow-y-auto">
            {sessions.map((s) => (
              <div
                key={s.id}
                onClick={() => onSelectSession(s.id)}
                className={`flex items-center gap-1.5 px-2 py-1 rounded cursor-pointer text-[11px] ${
                  s.id === activeSessionId
                    ? "bg-graphite-800 border border-accent-500/40 text-slate-100"
                    : "hover:bg-graphite-850 text-slate-400 border border-transparent"
                }`}
              >
                {s.platform === "web" ? (
                  <Globe className="w-3 h-3 text-accent-400 shrink-0" />
                ) : (
                  <Smartphone className="w-3 h-3 text-emerald-400 shrink-0" />
                )}
                <span className="truncate flex-1">{s.label}</span>
                {s.isMock && (
                  <span className="text-[9px] px-1 rounded bg-amber-500/20 text-amber-300 font-mono">
                    MOCK
                  </span>
                )}
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onCloseSession(s.id);
                  }}
                  className="text-slate-500 hover:text-rose-400"
                >
                  <X className="w-3 h-3" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="p-2 border-b border-graphite-700 flex items-center gap-1.5">
        <div className="relative flex-1">
          <Search className="w-3 h-3 absolute left-2 top-1/2 -translate-y-1/2 text-slate-500" />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filter elements..."
            className="w-full bg-graphite-950 border border-graphite-700 rounded pl-6 pr-2 py-1 text-[11px] text-slate-200 focus:outline-none focus:border-accent-500"
          />
        </div>
        <button
          onClick={onRefreshTree}
          className="p-1 rounded border border-graphite-700 hover:bg-graphite-800 text-slate-400"
          title="Refresh UI hierarchy"
        >
          <RefreshCw className="w-3 h-3" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto py-1">
        {roots.length === 0 ? (
          <div className="p-3 text-[11px] text-slate-500 text-center">
            {activeSessionId ? "No matching UI elements." : "Connect a session to inspect UI."}
          </div>
        ) : (
          roots.map((n) => renderNode(n, 0))
        )}
      </div>
    </aside>
  );
}
