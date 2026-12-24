# Vellium Text Actions - Svenska (sv)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pausad)
tray-settings = Inställningar
tray-enabled = Aktiverad
tray-about = Om
tray-exit = Avsluta
toast-save-failed = Inställningen kunde inte sparas.
toast-hotkey-conflict = Kortkommandot Ctrl+Alt+Skift+Mellanslag används redan av en annan app.
toast-startup-failed = Det gick inte att uppdatera Windows-autostart.
toast-replace-copied = Omvandlad text kopierades till urklipp. Tryck Ctrl+V för att klistra in.
toast-replace-failed = Texten kunde inte ersättas eller kopieras.
toast-plain-copied = Oformaterad text kopierad till urklipp.
toast-plain-failed = Kunde inte kopiera texten till urklipp.
toast-lang-preflight-failed = Det valda språkpaketet kunde inte verifieras. Nuvarande språk behålls.
toast-lang-restart-failed = Kunde inte starta om Vellium Text Actions automatiskt. Föregående språk återställdes.

# Toolbar & Radial Wheel Actions
action-cut = Klipp ut
action-copy = Kopiera
action-copied = Kopierad
action-paste = Klistra in
action-delete = Ta bort
action-search = Sök
action-translate = Översätt
action-transform = Omvandla
action-more = Mer

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Tillbaka
panel-prev = ‹ Föregående
panel-next = Nästa ›
panel-copy-plain = Kopiera som oformaterad text
panel-copy-plain-radial =
    Kopiera
    ren text
panel-transform-more = Omvandla ›
panel-open-link = Öppna länk
panel-open-link-radial =
    Öppna
    länk
panel-translate-online = Översätt (online)
panel-settings = Inställningar
panel-stats = { $words } ord · { $chars } tecken · { $lines } { $lines ->
    [one] rad
   *[other] rader
}
panel-stats-radial =
    { $words } ord
    { $chars } tkn · { $lines } rad

# Settings Window
settings-window-title = Vellium Text Actions · Inställningar
settings-section-appearance = Utseende
settings-section-behavior = Beteende
settings-section-visible = Synliga åtgärder
settings-section-preview = Förhandsgranskning
settings-auto-saved = Sparas automatiskt
settings-backdrop = Bakgrund
settings-field-theme = Tema
settings-field-language = Språk
settings-field-layout = Layout
settings-field-content = Knappinnehåll
settings-field-size = Storlek
settings-field-search = Sökmotor
settings-field-translation = Översättningstjänst och språk
settings-field-transform = Omvandla-knapp
settings-theme-wallpaper = Bakgrund
settings-theme-glass = Glas
settings-theme-light-glass = Ljust glas
settings-theme-mono = Monokrom
settings-theme-ocean = Hav
settings-theme-forest = Skog
settings-theme-sunset = Solnedgång
settings-theme-rose = Ros
settings-theme-violet = Violett
settings-theme-amoled = AMOLED-svart
settings-theme-white = Rent vitt
settings-theme-gray = Mörkgrå
settings-theme-smoked-glass = Rökfärgat glas
settings-theme-midnight = Midnatt
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Horisontell
settings-layout-vertical-list = Vertikal (lista)
settings-layout-vertical-stack = Vertikal (staplad)
settings-layout-radial = Cirkelmeny
settings-content-both = Ikon och text
settings-content-icon = Endast ikon
settings-content-label = Endast text
settings-size-xs = Mycket liten
settings-size-sm = Liten
settings-size-md = Normal
settings-size-lg = Stor
settings-size-xl = Mycket stor
settings-transform-none = Inga (0) · Anpassa
settings-transform-all = Alla ({ $total }) · Anpassa
settings-transform-selected = { $count } valda · { $first }
settings-enabled = Aktiverad
settings-startup = Starta med Windows
settings-restore = Återställ standard
settings-about = Om
settings-exit = Avsluta

