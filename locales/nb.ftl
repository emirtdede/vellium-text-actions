# Vellium Text Actions - Norsk bokmål (nb)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Satt på pause)
tray-settings = Innstillinger
tray-enabled = Aktivert
tray-about = Om
tray-exit = Avslutt
toast-save-failed = Innstillingen kunne ikke lagres.
toast-hotkey-conflict = Snarveien Ctrl+Alt+Shift+Space brukes allerede av en annen app.
toast-startup-failed = Kunne ikke oppdatere oppstart med Windows.
toast-replace-copied = Konvertert tekst er kopiert til utklippstavlen. Trykk Ctrl+V for å lime inn.
toast-replace-failed = Teksten kunne ikke erstattes eller kopieres.
toast-plain-copied = Ren tekst er kopiert til utklippstavlen.
toast-plain-failed = Kunne ikke kopiere teksten til utklippstavlen.
toast-lang-preflight-failed = Den valgte språkpakken kunne ikke bekreftes. Beholder gjeldende språk.
toast-lang-restart-failed = Kunne ikke starte Vellium Text Actions på nytt automatisk. Forrige språk ble gjenopprettet.

# Toolbar & Radial Wheel Actions
action-cut = Klipp ut
action-copy = Kopier
action-copied = Kopiert
action-paste = Lim inn
action-delete = Slett
action-search = Søk
action-translate = Oversett
action-transform = Omdann
action-more = Mer

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Tilbake
panel-prev = ‹ Forrige
panel-next = Neste ›
panel-copy-plain = Kopier ren tekst
panel-copy-plain-radial =
    Kopier ren
    tekst
panel-transform-more = Omdann ›
panel-open-link = Åpne lenke
panel-open-link-radial =
    Åpne
    lenke
panel-translate-online = Oversett (på nett)
panel-settings = Innstillinger
panel-stats = { $words } ord · { $chars } tegn · { $lines } { $lines ->
    [one] linje
   *[other] linjer
}
panel-stats-radial =
    { $words } ord
    { $chars } tegn · { $lines } ln

# Settings Window
settings-window-title = Vellium Text Actions · Innstillinger
settings-section-appearance = Utseende
settings-section-behavior = Oppførsel
settings-section-visible = Synlige handlinger
settings-section-preview = Forhåndsvisning
settings-auto-saved = Lagres automatisk
settings-backdrop = Bakgrunn
settings-field-theme = Tema
settings-field-language = Språk
settings-field-layout = Oppsett
settings-field-content = Knappeinnhold
settings-field-size = Størrelse
settings-field-search = Søkemotor
settings-field-translation = Oversettelsestjeneste og språk
settings-field-transform = Omdann-knapp
settings-theme-wallpaper = Bakgrunn
settings-theme-glass = Glass
settings-theme-light-glass = Lyst glass
settings-theme-mono = Monokrom
settings-theme-ocean = Hav
settings-theme-forest = Skog
settings-theme-sunset = Solnedgang
settings-theme-rose = Rose
settings-theme-violet = Fiolett
settings-theme-amoled = AMOLED Svart
settings-theme-white = Ren Hvit
settings-theme-gray = Mørk Grå
settings-theme-smoked-glass = Røykfarget glass
settings-theme-midnight = Midnatt
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Vannrett
settings-layout-vertical-list = Loddrett (liste)
settings-layout-vertical-stack = Loddrett (stablet)
settings-layout-radial = Sirkulær
settings-content-both = Ikon og tekst
settings-content-icon = Kun ikon
settings-content-label = Kun tekst
settings-size-xs = Ekstra liten
settings-size-sm = Liten
settings-size-md = Normal
settings-size-lg = Stor
settings-size-xl = Ekstra stor
settings-transform-none = Ingen (0) · Tilpass
settings-transform-all = Alle ({ $total }) · Tilpass
settings-transform-selected = { $count } valgt · { $first }
settings-enabled = Aktivert
settings-startup = Start med Windows
settings-restore = Tilbakestill standard
settings-about = Om
settings-exit = Avslutt

