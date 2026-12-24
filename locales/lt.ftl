# Vellium Text Actions - Lietuvių (lt)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pristabdyta)
tray-settings = Nustatymai
tray-enabled = Įjungta
tray-about = Apie
tray-exit = Išeiti
toast-save-failed = Nepavyko išsaugoti nuostatos.
toast-hotkey-conflict = Spartųjį klavišą Ctrl+Alt+Shift+Space jau naudoja kita programa.
toast-startup-failed = Nepavyko atnaujinti paleidimo su Windows nuostatos.
toast-replace-copied = Pakeistas tekstas nukopijuotas į iškarpinę. Spauskite Ctrl+V, kad įklijuotumėte.
toast-replace-failed = Nepavyko pakeisti ar nukopijuoti teksto.
toast-plain-copied = Paprastas tekstas nukopijuotas į iškarpinę.
toast-plain-failed = Nepavyko nukopijuoti teksto į iškarpinę.
toast-lang-preflight-failed = Nepavyko patikrinti pasirinkto kalbos paketo. Paliekama dabartinė kalba.
toast-lang-restart-failed = Nepavyko automatiškai paleisti Vellium Text Actions iš naujo. Atkurta ankstesnė kalba.

# Toolbar & Radial Wheel Actions
action-cut = Iškirpti
action-copy = Kopijuoti
action-copied = Nukopijuota
action-paste = Įklijuoti
action-delete = Ištrinti
action-search = Ieškoti
action-translate = Versti
action-transform = Pakeisti
action-more = Daugiau

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Atgal
panel-prev = ‹ Ankstesnis
panel-next = Kitas ›
panel-copy-plain = Kopijuoti paprastą tekstą
panel-copy-plain-radial =
    Kopijuoti
    paprastą
panel-transform-more = Pakeisti ›
panel-open-link = Atidaryti nuorodą
panel-open-link-radial =
    Atidaryti
    nuorodą
panel-translate-online = Versti (internete)
panel-settings = Nustatymai
panel-stats = { $words } { $words ->
    [one] žodis
    [few] žodžiai
   *[other] žodžių
} · { $chars } { $chars ->
    [one] simbolis
    [few] simboliai
   *[other] simbolių
} · { $lines } { $lines ->
    [one] eilutė
    [few] eilutės
   *[other] eilučių
}
panel-stats-radial =
    { $words } žod.
    { $chars } simb. · { $lines } eil.

# Settings Window
settings-window-title = Vellium Text Actions · Nustatymai
settings-section-appearance = Išvaizda
settings-section-behavior = Elgsena
settings-section-visible = Matomi veiksmai
settings-section-preview = Peržiūra
settings-auto-saved = Išsaugoma automatiškai
settings-backdrop = Fonas
settings-field-theme = Tema
settings-field-language = Kalba
settings-field-layout = Išdėstymas
settings-field-content = Mygtuko turinys
settings-field-size = Dydis
settings-field-search = Paieškos sistema
settings-field-translation = Vertimo paslauga ir kalba
settings-field-transform = Pakeitimo mygtukas
settings-theme-wallpaper = Fonas
settings-theme-glass = Stiklas
settings-theme-light-glass = Šviesus stiklas
settings-theme-mono = Monochrominis
settings-theme-ocean = Vandenynas
settings-theme-forest = Miškas
settings-theme-sunset = Saulėlydis
settings-theme-rose = Rožė
settings-theme-violet = Violetinė
settings-theme-amoled = AMOLED Juoda
settings-theme-white = Gryna Balta
settings-theme-gray = Tamsiai pilka
settings-theme-smoked-glass = Dūminis stiklas
settings-theme-midnight = Vidurnaktis
settings-theme-nord = Nord
settings-theme-amber = Gintaras
settings-layout-horizontal = Horizontalus
settings-layout-vertical-list = Vertikalus (sąrašas)
settings-layout-vertical-stack = Vertikalus (stulpelis)
settings-layout-radial = Apskritas
settings-content-both = Piktograma ir tekstas
settings-content-icon = Tik piktograma
settings-content-label = Tik tekstas
settings-size-xs = Labai mažas
settings-size-sm = Mažas
settings-size-md = Įprastas
settings-size-lg = Didelis
settings-size-xl = Labai didelis
settings-transform-none = Nėra (0) · Tinkinti
settings-transform-all = Visi ({ $total }) · Tinkinti
settings-transform-selected = Pasirinkta { $count } · { $first }
settings-enabled = Įjungta
settings-startup = Paleisti su Windows
settings-restore = Atkurti numatytuosius
settings-about = Apie
settings-exit = Išeiti

