---
status: Accepted
date: 2026-12-04
---
# Native Win32 Backend

## Context and Problem Statement

Windows Double Commander embeds WLX previews as Win32 child windows. The
Windows alpha needs a native view that keeps the shared Markdown parser, the
4 MiB input limit, and the restrictions on active content and resource loads.

## Decision Outcome

Use the system Rich Edit control with read-only RTF generated from the same
filtered events as the Linux and macOS HTML renderer. Accept UTF-16 paths via
ListLoadW and the Windows ANSI code page via ListLoad. Target x64 and ARM64
Windows builds. A manually triggered GitHub workflow builds x64 artifacts.
Validate F3 separately in Double Commander with a matching architecture.