# Global Language Picker & Continents
lang-picker-title = Språk
lang-picker-heading = Globalt språk ({ $total })
lang-picker-restart-note = Språkbytte starter appen på nytt automatisk og laster bare det valgte språket.
lang-picker-system = System (Automatisk)
lang-picker-system-detected = System · { $name }
lang-picker-close = Lukk
lang-picker-rtl-badge = RTL
continent-all = Alle
continent-europe = Europa
continent-americas = Amerika
continent-asia = Asia
continent-africa = Afrika
continent-oceania = Oseania

# Transform Picker Dialog
picker-title = Omdanningsvalg
picker-heading = Omdann ({ $count }/{ $total })
picker-select-all = Velg alle
picker-deselect-all = Fjern alle valg
picker-reset-order = Tilbakestill rekkefølge
picker-hint-empty = Velg minst 1 alternativ · 1: direkte · 2+: meny
picker-hint-default = 1 kjører direkte · 2+ åpner meny · Alt+↑↓ endre rekkefølge
picker-done = Ferdig

# Text Transforms
transform-upper = STORE BOKSTAVER
transform-lower = små bokstaver
transform-title = Stor Forbokstav
transform-sentence = Stor bokstav i setning
transform-swap = Bytt store/små bokstaver
transform-trim = Fjern ytre mellomrom
transform-collapse = Slå sammen gjentatte mellomrom
transform-remove-blank-lines = Fjern tomme linjer
transform-remove-breaks = Fjern linjeskift
transform-join-lines = Slå sammen linjer
transform-unique-lines = Fjern duplikatlinjer
transform-sort-lines = Sorter linjer
transform-reverse-lines = Snu linjerekkefølge
transform-normalize = Normaliser Unicode (NFC)
transform-url-encode = URL-kod
transform-url-decode = URL-dekod
transform-html-escape = HTML-escape
transform-html-unescape = HTML-unescape
transform-base64-encode = Base64-kod
transform-base64-decode = Base64-dekod

# About & Legal Dialog
about-window-title = Vellium Text Actions · Om og juridisk
about-heading = Om og juridisk informasjon
about-subtitle = Offisiell selskapsidentitet, juridiske lenker og datasikkerhetsløfte fra Vellium Teknoloji Anonim Şirketi
about-entity = Juridisk enhet
about-website = Offisielt nettsted
about-github = Offisiell GitHub
about-channel = Distribusjonskanal
about-sponsor = Støtt prosjektet
about-msix-publisher = Windows MSIX-utgiver
about-version = Appversjon
about-copy = Kopier
about-copied = Kopiert
about-privacy-title = Personvern og lokal sikkerhet
about-privacy-body = Appen kjører lokalt og frakoblet som standard. Ingen bakgrunnstrafikk, telemetri, tastelogg eller skjermbilder. Valgfri RAM-utklippshistorikk er av som standard og skrives aldri til disk. Passordfelt skjuler verktøylinjen automatisk. Søk og Oversett åpnes bare ved klikk.
about-store-source-title = Microsoft Store og juridisk kilde
about-store-source-link = Selskapsinformasjon (Offisiell) →
about-contacts-title = Offisielle kontaktadresser
about-contact-0 = Generell bedriftskontakt og partnerskap
about-contact-1 = Brukerstøtte og hjelp
about-contact-2 = Personvern, KVKK- og GDPR-forespørsler
about-contact-3 = Bruksvilkår, EULA, opphavsrett og varemerker
about-contact-4 = Sikkerhetspolitikk og sårbarhetsrapportering
about-contact-5 = Fakturering, betaling og abonnement
about-legal-title = Oppdaterte juridiske dokumenter (vellium.dev)
about-legal-0 = Juridisk senter
about-legal-1 = Selskapsinformasjon
about-legal-2 = Personvernerklæring
about-legal-3 = Tjenestevilkår (EULA)
about-legal-4 = Støttepolicy
about-legal-5 = Sikkerhetstilnærming
about-legal-6 = Sårbarhetsrapportering
about-legal-7 = KVKK-personvernerklæring
about-legal-8 = Informasjonskapsler
about-legal-9 = Akseptabel bruk
about-legal-10 = Merknad om KI-bruk
about-legal-11 = Varemerkepolicy
about-legal-12 = Forespørsler om personopplysninger
about-legal-13 = Produktets juridiske senter
about-legal-14 = Kontakt
about-social-title = Offisielle sosiale medier og fellesskap
about-msrefs-title = Offisielle Microsoft-referanseressurser
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Åpen kildekode-lisenser fra tredjepart
about-licenses-subtitle = Faktiske Rust-avhengigheter og lisensmerknader brukt i denne appen
about-third-party-notice = Tredjepartsmelding