# Global Language Picker & Continents
lang-picker-title = Kalba
lang-picker-heading = Pasaulinė kalba ({ $total })
lang-picker-restart-note = Pakeitus kalbą programa automatiškai paleidžiama iš naujo ir įkeliama tik pasirinkta kalba.
lang-picker-system = Sistema (Automatinė)
lang-picker-system-detected = Sistema · { $name }
lang-picker-close = Uždaryti
lang-picker-rtl-badge = RTL
continent-all = Visos
continent-europe = Europa
continent-americas = Amerika
continent-asia = Azija
continent-africa = Afrika
continent-oceania = Okeanija

# Transform Picker Dialog
picker-title = Keitimo parinktys
picker-heading = Pakeisti ({ $count }/{ $total })
picker-select-all = Pasirinkti viską
picker-deselect-all = Panaikinti pasirinkimą
picker-reset-order = Atkurti tvarką
picker-hint-empty = Pasirinkite bent 1 parinktį · 1: tiesiogiai · 2+: meniu
picker-hint-default = 1 vykdo tiesiogiai · 2+ atidaro meniu · Alt+↑↓ keisti tvarką
picker-done = Atlikta

# Text Transforms
transform-upper = DIDŽIOSIOS RAIDĖS
transform-lower = mažosios raidės
transform-title = Kiekvienas Žodis Iš Didžiosios
transform-sentence = Sakinio pirmoji didžioji
transform-swap = Sukeisti raidžių registrą
transform-trim = Pašalinti kraštinius tarpus
transform-collapse = Sutraukti pasikartojančius tarpus
transform-remove-blank-lines = Pašalinti tuščias eilutes
transform-remove-breaks = Pašalinti eilučių lūžius
transform-join-lines = Sujungti eilutes
transform-unique-lines = Pašalinti pasikartojančias eilutes
transform-sort-lines = Rūšiuoti eilutes
transform-reverse-lines = Apversti eilučių tvarką
transform-normalize = Normalizuoti Unicode (NFC)
transform-url-encode = Koduoti URL
transform-url-decode = Dekoduoti URL
transform-html-escape = Ekranuoti HTML
transform-html-unescape = Panaikinti HTML ekranavimą
transform-base64-encode = Koduoti Base64
transform-base64-decode = Dekoduoti Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Apie ir teisinė informacija
about-heading = Apie ir teisinė informacija
about-subtitle = Oficiali įmonės tapatybė, teisinės nuorodos ir duomenų saugumo įsipareigojimas · Vellium Teknoloji Anonim Şirketi
about-entity = Juridinis asmuo
about-website = Oficiali svetainė
about-github = Oficialus GitHub
about-channel = Platinimo kanalas
about-sponsor = Paremti projektą
about-msix-publisher = Windows MSIX leidėjas
about-version = Programos versija
about-copy = Kopijuoti
about-copied = Nukopijuota
about-privacy-title = Privatumas ir vietinis saugumas
about-privacy-body = Programa pagal numatymą veikia lokaliai ir neprisijungus. Jokio foninio tinklo srauto, telemetrijos, klavišų įrašymo ar ekrano kopijų. Pasirenkama RAM iškarpinės istorija pagal numatymą išjungta ir niekada nerašoma į diską. Slaptažodžių laukuose juosta automatiškai paslepiama.
about-store-source-title = Microsoft Store ir teisinis šaltinis
about-store-source-link = Įmonės informacija (Oficiali) →
about-contacts-title = Oficialūs įmonės kontaktiniai adresai
about-contact-0 = Bendri įmonės kontaktai ir partnerystės
about-contact-1 = Naudotojų palaikymas ir pagalba
about-contact-2 = Privatumo politika, KVKK ir BDAR užklausos
about-contact-3 = Naudojimo sąlygos, EULA, autorių teisės ir prekių ženklai
about-contact-4 = Saugumo politika ir pažeidžiamumų pranešimai
about-contact-5 = Sąskaitos, mokėjimai ir prenumeratos
about-legal-title = Aktualūs teisiniai dokumentai (vellium.dev)
about-legal-0 = Teisinis centras
about-legal-1 = Įmonės informacija
about-legal-2 = Privatumo politika
about-legal-3 = Paslaugų teikimo sąlygos (EULA)
about-legal-4 = Palaikymo politika
about-legal-5 = Saugumo požiūris
about-legal-6 = Pranešimas apie pažeidžiamumus
about-legal-7 = KVKK privatumo pranešimas
about-legal-8 = Slapukų politika
about-legal-9 = Priimtinas naudojimas
about-legal-10 = Pranešimas apie DI naudojimą
about-legal-11 = Prekių ženklų politika
about-legal-12 = Asmens duomenų užklausos
about-legal-13 = Produkto teisinis centras
about-legal-14 = Kontaktai
about-social-title = Oficialūs socialiniai tinklai ir bendruomenė
about-msrefs-title = Oficialūs Microsoft informaciniai ištekliai
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Trečiųjų šalių atvirojo kodo licencijos
about-licenses-subtitle = Tikrosios Rust priklausomybės ir licencijų pranešimai šioje programoje
about-third-party-notice = Trečiosios šalies pranešimas

