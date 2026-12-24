# Vellium Text Actions - Eesti (et)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Peatatud)
tray-settings = Seaded
tray-enabled = Lubatud
tray-about = Teave
tray-exit = Välju
toast-save-failed = Eelistust ei õnnestunud salvestada.
toast-hotkey-conflict = Kiirklahvi Ctrl+Alt+Shift+Space kasutab juba teine rakendus.
toast-startup-failed = Windowsiga käivitamise eelistust ei õnnestunud uuendada.
toast-replace-copied = Teisendatud tekst kopeeriti lõikelauale. Kleepimiseks vajutage Ctrl+V.
toast-replace-failed = Teksti ei õnnestunud asendada ega kopeerida.
toast-plain-copied = Lihttekst kopeeriti lõikelauale.
toast-plain-failed = Teksti ei õnnestunud lõikelauale kopeerida.
toast-lang-preflight-failed = Valitud keelepaketti ei õnnestunud kinnitada. Praegune keel jääb alles.
toast-lang-restart-failed = Vellium Text Actions ei saanud automaatselt taaskäivituda. Eelmine keel taastati.

# Toolbar & Radial Wheel Actions
action-cut = Lõika
action-copy = Kopeeri
action-copied = Kopeeritud
action-paste = Kleebi
action-delete = Kustuta
action-search = Otsi
action-translate = Tõlgi
action-transform = Teisenda
action-more = Rohkem

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Tagasi
panel-prev = ‹ Eelmine
panel-next = Järgmine ›
panel-copy-plain = Kopeeri lihttekst
panel-copy-plain-radial =
    Kopeeri
    lihttekst
panel-transform-more = Teisenda ›
panel-open-link = Ava link
panel-open-link-radial =
    Ava
    link
panel-translate-online = Tõlgi (veebis)
panel-settings = Seaded
panel-stats = { $words } { $words ->
    [one] sõna
   *[other] sõna
} · { $chars } { $chars ->
    [one] märk
   *[other] märki
} · { $lines } { $lines ->
    [one] rida
   *[other] rida
}
panel-stats-radial =
    { $words } sõna
    { $chars } mk · { $lines } r

# Settings Window
settings-window-title = Vellium Text Actions · Seaded
settings-section-appearance = Välimus
settings-section-behavior = Käitumine
settings-section-visible = Nähtavad toimingud
settings-section-preview = Eelvaade
settings-auto-saved = Salvestatakse automaatselt
settings-backdrop = Taust
settings-field-theme = Teema
settings-field-language = Keel
settings-field-layout = Paigutus
settings-field-content = Nupu sisu
settings-field-size = Suurus
settings-field-search = Otsingumootor
settings-field-translation = Tõlketeenus ja keel
settings-field-transform = Teisendamise nupp
settings-theme-wallpaper = Taustapilt
settings-theme-glass = Klaas
settings-theme-light-glass = Hele klaas
settings-theme-mono = Monokroom
settings-theme-ocean = Ookean
settings-theme-forest = Mets
settings-theme-sunset = Päikeseloojang
settings-theme-rose = Roos
settings-theme-violet = Lilla
settings-theme-amoled = AMOLED Must
settings-theme-white = Puhas Valge
settings-theme-gray = Tumehall
settings-theme-smoked-glass = Suitsuklaas
settings-theme-midnight = Kesköö
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Horisontaalne
settings-layout-vertical-list = Vertikaalne (loend)
settings-layout-vertical-stack = Vertikaalne (veerg)
settings-layout-radial = Ringjas
settings-content-both = Ikoon ja tekst
settings-content-icon = Ainult ikoon
settings-content-label = Ainult tekst
settings-size-xs = Väga väike
settings-size-sm = Väike
settings-size-md = Tavaline
settings-size-lg = Suur
settings-size-xl = Väga suur
settings-transform-none = Puudub (0) · Kohanda
settings-transform-all = Kõik ({ $total }) · Kohanda
settings-transform-selected = Valitud { $count } · { $first }
settings-enabled = Lubatud
settings-startup = Käivita koos Windowsiga
settings-restore = Taasta vaikesätted
settings-about = Teave
settings-exit = Välju

