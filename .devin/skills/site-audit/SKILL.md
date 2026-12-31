---
name: site-audit
description: End-to-end site audit, fix, build, deploy, and verification playbook using OpenCritiq MCP tools.
---

# Site Audit & Fix Loop Playbook

1. **Connect** — Call `connect_session` (`platform: "web"`, `target: "<url>"`).
2. **Audit** — Call `audit_site` (or individually run `get_perf_metrics`, `run_a11y_audit`, `get_console_logs`, `get_network_failures`).
3. **Trace to Code** — Use `search_code` and `read_file` with `repoPath` and any `data-component` / `suspectedFile` hints.
4. **Fix Safely** — Preview edits with `edit_file` (`dryRun: true`), confirm diff, then apply with `dryRun: false`.
5. **Build & Verify** — Run `run_command` (`npm run build` / `cargo test`), check `git_diff`, deploy if requested, then re-run `verify_fix` to confirm findings resolved.
