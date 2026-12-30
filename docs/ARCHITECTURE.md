# Architecture

All platform adapters implement `opencritiq_core::PlatformAdapter` and emit `shared_types::UiTreeSnapshot`.
The Tauri host and MCP server both share a single `SessionManager` instance backed by `event_stream::EventBus`.

No database is used anywhere in the workspace.