# Global Language Picker & Continents
lang-picker-title = Keel
lang-picker-heading = Üleilmne keel ({ $total })
lang-picker-restart-note = Keele muutmine taaskäivitab rakenduse automaatselt ja laadib ainult valitud keele.
lang-picker-system = Süsteem (Automaatne)
lang-picker-system-detected = Süsteem · { $name }
lang-picker-close = Sulge
lang-picker-rtl-badge = RTL
continent-all = Kõik
continent-europe = Euroopa
continent-americas = Ameerika
continent-asia = Aasia
continent-africa = Aafrika
continent-oceania = Okeaania

# Transform Picker Dialog
picker-title = Teisendamise valikud
picker-heading = Teisenda ({ $count }/{ $total })
picker-select-all = Vali kõik
picker-deselect-all = Tühista valik
picker-reset-order = Lähtesta järjekord
picker-hint-empty = Valige vähemalt 1 valik · 1: otse · 2+: menüü
picker-hint-default = 1 käivitab otse · 2+ avab menüü · Alt+↑↓ muuda järjekorda
picker-done = Valmis

# Text Transforms
transform-upper = SUURTÄHED
transform-lower = väiketähed
transform-title = Pealkirja Suurtähed
transform-sentence = Lause algustäht suur
transform-swap = Pööra tõst ümber
transform-trim = Eemalda äärmised tühikud
transform-collapse = Koonda korduvad tühikud
transform-remove-blank-lines = Eemalda tühjad read
transform-remove-breaks = Eemalda reavahetused
transform-join-lines = Ühenda read
transform-unique-lines = Eemalda korduvad read
transform-sort-lines = Sorteeri read
transform-reverse-lines = Pööra ridade järjekord
transform-normalize = Normaliseeri Unicode (NFC)
transform-url-encode = Kodeeri URL
transform-url-decode = Dekodeeri URL
transform-html-escape = Varjesta HTML
transform-html-unescape = Eemalda HTML-varjestus
transform-base64-encode = Kodeeri Base64
transform-base64-decode = Dekodeeri Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Teave ja õiguslik
about-heading = Teave ja õigusteave
about-subtitle = Vellium Teknoloji Anonim Şirketi ametlik ettevõtte identiteet, õiguslingid ja andmeturbe kohustus
about-entity = Juriidiline isik
about-website = Ametlik veebisait
about-github = Ametlik GitHub
about-channel = Levituskanal
about-sponsor = Toeta projekti
about-msix-publisher = Windows MSIX väljaandja
about-version = Rakenduse versioon
about-copy = Kopeeri
about-copied = Kopeeritud
about-privacy-title = Privaatsus ja kohalik turvalisus
about-privacy-body = See rakendus töötab vaikimisi lokaalselt ja võrguühenduseta. Taustal ei toimu võrguliiklust, telemeetriat, klahvivajutuste salvestamist ega ekraanipilte. Valikuline RAM-põhine lõikelaua ajalugu on vaikimisi väljas ega kirjuta kunagi kettale. Parooliväljadel peidetakse riba automaatselt.
about-store-source-title = Microsoft Store ja õigusallikas
about-store-source-link = Ettevõtte andmed (Ametlik) →
about-contacts-title = Ametlikud ettevõtte kontaktaadressid
about-contact-0 = Üldine ärikontakt ja partnerlused
about-contact-1 = Kasutajatugi ja abipäringud
about-contact-2 = Privaatsuspoliitika, KVKK ja GDPR päringud
about-contact-3 = Kasutustingimused, EULA, autoriõigus ja kaubamärgid
about-contact-4 = Turvapoliitika ja haavatavuste teavitamine
about-contact-5 = Arveldamine, maksed ja tellimused
about-legal-title = Kehtivad õigusdokumendid (vellium.dev)
about-legal-0 = Õiguskeskus
about-legal-1 = Ettevõtte andmed
about-legal-2 = Privaatsuspoliitika
about-legal-3 = Teenuse tingimused (EULA)
about-legal-4 = Toepoliitika
about-legal-5 = Turvalisuse lähenemine
about-legal-6 = Haavatavuste teavitamine
about-legal-7 = KVKK privaatsusteade
about-legal-8 = Küpsiste poliitika
about-legal-9 = Lubatud kasutus
about-legal-10 = Teade tehisaru kasutamise kohta
about-legal-11 = Kaubamärgipoliitika
about-legal-12 = Isikuandmete päringud
about-legal-13 = Toote õiguskeskus
about-legal-14 = Kontakt
about-social-title = Ametlikud sotsiaalmeedia kanalid
about-msrefs-title = Ametlikud Microsofti viiteallikad
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Kolmandate osapoolte avatud lähtekoodi litsentsid
about-licenses-subtitle = Selles rakenduses kasutatavad tegelikud Rusti sõltuvused ja litsentsiteated
about-third-party-notice = Kolmanda osapoole teade

