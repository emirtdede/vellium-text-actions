# Verification and remaining scope

## Implemented

The pure-Rust Windows 11 application includes Windows Composition glass, four
native layouts (Horizontal, Vertical list, Vertical stacked, and Radial wheel
with pure circular second-layer sub-wheels), twelve floating themes (9 glass
themes: Wallpaper dynamic hue, Glass, Light Glass, Monochrome, Ocean, Forest,
Sunset, Rose, Violet; plus 3 solid themes: AMOLED Black, Pure White, Dark Gray)
with an interactive 20%-100% opacity slider and visual theme swatch picker, custom accent color picking,
a reduced-motion-aware opening, closing, and panel reveal/collapse animation,
context-based clipboard actions, optional RAM-only clipboard history (off by
default, with preset/custom TTL and item limit controls, real-time occupancy
and Windows RAM telemetry, 4-layer password/secret exclusion, and lock/sleep
auto-wipe), double-click invocation at an empty caret, global
`Ctrl+Alt+Shift+Space` and `Ctrl+Alt+Shift+Q` hotkeys, customizable Search (11
built-in + up to 5 custom HTTPS `{query}` engines), Translate (4 built-in + up
to 5 custom HTTPS services with configurable source language across 73 target
languages), and More (Quick Calculator, quote/code wrap, HTTP(S) link & email
opening, basic text counts) pickers, 27 local Unicode transforms with
multi-select and custom ordering, borderless Windows 11 Fluent dark tray menu
and automatically saved AMOLED Settings, default-enabled per-user startup (HKCU
Run and MSIX `StartupTask`, toggleable anytime), 73 lazily loaded global
languages (`locales.pak`) with RTL support, five size presets, three display
modes, High Contrast support, a built-in 640x420 monochrome Setup and Uninstall
wizard (`--setup` / `--uninstall`), local portable ZIP + MSIX packaging
pipelines, and hosted GitHub Actions CI (`windows-2025` x64, `windows-11-arm`
arm64, `cargo audit`, `cargo deny check`, and unsigned artifact uploads).

## Pending

- Code signing, Windows App Certification Kit (WACK) verification on an
  elevated machine, and clean-install qualification.
- Optional future customization enhancements (animation override, toolbar action
  reordering, editable shortcuts, per-app exclusions).
- Full UI Automation provider exposure for custom toolbar buttons and speech
  announcements.
- Hover compositor animation and 10,000-cycle / 24-hour endurance stress runs.
- Physical ARM64 desktop hardware qualification beyond hosted `windows-11-arm` CI
  builds and unit tests.
