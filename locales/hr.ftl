# Vellium Text Actions - Hrvatski (hr)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pauzirano)
tray-settings = Postavke
tray-enabled = Omogućeno
tray-about = O aplikaciji
tray-exit = Izlaz
toast-save-failed = Postavku nije bilo moguće spremiti.
toast-hotkey-conflict = Prečac Ctrl+Alt+Shift+Space već koristi druga aplikacija.
toast-startup-failed = Nije moguće ažurirati pokretanje sa sustavom Windows.
toast-replace-copied = Pretvoreni tekst kopiran je u međuspremnik. Pritisnite Ctrl+V za lijepljenje.
toast-replace-failed = Tekst nije bilo moguće zamijeniti ni kopirati.
toast-plain-copied = Obični tekst kopiran je u međuspremnik.
toast-plain-failed = Tekst nije bilo moguće kopirati u međuspremnik.
toast-lang-preflight-failed = Odabrani jezični paket nije moguće provjeriti. Zadržava se trenutni jezik.
toast-lang-restart-failed = Vellium Text Actions nije se mogao automatski ponovno pokrenuti. Vraćen je prethodni jezik.

# Toolbar & Radial Wheel Actions
action-cut = Izreži
action-copy = Kopiraj
action-copied = Kopirano
action-paste = Zalijepi
action-delete = Izbriši
action-search = Pretraži
action-translate = Prevedi
action-transform = Pretvori
action-more = Više

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Natrag
panel-prev = ‹ Prethodno
panel-next = Sljedeće ›
panel-copy-plain = Kopiraj obični tekst
panel-copy-plain-radial =
    Kopiraj
    obični tekst
panel-transform-more = Pretvori ›
panel-open-link = Otvori vezu
panel-open-link-radial =
    Otvori
    vezu
panel-translate-online = Prevedi (mrežno)
panel-settings = Postavke
panel-stats = { $words } { $words ->
    [one] riječ
    [few] riječi
   *[other] riječi
} · { $chars } { $chars ->
    [one] znak
    [few] znaka
   *[other] znakova
} · { $lines } { $lines ->
    [one] redak
    [few] retka
   *[other] redaka
}
panel-stats-radial =
    { $words } { $words ->
        [one] riječ
       *[other] riječi
    }
    { $chars } zn · { $lines } r

# Settings Window
settings-window-title = Vellium Text Actions · Postavke
settings-section-appearance = Izgled
settings-section-behavior = Ponašanje
settings-section-visible = Vidljive radnje
settings-section-preview = Pregled
settings-auto-saved = Sprema se automatski
settings-backdrop = Pozadina
settings-field-theme = Tema
settings-field-language = Jezik
settings-field-layout = Raspored
settings-field-content = Sadržaj gumba
settings-field-size = Veličina
settings-field-search = Tražilica
settings-field-translation = Usluga i jezik prevođenja
settings-field-transform = Gumb Pretvori
settings-theme-wallpaper = Pozadina
settings-theme-glass = Staklo
settings-theme-light-glass = Svijetlo staklo
settings-theme-mono = Monokrom
settings-theme-ocean = Ocean
settings-theme-forest = Šuma
settings-theme-sunset = Zalazak
settings-theme-rose = Ruža
settings-theme-violet = Ljubičasta
settings-theme-amoled = AMOLED Crna
settings-theme-white = Čista Bijela
settings-theme-gray = Tamnosiva
settings-theme-smoked-glass = Dimljeno staklo
settings-theme-midnight = Ponoć
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Vodoravno
settings-layout-vertical-list = Okomito (popis)
settings-layout-vertical-stack = Okomito (stupac)
settings-layout-radial = Kružno
settings-content-both = Ikona i tekst
settings-content-icon = Samo ikona
settings-content-label = Samo tekst
settings-size-xs = Vrlo malo
settings-size-sm = Malo
settings-size-md = Normalno
settings-size-lg = Veliko
settings-size-xl = Vrlo veliko
settings-transform-none = Nijedna (0) · Prilagodi
settings-transform-all = Sve ({ $total }) · Prilagodi
settings-transform-selected = Odabrano { $count } · { $first }
settings-enabled = Omogućeno
settings-startup = Pokreni sa sustavom Windows
settings-restore = Vrati zadano
settings-about = O aplikaciji
settings-exit = Izlaz