# Global Language Picker & Continents
lang-picker-title = Språk
lang-picker-heading = Globala språk ({ $total })
lang-picker-restart-note = När du byter språk startas appen om automatiskt och laddar endast det valda språket.
lang-picker-system = System (Automatiskt)
lang-picker-system-detected = System · { $name }
lang-picker-close = Stäng
lang-picker-rtl-badge = RTL
continent-all = Alla
continent-europe = Europa
continent-americas = Amerika
continent-asia = Asien
continent-africa = Afrika
continent-oceania = Oceanien

# Transform Picker Dialog
picker-title = Omvandlingsalternativ
picker-heading = Omvandla ({ $count }/{ $total })
picker-select-all = Markera alla
picker-deselect-all = Avmarkera alla
picker-reset-order = Återställ ordning
picker-hint-empty = Välj minst 1 alternativ · 1: direkt · 2+: meny
picker-hint-default = 1 körs direkt · 2+ öppnar meny · Alt+↑↓ ändra ordning
picker-done = Klar

# Text Transforms
transform-upper = VERSALER
transform-lower = gemener
transform-title = Rubrikformat
transform-sentence = Meningsformat
transform-swap = Byt skiftläge
transform-trim = Ta bort kantblanksteg
transform-collapse = Komprimera upprepade blanksteg
transform-remove-blank-lines = Ta bort tomma rader
transform-remove-breaks = Ta bort radbrytningar
transform-join-lines = Slå samman rader
transform-unique-lines = Ta bort dubblettrader
transform-sort-lines = Sortera rader
transform-reverse-lines = Omvänd radordning
transform-normalize = Normalisera Unicode (NFC)
transform-url-encode = URL-koda
transform-url-decode = URL-avkoda
transform-html-escape = HTML-escape
transform-html-unescape = HTML-unescape
transform-base64-encode = Base64-koda
transform-base64-decode = Base64-avkoda

# About & Legal Dialog
about-window-title = Vellium Text Actions · Om och juridisk information
about-heading = Om och juridisk information
about-subtitle = Officiell företagsidentitet, juridiska länkar och datasäkerhetsåtagande från Vellium Teknoloji Anonim Şirketi
about-entity = Juridisk person
about-website = Officiell webbplats
about-github = Officiell GitHub
about-channel = Distributionskanal
about-sponsor = Stöd projektet
about-msix-publisher = Windows MSIX-utgivare
about-version = Appversion
about-copy = Kopiera
about-copied = Kopierad
about-privacy-title = Integritet och lokal säkerhet
about-privacy-body = Appen körs lokalt och offline som standard. Ingen bakgrundstrafik, telemetri, tangentloggning eller skärmdumpar förekommer. Valfri RAM-baserad urklippshistorik är avstängd som standard och skrivs aldrig till disk. Lösenordsfält döljer verktygsfältet automatiskt. Sök och Översätt öppnas först när du klickar.
about-store-source-title = Microsoft Store och officiell källa
about-store-source-link = Företagsinformation (officiell) →
about-contacts-title = Officiella kontaktadresser
about-contact-0 = Allmän företagskontakt och partnerskap
about-contact-1 = Användarsupport och hjälp
about-contact-2 = Integritetspolicy, KVKK- och GDPR-förfrågningar
about-contact-3 = Användarvillkor, EULA, upphovsrätt och varumärken
about-contact-4 = Säkerhetspolicy och sårbarhetsrapportering
about-contact-5 = Fakturering, betalningar och prenumerationer
about-legal-title = Aktuella juridiska dokument (vellium.dev)
about-legal-0 = Juridiskt nav
about-legal-1 = Företagsinformation
about-legal-2 = Integritetspolicy
about-legal-3 = Användarvillkor (EULA)
about-legal-4 = Supportpolicy
about-legal-5 = Säkerhetsarbete
about-legal-6 = Sårbarhetsrapportering
about-legal-7 = KVKK-integritetsmeddelande
about-legal-8 = Cookiepolicy
about-legal-9 = Godtagbar användning
about-legal-10 = Meddelande om AI-användning
about-legal-11 = Varumärkespolicy
about-legal-12 = Begäran om personuppgifter
about-legal-13 = Produktens juridiska nav
about-legal-14 = Kontakt
about-social-title = Officiella sociala medier och community
about-msrefs-title = Officiella Microsoft-resurser
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D och DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API för Rust (windows-rs)
about-licenses-title = Öppen källkod från tredje part
about-licenses-subtitle = Faktiska Rust-beroenden och licensmeddelanden i denna app
about-third-party-notice = Tredjepartsmeddelande

