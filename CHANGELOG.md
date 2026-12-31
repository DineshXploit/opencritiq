# Changelog

All notable changes to OpenCritiq are listed here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Releases: [github.com/DineshXploit/opencritiq/releases](https://github.com/DineshXploit/opencritiq/releases).

## [v0.3.0] - 2026-12-31

### Added
- Live view frames through Chrome `Page.startScreencast`. New MCP tools: `start_screencast` and `stop_screencast`.
- `HeuristicPlanner` in `agent-loop`. `run_autonomous_goal` now works without an LLM endpoint and model.
- Cached UI snapshot in `SessionManager`. The snapshot resets on navigation.
- Higher node limit (`MAX_NODES = 1500`) and an off-screen click that scrolls the element into view first.
- MCP server now lists resources and reads them over `stdio`.

### Fixed
- `type_text` now uses the native value setter and fires `input` and `change` events. This works better with React and Vue controlled inputs.
- `navigate_to_url` and `scroll_screen` now have JavaScript fallbacks. This makes them more stable in headed Chrome.
- CDP connection reconnects on its own when the session drops mid-way.
- Chromium flags now reduce background throttling: `--disable-dev-shm-usage`, `--disable-renderer-backgrounding`, `--disable-background-timer-throttling`.
- Windows command runner now wraps `npm`, `npx`, `tsc`, and `vercel` with `cmd /C`. A missing `git` now gives a clear error.
- `tokio::io::stdout()` compile error in the MCP stdio server.

## [v0.2.0] - 2026-12-31

### Added
- New `critic` crate with site audit and code tools.
- New `agent-loop` crate with `OpenAiCompatiblePlanner` and `run_autonomous_goal`.
- New MCP tools: `run_autonomous_goal`, `verify_fix`, `audit_site`, `screenshot_diff`, `evaluate_js`, `get_console_logs`, `get_network_failures`, `get_perf_metrics`, `read_file`, `write_file`, `edit_file`, `search_code`, `run_command`, `git_status`, `git_diff`, `git_commit`.
- Compact UI tree output in `inspector`.
- New diagnostics types and web-engine diagnostics.
- PR audit workflow (`.github/workflows/pr-audit.yml`).

### Changed
- `get_live_view` now returns a PNG frame as base64.
- Release workflow updated.

## [v0.1.0] - 2026-12-30

### Added
- First public release of OpenCritiq.
- Rust workspace: `web-engine`, `android-engine`, `inspector`, `interaction`, `visual-engine`, `event-stream`, `core`, and `mcp-server`.
- Tauri 2 desktop dashboard (React + TypeScript + Vite + Tailwind).
- 23 MCP tools over `stdio` and localhost HTTP/REST/WebSocket (`127.0.0.1:7331`).
- Unified `UiNode` model for Web and Android.
- Sensitive data redaction and destructive-action confirmation gates.
- TypeScript SDK (`@opencritiq/sdk`).
- Release workflow with binaries for Linux x86-64, Windows x86-64, macOS Intel, and macOS Apple Silicon, plus `SHA256SUMS`.

[v0.3.0]: https://github.com/DineshXploit/opencritiq/releases/tag/v0.3.0
[v0.2.0]: https://github.com/DineshXploit/opencritiq/releases/tag/v0.2.0
[v0.1.0]: https://github.com/DineshXploit/opencritiq/releases/tag/v0.1.0