# Global Language Picker & Continents
lang-picker-title = Jezik
lang-picker-heading = Globalni jezik ({ $total })
lang-picker-restart-note = Promjena jezika automatski ponovno pokreće aplikaciju i učitava samo odabrani jezik.
lang-picker-system = Sustav (Automatski)
lang-picker-system-detected = Sustav · { $name }
lang-picker-close = Zatvori
lang-picker-rtl-badge = RTL
continent-all = Sve
continent-europe = Europa
continent-americas = Amerika
continent-asia = Azija
continent-africa = Afrika
continent-oceania = Oceanija

# Transform Picker Dialog
picker-title = Mogućnosti pretvorbe
picker-heading = Pretvori ({ $count }/{ $total })
picker-select-all = Odaberi sve
picker-deselect-all = Poništi odabir
picker-reset-order = Vrati redoslijed
picker-hint-empty = Odaberite najmanje 1 opciju · 1: izravno · 2+: izbornik
picker-hint-default = 1 pokreće izravno · 2+ otvara izbornik · Alt+↑↓ redoslijed
picker-done = Gotovo

# Text Transforms
transform-upper = VELIKA SLOVA
transform-lower = mala slova
transform-title = Početna Velika Slova
transform-sentence = Veliko početno slovo rečenice
transform-swap = Zamijeni velika/mala slova
transform-trim = Ukloni rubne razmake
transform-collapse = Sažmi ponovljene razmake
transform-remove-blank-lines = Ukloni prazne retke
transform-remove-breaks = Ukloni prijelome redaka
transform-join-lines = Spoji retke
transform-unique-lines = Ukloni dvostruke retke
transform-sort-lines = Sortiraj retke
transform-reverse-lines = Obrni redoslijed redaka
transform-normalize = Normaliziraj Unicode (NFC)
transform-url-encode = Kodiraj URL
transform-url-decode = Dekodiraj URL
transform-html-escape = Escapiraj HTML
transform-html-unescape = Odescapiraj HTML
transform-base64-encode = Kodiraj Base64
transform-base64-decode = Dekodiraj Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · O aplikaciji i pravno
about-heading = O aplikaciji i pravne obavijesti
about-subtitle = Službeni korporativni identitet, pravne poveznice i predanost sigurnosti podataka tvrtke Vellium Teknoloji Anonim Şirketi
about-entity = Pravna osoba
about-website = Službena web stranica
about-github = Službeni GitHub
about-channel = Kanal distribucije
about-sponsor = Podrži projekt
about-msix-publisher = Izdavač Windows MSIX
about-version = Verzija aplikacije
about-copy = Kopiraj
about-copied = Kopirano
about-privacy-title = Privatnost i lokalna sigurnost
about-privacy-body = Aplikacija radi lokalno i izvan mreže prema zadanim postavkama. Nema pozadinskog mrežnog prometa, telemetrije, snimanja tipki ni snimki zaslona. Opcionalna RAM povijest međuspremnika je isključena prema zadanim postavkama i nikad ne piše na disk. Polja za lozinke automatski skrivaju alatnu traku.
about-store-source-title = Microsoft Store i pravni izvor
about-store-source-link = Podaci o tvrtki (Službeno) →
about-contacts-title = Službene korporativne kontakt adrese
about-contact-0 = Opći korporativni kontakt i partnerstva
about-contact-1 = Korisnička podrška i pomoć
about-contact-2 = Politika privatnosti, KVKK i GDPR zahtjevi
about-contact-3 = Uvjeti korištenja, EULA, autorska prava i žigovi
about-contact-4 = Sigurnosna politika i prijava ranjivosti
about-contact-5 = Naplata, plaćanja i pretplate
about-legal-title = Aktivni pravni dokumenti (vellium.dev)
about-legal-0 = Pravni centar
about-legal-1 = Podaci o tvrtki
about-legal-2 = Politika privatnosti
about-legal-3 = Uvjeti usluge (EULA)
about-legal-4 = Politika podrške
about-legal-5 = Sigurnosni pristup
about-legal-6 = Prijava ranjivosti
about-legal-7 = KVKK obavijest o privatnosti
about-legal-8 = Politika kolačića
about-legal-9 = Prihvatljiva uporaba
about-legal-10 = Obavijest o uporabi AI-ja
about-legal-11 = Politika zaštitnih znakova
about-legal-12 = Zahtjevi za osobne podatke
about-legal-13 = Pravni centar proizvoda
about-legal-14 = Kontakt
about-social-title = Službene društvene mreže i zajednica
about-msrefs-title = Službeni Microsoft referentni resursi
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Licence otvorenog koda trećih strana
about-licenses-subtitle = Stvarne Rust ovisnosti i obavijesti o licencama korištene u ovoj aplikaciji
about-third-party-notice = Obavijest treće strane

