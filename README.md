# OpenCritiq

![OpenCritiq banner](brand/banner.webp)

**See. Inspect. Understand. Interact.**

OpenCritiq is a local-first, database-free, open-source developer platform powered by **Rust** and **Tauri 2** that enables external AI agents and engineers to visually explore, inspect, understand, and interact with **Web** and **Native Android** applications through a unified UI model.

## Highlights

- **Rust-First Architecture** — Modular Cargo workspace with native CDP WebSocket JSON-RPC for Chromium and ADB / UiAutomator2 / scrcpy orchestration for Android.
- **Strictly Database-Free** — Runtime memory, JSON configuration, and exportable JSON inspection reports. No SQLite, Postgres, cloud backend, or account system.
- **Unified Cross-Platform UI Schema** — Web DOM/Accessibility nodes and Android Accessibility hierarchy nodes map to a single `UiNode` model.
- **Human-Like Interaction Engine** — Element-based and coordinate-based actions with visibility/enabled checks, destructive-action confirmation gates, and post-action state-diff verification.
- **AI Agent Integration via MCP** — Ships 23 MCP tools over `stdio` JSON-RPC and localhost-only HTTP/REST/WebSocket (`127.0.0.1:7331`), plus a TypeScript SDK (`@opencritiq/sdk`).
- **Sensitive Data Redaction** — Automatically redacts password fields, bearer tokens, API keys, and sensitive attributes before returning data to agents or logs.

## Architecture

```
Dashboard (React + TS + Vite + Tailwind)
        |
Tauri 2 Desktop Host
        |
Rust Application Core (SessionManager)
   ├── web-engine      (Chromium launcher, Rust-native CDP client, DOM/AX/CSS/Input/Runtime)
   ├── android-engine  (ADB wrapper, UiAutomator2 XML parser, Appium REST client, scrcpy)
   ├── inspector       (Filtering, ancestors, stale checks, state diff, redaction)
   ├── interaction     (Validation, permissions, confirmation gates)
   ├── visual-engine   (Animation observer, visual-semantic IoU matching, comparison)
   ├── event-stream    (Tokio broadcast bus + bounded ring buffer)
   └── mcp-server      (23 MCP tools over stdio & localhost HTTP/WS)
```

## Quick Start

### Prerequisites

- **Rust stable** (1.78+) with `cargo`
- **Node.js 18+** and `npm`
- **Chromium or Google Chrome** (for real Web sessions)
- **Android SDK Platform-Tools (`adb`)**, optional `scrcpy`, optional Appium UiAutomator2 (for real Android sessions)

### Run Environment Check

```bash
./scripts/check_env.sh
```

### Build & Run

```bash
# Check & test Rust workspace
cargo test --workspace

# Install frontend dependencies and start desktop app
npm install
npm run tauri:dev

# Run standalone MCP server over stdio
cargo run -p mcp-server -- stdio

# Run standalone MCP / REST / WebSocket server on 127.0.0.1:7331
cargo run -p mcp-server -- http
```

## Releases

Download the latest binaries from the [Releases](https://github.com/DineshXploit/opencritiq/releases) page. See [CHANGELOG.md](./CHANGELOG.md) for the changes in each release.

| Platform | Download |
| --- | --- |
| Linux x86-64 | [opencritiq-mcp-linux-x86_64](https://github.com/DineshXploit/opencritiq/releases/latest/download/opencritiq-mcp-linux-x86_64) |
| Windows x86-64 | [opencritiq-mcp-windows-x86_64.exe](https://github.com/DineshXploit/opencritiq/releases/latest/download/opencritiq-mcp-windows-x86_64.exe) |
| macOS Intel | [opencritiq-mcp-macos-x86_64](https://github.com/DineshXploit/opencritiq/releases/latest/download/opencritiq-mcp-macos-x86_64) |
| macOS Apple Silicon | [opencritiq-mcp-macos-aarch64](https://github.com/DineshXploit/opencritiq/releases/latest/download/opencritiq-mcp-macos-aarch64) |
| Checksums | [SHA256SUMS](https://github.com/DineshXploit/opencritiq/releases/latest/download/SHA256SUMS) |

## License

MIT — see [LICENSE](./LICENSE).

## Brand

The OpenCritiq banner and icon live in [`brand/`](./brand).

<img src="brand/icon.webp" alt="OpenCritiq icon" width="96" />
