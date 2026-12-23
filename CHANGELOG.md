# Changelog

All notable changes to Vellium Text Actions are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.1] - 2026-12-24

### Fixed
- Clipboard snapshot handling now uses text-only and classify-only modes so Append to Clipboard and rich-text restoration work cleanly across browsers, IDEs, and Office without failing on zero-byte marker formats, >12 registered formats, or larger HTML/RTF payloads.
- Radial sub-wheel now saves and restores the main wheel's DPI when collapsing or hiding on smaller or high-DPI displays.
- Browser/Electron/WebView2 UI Automation fallback now uses a bounded control-view BFS that skips DOM descendants for responsive selection detection on heavy pages.
- Wallpaper theme detection now checks `IDesktopWallpaper` (with per-monitor fallback) even when `SPI_GETDESKWALLPAPER` returns empty on Windows 11 Slideshow, Spotlight, or multi-monitor setups.
- Temporary global `Esc` and navigation hotkeys are now registered strictly during active keyboard navigation and tracked per key bitmask so mouse-opened toolbars never hijack `Esc` from other apps.
- Failed `ShellExecuteW` launches now surface a localized tray warning instead of failing silently.
- Clipboard history now places "Clear history" on page 1 of paged radial sub-wheels, checks `windows::core::Error::code()` directly, and updates cursor hints (`IDC_ARROW`) on disabled buttons and locked last content types.
- Installer self-cleanup retry loop now uses `&&` / `||` properly so transient locks retry up to 15 times; pre-existing user doc files are preserved via `InstalledDocs` tracking; `is_reparse_point` retries transient sharing locks; portable `--uninstall` guard stays active alongside an installed copy; and same-version reinstall CTA displays Install.
- Settings footer switched to a balanced `2 + 3` grid widening Enabled and Start with Windows checkboxes from 200 to 303 DIP so localized labels fit cleanly without clipping, and radial tight-wedge label clamping aligns with `circle_cap`.

## [1.0.0] - 2026-12-18

### Added
- Native Rust (edition 2024) floating text-action toolbar for Windows 11 powered by Windows UI Automation, Direct2D, Direct3D 11, DirectWrite, and `Windows.UI.Composition`.
- Four native layouts: compact Horizontal Bar, Vertical (list), Vertical (stacked), and segmented circular Radial Action Wheel with a second-layer circular sub-wheel for `More`, `Transform`, `Search`, and `Translate` menus.
- Twelve surface themes for the floating toolbar and live preview (Wallpaper, Glass, Light Glass, Mono, Ocean, Forest, Sunset, Rose, Violet, AMOLED, White, and Gray) with a 20%-100% opacity slider and `-`/`+` steppers, custom HSV/hex Accent Color picker, and automatic Windows High Contrast and WARP fallback support.
- Five toolbar size presets (Extra small, Small, Normal, Large, Extra large) and three button display modes (Icon and label, Icons only, Labels only).
- 27 local Unicode text transforms across casing, identifier styles, whitespace cleanup, line deduplication/sorting/reversing, Unicode NFC normalization, URL encoding, HTML entities, and Base64, plus customizable AMOLED multi-select and ordering pickers for `Transform`, `More` (Quick Calculator, quote/code wrap, link/email opening, text stats), `Search` (11 built-in + up to 5 custom HTTPS `{query}` engines), and `Translate` (Google Translate, DeepL, Bing Translator, Yandex Translate, plus up to 5 custom HTTPS translation services with configurable source language across 73 target languages), all supporting High Contrast, Per-Monitor DPI, RTL layouts, and keyboard reordering.
- Optional RAM-only Clipboard History (disabled by default) accessible from Paste and configurable via a dedicated AMOLED dialog with preset and custom retention durations (`10s` to `24h` or session, with `-`/`+` steppers), preset and custom item limits (`1` to `100`, with `-`/`+` steppers), content-type filters, real-time occupancy bar with live Windows `PrivateWorkingSetSize` and physical RAM telemetry, mandatory password-manager exclusion, heuristic secret filtering, volatile-zero memory scrubbing, and session lock/sleep auto-wipe.
- Single-instance session guards (`Local\Vellium.TextActions.SingleInstance` and `Installer`), direct-launch Settings activation, silent `--background` / MSIX `StartupTask` startup, borderless Windows 11 Fluent dark tray right-click menu with trailing checkmarks, persistent `Enabled` toggle, smooth reveal/collapse toolbar and menu animations, GPU reset / `WM_DISPLAYCHANGE` Composition recovery, and `WM_ENDSESSION` clean shutdown.
- AMOLED Settings window with live interactive preview across five selectable sample backdrops, automatic saving, visible action toggles, browser Search and Translate provider selection, Clipboard History configuration button, balanced 3+2 footer controls, and default-enabled Start with Windows registration (toggleable anytime).
- 73 localized languages across five continents (including Arabic, Hebrew, Persian, and Urdu RTL layouts) loaded lazily on demand from `locales.pak`, following the Windows UI language or manual user selection with controlled automatic restart.
- Native AMOLED About & Legal window displaying Vellium Teknoloji Anonim Şirketi identity, live legal references, official `@vellium.dev` copyable contact addresses, open-source license notices, and channel-aware Microsoft Store (MSIX) presentation.
- Built-in 100% pure-Rust frameless 640x420 monochrome Setup and Uninstall wizard (`--setup` / `--uninstall`) supporting all 73 languages (including RTL), atomic install/upgrade rollback, Start Menu and Desktop shortcuts, custom folder picker, and Apps & Features uninstall registration.
- Microsoft Store MSIX packaging pipeline (`packaging/msix/AppxManifest.xml`, 27 monochrome tile assets, `scripts/package-msix.ps1`), standalone self-extracting Setup EXE pipeline (`src/bin/setup.rs`, `scripts/package-setup.ps1`), and portable release pipeline (`scripts/package-portable.ps1` with CycloneDX 1.5 SBOM and SHA-256 verification).

### Security
- Zero background network traffic, zero telemetry, zero keystroke logging, and zero clipboard history written to disk (optional RAM-only clipboard history is off by default and scrubbed with volatile zeroes on removal, lock/sleep, or exit).
- Automatic suppression of the floating toolbar on UI Automation password fields; explicitly invoked hotkeys (`Ctrl+Alt+Shift+Space`) expose only Paste and Delete without reading password text.
- Re-verification of the focused element and selection bounds before dispatching Cut, Paste, or Delete keystrokes.
- Locked dependency graph (`Cargo.lock`) audited with `cargo audit` (0 advisories) and `cargo deny check`.
