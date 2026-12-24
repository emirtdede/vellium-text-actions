# Vellium Text Actions - Slovenščina (sl)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Začasno ustavljeno)
tray-settings = Nastavitve
tray-enabled = Omogočeno
tray-about = O programu
tray-exit = Izhod
toast-save-failed = Nastavitve ni bilo mogoče shraniti.
toast-hotkey-conflict = Bližnjico Ctrl+Alt+Shift+Space že uporablja druga aplikacija.
toast-startup-failed = Zagona z Windows ni bilo mogoče posodobiti.
toast-replace-copied = Pretvorjeno besedilo je kopirano v odložišče. Pritisnite Ctrl+V za lepljenje.
toast-replace-failed = Besedila ni bilo mogoče zamenjati ali kopirati.
toast-plain-copied = Navadno besedilo je kopirano v odložišče.
toast-plain-failed = Besedila ni bilo mogoče kopirati v odložišče.
toast-lang-preflight-failed = Izbranega jezikovnega paketa ni bilo mogoče preveriti. Ohranja se trenutni jezik.
toast-lang-restart-failed = Vellium Text Actions se ni mogel samodejno znova zagnati. Prejšnji jezik je bil obnovljen.

# Toolbar & Radial Wheel Actions
action-cut = Izreži
action-copy = Kopiraj
action-copied = Kopirano
action-paste = Prilepi
action-delete = Izbriši
action-search = Išči
action-translate = Prevedi
action-transform = Pretvori
action-more = Več

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Nazaj
panel-prev = ‹ Prejšnje
panel-next = Naslednje ›
panel-copy-plain = Kopiraj navadno besedilo
panel-copy-plain-radial =
    Kopiraj
    čisto besedilo
panel-transform-more = Pretvori ›
panel-open-link = Odpri povezavo
panel-open-link-radial =
    Odpri
    povezavo
panel-translate-online = Prevedi (spletno)
panel-settings = Nastavitve
panel-stats = { $words } { $words ->
    [one] beseda
    [two] besedi
    [few] besede
   *[other] besed
} · { $chars } { $chars ->
    [one] znak
    [two] znaka
    [few] znaki
   *[other] znakov
} · { $lines } { $lines ->
    [one] vrstica
    [two] vrstici
    [few] vrstice
   *[other] vrstic
}
panel-stats-radial =
    { $words } { $words ->
        [one] beseda
       *[other] besed
    }
    { $chars } zn · { $lines } vr

# Settings Window
settings-window-title = Vellium Text Actions · Nastavitve
settings-section-appearance = Videz
settings-section-behavior = Vedenje
settings-section-visible = Vidna dejanja
settings-section-preview = Predogled
settings-auto-saved = Samodejno shranjeno
settings-backdrop = Ozadje
settings-field-theme = Tema
settings-field-language = Jezik
settings-field-layout = Postavitev
settings-field-content = Vsebina gumba
settings-field-size = Velikost
settings-field-search = Iskalnik
settings-field-translation = Prevajalna storitev in jezik
settings-field-transform = Gumb Pretvori
settings-theme-wallpaper = Ozadje
settings-theme-glass = Steklo
settings-theme-light-glass = Svetlo steklo
settings-theme-mono = Enobarvno
settings-theme-ocean = Ocean
settings-theme-forest = Gozd
settings-theme-sunset = Sončni zahod
settings-theme-rose = Vrtnica
settings-theme-violet = Vijolična
settings-theme-amoled = AMOLED Črna
settings-theme-white = Čista Bela
settings-theme-gray = Temno siva
settings-theme-smoked-glass = Dimljeno steklo
settings-theme-midnight = Polnoč
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Vodoravno
settings-layout-vertical-list = Navpično (seznam)
settings-layout-vertical-stack = Navpično (stolpec)
settings-layout-radial = Krožno
settings-content-both = Ikona in besedilo
settings-content-icon = Samo ikona
settings-content-label = Samo besedilo
settings-size-xs = Zelo majhna
settings-size-sm = Majhna
settings-size-md = Običajna
settings-size-lg = Velika
settings-size-xl = Zelo velika
settings-transform-none = Nobena (0) · Prilagodi
settings-transform-all = Vse ({ $total }) · Prilagodi
settings-transform-selected = Izbrano { $count } · { $first }
settings-enabled = Omogočeno
settings-startup = Zaženi z Windows
settings-restore = Obnovi privzeto
settings-about = O programu
settings-exit = Izhod

