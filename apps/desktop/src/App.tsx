import { useEffect, useState, useCallback } from "react";
import { TopBar } from "./components/TopBar";
import { LeftPanel } from "./components/LeftPanel";
import { ViewportPanel } from "./components/ViewportPanel";
import { InspectorPanel } from "./components/InspectorPanel";
import { BottomPanel } from "./components/BottomPanel";
import { ConnectModal, DiagnosticsModal, McpModal } from "./components/Modals";
import {
  closeSession,
  connectSession,
  exportReport,
  getDiagnostics,
  getLiveFrame,
  getRecentEvents,
  getUiTree,
  highlightElement,
  isTauriRuntime,
  listAndroidDevices,
  listSessions,
  navigateToUrl,
  performAction
} from "./api";
import type {
  AgentEvent,
  DependencyStatus,
  DeviceInfo,
  LiveFrame,
  Platform,
  SessionInfo,
  UiNode,
  UiTreeSnapshot
} from "./types";

export default function App() {
  const tauriActive = isTauriRuntime();
  const [platformFilter, setPlatformFilter] = useState<Platform>("web");
  const [sessions, setSessions] = useState<SessionInfo[]>([]);
  const [activeSessionId, setActiveSessionId] = useState<string | null>(null);
  const [snapshot, setSnapshot] = useState<UiTreeSnapshot | null>(null);
  const [frame, setFrame] = useState<LiveFrame | null>(null);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);
  const [events, setEvents] = useState<AgentEvent[]>([]);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  const [showConnect, setShowConnect] = useState(false);
  const [showMcp, setShowMcp] = useState(false);
  const [showDiagnostics, setShowDiagnostics] = useState(false);
  const [deps, setDeps] = useState<DependencyStatus[]>([]);
  const [androidDevices, setAndroidDevices] = useState<DeviceInfo[]>([]);

  const activeSession = sessions.find((s) => s.id === activeSessionId) ?? null;
  const selectedNode = snapshot?.nodes.find((n) => n.id === selectedNodeId) ?? null;

  const refreshSessions = useCallback(async () => {
    try {
      const list = await listSessions();
      setSessions(list);
      const evs = await getRecentEvents(activeSessionId ?? undefined);
      setEvents(evs);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }, [activeSessionId]);

  const refreshActiveView = useCallback(async (sid: string) => {
    try {
      const tree = await getUiTree(sid);
      setSnapshot(tree);
      const live = await getLiveFrame(sid).catch(() => null);
      setFrame(live);
      const evs = await getRecentEvents(sid);
      setEvents(evs);
      setErrorBanner(null);
    } catch (err) {
      setErrorBanner(String(err));
    }
  }, []);

  useEffect(() => {
    refreshSessions();
  }, [refreshSessions]);

  useEffect(() => {
    if (activeSessionId) {
      refreshActiveView(activeSessionId);
    } else {
      setSnapshot(null);
      setFrame(null);
    }
  }, [activeSessionId, refreshActiveView]);

  const handleConnect = async (params: {
    platform: Platform;
    target?: string;
    endpoint?: string;
    useMock?: boolean;
  }) => {
    try {
      const info = await connectSession(params);
      setShowConnect(false);
      await refreshSessions();
      setActiveSessionId(info.id);
    } catch (err) {
      setErrorBanner(String(err));
    }
  };

  const handleSelectNode = async (node: UiNode) => {
    setSelectedNodeId(node.id);
    if (activeSessionId) {
      await highlightElement(activeSessionId, node.id).catch(() => undefined);
    }
  };

  const handleAction = async (action: string, elementId: string, text?: string) => {
    if (!activeSessionId) return;
    try {
      await performAction({ sessionId: activeSessionId, action, elementId, text, confirmed: false });
      await refreshActiveView(activeSessionId);
    } catch (err) {
      setErrorBanner(String(err));
    }
  };

  const handleExportReport = async () => {
    if (!activeSessionId) return;
    try {
      const report = await exportReport(activeSessionId);
      const blob = new Blob([JSON.stringify(report, null, 2)], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `opencritiq-report-${activeSessionId}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (err) {
      setErrorBanner(String(err));
    }
  };

  return (
    <div className="h-screen w-screen flex flex-col bg-graphite-950 text-slate-200 overflow-hidden">
      <TopBar
        activeSession={activeSession}
        platformFilter={platformFilter}
        onPlatformChange={setPlatformFilter}
        onOpenConnect={async () => {
          setShowConnect(true);
          setAndroidDevices(await listAndroidDevices().catch(() => []));
        }}
        onOpenMcp={() => setShowMcp(true)}
        onOpenSettings={async () => {
          setDeps(await getDiagnostics());
          setShowDiagnostics(true);
        }}
        onExportReport={handleExportReport}
        tauriActive={tauriActive}
      />

      {errorBanner && (
        <div className="bg-rose-500/15 border-b border-rose-500/30 px-3 py-1 text-[11px] text-rose-300 flex items-center justify-between">
          <span>{errorBanner}</span>
          <button onClick={() => setErrorBanner(null)} className="text-rose-200 hover:underline">
            Dismiss
          </button>
        </div>
      )}

      <div className="flex-1 flex min-h-0">
        <LeftPanel
          sessions={sessions}
          activeSessionId={activeSessionId}
          onSelectSession={setActiveSessionId}
          onCloseSession={async (id) => {
            await closeSession(id);
            if (activeSessionId === id) setActiveSessionId(null);
            await refreshSessions();
          }}
          nodes={snapshot?.nodes ?? []}
          selectedNodeId={selectedNodeId}
          onSelectNode={handleSelectNode}
          onRefreshTree={() => activeSessionId && refreshActiveView(activeSessionId)}
        />

        <ViewportPanel
          snapshot={snapshot}
          frame={frame}
          selectedNode={selectedNode}
          onSelectNode={handleSelectNode}
          onNavigate={async (url) => {
            if (!activeSessionId) return;
            await navigateToUrl(activeSessionId, url);
            await refreshActiveView(activeSessionId);
          }}
          onRefresh={() => activeSessionId && refreshActiveView(activeSessionId)}
        />

        <InspectorPanel node={selectedNode} onAction={handleAction} />
      </div>

      <BottomPanel events={events} />

      {showConnect && (
        <ConnectModal
          defaultPlatform={platformFilter}
          androidDevices={androidDevices}
          onClose={() => setShowConnect(false)}
          onConnect={handleConnect}
        />
      )}
      {showMcp && <McpModal onClose={() => setShowMcp(false)} />}
      {showDiagnostics && (
        <DiagnosticsModal deps={deps} onClose={() => setShowDiagnostics(false)} />
      )}
    </div>
  );
}