# Setup & Uninstall (640x420)
installer-setup-title = Instalacija Vellium Text Actions
installer-uninstall-title = Deinstaliraj Vellium Text Actions
installer-welcome-install = Instalacijski program instalirat će Vellium Text Actions { $ver } na ovo računalo.
installer-welcome-upgrade = Instalacijski program ažurirat će Vellium Text Actions s verzije { $old } na { $ver }.
installer-cta-install = Instaliraj
installer-cta-update = Ažuriraj
installer-options-btn = Mogućnosti
installer-hide-btn = Sakrij
installer-footer-caption = 100% lokalno izvođenje · Nula telemetrije i potpuna privatnost.
installer-language-label = Jezik
installer-dir-label = Mapa instalacije
installer-browse-btn = Promijeni...
installer-opt-desktop = Stvori prečac na radnoj površini
installer-opt-start-menu = Stvori prečac u izborniku Start
installer-opt-autostart = Pokreni Vellium Text Actions pri prijavi
installer-options-hint = Ove postavke možete kasnije promijeniti u Postavkama aplikacije.
installer-disk-space = Vellium Text Actions zahtijeva oko { $mb } MB prostora na disku.
installer-installing-title = Instaliranje Vellium Text Actions...
installer-updating-title = Ažuriranje Vellium Text Actions...
installer-uninstalling-title = Uklanjanje Vellium Text Actions...
installer-stage-validate = Provjera odredišne mape...
installer-stage-stop = Zatvaranje pokrenute instance aplikacije...
installer-stage-copy = Kopiranje datoteka aplikacije...
installer-stage-shortcuts = Stvaranje prečaca i Windows registracije...
installer-stage-finalize = Dovršavanje instalacije...
installer-stage-remove-shortcuts = Uklanjanje prečaca i Windows registracije...
installer-stage-remove-files = Čišćenje datoteka aplikacije...
installer-done-title = Vellium Text Actions je spreman
installer-done-desc = Instalacija je dovršena. Označite bilo koji tekst kako biste odmah koristili plutajuću traku.
installer-close-btn = Zatvori
installer-launch-btn = Pokreni Vellium Text Actions
installer-uninstall-heading = Deinstaliraj Vellium Text Actions
installer-uninstall-desc = Ovo će ukloniti Vellium Text Actions { $ver } te prečace s radne površine i izbornika Start.
installer-uninstall-data-label = Izbriši i spremljene postavke i preference aplikacije
installer-uninstall-data-hint = Spremljeno u HKCU\Software\Vellium\Vellium Text Actions. Zadržite ih ako planirate ponovnu instalaciju.
installer-cancel-btn = Odustani
installer-uninstall-btn = Deinstaliraj
installer-uninstalled-title = Vellium Text Actions je uklonjen
installer-uninstalled-kept-desc = Aplikacija je uklonjena. Vaše postavke sačuvane su za buduću instalaciju.
installer-uninstalled-deleted-desc = Aplikacija i sve lokalne postavke uklonjene su s ovog računala.
installer-failed-install-title = Instalacija nije dovršena
installer-failed-uninstall-title = Deinstalacija nije dovršena
installer-copy-details-btn = Kopiraj pojedinosti
installer-copied-btn = Kopirano
installer-err-dir-access = Nije moguće stvoriti ili pisati u odredišnu mapu. Odaberite drugu mapu i pokušajte ponovno.
installer-err-copy-files = Nije moguće kopirati datoteke aplikacije. Zatvorite Vellium Text Actions ako radi i pokušajte ponovno.
installer-err-shortcuts = Nije moguće ažurirati prečace ili Windows registraciju. Promjene su poništene.
installer-err-remove-files = Nije moguće ukloniti datoteke aplikacije. Datoteka je možda u uporabi ili je pristup odbijen.
installer-err-generic-install = Instalaciju nije moguće dovršiti zbog pogreške sustava.
installer-err-details-prefix = Pojedinosti:
installer-val-empty = Mapa instalacije ne može biti prazna.
installer-val-control = Mapa instalacije ne može sadržavati kontrolne znakove.
installer-val-absolute = Mapa instalacije mora biti apsolutni put.
installer-val-local-drive = Mapa instalacije mora biti na lokalnom pogonu (npr. C:\...).
installer-val-relative = Mapa instalacije ne može sadržavati relativne segmente (. ili ..).
installer-val-trailing = Nazivi mapa ne mogu završavati točkom ili razmakom.
installer-val-illegal-chars = Mapa instalacije sadrži nevažeće znakove putova sustava Windows.
installer-val-reserved-device = Mapa instalacije ne može sadržavati rezervirane nazive uređaja sustava Windows.
installer-val-system-dir = Sistemske mape ne mogu se koristiti kao odredište instalacije.
installer-val-subfolder = Odaberite posebnu podmapu aplikacije umjesto korijena pogona.
installer-val-reparse = Odredište instalacije ne smije prolaziti kroz simboličku vezu ili spojnicu direktorija.