# Setup & Uninstall (640x420)
installer-setup-title = Vellium Text Actions paigaldus
installer-uninstall-title = Eemalda Vellium Text Actions
installer-welcome-install = Paigaldaja paigaldab Vellium Text Actions { $ver } sellesse arvutisse.
installer-welcome-upgrade = Paigaldaja uuendab Vellium Text Actions versioonilt { $old } versioonile { $ver }.
installer-cta-install = Paigalda
installer-cta-update = Uuenda
installer-options-btn = Valikud
installer-hide-btn = Peida
installer-footer-caption = 100% kohalik töö · Null telemeetriat ja täielik privaatsus.
installer-language-label = Keel
installer-dir-label = Paigalduskaust
installer-browse-btn = Muuda...
installer-opt-desktop = Loo töölaua otsetee
installer-opt-start-menu = Loo Start-menüü otsetee
installer-opt-autostart = Käivita Vellium Text Actions sisselogimisel
installer-options-hint = Neid eelistusi saate hiljem muuta rakenduse Seadetes.
installer-disk-space = Vellium Text Actions vajab umbes { $mb } MB kettaruumi.
installer-installing-title = Vellium Text Actions paigaldamine...
installer-updating-title = Vellium Text Actions uuendamine...
installer-uninstalling-title = Vellium Text Actions eemaldamine...
installer-stage-validate = Sihtkausta kontrollimine...
installer-stage-stop = Töötava rakenduse sulgemine...
installer-stage-copy = Rakenduse failide kopeerimine...
installer-stage-shortcuts = Otseteede ja Windowsi registreerimise loomine...
installer-stage-finalize = Paigalduse lõpetamine...
installer-stage-remove-shortcuts = Otseteede ja Windowsi registreerimise eemaldamine...
installer-stage-remove-files = Rakenduse failide puhastamine...
installer-done-title = Vellium Text Actions on valmis
installer-done-desc = Paigaldamine on lõppenud. Valige mis tahes tekst, et kohe kasutada ujuvat tööriistariba.
installer-close-btn = Sulge
installer-launch-btn = Käivita Vellium Text Actions
installer-uninstall-heading = Eemalda Vellium Text Actions
installer-uninstall-desc = See eemaldab Vellium Text Actions { $ver } ning töölaua ja Start-menüü otseteed.
installer-uninstall-data-label = Kustuta ka salvestatud eelistused ja rakenduse seaded
installer-uninstall-data-hint = Salvestatud asukohas HKCU\Software\Vellium\Vellium Text Actions. Jätke alles hilisemaks paigalduseks.
installer-cancel-btn = Loobu
installer-uninstall-btn = Eemalda
installer-uninstalled-title = Vellium Text Actions eemaldati
installer-uninstalled-kept-desc = Rakendus on eemaldatud. Teie eelistused säilitati tulevaseks paigalduseks.
installer-uninstalled-deleted-desc = Rakendus ja kõik kohalikud eelistused on sellest arvutist eemaldatud.
installer-failed-install-title = Paigaldus ei lõppenud
installer-failed-uninstall-title = Eemaldamine ei lõppenud
installer-copy-details-btn = Kopeeri üksikasjad
installer-copied-btn = Kopeeritud
installer-err-dir-access = Sihtkausta ei saanud luua ega sinna kirjutada. Valige teine kaust ja proovige uuesti.
installer-err-copy-files = Rakenduse faile ei saanud kopeerida. Sulgege töötav Vellium Text Actions ja proovige uuesti.
installer-err-shortcuts = Otseteid või Windowsi registreerimist ei saanud uuendada. Muudatused tühistati.
installer-err-remove-files = Rakenduse faile ei saanud eemaldada. Fail võib olla kasutuses või juurdepääs keelatud.
installer-err-generic-install = Paigaldust ei saanud süsteemivea tõttu lõpetada.
installer-err-details-prefix = Üksikasjad:
installer-val-empty = Paigalduskaust ei saa olla tühi.
installer-val-control = Paigalduskaust ei saa sisaldada juhtimärke.
installer-val-absolute = Paigalduskaust peab olema absoluutne tee.
installer-val-local-drive = Paigalduskaust peab asuma kohalikul kettal (nt C:\...).
installer-val-relative = Paigalduskaust ei saa sisaldada suhtelisi osi (. või ..).
installer-val-trailing = Kaustanimed ei saa lõppeda punkti ega tühikuga.
installer-val-illegal-chars = Paigalduskaust sisaldab kehtetuid Windowsi teemärke.
installer-val-reserved-device = Paigalduskaust ei saa sisaldada reserveeritud Windowsi seadmenimesid.
installer-val-system-dir = Süsteemikaustu ei saa paigaldussihtkohana kasutada.
installer-val-subfolder = Valige ketta juurkausta asemel spetsiaalne rakenduse alamkaust.
installer-val-reparse = Paigaldussihtkoht ei saa läbida sümbollinki ega kaustaliidet.

