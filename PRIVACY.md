# Privacy

Vellium Text Actions processes supported text selections on the device. It does not
record typed keys, take screenshots, send telemetry, or make background network
requests. It suppresses its toolbar for password fields during automatic selection.
An explicitly invoked password toolbar offers Paste and Delete without reading the
password.

Optional clipboard history is disabled by default. When explicitly enabled in Settings,
Vellium Text Actions listens only for plain-text clipboard updates and keeps a bounded
recent list strictly in volatile process RAM (never written to disk, Registry, or logs).
Items expire automatically after the chosen retention duration, are scrubbed from RAM
with volatile zero writes on removal or exit, and are cleared automatically on Windows
session lock or sleep when enabled. Password manager exclusion formats
(`ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`,
`CanIncludeInClipboardHistory = 0`) and known password manager owner processes are
always skipped, and heuristic secret/password filtering is enabled by default.

Clipboard content is changed only for an explicit copy action or when the target
application processes Cut or Paste. In supported browsers, for long or multi-line/tabbed
text replacements (over 256 UTF-16 code units or containing line breaks/tabs), or when
pasting a chosen clipboard history entry, a requested action temporarily stages its text
on the clipboard (tagged to exclude it from Windows clipboard history, cloud sync, and
monitor processing) to paste into the verified selection, and then restores the previous
plain-text clipboard entry along with any accompanying `HTML Format` or `Rich Text Format`
text payloads (up to 1 MiB per format in volatile RAM before volatile-zeroing the temporary
snapshot). Protected or non-text clipboard items (such as password-manager entries,
blocked password-manager owners, images, or files) are never overwritten or read.

Search and translation open an external website in the default browser after you
choose a provider. The selected text is part of that request. The chosen website and
browser apply their own privacy and history settings.

Toolbar preferences, clipboard history settings (never copied content), and startup
settings are stored per Windows user under `HKCU\Software\Vellium\Vellium Text Actions`.
Start with Windows is enabled by default and can be turned off anytime in Settings, the
system tray menu, Setup Options, or Windows Startup Apps.