# Global Language Picker & Continents
lang-picker-title = Jezik
lang-picker-heading = Globalni jezik ({ $total })
lang-picker-restart-note = Sprememba jezika samodejno znova zažene aplikacijo in naloži le izbrani jezik.
lang-picker-system = Sistem (Samodejno)
lang-picker-system-detected = Sistem · { $name }
lang-picker-close = Zapri
lang-picker-rtl-badge = RTL
continent-all = Vsi
continent-europe = Evropa
continent-americas = Amerika
continent-asia = Azija
continent-africa = Afrika
continent-oceania = Oceanija

# Transform Picker Dialog
picker-title = Možnosti pretvorbe
picker-heading = Pretvori ({ $count }/{ $total })
picker-select-all = Izberi vse
picker-deselect-all = Počisti izbor
picker-reset-order = Ponastavi vrstni red
picker-hint-empty = Izberite vsaj 1 možnost · 1: neposredno · 2+: meni
picker-hint-default = 1 zažene neposredno · 2+ odpre meni · Alt+↑↓ vrstni red
picker-done = Končano

# Text Transforms
transform-upper = VELIKE ČRKE
transform-lower = male črke
transform-title = Velike Začetnice
transform-sentence = Velika začetnica stavka
transform-swap = Zamenjaj velikost črk
transform-trim = Odstrani robne presledke
transform-collapse = Združi ponovljene presledke
transform-remove-blank-lines = Odstrani prazne vrstice
transform-remove-breaks = Odstrani prelome vrstic
transform-join-lines = Združi vrstice
transform-unique-lines = Odstrani podvojene vrstice
transform-sort-lines = Razvrsti vrstice
transform-reverse-lines = Obrni vrstni red vrstic
transform-normalize = Normaliziraj Unicode (NFC)
transform-url-encode = Kodiraj URL
transform-url-decode = Dekodiraj URL
transform-html-escape = Ubeži HTML
transform-html-unescape = Razveljavi ubežni HTML
transform-base64-encode = Kodiraj Base64
transform-base64-decode = Dekodiraj Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · O programu in pravno
about-heading = O programu in pravna obvestila
about-subtitle = Uradna korporativna identiteta, pravne povezave in zaveza varnosti podatkov družbe Vellium Teknoloji Anonim Şirketi
about-entity = Pravna oseba
about-website = Uradna spletna stran
about-github = Uradni GitHub
about-channel = Distribucijski kanal
about-sponsor = Podpri projekt
about-msix-publisher = Izdajatelj Windows MSIX
about-version = Različica aplikacije
about-copy = Kopiraj
about-copied = Kopirano
about-privacy-title = Zasebnost in lokalna varnost
about-privacy-body = Aplikacija privzeto deluje lokalno in brez povezave. Ni omrežnega prometa v ozadju, telemetrije, beleženja tipk ali posnetkov zaslona. Izbirna zgodovina odložišča v RAM-u je privzeto izklopljena in nikoli ne piše na disk. Polja za gesla samodejno skrijejo orodno vrstico.
about-store-source-title = Microsoft Store in pravni vir
about-store-source-link = Podatki o podjetju (Uradno) →
about-contacts-title = Uradni korporativni kontaktni naslovi
about-contact-0 = Splošni korporativni stik in partnerstva
about-contact-1 = Podpora uporabnikom in pomoč
about-contact-2 = Politika zasebnosti, zahteve KVKK in GDPR
about-contact-3 = Pogoji uporabe, EULA, avtorske pravice in blagovne znamke
about-contact-4 = Varnostna politika in prijava ranljivosti
about-contact-5 = Obračun, plačila in naročnine
about-legal-title = Aktualni pravni dokumenti (vellium.dev)
about-legal-0 = Pravno središče
about-legal-1 = Podatki o podjetju
about-legal-2 = Politika zasebnosti
about-legal-3 = Pogoji storitve (EULA)
about-legal-4 = Politika podpore
about-legal-5 = Varnostni pristop
about-legal-6 = Prijava ranljivosti
about-legal-7 = Obvestilo o zasebnosti KVKK
about-legal-8 = Politika piškotkov
about-legal-9 = Sprejemljiva uporaba
about-legal-10 = Obvestilo o uporabi UI
about-legal-11 = Politika blagovnih znamk
about-legal-12 = Zahteve za osebne podatke
about-legal-13 = Pravno središče izdelka
about-legal-14 = Stik
about-social-title = Uradna družbena omrežja in skupnost
about-msrefs-title = Uradni Microsoft referenčni viri
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Odprtokodne licence tretjih oseb
about-licenses-subtitle = Dejanske odvisnosti Rust in licenčna obvestila v tej aplikaciji
about-third-party-notice = Obvestilo tretje osebe