# Setup & Uninstall (640x420)
installer-setup-title = Installasjon av Vellium Text Actions
installer-uninstall-title = Avinstaller Vellium Text Actions
installer-welcome-install = Installasjonsprogrammet installerer Vellium Text Actions { $ver } på denne datamaskinen.
installer-welcome-upgrade = Installasjonsprogrammet oppdaterer Vellium Text Actions fra versjon { $old } til { $ver }.
installer-cta-install = Installer
installer-cta-update = Oppdater
installer-options-btn = Valg
installer-hide-btn = Skjul
installer-footer-caption = 100% lokal kjøring · Null telemetri og fullt personvern.
installer-language-label = Språk
installer-dir-label = Installasjonsmappe
installer-browse-btn = Endre...
installer-opt-desktop = Opprett snarvei på skrivebordet
installer-opt-start-menu = Opprett snarvei i Start-menyen
installer-opt-autostart = Start Vellium Text Actions ved pålogging
installer-options-hint = Du kan endre disse valgene senere i appens Innstillinger.
installer-disk-space = Vellium Text Actions trenger omtrent { $mb } MB diskplass.
installer-installing-title = Installerer Vellium Text Actions...
installer-updating-title = Oppdaterer Vellium Text Actions...
installer-uninstalling-title = Fjerner Vellium Text Actions...
installer-stage-validate = Validerer målmappe...
installer-stage-stop = Lukker kjørende app-instans...
installer-stage-copy = Kopierer app-filer...
installer-stage-shortcuts = Oppretter snarveier og Windows-registrering...
installer-stage-finalize = Fullfører installasjonen...
installer-stage-remove-shortcuts = Fjerner snarveier og Windows-registrering...
installer-stage-remove-files = Rydder opp app-filer...
installer-done-title = Vellium Text Actions er klar
installer-done-desc = Installasjonen er fullført. Merk en tekst for å bruke den flytende verktøylinjen med en gang.
installer-close-btn = Lukk
installer-launch-btn = Start Vellium Text Actions
installer-uninstall-heading = Avinstaller Vellium Text Actions
installer-uninstall-desc = Dette fjerner Vellium Text Actions { $ver } samt snarveier på skrivebordet og i Start-menyen.
installer-uninstall-data-label = Slett også lagrede preferanser og app-innstillinger
installer-uninstall-data-hint = Lagret i HKCU\Software\Vellium\Vellium Text Actions. Behold dem om du vil installere på nytt senere.
installer-cancel-btn = Avbryt
installer-uninstall-btn = Avinstaller
installer-uninstalled-title = Vellium Text Actions ble fjernet
installer-uninstalled-kept-desc = Appen er fjernet. Innstillingene dine ble beholdt for fremtidig reinstallasjon.
installer-uninstalled-deleted-desc = Appen og alle lokale innstillinger er fjernet fra denne datamaskinen.
installer-failed-install-title = Installasjonen ble ikke fullført
installer-failed-uninstall-title = Avinstallasjonen ble ikke fullført
installer-copy-details-btn = Kopier detaljer
installer-copied-btn = Kopiert
installer-err-dir-access = Kunne ikke opprette eller skrive til målmappen. Velg en annen mappe og prøv igjen.
installer-err-copy-files = Kunne ikke kopiere app-filene. Lukk Vellium Text Actions hvis den kjører, og prøv igjen.
installer-err-shortcuts = Kunne ikke oppdatere snarveier eller Windows-registrering. Endringene ble tilbakestilt.
installer-err-remove-files = Kunne ikke fjerne app-filene. En fil kan være i bruk eller tilgang nektet.
installer-err-generic-install = Installasjonen kunne ikke fullføres på grunn av en systemfeil.
installer-err-details-prefix = Detaljer:
installer-val-empty = Installasjonsmappen kan ikke være tom.
installer-val-control = Installasjonsmappen kan ikke inneholde kontrolltegn.
installer-val-absolute = Installasjonsmappen må være en absolutt bane.
installer-val-local-drive = Installasjonsmappen må ligge på en lokal stasjon (f.eks. C:\...).
installer-val-relative = Installasjonsmappen kan ikke inneholde relative segmenter (. eller ..).
installer-val-trailing = Mappenavn kan ikke slutte med punktum eller mellomrom.
installer-val-illegal-chars = Installasjonsmappen inneholder ugyldige Windows-banetegn.
installer-val-reserved-device = Installasjonsmappen kan ikke inneholde reserverte Windows-enhetsnavn.
installer-val-system-dir = Systemmapper kan ikke brukes som installasjonsmål.
installer-val-subfolder = Velg en egen undermappe for appen i stedet for stasjonsroten.
installer-val-reparse = Installasjonsmålet kan ikke krysse en symbolsk lenke eller mappekobling.