# Accent Color & Customizable More Menu
toast-appended-copied = Odabrani tekst dodan je u međuspremnik.
panel-append-clipboard = Dodaj u međuspremnik
panel-append-clipboard-radial =
    Dodaj u
    međuspr.
panel-send-email = Pošalji e-poštu
panel-send-email-radial =
    Pošalji
    e-poštu
panel-wrap-quotes = Stavi u navodnike
panel-wrap-quotes-radial =
    Stavi u
    navodnike
panel-wrap-code = Stavi u kôd
panel-wrap-code-radial =
    Stavi u
    kôd
settings-field-accent = Boja naglaska
settings-field-more = Gumb Više
accent-system = Zadano sustava
settings-more-none = Ništa (0) · Prilagodi
settings-more-all = Sve ({ $total }) · Prilagodi
settings-more-selected = Odabrano { $count } · { $first }
accent-picker-title = Boja naglaska
accent-picker-heading = Boja naglaska
accent-picker-system = Boja sustava
accent-picker-apply = Primijeni
accent-picker-hint = Unesite #RRGGBB kôd ili odaberite iz palete
accent-picker-invalid = Neispravan kôd boje · Primjer: #0078D4
accent-picker-status-system = Koristi se sistemska boja sustava Windows
more-picker-title = Mogućnosti gumba Više
more-picker-heading = Više ({ $count }/{ $total })
more-picker-smart-badge = Pametno
more-picker-smart-tip-calc = Prikazuje se samo kad je odabran matematički izraz (npr. 125 * 4).
more-picker-smart-tip-link = Prikazuje se samo kad je odabrana poveznica http:// ili https://.
more-picker-smart-tip-email = Prikazuje se samo kad je odabrana valjana adresa e-pošte.
more-picker-hint-empty = Odaberite barem 1 opciju za prikaz izbornika
more-picker-hint-default = Pametne stavke pojavljuju se samo uz odgovarajući tekst · Alt+↑↓ redoslijed
more-item-quick-calc = Brzi izračun (= rezultat)
more-item-transform = Izbornik Pretvori
more-item-stats = Broj riječi i znakova

