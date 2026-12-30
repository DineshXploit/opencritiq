# Security Model

- Localhost-only network binding (`127.0.0.1`).
- No shell command injection: all subprocesses (`adb`, `scrcpy`, `chromium`) use explicit argument arrays and strict package-name validation.
- Password fields, bearer tokens, API keys, and matching attributes are automatically redacted by `inspector::redaction`.
- Destructive action labels (delete, remove, wire transfer, pay now, etc.) require `confirmed: true`.
- Blocked URL schemes: `javascript:`, `file://`, `chrome://`.
