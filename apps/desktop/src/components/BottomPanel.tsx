import type { AgentEvent } from "../types";

export function BottomPanel({ events }: { events: AgentEvent[] }) {
  return (
    <footer className="h-40 bg-graphite-900 border-t border-graphite-700 flex flex-col shrink-0">
      <div className="h-7 px-3 border-b border-graphite-700 flex items-center justify-between text-[10px] uppercase tracking-wider text-slate-500">
        <span>Real-Time Activity & Event Stream ({events.length})</span>
      </div>
      <div className="flex-1 overflow-y-auto font-mono text-[11px] divide-y divide-graphite-800">
        {events.length === 0 ? (
          <div className="px-3 py-2 text-slate-600">No events recorded in the active session yet.</div>
        ) : (
          [...events].reverse().map((ev) => (
            <div key={ev.id} className="px-3 py-1 flex items-center gap-2 hover:bg-graphite-850">
              <span className="text-slate-500 text-[10px] shrink-0">
                {new Date(ev.timestamp).toLocaleTimeString()}
              </span>
              <span
                className={`text-[10px] uppercase px-1 rounded ${
                  ev.severity === "error"
                    ? "bg-rose-500/20 text-rose-300"
                    : ev.severity === "warn"
                      ? "bg-amber-500/20 text-amber-300"
                      : "bg-accent-500/15 text-accent-300"
                }`}
              >
                {ev.category}
              </span>
              <span className="text-slate-400">{ev.eventType}</span>
              <span className="text-slate-200 truncate">{ev.message}</span>
            </div>
          ))
        )}
      </div>
    </footer>
  );
}
