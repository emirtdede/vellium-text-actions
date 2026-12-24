# Vellium Text Actions - Latviešu (lv)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pauzēts)
tray-settings = Iestatījumi
tray-enabled = Iespējots
tray-about = Par lietotni
tray-exit = Iziet
toast-save-failed = Neizdevās saglabāt iestatījumu.
toast-hotkey-conflict = Saīsni Ctrl+Alt+Shift+Space jau izmanto cita lietotne.
toast-startup-failed = Neizdevās atjaunināt palaišanu kopā ar Windows.
toast-replace-copied = Pārveidotais teksts nokopēts starpliktuvē. Nospiediet Ctrl+V, lai ielīmētu.
toast-replace-failed = Tekstu neizdevās aizstāt vai nokopēt.
toast-plain-copied = Vienkāršs teksts nokopēts starpliktuvē.
toast-plain-failed = Neizdevās nokopēt tekstu starpliktuvē.
toast-lang-preflight-failed = Neizdevās pārbaudīt izvēlēto valodas pakotni. Tiek saglabāta pašreizējā valoda.
toast-lang-restart-failed = Neizdevās automātiski restartēt Vellium Text Actions. Atjaunota iepriekšējā valoda.

# Toolbar & Radial Wheel Actions
action-cut = Izgriezt
action-copy = Kopēt
action-copied = Nokopēts
action-paste = Ielīmēt
action-delete = Dzēst
action-search = Meklēt
action-translate = Tulkot
action-transform = Pārveidot
action-more = Vairāk

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Atpakaļ
panel-prev = ‹ Iepriekšējais
panel-next = Nākamais ›
panel-copy-plain = Kopēt vienkāršu tekstu
panel-copy-plain-radial =
    Kopēt
    tīru tekstu
panel-transform-more = Pārveidot ›
panel-open-link = Atvērt saiti
panel-open-link-radial =
    Atvērt
    saiti
panel-translate-online = Tulkot (tiešsaistē)
panel-settings = Iestatījumi
panel-stats = { $words } { $words ->
    [one] vārds
   *[other] vārdi
} · { $chars } { $chars ->
    [one] rakstzīme
   *[other] rakstzīmes
} · { $lines } { $lines ->
    [one] rinda
   *[other] rindas
}
panel-stats-radial =
    { $words } v.
    { $chars } z. · { $lines } r.

# Settings Window
settings-window-title = Vellium Text Actions · Iestatījumi
settings-section-appearance = Izskats
settings-section-behavior = Uzvedība
settings-section-visible = Redzamās darbības
settings-section-preview = Priekšskatījums
settings-auto-saved = Saglabāts automātiski
settings-backdrop = Fons
settings-field-theme = Tēma
settings-field-language = Valoda
settings-field-layout = Izkārtojums
settings-field-content = Pogas saturs
settings-field-size = Izmērs
settings-field-search = Meklētājprogramma
settings-field-translation = Tulkošanas pakalpojums un valoda
settings-field-transform = Pārveidošanas poga
settings-theme-wallpaper = Fona attēls
settings-theme-glass = Stikls
settings-theme-light-glass = Gaišs stikls
settings-theme-mono = Monohroms
settings-theme-ocean = Okeāns
settings-theme-forest = Mežs
settings-theme-sunset = Saulriets
settings-theme-rose = Roze
settings-theme-violet = Violets
settings-theme-amoled = AMOLED Melna
settings-theme-white = Tīri Balta
settings-theme-gray = Tumši pelēka
settings-theme-smoked-glass = Dūmu stikls
settings-theme-midnight = Pusnakts
settings-theme-nord = Nord
settings-theme-amber = Dzintars
settings-layout-horizontal = Horizontāls
settings-layout-vertical-list = Vertikāls (saraksts)
settings-layout-vertical-stack = Vertikāls (kolonna)
settings-layout-radial = Apļveida
settings-content-both = Ikona un teksts
settings-content-icon = Tikai ikona
settings-content-label = Tikai teksts
settings-size-xs = Ļoti mazs
settings-size-sm = Mazs
settings-size-md = Normāls
settings-size-lg = Liels
settings-size-xl = Ļoti liels
settings-transform-none = Neviena (0) · Pielāgot
settings-transform-all = Visas ({ $total }) · Pielāgot
settings-transform-selected = Atlasītas { $count } · { $first }
settings-enabled = Iespējots
settings-startup = Palaist kopā ar Windows
settings-restore = Atjaunot noklusējumu
settings-about = Par lietotni
settings-exit = Iziet