# Setup & Uninstall (640x420)
installer-setup-title = Vellium Text Actions diegimas
installer-uninstall-title = Pašalinti Vellium Text Actions
installer-welcome-install = Diegimo programa įdiegs Vellium Text Actions { $ver } šiame kompiuteryje.
installer-welcome-upgrade = Diegimo programa atnaujins Vellium Text Actions iš versijos { $old } į { $ver }.
installer-cta-install = Įdiegti
installer-cta-update = Atnaujinti
installer-options-btn = Parinktys
installer-hide-btn = Slėpti
installer-footer-caption = 100% vietinis veikimas · Nulis telemetrijos ir visiškas privatumas.
installer-language-label = Kalba
installer-dir-label = Diegimo aplankas
installer-browse-btn = Keisti...
installer-opt-desktop = Sukurti nuorodą darbalaukyje
installer-opt-start-menu = Sukurti nuorodą meniu Pradėti
installer-opt-autostart = Paleisti Vellium Text Actions prisijungus
installer-options-hint = Šias nuostatas vėliau galėsite pakeisti programos Nustatymuose.
installer-disk-space = Vellium Text Actions reikia apie { $mb } MB vietos diske.
installer-installing-title = Diegiama Vellium Text Actions...
installer-updating-title = Atnaujinama Vellium Text Actions...
installer-uninstalling-title = Šalinama Vellium Text Actions...
installer-stage-validate = Tikrinamas paskirties aplankas...
installer-stage-stop = Uždaroma veikianti programa...
installer-stage-copy = Kopijuojami programos failai...
installer-stage-shortcuts = Kuriamos nuorodos ir Windows registracija...
installer-stage-finalize = Užbaigiamas diegimas...
installer-stage-remove-shortcuts = Šalinamos nuorodos ir Windows registracija...
installer-stage-remove-files = Valomi programos failai...
installer-done-title = Vellium Text Actions paruošta
installer-done-desc = Diegimas baigtas. Pažymėkite bet kurį tekstą, kad iškart naudotumėte slankiąją juostą.
installer-close-btn = Uždaryti
installer-launch-btn = Paleisti Vellium Text Actions
installer-uninstall-heading = Pašalinti Vellium Text Actions
installer-uninstall-desc = Tai pašalins Vellium Text Actions { $ver } bei darbalaukio ir meniu Pradėti nuorodas.
installer-uninstall-data-label = Taip pat ištrinti išsaugotas nuostatas ir programos nustatymus
installer-uninstall-data-hint = Saugoma HKCU\Software\Vellium\Vellium Text Actions. Palikite, jei planuojate įdiegti vėliau.
installer-cancel-btn = Atšaukti
installer-uninstall-btn = Pašalinti
installer-uninstalled-title = Vellium Text Actions pašalinta
installer-uninstalled-kept-desc = Programa pašalinta. Jūsų nuostatos išsaugotos būsimam įdiegimui.
installer-uninstalled-deleted-desc = Programa ir visi vietiniai nustatymai pašalinti iš šio kompiuterio.
installer-failed-install-title = Diegimas nebaigtas
installer-failed-uninstall-title = Šalinimas nebaigtas
installer-copy-details-btn = Kopijuoti informaciją
installer-copied-btn = Nukopijuota
installer-err-dir-access = Nepavyko sukurti ar įrašyti į paskirties aplanką. Pasirinkite kitą aplanką ir bandykite dar kartą.
installer-err-copy-files = Nepavyko nukopijuoti programos failų. Uždarykite veikiančią Vellium Text Actions ir bandykite dar kartą.
installer-err-shortcuts = Nepavyko atnaujinti nuorodų ar Windows registracijos. Pakeitimai buvo atšaukti.
installer-err-remove-files = Nepavyko pašalinti programos failų. Failas gali būti naudojamas arba prieiga uždrausta.
installer-err-generic-install = Diegimo nepavyko užbaigti dėl sistemos klaidos.
installer-err-details-prefix = Informacija:
installer-val-empty = Diegimo aplankas negali būti tuščias.
installer-val-control = Diegimo aplanke negali būti valdymo simbolių.
installer-val-absolute = Diegimo aplankas turi būti absoliutus kelias.
installer-val-local-drive = Diegimo aplankas turi būti vietiniame diske (pvz., C:\...).
installer-val-relative = Diegimo aplanke negali būti santykinių segmentų (. arba ..).
installer-val-trailing = Aplankų pavadinimai negali baigtis tašku ar tarpu.
installer-val-illegal-chars = Diegimo aplanke yra neleistinų Windows kelio simbolių.
installer-val-reserved-device = Diegimo aplanke negali būti rezervuotų Windows įrenginių pavadinimų.
installer-val-system-dir = Sisteminiai aplankai negali būti naudojami diegimui.
installer-val-subfolder = Vietoj disko šakninio aplanko pasirinkite specialų programos poaplankį.
installer-val-reparse = Diegimo kelias negali eiti per simbolinę nuorodą ar aplankų jungtį.