# Setup & Uninstall (640x420)
installer-setup-title = Namestitev Vellium Text Actions
installer-uninstall-title = Odstrani Vellium Text Actions
installer-welcome-install = Namestitveni program bo na ta računalnik namestil Vellium Text Actions { $ver }.
installer-welcome-upgrade = Namestitveni program bo posodobil Vellium Text Actions iz različice { $old } na { $ver }.
installer-cta-install = Namesti
installer-cta-update = Posodobi
installer-options-btn = Možnosti
installer-hide-btn = Skrij
installer-footer-caption = 100% lokalno izvajanje · Brez telemetrije in popolna zasebnost.
installer-language-label = Jezik
installer-dir-label = Namestitvena mapa
installer-browse-btn = Spremeni...
installer-opt-desktop = Ustvari bližnjico na namizju
installer-opt-start-menu = Ustvari bližnjico v meniju Start
installer-opt-autostart = Zaženi Vellium Text Actions ob prijavi
installer-options-hint = Te nastavitve lahko pozneje spremenite v Nastavitvah aplikacije.
installer-disk-space = Vellium Text Actions potrebuje približno { $mb } MB prostora na disku.
installer-installing-title = Nameščanje Vellium Text Actions...
installer-updating-title = Posodabljanje Vellium Text Actions...
installer-uninstalling-title = Odstranjevanje Vellium Text Actions...
installer-stage-validate = Preverjanje ciljne mape...
installer-stage-stop = Zapiranje zagnane aplikacije...
installer-stage-copy = Kopiranje datotek aplikacije...
installer-stage-shortcuts = Ustvarjanje bližnjic in registracije Windows...
installer-stage-finalize = Dokončevanje namestitve...
installer-stage-remove-shortcuts = Odstranjevanje bližnjic in registracije Windows...
installer-stage-remove-files = Čiščenje datotek aplikacije...
installer-done-title = Vellium Text Actions je pripravljen
installer-done-desc = Namestitev je zaključena. Izberite poljubno besedilo za takojšnjo uporabo plavajoče vrstice.
installer-close-btn = Zapri
installer-launch-btn = Zaženi Vellium Text Actions
installer-uninstall-heading = Odstrani Vellium Text Actions
installer-uninstall-desc = To bo odstranilo Vellium Text Actions { $ver } ter bližnjice na namizju in v meniju Start.
installer-uninstall-data-label = Izbriši tudi shranjene nastavitve in preference aplikacije
installer-uninstall-data-hint = Shranjeno v HKCU\Software\Vellium\Vellium Text Actions. Ohranite jih za poznejšo ponovno namestitev.
installer-cancel-btn = Prekliči
installer-uninstall-btn = Odstrani
installer-uninstalled-title = Vellium Text Actions je bil odstranjen
installer-uninstalled-kept-desc = Aplikacija je bila odstranjena. Vaše nastavitve so bile ohranjene za prihodnjo namestitev.
installer-uninstalled-deleted-desc = Aplikacija in vse lokalne nastavitve so bile odstranjene s tega računalnika.
installer-failed-install-title = Namestitev ni bila dokončana
installer-failed-uninstall-title = Odstranitev ni bila dokončana
installer-copy-details-btn = Kopiraj podrobnosti
installer-copied-btn = Kopirano
installer-err-dir-access = Ciljne mape ni bilo mogoče ustvariti ali vanjo pisati. Izberite drugo mapo in poskusite znova.
installer-err-copy-files = Datotek aplikacije ni bilo mogoče kopirati. Zaprite Vellium Text Actions, če teče, in poskusite znova.
installer-err-shortcuts = Bližnjic ali registracije Windows ni bilo mogoče posodobiti. Spremembe so bile razveljavljene.
installer-err-remove-files = Datotek aplikacije ni bilo mogoče odstraniti. Datoteka je morda v uporabi ali je dostop zavrnjen.
installer-err-generic-install = Namestitve ni bilo mogoče dokončati zaradi sistemske napake.
installer-err-details-prefix = Podrobnosti:
installer-val-empty = Namestitvena mapa ne sme biti prazna.
installer-val-control = Namestitvena mapa ne sme vsebovati nadzornih znakov.
installer-val-absolute = Namestitvena mapa mora biti absolutna pot.
installer-val-local-drive = Namestitvena mapa mora biti na lokalnem pogonu (npr. C:\...).
installer-val-relative = Namestitvena mapa ne sme vsebovati relativnih segmentov (. ali ..).
installer-val-trailing = Imena map se ne smejo končati s piko ali presledkom.
installer-val-illegal-chars = Namestitvena mapa vsebuje neveljavne znake poti Windows.
installer-val-reserved-device = Namestitvena mapa ne sme vsebovati rezerviranih imen naprav Windows.
installer-val-system-dir = Sistemskih map ni mogoče uporabiti kot cilj namestitve.
installer-val-subfolder = Namesto korena pogona izberite namensko podmapo aplikacije.
installer-val-reparse = Cilj namestitve ne sme prečkati simbolne povezave ali stičišča imenika.