# Global Language Picker & Continents
lang-picker-title = Valoda
lang-picker-heading = Globālā valoda ({ $total })
lang-picker-restart-note = Mainot valodu, lietotne automātiski restartējas un ielādē tikai izvēlēto valodu.
lang-picker-system = Sistēma (Automātiski)
lang-picker-system-detected = Sistēma · { $name }
lang-picker-close = Aizvērt
lang-picker-rtl-badge = RTL
continent-all = Visas
continent-europe = Eiropa
continent-americas = Amerika
continent-asia = Āzija
continent-africa = Āfrika
continent-oceania = Okeānija

# Transform Picker Dialog
picker-title = Pārveidošanas opcijas
picker-heading = Pārveidot ({ $count }/{ $total })
picker-select-all = Atlasīt visu
picker-deselect-all = Noņemt atlasi
picker-reset-order = Atiestatīt secību
picker-hint-empty = Atlasiet vismaz 1 opciju · 1: tieši · 2+: izvēlne
picker-hint-default = 1 izpilda tieši · 2+ atver izvēlni · Alt+↑↓ mainīt secību
picker-done = Gatavs

# Text Transforms
transform-upper = LIELIE BURTI
transform-lower = mazie burti
transform-title = Katrs Vārds Ar Lielo
transform-sentence = Teikuma pirmais lielais
transform-swap = Apvērst burtu reģistru
transform-trim = Noņemt malu atstarpes
transform-collapse = Apvienot atkārtotas atstarpes
transform-remove-blank-lines = Noņemt tukšās rindas
transform-remove-breaks = Noņemt rindu pārtraukumus
transform-join-lines = Savienot rindas
transform-unique-lines = Noņemt dublikātu rindas
transform-sort-lines = Kārtot rindas
transform-reverse-lines = Apvērst rindu secību
transform-normalize = Normalizēt Unicode (NFC)
transform-url-encode = Kodēt URL
transform-url-decode = Dekodēt URL
transform-html-escape = Aizsargāt HTML
transform-html-unescape = Atkodēt HTML
transform-base64-encode = Kodēt Base64
transform-base64-decode = Dekodēt Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Par un juridiskā informācija
about-heading = Par lietotni un juridiskā informācija
about-subtitle = Oficiālā korporatīvā identitāte, juridiskās saites un datu drošības saistības · Vellium Teknoloji Anonim Şirketi
about-entity = Juridiskā persona
about-website = Oficiālā vietne
about-github = Oficiālais GitHub
about-channel = Izplatīšanas kanāls
about-sponsor = Atbalstīt projektu
about-msix-publisher = Windows MSIX izdevējs
about-version = Lietotnes versija
about-copy = Kopēt
about-copied = Nokopēts
about-privacy-title = Privātums un lokālā drošība
about-privacy-body = Lietotne pēc noklusējuma darbojas lokāli un bezsaistē. Nav fona tīkla trafika, telemetrijas, taustiņu ierakstīšanas vai ekrānuzņēmumu. Izvēles RAM starpliktuves vēsture pēc noklusējuma ir izslēgta un nekad netiek rakstīta diskā. Paroles laukos rīkjosla automātiski tiek paslēpta.
about-store-source-title = Microsoft Store un juridiskais avots
about-store-source-link = Uzņēmuma informācija (Oficiāla) →
about-contacts-title = Oficiālās korporatīvās kontaktadreses
about-contact-0 = Vispārējie korporatīvie kontakti un partnerības
about-contact-1 = Lietotāju atbalsts un palīdzība
about-contact-2 = Privātuma politika, KVKK un VDAR pieprasījumi
about-contact-3 = Lietošanas noteikumi, EULA, autortiesības un preču zīmes
about-contact-4 = Drošības politika un ievainojamību ziņošana
about-contact-5 = Norēķini, maksājumi un abonementi
about-legal-title = Aktuālie juridiskie dokumenti (vellium.dev)
about-legal-0 = Juridiskais centrs
about-legal-1 = Uzņēmuma informācija
about-legal-2 = Privātuma politika
about-legal-3 = Pakalpojuma noteikumi (EULA)
about-legal-4 = Atbalsta politika
about-legal-5 = Drošības pieeja
about-legal-6 = Ziņošana par ievainojamībām
about-legal-7 = KVKK privātuma paziņojums
about-legal-8 = Sīkdatņu politika
about-legal-9 = Pieņemama lietošana
about-legal-10 = Paziņojums par MI lietošanu
about-legal-11 = Preču zīmju politika
about-legal-12 = Personas datu pieprasījumi
about-legal-13 = Produkta juridiskais centrs
about-legal-14 = Kontakti
about-social-title = Oficiālie sociālie tīkli un kopiena
about-msrefs-title = Oficiālie Microsoft uzziņu resursi
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Trešo pušu atvērtā pirmkoda licences
about-licenses-subtitle = Šajā lietotnē izmantotās faktiskās Rust atkarības un licenču paziņojumi
about-third-party-notice = Trešās puses paziņojums