# Setup & Uninstall (640x420)
installer-setup-title = Installation av Vellium Text Actions
installer-uninstall-title = Avinstallera Vellium Text Actions
installer-welcome-install = Installationsprogrammet installerar Vellium Text Actions { $ver } på den här datorn.
installer-welcome-upgrade = Installationsprogrammet uppdaterar Vellium Text Actions från version { $old } till { $ver }.
installer-cta-install = Installera
installer-cta-update = Uppdatera
installer-options-btn = Alternativ
installer-hide-btn = Dölj
installer-footer-caption = 100 % lokal körning · Noll telemetri och full integritet.
installer-language-label = Språk
installer-dir-label = Installationsmapp
installer-browse-btn = Ändra...
installer-opt-desktop = Skapa genväg på skrivbordet
installer-opt-start-menu = Skapa genväg i Start-menyn
installer-opt-autostart = Starta Vellium Text Actions när jag loggar in
installer-options-hint = Du kan ändra dessa val senare under Inställningar i appen.
installer-disk-space = Vellium Text Actions behöver cirka { $mb } MB diskutrymme.
installer-installing-title = Installerar Vellium Text Actions...
installer-updating-title = Uppdaterar Vellium Text Actions...
installer-uninstalling-title = Tar bort Vellium Text Actions...
installer-stage-validate = Validerar målmappen...
installer-stage-stop = Stänger körande appinstans...
installer-stage-copy = Kopierar programfiler...
installer-stage-shortcuts = Skapar genvägar och Windows-registrering...
installer-stage-finalize = Slutför installationen...
installer-stage-remove-shortcuts = Tar bort genvägar och registerposter...
installer-stage-remove-files = Rensar programfiler...
installer-done-title = Vellium Text Actions är klart
installer-done-desc = Installationen är klar. Markera valfri text för att använda verktygsfältet direkt.
installer-close-btn = Stäng
installer-launch-btn = Starta Vellium Text Actions
installer-uninstall-heading = Avinstallera Vellium Text Actions
installer-uninstall-desc = Detta tar bort Vellium Text Actions { $ver } samt genvägar på skrivbordet och i Start-menyn.
installer-uninstall-data-label = Ta även bort mina sparade inställningar och val
installer-uninstall-data-hint = Sparas i HKCU\Software\Vellium\Vellium Text Actions. Behåll dem vid ominstallation.
installer-cancel-btn = Avbryt
installer-uninstall-btn = Avinstallera
installer-uninstalled-title = Vellium Text Actions har tagits bort
installer-uninstalled-kept-desc = Appen har tagits bort. Dina inställningar behölls för framtida ominstallation.
installer-uninstalled-deleted-desc = Appen och alla lokala inställningar har tagits bort från datorn.
installer-failed-install-title = Installationen slutfördes inte
installer-failed-uninstall-title = Avinstallationen slutfördes inte
installer-copy-details-btn = Kopiera detaljer
installer-copied-btn = Kopierad
installer-err-dir-access = Kunde inte skapa eller skriva till målmappen. Välj en annan mapp.
installer-err-copy-files = Kunde inte kopiera programfiler. Stäng Vellium Text Actions och försök igen.
installer-err-shortcuts = Kunde inte uppdatera genvägar eller Windows-registrering. Ändringar återställdes.
installer-err-remove-files = Kunde inte ta bort programfiler. En fil kan användas eller sakna behörighet.
installer-err-generic-install = Installationen kunde inte slutföras på grund av ett systemfel.
installer-err-details-prefix = Detaljer:
installer-val-empty = Installationsmappen får inte vara tom.
installer-val-control = Installationssökvägen får inte innehålla kontrolltecken.
installer-val-absolute = Installationsmappen måste vara en absolut sökväg.
installer-val-local-drive = Installationsmappen måste vara en lokal enhetssökväg (t.ex. C:\...).
installer-val-relative = Sökvägen får inte innehålla relativa segment (. eller ..).
installer-val-trailing = Mappnamn får inte sluta med punkt eller mellanslag.
installer-val-illegal-chars = Mappen innehåller ogiltiga Windows-sökvägstecken.
installer-val-reserved-device = Sökvägen får inte innehålla reserverade Windows-enhetsnamn.
installer-val-system-dir = Systemkataloger kan inte användas som installationsmål.
installer-val-subfolder = Välj en egen programundermapp i stället för enhetsroten.
installer-val-reparse = Installationsmålet får inte passera en symbolisk länk eller mappkoppling.