# Accent Color & Customizable More Menu
toast-appended-copied = Valitud tekst lisati lõikelauale.
panel-append-clipboard = Lisa lõikelauale
panel-append-clipboard-radial =
    Lisa
    lõikelauale
panel-send-email = Saada e-kiri
panel-send-email-radial =
    Saada
    e-kiri
panel-wrap-quotes = Lisa jutumärgid
panel-wrap-quotes-radial =
    Lisa
    jutumärgid
panel-wrap-code = Lisa koodimärgid
panel-wrap-code-radial =
    Lisa
    koodimärk
settings-field-accent = Rõhuvärv
settings-field-more = Nupp Rohkem
accent-system = Süsteemi vaikevärv
settings-more-none = Mitte ühtegi (0) · Kohanda
settings-more-all = Kõik ({ $total }) · Kohanda
settings-more-selected = { $count } valitud · { $first }
accent-picker-title = Rõhuvärv
accent-picker-heading = Rõhuvärv
accent-picker-system = Süsteemivärv
accent-picker-apply = Rakenda
accent-picker-hint = Sisesta #RRGGBB kood või vali paletist
accent-picker-invalid = Vigane värvikood · Näide: #0078D4
accent-picker-status-system = Kasutatakse Windowsi süsteemivärvi
more-picker-title = Valikud nupule Rohkem
more-picker-heading = Rohkem ({ $count }/{ $total })
more-picker-smart-badge = Nutikas
more-picker-smart-tip-calc = Kuvatakse ainult matemaatilise avaldise valimisel (nt 125 * 4).
more-picker-smart-tip-link = Kuvatakse ainult http:// või https:// lingi valimisel.
more-picker-smart-tip-email = Kuvatakse ainult kehtiva e-posti aadressi valimisel.
more-picker-hint-empty = Menüü kuvamiseks vali vähemalt 1 suvand
more-picker-hint-default = Nutikad üksused ilmuvad ainult sobival tekstil · Alt+↑↓ järjekord
more-item-quick-calc = Kiirarvutus (= tulemus)
more-item-transform = Teisendamise menüü
more-item-stats = Sõnade ja märkide arv