# Setup & Uninstall (640x420)
installer-setup-title = Vellium Text Actions instalēšana
installer-uninstall-title = Atinstalēt Vellium Text Actions
installer-welcome-install = Instalētājs šajā datorā instalēs Vellium Text Actions { $ver }.
installer-welcome-upgrade = Instalētājs atjauninās Vellium Text Actions no versijas { $old } uz { $ver }.
installer-cta-install = Instalēt
installer-cta-update = Atjaunināt
installer-options-btn = Opcijas
installer-hide-btn = Paslēpt
installer-footer-caption = 100% lokāla darbība · Nulle telemetrijas un pilnīgs privātums.
installer-language-label = Valoda
installer-dir-label = Instalēšanas mape
installer-browse-btn = Mainīt...
installer-opt-desktop = Izveidot saīsni uz darbvirsmas
installer-opt-start-menu = Izveidot saīsni izvēlnē Sākt
installer-opt-autostart = Palaist Vellium Text Actions pie pieteikšanās
installer-options-hint = Šos iestatījumus vēlāk varēsiet mainīt lietotnes Iestatījumos.
installer-disk-space = Vellium Text Actions nepieciešami aptuveni { $mb } MB brīvas vietas diskā.
installer-installing-title = Instalē Vellium Text Actions...
installer-updating-title = Atjaunina Vellium Text Actions...
installer-uninstalling-title = Noņem Vellium Text Actions...
installer-stage-validate = Pārbauda mērķa mapi...
installer-stage-stop = Aizver darbojošos lietotni...
installer-stage-copy = Kopē lietotnes failus...
installer-stage-shortcuts = Izveido saīsnes un Windows reģistrāciju...
installer-stage-finalize = Pabeidz instalēšanu...
installer-stage-remove-shortcuts = Noņem saīsnes un Windows reģistrāciju...
installer-stage-remove-files = Attīra lietotnes failus...
installer-done-title = Vellium Text Actions ir gatavs
installer-done-desc = Instalēšana ir pabeigta. Atlasiet jebkuru tekstu, lai uzreiz izmantotu peldošo rīkjoslu.
installer-close-btn = Aizvērt
installer-launch-btn = Palaist Vellium Text Actions
installer-uninstall-heading = Atinstalēt Vellium Text Actions
installer-uninstall-desc = Tas noņems Vellium Text Actions { $ver }, kā arī darbvirsmas un izvēlnes Sākt saīsnes.
installer-uninstall-data-label = Dzēst arī saglabātos iestatījumus un lietotnes preferences
installer-uninstall-data-hint = Glabājas HKCU\Software\Vellium\Vellium Text Actions. Saglabājiet, ja plānojat pārinstalēt.
installer-cancel-btn = Atcelt
installer-uninstall-btn = Atinstalēt
installer-uninstalled-title = Vellium Text Actions tika noņemts
installer-uninstalled-kept-desc = Lietotne tika noņemta. Jūsu iestatījumi tika saglabāti turpmākai instalēšanai.
installer-uninstalled-deleted-desc = Lietotne un visi lokālie iestatījumi tika noņemti no šī datora.
installer-failed-install-title = Instalēšana netika pabeigta
installer-failed-uninstall-title = Atinstalēšana netika pabeigta
installer-copy-details-btn = Kopēt detaļas
installer-copied-btn = Nokopēts
installer-err-dir-access = Neizdevās izveidot vai rakstīt mērķa mapē. Izvēlieties citu mapi un mēģiniet vēlreiz.
installer-err-copy-files = Neizdevās nokopēt lietotnes failus. Aizveriet Vellium Text Actions, ja tā darbojas, un mēģiniet vēlreiz.
installer-err-shortcuts = Neizdevās atjaunināt saīsnes vai Windows reģistrāciju. Izmaiņas tika atsauktas.
installer-err-remove-files = Neizdevās noņemt lietotnes failus. Fails var būt lietošanā vai piekļuve liegta.
installer-err-generic-install = Instalēšanu nevarēja pabeigt sistēmas kļūdas dēļ.
installer-err-details-prefix = Detaļas:
installer-val-empty = Instalēšanas mape nevar būt tukša.
installer-val-control = Instalēšanas mape nevar saturēt vadības rakstzīmes.
installer-val-absolute = Instalēšanas mapei jābūt absolūtam ceļam.
installer-val-local-drive = Instalēšanas mapei jāatrodas lokālā diskā (piem., C:\...).
installer-val-relative = Instalēšanas mape nevar saturēt relatīvus segmentus (. vai ..).
installer-val-trailing = Mapju nosaukumi nevar beigties ar punktu vai atstarpi.
installer-val-illegal-chars = Instalēšanas mape satur nederīgas Windows ceļa rakstzīmes.
installer-val-reserved-device = Instalēšanas mape nevar saturēt rezervētos Windows ierīču nosaukumus.
installer-val-system-dir = Sistēmas mapes nevar izmantot kā instalēšanas mērķi.
installer-val-subfolder = Diska saknes vietā izvēlieties atsevišķu lietotnes apakšmapi.
installer-val-reparse = Instalēšanas ceļš nedrīkst šķērsot simbolisko saiti vai mapju savienojumu.

