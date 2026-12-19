# Microsoft Store & GitHub Submission Checklist - Vellium Text Actions v1.0.0

## 1. Verified Partner Center Product Identity
- **Store ID:** `9P96432GD883`
- **Package Identity Name:** `Vellium.VelliumTextActions`
- **Publisher:** `CN=1DDB196A-421B-4090-8DC2-62C1AD43C8F0`
- **Publisher Display Name:** `Vellium`
- **Package Family Name (PFN):** `Vellium.VelliumTextActions_3ktyfn38rr7qr`
- **Package SID:** `S-1-15-2-1978097480-1340781984-678604573-2249252317-1924761079-2500924116-3770872398`
- **Version:** `1.0.0.0`
- **Architecture:** `x64` (`arm64` also supported via `scripts/package-msix.ps1 -Architecture arm64` on an ARM64 runner)
- **Package Manifest Resources:** 69 Microsoft Store-recognized BCP-47 languages backed by tested `locales.pak` translations (plus 4 additional runtime locales `fj`, `ht`, `sm`, `so` loaded on demand from `locales.pak`, totaling 73 runtime languages)
- **License & Attribution:** Apache-2.0 (`LICENSE` + mandatory `NOTICE` bundled in both MSIX and Portable ZIP)
- **Startup Task:** `VelliumTextActionsStartup` (`Enabled="true"`, silent background startup via `ActivationKind::StartupTask`, toggleable anytime in Settings or Windows Startup Apps)
- **Store Signing:** Microsoft Store signs the uploaded MSIX automatically during certification; no third-party code-signing certificate is required for Store submission.
- **Store Policy 10.8.2 Compliance:** When running with MSIX package identity (`GetCurrentPackageFullName` succeeds), external donation links (`GitHub Sponsors`) are automatically hidden in the About dialog.

## 2. Restricted Capability Justification (`runFullTrust` - 489 chars, <= 500 limit)
> Vellium Text Actions is a floating desktop productivity utility showing quick text actions (Copy, Cut, Paste, Delete, local text transforms, and user-initiated browser Search/Translate) when selecting text in Windows desktop apps. It requires runFullTrust to listen to Windows UI Automation selection events, register a global hotkey (Ctrl+Alt+Shift+Space), observe pointer clicks outside the floating bar, and send verified edit actions. No background network requests or telemetry occur.

## 3. Notes for Certification (Reviewers)
1. Launch Vellium Text Actions from the Start menu; Settings opens and its monochrome icon appears in the Windows notification area (system tray).
2. Open Notepad or any text editor, type a sentence, and highlight a word with the mouse (or press `Ctrl+Alt+Shift+Space`).
3. The floating toolbar / radial wheel appears near the selection. Try Copy, Transform (e.g., Title Case or UPPERCASE), or More -> Copy plain text.
4. Click the notification-area icon to open Settings, preview all 12 themes (9 glass + 3 solid) and the 20%-100% opacity slider across 5 sizes, switch among 73 languages, open Transform options, and view About & Legal.
5. Password fields are intentionally suppressed during automatic selection and never read.
6. The application runs 100% offline locally; Search and Translate open the chosen website in the default browser only after an explicit click.
7. Start with Windows is enabled by default for convenience and can be toggled off anytime in Settings or Windows Startup Apps.
8. Optional clipboard history is disabled by default; when enabled in Settings, it stores bounded plain-text entries strictly in volatile RAM (never written to disk), skips password-manager exclusion formats and known password manager processes, and wipes RAM on session lock or sleep.
9. Press `Ctrl+Alt+Shift+Q` or right-click the notification-area icon and select `Exit` to close the app cleanly.

## 4. Open-Source Output & Media Locations
- **Source Repository:** `D:\SOFTWARE DEVELOPMENT\open-source\source-code\vellium-text-actions`
- **Build Artifacts:** `D:\SOFTWARE DEVELOPMENT\open-source\build\vellium-text-actions` (`VelliumTextActions_1.0.0.0_x64.msix`, `Vellium Text Actions x64.zip`, `.sha256`)
- **Store Visuals (15 PNGs, v2.1):** `D:\SOFTWARE DEVELOPMENT\open-source\media\vellium-text-actions\microsoft-store\` (`store-art/` = 5 PNGs, `screenshots/` = 10 PNGs)

## 5. Local WACK (Windows App Certification Kit) Verification
Run from an **elevated Administrator PowerShell** before Partner Center upload:
```powershell
& "C:\Program Files (x86)\Windows Kits\10\App Certification Kit\appcert.exe" test `
  -appxpackagepath "D:\SOFTWARE DEVELOPMENT\open-source\build\vellium-text-actions\VelliumTextActions_1.0.0.0_x64.msix" `
  -reportoutputpath "D:\SOFTWARE DEVELOPMENT\open-source\build\vellium-text-actions\wack-report.xml"
```
*(Note: WACK requires interactive elevation and a locally trusted test certificate if testing unsigned MSIX locally; Partner Center signs automatically on upload.)*

## 6. Partner Center Manual / Authorized Steps Remaining
- [x] Reserve product name `Vellium Text Actions` in Partner Center (`Store ID: 9P96432GD883`) and lock `Identity Name="Vellium.VelliumTextActions"` in `packaging/msix/AppxManifest.xml`.
- [ ] Complete Age Ratings questionnaire in Partner Center UI.
- [ ] Set Pricing (`Free`), Availability, and Markets per explicit publisher decision.
- [ ] Upload `VelliumTextActions_1.0.0.0_x64.msix` from `D:\SOFTWARE DEVELOPMENT\open-source\build\vellium-text-actions\` (and optional `arm64` MSIX from GitHub Actions).
- [ ] Upload all 15 verified PNGs (5 Store art + 10 desktop screenshots) from `D:\SOFTWARE DEVELOPMENT\open-source\media\vellium-text-actions\microsoft-store\` and apply localized listings.
- [ ] Submit for Microsoft Store certification only after explicit approval.