# Search & Translation Pickers
settings-search-none = Puudub (0) · Kohanda
settings-search-selected = { $count } valitud · { $first }
settings-translate-none = Sihtkeel puudub
settings-translate-selected = { $provider } · { $count } keelt
search-picker-title = Vellium Text Actions · Otsingumootor
search-picker-heading = Otsingumootorid
search-picker-custom-heading = Lisa kohandatud otsingumootor
search-picker-name-placeholder = Nimi (nt MDN)
search-picker-url-hint = Kasuta URL-is {"{query}"}
search-picker-add = Lisa
search-picker-https-note = Lubatud on ainult HTTPS-aadressid.
search-picker-err-name = Sisesta sobiv nimi (kuni 40 märki).
search-picker-err-https = Aadress peab algama eesliitega https://.
search-picker-err-placeholder = URL peab sisaldama kohatäidet {"{query}"}.
search-picker-err-url = Sisesta kehtiv HTTPS-domeen ja URL.
search-picker-err-limit = Lisada saab kuni 5 kohandatud otsingumootorit.
search-picker-hint-none = Valik puudub: Otsi nupp on keelatud
search-picker-hint-direct = 1 valitud: Otsi nupp avab otse
search-picker-hint-menu = { $count } valitud: Otsi nupp avab menüü selles järjekorras
translate-picker-title = Vellium Text Actions · Tõlge
translate-picker-heading = Tõlketeenus ja sihtkeeled
translate-picker-selected-tab = Valitud
translate-target-auto = Rakenduse keel (Automaatne)
translate-picker-unsupported = Pole toetatud
translate-picker-hint-none = Keel valimata: Tõlgi nupp on keelatud
translate-picker-hint-direct = 1 keel valitud: Tõlgi nupp avab otse
translate-picker-hint-menu = { $count } keelt valitud: Tõlgi nupp avab menüü selles järjekorras
translate-picker-hint-unsupported = Valitud teenus ei toeta { $count } valitud keelt
translate-field-service = Tõlketeenus
translate-field-source = Lähtekeel
translate-source-auto = Tuvasta automaatselt
translate-field-targets = Sihtkeeled
translate-add-custom = Lisa kohandatud teenus
translate-custom-name-placeholder = Nimi (nt Kagi)
translate-custom-url-hint = Kasuta {"{text}"} (valikuline {"{from}"}, {"{to}"})
translate-err-missing-text = URL peab sisaldama kohatäidet {"{text}"}.
translate-err-host-placeholder = Kohatäited ei tohi olla domeeninimes.
translate-err-limit = Lisada saab kuni 5 kohandatud tõlketeenust.
translate-custom-no-target-hint = Kindla sihtkeelega teenus: Tõlgi avaneb otse.

# Clipboard History (Opt-in, RAM-only)
action-history = Ajalugu
settings-clipboard-off = Lõikelaud · Väljas
settings-clipboard-on = Lõikelaud · { $count }
clipboard-title = Lõikelaua ajalugu
clipboard-enable = Luba lõikelaua ajalugu
clipboard-ram-note = Ainult RAM-mälus · ei kirjutata kunagi kettale
clipboard-memory-label = Lõikelaua mälu
clipboard-memory-off = Väljas
clipboard-memory-budget = { $count } / { $limit } üksust ({ $pct }%)
clipboard-memory-live = Kasutus: { $used } · Piir: { $max } ({ $per } / üksus)
clipboard-memory-system = Rakendus (privaatne): { $app } · Süsteemi RAM: { $avail } / { $total } vaba
clipboard-custom = Kohandatud
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = t
clipboard-ttl-label = Säilitusaeg
clipboard-ttl-session = Seanss
clipboard-limit-label = Maksimaalne kirjete arv
clipboard-types-label = Salvestatavad sisutüübid
clipboard-type-text = Lihttekst
clipboard-type-url = Lingid (URL)
clipboard-type-path = Faili- / kaustateed
clipboard-type-email = E-posti aadressid
clipboard-type-code = Kood / identifikaator (slug)
clipboard-security-label = Turvalisus ja privaatsus
clipboard-skip-sensitive = Jäta paroolid ja võtmed vahele
clipboard-clear-lock = Tühjenda ekraanilukul või unerežiimis
clipboard-pm-note = Paroolihaldurite kaitstud sisu blokeeritakse alati.
clipboard-clear-now = Tühjenda ajalugu
clipboard-reset = Vaikeväärtused
clipboard-age-now = praegu
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } t
toast-history-cleared = Lõikelaua ajalugu tühjendati.

theme-picker-title = Teema ja läbipaistvus
theme-picker-opacity = Läbipaistmatus
theme-picker-opacity-hint = Madalam väärtus näitab tööriistariba tagant rohkem; 100% kasutab ühtlast pinda.
theme-picker-default-tag = Vaikimisi
theme-picker-solid-tag = Ühtlane
theme-picker-reset-opacity = Teema vaikimisi
theme-picker-wallpaper-hint = Kohandub automaatselt töölaua taustapildi põhivärviga.