# Accent Color & Customizable More Menu
toast-appended-copied = Atlasītais teksts pievienots starpliktuvei.
panel-append-clipboard = Pievienot starpliktuvei
panel-append-clipboard-radial =
    Pievienot
    starplikt.
panel-send-email = Sūtīt e-pastu
panel-send-email-radial =
    Sūtīt
    e-pastu
panel-wrap-quotes = Ietvert pēdiņās
panel-wrap-quotes-radial =
    Ietvert
    pēdiņās
panel-wrap-code = Ietvert kā kodu
panel-wrap-code-radial =
    Ietvert
    kā kodu
settings-field-accent = Akcenta krāsa
settings-field-more = Poga Vairāk
accent-system = Sistēmas noklusējums
settings-more-none = Nav (0) · Pielāgot
settings-more-all = Visi ({ $total }) · Pielāgot
settings-more-selected = Atlasīti { $count } · { $first }
accent-picker-title = Akcenta krāsa
accent-picker-heading = Akcenta krāsa
accent-picker-system = Sistēmas krāsa
accent-picker-apply = Lietot
accent-picker-hint = Ievadiet #RRGGBB kodu vai izvēlieties no paletes
accent-picker-invalid = Nederīgs krāsas kods · Piemērs: #0078D4
accent-picker-status-system = Tiek izmantota Windows sistēmas krāsa
more-picker-title = Vairāk opcijas
more-picker-heading = Vairāk ({ $count }/{ $total })
more-picker-smart-badge = Vieds
more-picker-smart-tip-calc = Tiek rādīts tikai tad, ja ir atlasīta matemātiska izteiksme (piem. 125 * 4).
more-picker-smart-tip-link = Tiek rādīts tikai tad, ja ir atlasīta http:// vai https:// saite.
more-picker-smart-tip-email = Tiek rādīts tikai tad, ja ir atlasīta derīga e-pasta adrese.
more-picker-hint-empty = Atlasiet vismaz 1 opciju, lai rādītu izvēlni
more-picker-hint-default = Viedie vienumi parādās tikai atbilstošam tekstam · Alt+↑↓ secība
more-item-quick-calc = Ātrais aprēķins (= rezultāts)
more-item-transform = Pārveidošanas izvēlne
more-item-stats = Vārdu un rakstzīmju skaits