# Search & Translation Pickers
settings-search-none = Ništa (0) · Prilagodi
settings-search-selected = Odabrano { $count } · { $first }
settings-translate-none = Bez jezika
settings-translate-selected = { $provider } · { $count } jezika
search-picker-title = Vellium Text Actions · Tražilica
search-picker-heading = Tražilice
search-picker-custom-heading = Dodaj prilagođenu tražilicu
search-picker-name-placeholder = Naziv (npr. MDN)
search-picker-url-hint = Koristite {"{query}"} u URL-u
search-picker-add = Dodaj
search-picker-https-note = Prihvaćaju se samo HTTPS adrese.
search-picker-err-name = Unesite valjan naziv (do 40 znakova).
search-picker-err-https = Adresa mora započeti s https://.
search-picker-err-placeholder = URL mora sadržavati {"{query}"}.
search-picker-err-url = Unesite valjanu HTTPS domenu i URL.
search-picker-err-limit = Može se dodati najviše 5 prilagođenih tražilica.
search-picker-hint-none = Ništa nije odabrano: gumb Traži je onemogućen
search-picker-hint-direct = Odabrana 1: gumb Traži otvara izravno
search-picker-hint-menu = Odabrano { $count }: gumb Traži otvara izbornik ovim redoslijedom
translate-picker-title = Vellium Text Actions · Prijevod
translate-picker-heading = Usluga prevođenja i jezici
translate-picker-selected-tab = Odabrano
translate-target-auto = Jezik aplikacije (Automatski)
translate-picker-unsupported = Nije podržano
translate-picker-hint-none = Nije odabran jezik: gumb Prevedi je onemogućen
translate-picker-hint-direct = Odabran 1 jezik: gumb Prevedi otvara izravno
translate-picker-hint-menu = Odabrano { $count } jezika: gumb Prevedi otvara izbornik ovim redoslijedom
translate-picker-hint-unsupported = Odabrana usluga ne podržava { $count } odabranih jezika
translate-field-service = Usluga prevođenja
translate-field-source = Izvorni jezik
translate-source-auto = Automatsko prepoznavanje
translate-field-targets = Ciljni jezici
translate-add-custom = Dodaj prilagođenu uslugu
translate-custom-name-placeholder = Naziv (npr. Kagi)
translate-custom-url-hint = Koristite {"{text}"} (neobavezno {"{from}"}, {"{to}"})
translate-err-missing-text = URL mora sadržavati oznaku {"{text}"}.
translate-err-host-placeholder = Oznake se ne smiju nalaziti u domeni.
translate-err-limit = Može se dodati najviše 5 prilagođenih usluga prevođenja.
translate-custom-no-target-hint = Prilagođena usluga sa stalnim ciljem: Prevedi se otvara izravno.

# Clipboard History (Opt-in, RAM-only)
action-history = Povijest
settings-clipboard-off = Međuspremnik · Isklj.
settings-clipboard-on = Međuspremnik · { $count }
clipboard-title = Povijest međuspremnika
clipboard-enable = Omogući povijest međuspremnika
clipboard-ram-note = Pohranjeno samo u RAM-u · nikad na disku
clipboard-memory-label = Memorija međuspremnika
clipboard-memory-off = Isključeno
clipboard-memory-budget = { $count } / { $limit } stavki ({ $pct }%)
clipboard-memory-live = Zauzeto: { $used } · Ograničenje: { $max } ({ $per } / stavka)
clipboard-memory-system = Aplikacija (privatno): { $app } · RAM sustava: { $avail } / { $total } slobodno
clipboard-custom = Prilagođeno
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = sat
clipboard-ttl-label = Trajanje zadržavanja
clipboard-ttl-session = Sesija
clipboard-limit-label = Maksimalno stavki
clipboard-types-label = Vrste sadržaja za spremanje
clipboard-type-text = Običan tekst
clipboard-type-url = Veze (URL)
clipboard-type-path = Putanje datoteka / mapa
clipboard-type-email = Adrese e-pošte
clipboard-type-code = Kôd / identifikator (slug)
clipboard-security-label = Sigurnost i privatnost
clipboard-skip-sensitive = Preskoči lozinke i ključeve
clipboard-clear-lock = Očisti pri zaključavanju zaslona ili spavanju
clipboard-pm-note = Sadržaj zaštićen upraviteljima lozinki uvijek je blokiran.
clipboard-clear-now = Očisti povijest
clipboard-reset = Zadano
clipboard-age-now = sada
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } sat
toast-history-cleared = Povijest međuspremnika je očišćena.

theme-picker-title = Tema i prozirnost
theme-picker-opacity = Neprozirnost
theme-picker-opacity-hint = Niže vrijednosti pokazuju više pozadine; 100 % koristi punu površinu.
theme-picker-default-tag = Zadano
theme-picker-solid-tag = Puno
theme-picker-reset-opacity = Zadano za temu
theme-picker-wallpaper-hint = Automatski se prilagođava prevladavajućoj boji pozadine radne površine.
