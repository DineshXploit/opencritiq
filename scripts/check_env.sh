#!/usr/bin/env bash
set -euo pipefail
for cmd in rustc cargo node npm chromium google-chrome adb scrcpy appium; do
  if command -v "$cmd" >/dev/null 2>&1; then
    printf "OK      %-15s %s\n" "$cmd" "$(command -v "$cmd")"
  else
    printf "MISSING %-15s\n" "$cmd"
  fi
done
