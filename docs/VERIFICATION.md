# Verification and remaining scope

## Implemented

The pure-Rust Windows 11 application includes Windows Composition glass, four
native layouts (Horizontal, Vertical list, Vertical stacked, and Radial wheel
with pure circular second-layer sub-wheels), six floating themes (Windows Glass,
Mica, Acrylic, AMOLED Black, Pure White, Dark Gray), custom accent color picking,
a reduced-motion-aware opening fade, context-based clipboard actions,
double-click invocation at an empty caret, global `Ctrl+Alt+Shift+Space` and
`Ctrl+Alt+Shift+Q` hotkeys, customizable Search (11 built-in + up to 5 custom
HTTPS `{query}` engines), Translate (Google, DeepL, Bing, Yandex across 73
languages), and More (Quick Calculator, quote/code wrap, HTTP(S) link & email
opening, basic text counts) pickers, 27 local Unicode transforms with
multi-select and custom ordering, notification-area controls with automatically
saved AMOLED Settings, default-enabled per-user startup (HKCU Run and MSIX
`StartupTask`, toggleable anytime), 73 lazily loaded global languages
(`locales.pak`) with RTL support, five size presets, three display modes, High
Contrast support, a built-in 640x420 monochrome Setup and Uninstall wizard
(`--setup` / `--uninstall`), local portable ZIP + MSIX packaging pipelines, and
hosted GitHub Actions CI (`windows-2025` x64, `windows-11-arm` arm64,
`cargo audit`, `cargo deny check`, and unsigned artifact uploads).

## Pending

- Code signing, Windows App Certification Kit (WACK) verification on an
  elevated machine, and clean-install qualification.
- Optional future customization enhancements (opacity slider, animation
  override, toolbar action reordering, editable shortcuts, per-app exclusions).
- Full UI Automation provider exposure for custom toolbar buttons and speech
  announcements.
- Closing and hover compositor animation and 10,000-cycle / 24-hour endurance
  stress runs.
- Physical ARM64 desktop hardware qualification beyond hosted `windows-11-arm` CI
  builds and unit tests.