# Accent Color & Customizable More Menu
toast-appended-copied = Izbrano besedilo je dodano v odložišče.
panel-append-clipboard = Dodaj v odložišče
panel-append-clipboard-radial =
    Dodaj v
    odložišče
panel-send-email = Pošlji e-pošto
panel-send-email-radial =
    Pošlji
    e-pošto
panel-wrap-quotes = Postavi v narekovaje
panel-wrap-quotes-radial =
    Postavi v
    narekovaje
panel-wrap-code = Postavi v kodo
panel-wrap-code-radial =
    Postavi
    v kodo
settings-field-accent = Barva poudarka
settings-field-more = Gumb Več
accent-system = Privzeto sistema
settings-more-none = Nič (0) · Prilagodi
settings-more-all = Vse ({ $total }) · Prilagodi
settings-more-selected = Izbrano { $count } · { $first }
accent-picker-title = Barva poudarka
accent-picker-heading = Barva poudarka
accent-picker-system = Sistemska barva
accent-picker-apply = Uporabi
accent-picker-hint = Vnesite kodo #RRGGBB ali izberite iz palete
accent-picker-invalid = Neveljavna koda barve · Primer: #0078D4
accent-picker-status-system = Uporablja se sistemska barva Windows
more-picker-title = Možnosti gumba Več
more-picker-heading = Več ({ $count }/{ $total })
more-picker-smart-badge = Pametno
more-picker-smart-tip-calc = Prikaže se le, ko je izbran matematični izraz (npr. 125 * 4).
more-picker-smart-tip-link = Prikaže se le, ko je izbrana povezava http:// ali https://.
more-picker-smart-tip-email = Prikaže se le, ko je izbran veljaven e-poštni naslov.
more-picker-hint-empty = Izberite vsaj 1 možnost za prikaz menija
more-picker-hint-default = Pametni elementi se prikažejo samo pri ustreznem besedilu · Alt+↑↓ red
more-item-quick-calc = Hiter izračun (= rezultat)
more-item-transform = Meni Pretvori
more-item-stats = Število besed in znakov