# Accent Color & Customizable More Menu
toast-appended-copied = Pasirinktas tekstas pridėtas prie iškarpinės.
panel-append-clipboard = Pridėti prie iškarpinės
panel-append-clipboard-radial =
    Pridėti į
    iškarpinę
panel-send-email = Siųsti el. laišką
panel-send-email-radial =
    Siųsti
    el. laišką
panel-wrap-quotes = Apgaubti kabutėmis
panel-wrap-quotes-radial =
    Apgaubti
    kabutėmis
panel-wrap-code = Apgaubti kaip kodą
panel-wrap-code-radial =
    Kaip
    kodą
settings-field-accent = Akcento spalva
settings-field-more = Mygtukas Daugiau
accent-system = Sistemos numatytoji
settings-more-none = Nieko (0) · Tinkinti
settings-more-all = Visi ({ $total }) · Tinkinti
settings-more-selected = Pasirinkta { $count } · { $first }
accent-picker-title = Akcento spalva
accent-picker-heading = Akcento spalva
accent-picker-system = Sistemos spalva
accent-picker-apply = Taikyti
accent-picker-hint = Įveskite #RRGGBB kodą arba pasirinkite iš paletės
accent-picker-invalid = Netinkamas spalvos kodas · Pavyzdys: #0078D4
accent-picker-status-system = Naudojama Windows sistemos spalva
more-picker-title = Daugiau parinktys
more-picker-heading = Daugiau ({ $count }/{ $total })
more-picker-smart-badge = Išmanus
more-picker-smart-tip-calc = Rodoma tik pasirinkus matematinę išraišką (pvz., 125 * 4).
more-picker-smart-tip-link = Rodoma tik pasirinkus http:// arba https:// nuorodą.
more-picker-smart-tip-email = Rodoma tik pasirinkus galiojantį el. pašto adresą.
more-picker-hint-empty = Pasirinkite bent 1 parinktį, kad būtų rodomas meniu
more-picker-hint-default = Išmanieji elementai rodomi tik atitinkančiam tekstui · Alt+↑↓ tvarka
more-item-quick-calc = Greitas skaičiavimas (= rezultatas)
more-item-transform = Keitimo meniu
more-item-stats = Žodžių ir simbolių skaičius

