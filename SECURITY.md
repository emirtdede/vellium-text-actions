# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `1.0.x` | Yes |

## Reporting a Vulnerability

If you discover a security vulnerability in **Vellium Text Actions**, please report it privately rather than opening a public GitHub issue.

- **Security contact:** [security@vellium.dev](mailto:security@vellium.dev)
- **Vulnerability Disclosure Policy (EN):** https://vellium.dev/en/legal/security-disclosure
- **Security Approach (EN):** https://vellium.dev/en/legal/security
- **Güvenlik Açığı Bildirimi (TR):** https://vellium.dev/tr/yasal/guvenlik-acigi-bildirimi
- **Güvenlik Yaklaşımı (TR):** https://vellium.dev/tr/yasal/guvenlik-yaklasimi

Please include:
- A clear description of the issue and potential impact
- Steps to reproduce (Windows 11 build version, target application, and Vellium Text Actions version or distribution channel)
- Any proof-of-concept details needed to validate the fix

## Architectural Security Guarantees

- **Local-first and offline by default:** Vellium Text Actions contains no embedded HTTP client and makes zero background network requests.
- **No telemetry or tracking:** The application does not collect analytics, crash uploads, typed keystrokes, or screenshots, and never writes copied clipboard content to disk or Registry.
- **Opt-in RAM-only clipboard history boundary:** Disabled by default. When enabled in Settings, only bounded plain-text updates are held in volatile process RAM with automatic TTL expiry, volatile-zero scrubbing on removal/exit, optional lock/sleep wipe, mandatory Windows clipboard exclusion format checks (`ExcludeClipboardContentFromMonitorProcessing`, `Clipboard Viewer Ignore`, `CanIncludeInClipboardHistory = 0`), password-manager process owner blocking, and heuristic secret filtering.
- **Password field boundary:** Automatic selection handling suppresses the toolbar when Windows UI Automation marks the focused control as a password field (`UIA_IsPasswordPropertyId`). Explicit caret invocation (`Ctrl+Alt+Shift+Space`) offers only Paste and Delete without reading password contents.
- **Explicit clipboard and browser handoff:** Copy writes to the system clipboard only after an explicit click. Search and Translate validate all built-in and custom URL templates strictly against `https://` with host/port/control-character/credential checks and launch the default browser only upon an explicit click.
- **Supply-chain controls:** Release builds use `--locked` dependencies verified with `cargo audit` and `cargo deny check`, and portable distributions include a CycloneDX 1.5 SBOM (`sbom.cdx.json`) and `SHA256SUMS.txt`.