# Search & Translation Pickers
settings-search-none = Noben (0) · Prilagodi
settings-search-selected = Izbranih { $count } · { $first }
settings-translate-none = Brez jezika
settings-translate-selected = { $provider } · { $count } jezikov
search-picker-title = Vellium Text Actions · Iskalnik
search-picker-heading = Iskalniki
search-picker-custom-heading = Dodaj iskalnik po meri
search-picker-name-placeholder = Ime (npr. MDN)
search-picker-url-hint = Uporabite {"{query}"} v URL-ju
search-picker-add = Dodaj
search-picker-https-note = Dovoljeni so samo naslovi HTTPS.
search-picker-err-name = Vnesite veljavno ime (do 40 znakov).
search-picker-err-https = Naslov se mora začeti s https://.
search-picker-err-placeholder = URL mora vsebovati {"{query}"}.
search-picker-err-url = Vnesite veljavno domeno in URL HTTPS.
search-picker-err-limit = Dodate lahko največ 5 iskalnikov po meri.
search-picker-hint-none = Nič ni izbrano: gumb Išči je onemogočen
search-picker-hint-direct = Izbran 1: gumb Išči odpre neposredno
search-picker-hint-menu = Izbranih { $count }: Išči odpre meni v tem vrstnem redu
translate-picker-title = Vellium Text Actions · Prevod
translate-picker-heading = Storitev prevajanja in jeziki
translate-picker-selected-tab = Izbrani
translate-target-auto = Jezik aplikacije (Samodejno)
translate-picker-unsupported = Ni podprto
translate-picker-hint-none = Ni izbranega jezika: gumb Prevedi je onemogočen
translate-picker-hint-direct = Izbran 1 jezik: gumb Prevedi odpre neposredno
translate-picker-hint-menu = Izbranih { $count } jezikov: Prevedi odpre meni v tem vrstnem redu
translate-picker-hint-unsupported = Izbrana storitev ne podpira { $count } izbranih jezikov
translate-field-service = Storitev prevajanja
translate-field-source = Izvorni jezik
translate-source-auto = Samodejno zaznavanje
translate-field-targets = Ciljni jeziki
translate-add-custom = Dodaj storitev po meri
translate-custom-name-placeholder = Ime (npr. Kagi)
translate-custom-url-hint = Uporabite {"{text}"} (izbirno {"{from}"}, {"{to}"})
translate-err-missing-text = URL mora vsebovati označbo {"{text}"}.
translate-err-host-placeholder = Označbe ne smejo biti v domeni.
translate-err-limit = Dodate lahko največ 5 storitev prevajanja po meri.
translate-custom-no-target-hint = Storitev s stalnim ciljem: Prevedi se odpre neposredno.

# Clipboard History (Opt-in, RAM-only)
action-history = Zgodovina
settings-clipboard-off = Odložišče · Izklopljeno
settings-clipboard-on = Odložišče · { $count }
clipboard-title = Zgodovina odložišča
clipboard-enable = Omogoči zgodovino odložišča
clipboard-ram-note = Shranjeno le v RAM-u · nikoli na disku
clipboard-memory-label = Pomnilnik odložišča
clipboard-memory-off = Izklopljeno
clipboard-memory-budget = { $count } / { $limit } elementov ({ $pct }%)
clipboard-memory-live = Porabljeno: { $used } · Omejitev: { $max } ({ $per } / element)
clipboard-memory-system = Aplikacija (zasebni): { $app } · Sistemski RAM: { $avail } / { $total } prosto
clipboard-custom = Po meri
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = ur
clipboard-ttl-label = Čas hrambe
clipboard-ttl-session = Seja
clipboard-limit-label = Največje število vnosov
clipboard-types-label = Vrste vsebine za shranjevanje
clipboard-type-text = Navadno besedilo
clipboard-type-url = Povezave (URL)
clipboard-type-path = Poti do datotek / map
clipboard-type-email = E-poštni naslovi
clipboard-type-code = Koda / identifikator (slug)
clipboard-security-label = Varnost in zasebnost
clipboard-skip-sensitive = Preskoči gesla in ključe
clipboard-clear-lock = Počisti ob zaklepanju zaslona ali spanju
clipboard-pm-note = Vsebina upraviteljev gesel je vedno blokirana.
clipboard-clear-now = Počisti zgodovino
clipboard-reset = Privzeto
clipboard-age-now = zdaj
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } ur
toast-history-cleared = Zgodovina odložišča je počiščena.

theme-picker-title = Tema in prosojnost
theme-picker-opacity = Motnost
theme-picker-opacity-hint = Nižje vrednosti prikažejo več ozadja; 100 % uporabi polno površino.
theme-picker-default-tag = Privzeto
theme-picker-solid-tag = Polno
theme-picker-reset-opacity = Privzeto za temo
theme-picker-wallpaper-hint = Samodejno se prilagodi prevladujoči barvi ozadja namizja.