# Accent Color & Customizable More Menu
toast-appended-copied = Markerad text lades till i urklipp.
panel-append-clipboard = Lägg till i urklipp
panel-append-clipboard-radial =
    Lägg till
    i urklipp
panel-send-email = Skicka e-post
panel-send-email-radial =
    Skicka
    e-post
panel-wrap-quotes = Omge med citattecken
panel-wrap-quotes-radial =
    Omge med
    citat
panel-wrap-code = Omge som kod
panel-wrap-code-radial =
    Omge
    som kod
settings-field-accent = Accentfärg
settings-field-more = Knappen Mer
accent-system = Systemstandard
settings-more-none = Ingen (0) · Anpassa
settings-more-all = Alla ({ $total }) · Anpassa
settings-more-selected = { $count } valda · { $first }
accent-picker-title = Accentfärg
accent-picker-heading = Accentfärg
accent-picker-system = Systemfärg
accent-picker-apply = Tillämpa
accent-picker-hint = Ange en #RRGGBB-kod eller välj från paletten
accent-picker-invalid = Ogiltig färgkod · Exempel: #0078D4
accent-picker-status-system = Använder Windows systemfärg
more-picker-title = Fler alternativ
more-picker-heading = Mer ({ $count }/{ $total })
more-picker-smart-badge = Kontext
more-picker-smart-tip-calc = Visas bara när ett matematiskt uttryck är markerat (t.ex. 125 * 4).
more-picker-smart-tip-link = Visas bara när en http://- eller https://-länk är markerad.
more-picker-smart-tip-email = Visas bara när en giltig e-postadress är markerad.
more-picker-hint-empty = Välj minst 1 alternativ för att visa menyn
more-picker-hint-default = Kontextval visas bara för matchande text · Alt+↑↓ ordning
more-item-quick-calc = Snabbberäkning (= resultat)
more-item-transform = Omvandla-meny
more-item-stats = Antal ord och tecken