# Search & Translation Pickers
settings-search-none = Nėra (0) · Tinkinti
settings-search-selected = Pasirinkta { $count } · { $first }
settings-translate-none = Nėra kalbos
settings-translate-selected = { $provider } · { $count } kalb.
search-picker-title = Vellium Text Actions · Paieškos sistema
search-picker-heading = Paieškos sistemos
search-picker-custom-heading = Pridėti pasirinktinę paiešką
search-picker-name-placeholder = Pavadinimas (pvz. MDN)
search-picker-url-hint = Naudokite {"{query}"} adrese
search-picker-add = Pridėti
search-picker-https-note = Priimami tik HTTPS adresai.
search-picker-err-name = Įveskite tinkamą pavadinimą (iki 40 simbolių).
search-picker-err-https = Adresas turi prasidėti https://.
search-picker-err-placeholder = URL privalo turėti {"{query}"}.
search-picker-err-url = Įveskite galiojantį HTTPS domeną ir URL.
search-picker-err-limit = Galima pridėti iki 5 pasirinktinių paieškos sistemų.
search-picker-hint-none = Nieko nepasirinkta: mygtukas Ieškoti išjungtas
search-picker-hint-direct = Pasirinkta 1: mygtukas Ieškoti atidaro iškart
search-picker-hint-menu = Pasirinkta { $count }: Ieškoti atidaro meniu šia tvarka
translate-picker-title = Vellium Text Actions · Vertimas
translate-picker-heading = Vertimo paslauga ir kalbos
translate-picker-selected-tab = Pasirinktos
translate-target-auto = Programos kalba (Automatiškai)
translate-picker-unsupported = Nepalaikoma
translate-picker-hint-none = Kalba nepasirinkta: mygtukas Versti išjungtas
translate-picker-hint-direct = Pasirinkta 1 kalba: mygtukas Versti atidaro iškart
translate-picker-hint-menu = Pasirinkta { $count } kalbų: Versti atidaro meniu šia tvarka
translate-picker-hint-unsupported = Pasirinkta paslauga nepalaiko { $count } pasirinktų kalbų
translate-field-service = Vertimo paslauga
translate-field-source = Šaltinio kalba
translate-source-auto = Automatinis aptikimas
translate-field-targets = Tikslinės kalbos
translate-add-custom = Pridėti pasirinktinę paslaugą
translate-custom-name-placeholder = Pavadinimas (pvz. Kagi)
translate-custom-url-hint = Naudokite {"{text}"} (nebūtina {"{from}"}, {"{to}"})
translate-err-missing-text = URL adrese turi būti {"{text}"} žymeklis.
translate-err-host-placeholder = Žymekliai negali būti domeno varde.
translate-err-limit = Galima pridėti iki 5 pasirinktinių vertimo paslaugų.
translate-custom-no-target-hint = Fiksuotos krypties paslauga: Versti atveria tiesiogiai.

# Clipboard History (Opt-in, RAM-only)
action-history = Istorija
settings-clipboard-off = Iškarpinė · Išjungta
settings-clipboard-on = Iškarpinė · { $count }
clipboard-title = Iškarpinės istorija
clipboard-enable = Įjungti iškarpinės istoriją
clipboard-ram-note = Saugoma tik RAM · niekada nerašoma į diską
clipboard-memory-label = Iškarpinės atmintis
clipboard-memory-off = Išjungta
clipboard-memory-budget = { $count } / { $limit } elem. ({ $pct }%)
clipboard-memory-live = Naudojama: { $used } · Riba: { $max } ({ $per } / elem.)
clipboard-memory-system = Programa (privati): { $app } · Sistemos RAM: { $avail } / { $total } laisva
clipboard-custom = Pasirinktinė
clipboard-unit-sec = sek.
clipboard-unit-min = min.
clipboard-unit-hour = val.
clipboard-ttl-label = Saugojimo trukmė
clipboard-ttl-session = Seansas
clipboard-limit-label = Daugiausia įrašų
clipboard-types-label = Saugomi turinio tipai
clipboard-type-text = Paprastas tekstas
clipboard-type-url = Nuorodos (URL)
clipboard-type-path = Failų / aplankų keliai
clipboard-type-email = El. pašto adresai
clipboard-type-code = Kodas / identifikatorius (slug)
clipboard-security-label = Saugumas ir privatumas
clipboard-skip-sensitive = Praleisti slaptažodžius ir raktus
clipboard-clear-lock = Išvalyti užrakinus ekraną ar užmigdžius
clipboard-pm-note = Slaptažodžių tvarkyklių apsaugota iškarpinė visada blokuojama.
clipboard-clear-now = Išvalyti istoriją
clipboard-reset = Numatytieji
clipboard-age-now = dabar
clipboard-age-sec = { $n } sek.
clipboard-age-min = { $n } min.
clipboard-age-hour = { $n } val.
toast-history-cleared = Iškarpinės istorija išvalyta.

theme-picker-title = Tema ir skaidrumas
theme-picker-opacity = Nepermatomumas
theme-picker-opacity-hint = Mažesnė reikšmė rodo daugiau fono; 100 % naudoja vientisą paviršių.
theme-picker-default-tag = Numatytoji
theme-picker-solid-tag = Vientisa
theme-picker-reset-opacity = Temos numatytoji
theme-picker-wallpaper-hint = Automatiškai prisitaiko prie pagrindinės darbalaukio fono spalvos.