# Accent Color & Customizable More Menu
toast-appended-copied = Merket tekst ble lagt til i utklippstavlen.
panel-append-clipboard = Legg til i utklippstavlen
panel-append-clipboard-radial =
    Legg til
    utklipp
panel-send-email = Send e-post
panel-send-email-radial =
    Send
    e-post
panel-wrap-quotes = Sett i anførselstegn
panel-wrap-quotes-radial =
    Sett i
    sitat
panel-wrap-code = Sett i kode
panel-wrap-code-radial =
    Sett i
    kode
settings-field-accent = Aksentfarge
settings-field-more = Knappen Mer
accent-system = Systemstandard
settings-more-none = Ingen (0) · Tilpass
settings-more-all = Alle ({ $total }) · Tilpass
settings-more-selected = { $count } valgt · { $first }
accent-picker-title = Aksentfarge
accent-picker-heading = Aksentfarge
accent-picker-system = Systemfarge
accent-picker-apply = Bruk
accent-picker-hint = Skriv inn en #RRGGBB-kode eller velg fra paletten
accent-picker-invalid = Ugyldig fargekode · Eksempel: #0078D4
accent-picker-status-system = Bruker Windows-systemfarge
more-picker-title = Flere alternativer
more-picker-heading = Mer ({ $count }/{ $total })
more-picker-smart-badge = Kontekst
more-picker-smart-tip-calc = Vises bare når et matematisk uttrykk er valgt (f.eks. 125 * 4).
more-picker-smart-tip-link = Vises bare når en http://- eller https://-lenke er valgt.
more-picker-smart-tip-email = Vises bare når en gyldig e-postadresse er valgt.
more-picker-hint-empty = Velg minst 1 alternativ for å vise menyen
more-picker-hint-default = Kontekstvalg vises bare ved samsvarende tekst · Alt+↑↓ rekkefølge
more-item-quick-calc = Hurtigberegning (= resultat)
more-item-transform = Endre-meny
more-item-stats = Antall ord og tegn

