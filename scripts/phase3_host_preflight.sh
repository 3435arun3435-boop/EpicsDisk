#!/usr/bin/env bash
# Read-only NexaDesk Phase 3 macOS host preflight.
# Does not change TCC permissions, install packages, start services, or alter firewall rules.
set +e
printf '%s\n' '=== NexaDesk Phase 3 macOS Host Preflight (READ ONLY) ==='
printf 'Date: '; date -Iseconds
printf 'Host: '; scutil --get ComputerName 2>/dev/null || hostname
printf 'macOS: '; sw_vers -productVersion
printf 'Build: '; sw_vers -buildVersion
printf 'Architecture: '; uname -m
printf 'Hardware: '; system_profiler SPHardwareDataType 2>/dev/null | awk -F': ' '/Model Name|Chip|Processor Name|Memory/ {print $1 ": " $2}' | tr '\n' '; '; printf '\n'
for tool in git xcodebuild xcrun rustc cargo node npm cmake ninja ffmpeg; do
  if command -v "$tool" >/dev/null 2>&1; then printf '%s: %s\n' "$tool" "$(command -v "$tool")"; else printf '%s: NOT FOUND\n' "$tool"; fi
done
if command -v xcodebuild >/dev/null 2>&1; then xcodebuild -version; fi
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  printf 'Git branch: '; git branch --show-current
  printf 'Git latest: '; git log -1 --oneline
  printf 'Git status:\n'; git status --short
else
  printf '%s\n' 'Git repository: NOT FOUND'
fi
printf '%s\n' 'NOTE: This is an environment inventory only. It does not prove host engine compatibility.'
