# Privacy

Vellium Text Actions processes supported text selections on the device. It does not
record typed keys, take screenshots, maintain clipboard history, send telemetry,
or make background network requests. It suppresses its toolbar for password
fields during automatic selection. An explicitly invoked password toolbar offers Paste and Delete without reading the password. Clipboard content is changed only for an explicit copy action or when
the target application processes Cut or Paste. In supported browsers and for
long text replacements (over 256 UTF-16 code units), a requested transformation
temporarily stages its result on the clipboard (tagged to exclude it from
Windows clipboard history, cloud sync, and monitor processing) to paste into the
verified selection, and then restores the previous plain-text clipboard entry;
protected or non-text clipboard items (such as password-manager entries, images,
or files) are never overwritten.

Search and translation open an external website in the default browser after
you choose a provider. The selected text is part of that request. The chosen
website and browser apply their own privacy and history settings.

Toolbar preferences and startup settings are stored per Windows user under `HKCU\Software\Vellium\Vellium Text Actions`. Start with Windows is enabled by default and can be turned off anytime in Settings, Setup Options, or Windows Startup Apps.