# Search & Translation Pickers
settings-search-none = Ingen (0) · Anpassa
settings-search-selected = { $count } valda · { $first }
settings-translate-none = Inget mål
settings-translate-selected = { $provider } · { $count } språk
search-picker-title = Vellium Text Actions · Sökmotor
search-picker-heading = Sökmotorer
search-picker-custom-heading = Lägg till egen sökmotor
search-picker-name-placeholder = Namn (t.ex. MDN)
search-picker-url-hint = Använd {"{query}"} i URL:en
search-picker-add = Lägg till
search-picker-https-note = Endast HTTPS-adresser godkänns.
search-picker-err-name = Ange ett giltigt namn (högst 40 tecken).
search-picker-err-https = Adressen måste börja med https://.
search-picker-err-placeholder = URL:en måste innehålla {"{query}"}.
search-picker-err-url = Ange en giltig HTTPS-domän och URL.
search-picker-err-limit = Upp till 5 egna sökmotorer kan läggas till.
search-picker-hint-none = Ingen vald: Sök-knappen är inaktiverad
search-picker-hint-direct = 1 vald: Sök-knappen öppnas direkt
search-picker-hint-menu = { $count } valda: Sök-knappen öppnar en meny i denna ordning
translate-picker-title = Vellium Text Actions · Översättning
translate-picker-heading = Översättningstjänst och språk
translate-picker-selected-tab = Valda
translate-target-auto = Appspråk (Automatiskt)
translate-picker-unsupported = Stöds ej
translate-picker-hint-none = Inget språk valt: Översätt-knappen är inaktiverad
translate-picker-hint-direct = 1 språk valt: Översätt-knappen öppnas direkt
translate-picker-hint-menu = { $count } språk valda: Översätt öppnar en meny i denna ordning
translate-picker-hint-unsupported = Vald tjänst stöder inte { $count } valda språk
translate-field-service = Översättningstjänst
translate-field-source = Källspråk
translate-source-auto = Identifiera automatiskt
translate-field-targets = Målspråk
translate-add-custom = Lägg till egen tjänst
translate-custom-name-placeholder = Namn (t.ex. Kagi)
translate-custom-url-hint = Använd {"{text}"} (valfritt {"{from}"}, {"{to}"})
translate-err-missing-text = Webbadressen måste innehålla platshållaren {"{text}"}.
translate-err-host-placeholder = Platshållare får inte förekomma i domänen.
translate-err-limit = Upp till 5 egna översättningstjänster kan läggas till.
translate-custom-no-target-hint = Anpassad tjänst med fast mål: Översätt öppnas direkt.

# Clipboard History (Opt-in, RAM-only)
action-history = Historik
settings-clipboard-off = Urklipp · Av
settings-clipboard-on = Urklipp · { $count }
clipboard-title = Urklippshistorik
clipboard-enable = Aktivera urklippshistorik
clipboard-ram-note = Lagras endast i RAM · skrivs aldrig till disk
clipboard-memory-label = Urklippsminne
clipboard-memory-off = Av
clipboard-memory-budget = { $count } / { $limit } objekt ({ $pct }%)
clipboard-memory-live = Använt: { $used } · Tak: { $max } ({ $per } / objekt)
clipboard-memory-system = App (privat): { $app } · System-RAM: { $avail } / { $total } ledigt
clipboard-custom = Anpassad
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = tim
clipboard-ttl-label = Lagringstid
clipboard-ttl-session = Session
clipboard-limit-label = Max antal objekt
clipboard-types-label = Innehållstyper att spara
clipboard-type-text = Ren text
clipboard-type-url = Länkar (URL)
clipboard-type-path = Fil- / mappsökvägar
clipboard-type-email = E-postadresser
clipboard-type-code = Kod / identifierare (slug)
clipboard-security-label = Säkerhet och integritet
clipboard-skip-sensitive = Hoppa över lösenords- och nyckelliknande text
clipboard-clear-lock = Rensa vid skärmlås eller viloläge
clipboard-pm-note = Urklipp skyddade av lösenordshanterare blockeras alltid.
clipboard-clear-now = Rensa historik
clipboard-reset = Standard
clipboard-age-now = nu
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } tim
toast-history-cleared = Urklippshistoriken rensades.

theme-picker-title = Tema och transparens
theme-picker-opacity = Opacitet
theme-picker-opacity-hint = Lägre värden visar mer bakom verktygsfältet; 100 % använder en täckande yta.
theme-picker-default-tag = Standard
theme-picker-solid-tag = Täckande
theme-picker-reset-opacity = Temastandard
theme-picker-wallpaper-hint = Anpassar sig automatiskt till huvudfärgen i din skrivbordsbakgrund.