# Search & Translation Pickers
settings-search-none = Nav (0) · Pielāgot
settings-search-selected = Atlasīti { $count } · { $first }
settings-translate-none = Nav valodas
settings-translate-selected = { $provider } · { $count } val.
search-picker-title = Vellium Text Actions · Meklētājprogramma
search-picker-heading = Meklētājprogrammas
search-picker-custom-heading = Pievienot pielāgotu meklētāju
search-picker-name-placeholder = Nosaukums (piem. MDN)
search-picker-url-hint = Izmantojiet {"{query}"} URL adresē
search-picker-add = Pievienot
search-picker-https-note = Tiek pieņemtas tikai HTTPS adreses.
search-picker-err-name = Ievadiet derīgu nosaukumu (līdz 40 rakstzīmēm).
search-picker-err-https = Adresei jāsākas ar https://.
search-picker-err-placeholder = URL adresei jāietver {"{query}"}.
search-picker-err-url = Ievadiet derīgu HTTPS domēnu un URL.
search-picker-err-limit = Var pievienot līdz 5 pielāgotiem meklētājiem.
search-picker-hint-none = Nav atlasīts: poga Meklēt ir atspējota
search-picker-hint-direct = Atlasīts 1: poga Meklēt atver tieši
search-picker-hint-menu = Atlasīti { $count }: Meklēt atver izvēlni šādā secībā
translate-picker-title = Vellium Text Actions · Tulkošana
translate-picker-heading = Tulkošanas pakalpojums un valodas
translate-picker-selected-tab = Atlasītās
translate-target-auto = Lietotnes valoda (Automātiski)
translate-picker-unsupported = Netiek atbalstīts
translate-picker-hint-none = Nav atlasīta valoda: poga Tulkot ir atspējota
translate-picker-hint-direct = Atlasīta 1 valoda: poga Tulkot atver tieši
translate-picker-hint-menu = Atlasītas { $count } valodas: Tulkot atver izvēlni šādā secībā
translate-picker-hint-unsupported = Izvēlētais pakalpojums neatbalsta { $count } atlasītās valodas
translate-field-service = Tulkošanas pakalpojums
translate-field-source = Avota valoda
translate-source-auto = Automātiska noteikšana
translate-field-targets = Mērķa valodas
translate-add-custom = Pievienot pielāgotu pakalpojumu
translate-custom-name-placeholder = Nosaukums (piem. Kagi)
translate-custom-url-hint = Izmantojiet {"{text}"} (neobligāti {"{from}"}, {"{to}"})
translate-err-missing-text = URL ir jāietver vietturis {"{text}"}.
translate-err-host-placeholder = Vietturi nedrīkst atrasties domēnā.
translate-err-limit = Var pievienot līdz 5 pielāgotiem tulkošanas pakalpojumiem.
translate-custom-no-target-hint = Fiksēta mērķa pakalpojums: Tulkot atveras tieši.

# Clipboard History (Opt-in, RAM-only)
action-history = Vēsture
settings-clipboard-off = Starpliktuve · Izsl.
settings-clipboard-on = Starpliktuve · { $count }
clipboard-title = Starpliktuves vēsture
clipboard-enable = Iespējot starpliktuves vēsturi
clipboard-ram-note = Glabāts tikai RAM · nekad netiek rakstīts diskā
clipboard-memory-label = Starpliktuves atmiņa
clipboard-memory-off = Izslēgts
clipboard-memory-budget = { $count } / { $limit } vienumi ({ $pct }%)
clipboard-memory-live = Izmantots: { $used } · Limits: { $max } ({ $per } / vienums)
clipboard-memory-system = Lietotne (privātā): { $app } · Sistēmas RAM: { $avail } / { $total } brīva
clipboard-custom = Pielāgots
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = st
clipboard-ttl-label = Glabāšanas ilgums
clipboard-ttl-session = Sesija
clipboard-limit-label = Maksimālais skaits
clipboard-types-label = Saglabājamie satura veidi
clipboard-type-text = Vienkāršs teksts
clipboard-type-url = Saites (URL)
clipboard-type-path = Failu / mapju ceļi
clipboard-type-email = E-pasta adreses
clipboard-type-code = Kods / identifikators (slug)
clipboard-security-label = Drošība un privātums
clipboard-skip-sensitive = Izlaist paroles un atslēgas
clipboard-clear-lock = Notīrīt ekrāna bloķēšanā vai miegā
clipboard-pm-note = Paroļu pārvaldnieku aizsargātie dati vienmēr tiek bloķēti.
clipboard-clear-now = Notīrīt vēsturi
clipboard-reset = Noklusējums
clipboard-age-now = tagad
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } st
toast-history-cleared = Starpliktuves vēsture notīrīta.

theme-picker-title = Tēma un caurspīdīgums
theme-picker-opacity = Necaurspīdīgums
theme-picker-opacity-hint = Zemāka vērtība rāda vairāk fona; 100% izmanto pilnīgu virsmu.
theme-picker-default-tag = Noklusējums
theme-picker-solid-tag = Pilnīgs
theme-picker-reset-opacity = Tēmas noklusējums
theme-picker-wallpaper-hint = Automātiski pielāgojas darbvirsmas fona attēla galvenajai krāsai.
