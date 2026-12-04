# Agent Notes

This repository contains a standalone WLX (Lister) plugin for Double Commander
with Linux Qt5, Apple Silicon macOS Cocoa, and an alpha Win32 backend. The plugin
is a Rust `cdylib` with native view shims in `src/qt5_shim.cpp`,
`src/cocoa_shim.mm`, and `src/win32_shim.c`.
The source and documentation are licensed under EUPL 1.2; copyright is held
by Martin Brozkeff Malec. See `README.md`, `LICENSE`, and
`THIRD-PARTY-NOTICES.md` before changing distribution or attribution details.

The renderer uses `pulldown-cmark` with a safe event filter. Keep raw HTML
escaped, link destinations and image resources inactive, scripts and remote
resources disabled, and the preview limit at 4 MiB. Keep unsafe Rust code at
the WLX/native-view FFI boundary, document each unsafe block with a local
`SAFETY` comment, and prevent Rust panics and C++/Objective-C exceptions from
crossing the C ABI.

Build the native plugin with `./scripts/build.sh` (or explicit `qt5` on Linux
and `cocoa` on Apple Silicon macOS) and run
`./scripts/smoke-test.sh`. Outputs belong in ignored `build/`; Cargo state is
under ignored `target/`. Run `cargo fmt --all -- --check`, `cargo test
--locked`, and `cargo clippy --locked --all-targets -- -D warnings` when
validating code changes. For release validation, manually test F3 in matching
Qt5 or ARM64 Cocoa Double Commander; the v0.2.0 Linux build has been confirmed
in the host. The Cocoa backend has been manually tested successfully by the
user in ARM64 Double Commander 1.2.7 gamma on macOS 27. macOS builds link only
system AppKit/WebKit frameworks; keep JavaScript disabled, the restrictive
CSP, and navigation/new-window blocking in the Cocoa bridge.
Windows builds use a read-only system Rich Edit control. Escape Markdown text
for RTF and keep URL detection disabled. Validate F3 in a Windows Double
Commander process with the same architecture as the plugin.

Keep Rust test bodies in separate files under `tests/unit/`; use test-only
path modules when tests need access to private helpers.

The replaced v0.1 Pascal sources and build scripts are retained under `v0.1/`
for review and may be removed later. Release binaries are published manually
as GitHub release assets. The Windows GitHub Actions workflow runs only on
manual dispatch.

Architecture decisions are in `docs/decisions/`, starting at `0001`. Write a
new numbered ADR for a significant decision using minimal YAML metadata
(`status`, `date`), an H1 title, and the required `Context and Problem
Statement` and `Decision Outcome` sections. Keep it to two or three short
paragraphs, mark confirmed decisions `Accepted`, and supersede rather than
rewrite an accepted ADR.