# Search & Translation Pickers
settings-search-none = Ingen (0) · Tilpass
settings-search-selected = { $count } valgt · { $first }
settings-translate-none = Ingen mål
settings-translate-selected = { $provider } · { $count } språk
search-picker-title = Vellium Text Actions · Søkemotor
search-picker-heading = Søkemotorer
search-picker-custom-heading = Legg til egendefinert søkemotor
search-picker-name-placeholder = Navn (f.eks. MDN)
search-picker-url-hint = Bruk {"{query}"} i nettadressen
search-picker-add = Legg til
search-picker-https-note = Kun HTTPS-adresser godtas.
search-picker-err-name = Skriv inn et gyldig navn (opptil 40 tegn).
search-picker-err-https = Adressen må starte med https://.
search-picker-err-placeholder = Nettadressen må inneholde {"{query}"}.
search-picker-err-url = Skriv inn et gyldig HTTPS-domene og URL.
search-picker-err-limit = Du kan legge til opptil 5 egendefinerte søkemotorer.
search-picker-hint-none = Ingen valgt: Søk-knappen er deaktivert
search-picker-hint-direct = 1 valgt: Søk-knappen åpner direkte
search-picker-hint-menu = { $count } valgt: Søk-knappen åpner en meny i denne rekkefølgen
translate-picker-title = Vellium Text Actions · Oversettelse
translate-picker-heading = Oversettelsestjeneste og språk
translate-picker-selected-tab = Valgte
translate-target-auto = Appspråk (Automatisk)
translate-picker-unsupported = Ikke støttet
translate-picker-hint-none = Ingen språk valgt: Oversett-knappen er deaktivert
translate-picker-hint-direct = 1 språk valgt: Oversett-knappen åpner direkte
translate-picker-hint-menu = { $count } språk valgt: Oversett åpner en meny i denne rekkefølgen
translate-picker-hint-unsupported = Valgt tjeneste støtter ikke { $count } valgte språk
translate-field-service = Oversettelsestjeneste
translate-field-source = Kildespråk
translate-source-auto = Oppdag automatisk
translate-field-targets = Målspråk
translate-add-custom = Legg til egendefinert tjeneste
translate-custom-name-placeholder = Navn (f.eks. Kagi)
translate-custom-url-hint = Bruk {"{text}"} (valgfritt {"{from}"}, {"{to}"})
translate-err-missing-text = URL-en må inneholde plassholderen {"{text}"}.
translate-err-host-placeholder = Plassholdere kan ikke brukes i domenet.
translate-err-limit = Du kan legge til opptil 5 egendefinerte oversettelsestjenester.
translate-custom-no-target-hint = Egendefinert tjeneste med fast mål: Oversett åpnes direkte.

# Clipboard History (Opt-in, RAM-only)
action-history = Historikk
settings-clipboard-off = Utklippstavle · Av
settings-clipboard-on = Utklippstavle · { $count }
clipboard-title = Utklippshistorikk
clipboard-enable = Aktiver utklippshistorikk
clipboard-ram-note = Lagres kun i RAM · skrives aldri til disk
clipboard-memory-label = Utklippstavleminne
clipboard-memory-off = Av
clipboard-memory-budget = { $count } / { $limit } elementer ({ $pct }%)
clipboard-memory-live = Brukt: { $used } · Tak: { $max } ({ $per } / element)
clipboard-memory-system = App (privat): { $app } · System-RAM: { $avail } / { $total } ledig
clipboard-custom = Egendefinert
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = t
clipboard-ttl-label = Lagringstid
clipboard-ttl-session = Økt
clipboard-limit-label = Maks antall elementer
clipboard-types-label = Innholdstyper som lagres
clipboard-type-text = Ren tekst
clipboard-type-url = Lenker (URL)
clipboard-type-path = Fil- / mappestier
clipboard-type-email = E-postadresser
clipboard-type-code = Kode / identifikator (slug)
clipboard-security-label = Sikkerhet og personvern
clipboard-skip-sensitive = Hopp over passord- og nøkkellignende tekst
clipboard-clear-lock = Tøm ved skjermlås eller hvilemodus
clipboard-pm-note = Utklipp beskyttet av passordbehandlere blokkeres alltid.
clipboard-clear-now = Tøm historikk
clipboard-reset = Standard
clipboard-age-now = nå
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } t
toast-history-cleared = Utklippshistorikken er tømt.

theme-picker-title = Tema og gjennomsiktighet
theme-picker-opacity = Ugjennomsiktighet
theme-picker-opacity-hint = Lavere verdier viser mer bak verktøylinjen; 100 % bruker en heltett flate.
theme-picker-default-tag = Standard
theme-picker-solid-tag = Heltett
theme-picker-reset-opacity = Temastandard
theme-picker-wallpaper-hint = Tilpasser seg automatisk hovedfargen i skrivebordsbakgrunnen.
