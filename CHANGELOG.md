# Changelog

All notable changes to Vellium Text Actions are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-12-16

### Added
- Native Rust (edition 2024) floating text-action toolbar for Windows 11 powered by Windows UI Automation, Direct2D, Direct3D 11, DirectWrite, and `Windows.UI.Composition`.
- Four native layouts: compact Horizontal Bar, Vertical (list), Vertical (stacked), and segmented circular Radial Action Wheel with a second-layer circular sub-wheel for `More`, `Transform`, `Search`, and `Translate` menus.
- Six surface themes for the floating toolbar and live preview (Windows Glass, Soft Glass (Mica), Frosted Glass (Acrylic), AMOLED Black, Pure White, and Dark Gray), custom HSV/hex Accent Color picker, and automatic Windows High Contrast and WARP fallback support.
- Five toolbar size presets (Extra small, Small, Normal, Large, Extra large) and three button display modes (Icon and label, Icons only, Labels only).
- 27 local Unicode text transforms across casing, identifier styles, whitespace cleanup, line deduplication/sorting/reversing, Unicode NFC normalization, URL encoding, HTML entities, and Base64, plus customizable AMOLED multi-select and ordering pickers for `Transform`, `More` (Quick Calculator, quote/code wrap, link/email opening, text stats), `Search` (11 built-in + up to 5 custom HTTPS `{query}` engines), and `Translate` (Google Translate, DeepL, Bing Translator, and Yandex Translate across 73 languages), all supporting High Contrast, Per-Monitor DPI, RTL layouts, and keyboard reordering.
- Single-instance session guards (`Local\Vellium.TextActions.SingleInstance` and `Installer`), direct-launch Settings activation, silent `--background` / MSIX `StartupTask` startup, native tray right-click context menu, persistent `Enabled` toggle, GPU reset / `WM_DISPLAYCHANGE` Composition recovery, and `WM_ENDSESSION` clean shutdown.
- AMOLED Settings window with live interactive preview across five selectable sample backdrops, automatic saving, visible action toggles, browser Search and Translate provider selection, equal-width 2+3 footer controls, and default-enabled Start with Windows registration (toggleable anytime).
- 73 localized languages across five continents (including Arabic, Hebrew, Persian, and Urdu RTL layouts) loaded lazily on demand from `locales.pak`, following the Windows UI language or manual user selection with controlled automatic restart.
- Native AMOLED About & Legal window displaying Vellium Teknoloji Anonim Şirketi identity, live legal references, official `@vellium.dev` copyable contact addresses, open-source license notices, and channel-aware Microsoft Store (MSIX) presentation.
- Built-in 100% pure-Rust frameless 640x420 monochrome Setup and Uninstall wizard (`--setup` / `--uninstall`) supporting all 73 languages (including RTL), atomic install/upgrade rollback, Start Menu and Desktop shortcuts, custom folder picker, and Apps & Features uninstall registration.
- Microsoft Store MSIX packaging pipeline (`packaging/msix/AppxManifest.xml`, 27 monochrome tile assets, `scripts/package-msix.ps1`) and portable release pipeline (`scripts/package-portable.ps1` with CycloneDX 1.5 SBOM and SHA-256 verification).

### Security
- Zero background network traffic, zero telemetry, zero keystroke logging, and zero persistent clipboard history.
- Automatic suppression of the floating toolbar on UI Automation password fields; explicitly invoked hotkeys (`Ctrl+Alt+Shift+Space`) expose only Paste and Delete without reading password text.
- Re-verification of the focused element and selection bounds before dispatching Cut, Paste, or Delete keystrokes.
- Locked dependency graph (`Cargo.lock`) audited with `cargo audit` (0 advisories) and `cargo deny check`.
