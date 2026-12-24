# Vellium Text Actions - Slovenčina (sk)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pozastavené)
tray-settings = Nastavenia
tray-enabled = Povolené
tray-about = O aplikácii
tray-exit = Ukončiť
toast-save-failed = Nastavenie sa nepodarilo uložiť.
toast-hotkey-conflict = Skratku Ctrl+Alt+Shift+Space už používa iná aplikácia.
toast-startup-failed = Nepodarilo sa aktualizovať spustenie s Windows.
toast-replace-copied = Prevedený text bol skopírovaný do schránky. Vložte ho pomocou Ctrl+V.
toast-replace-failed = Text sa nepodarilo nahradiť ani skopírovať.
toast-plain-copied = Čistý text bol skopírovaný do schránky.
toast-plain-failed = Text sa nepodarilo skopírovať do schránky.
toast-lang-preflight-failed = Vybraný jazykový balík sa nepodarilo overiť. Ponecháva sa aktuálny jazyk.
toast-lang-restart-failed = Vellium Text Actions sa nepodarilo automaticky reštartovať. Obnovil sa predchádzajúci jazyk.

# Toolbar & Radial Wheel Actions
action-cut = Vystrihnúť
action-copy = Kopírovať
action-copied = Skopírované
action-paste = Prilepiť
action-delete = Odstrániť
action-search = Hľadať
action-translate = Preložiť
action-transform = Previesť
action-more = Viac

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Späť
panel-prev = ‹ Predchádzajúce
panel-next = Ďalšie ›
panel-copy-plain = Kopírovať čistý text
panel-copy-plain-radial =
    Kopírovať
    čistý text
panel-transform-more = Previesť ›
panel-open-link = Otvoriť odkaz
panel-open-link-radial =
    Otvoriť
    odkaz
panel-translate-online = Preložiť (online)
panel-settings = Nastavenia
panel-stats = { $words } { $words ->
    [one] slovo
    [few] slová
   *[other] slov
} · { $chars } { $chars ->
    [one] znak
    [few] znaky
   *[other] znakov
} · { $lines } { $lines ->
    [one] riadok
    [few] riadky
   *[other] riadkov
}
panel-stats-radial =
    { $words } { $words ->
        [one] slovo
        [few] slová
       *[other] slov
    }
    { $chars } zn · { $lines } r

# Settings Window
settings-window-title = Vellium Text Actions · Nastavenia
settings-section-appearance = Vzhľad
settings-section-behavior = Správanie
settings-section-visible = Viditeľné akcie
settings-section-preview = Náhľad
settings-auto-saved = Ukladá sa automaticky
settings-backdrop = Pozadie
settings-field-theme = Motív
settings-field-language = Jazyk
settings-field-layout = Rozloženie
settings-field-content = Obsah tlačidla
settings-field-size = Veľkosť
settings-field-search = Vyhľadávač
settings-field-translation = Prekladová služba a jazyk
settings-field-transform = Tlačidlo Previesť
settings-theme-wallpaper = Tapeta
settings-theme-glass = Sklo
settings-theme-light-glass = Svetlé sklo
settings-theme-mono = Monochróm
settings-theme-ocean = Oceán
settings-theme-forest = Les
settings-theme-sunset = Západ slnka
settings-theme-rose = Ruža
settings-theme-violet = Fialová
settings-theme-amoled = AMOLED Čierna
settings-theme-white = Čistá Biela
settings-theme-gray = Tmavosivá
settings-theme-smoked-glass = Dymové sklo
settings-theme-midnight = Polnoc
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Vodorovné
settings-layout-vertical-list = Zvislé (zoznam)
settings-layout-vertical-stack = Zvislé (stĺpec)
settings-layout-radial = Kruhové
settings-content-both = Ikona a text
settings-content-icon = Len ikona
settings-content-label = Len text
settings-size-xs = Veľmi malá
settings-size-sm = Malá
settings-size-md = Normálna
settings-size-lg = Veľká
settings-size-xl = Veľmi veľká
settings-transform-none = Žiadna (0) · Prispôsobiť
settings-transform-all = Všetky ({ $total }) · Prispôsobiť
settings-transform-selected = Vybraté { $count } · { $first }
settings-enabled = Povolené
settings-startup = Spustiť s Windows
settings-restore = Obnoviť predvolené
settings-about = O aplikácii
settings-exit = Ukončiť

# Global Language Picker & Continents
lang-picker-title = Jazyk
lang-picker-heading = Globálny jazyk ({ $total })
lang-picker-restart-note = Zmena jazyka automaticky reštartuje aplikáciu a načíta iba vybraný jazyk.
lang-picker-system = Systém (Automaticky)
lang-picker-system-detected = Systém · { $name }
lang-picker-close = Zavrieť
lang-picker-rtl-badge = RTL
continent-all = Všetky
continent-europe = Európa
continent-americas = Amerika
continent-asia = Ázia
continent-africa = Afrika
continent-oceania = Oceánia

# Transform Picker Dialog
picker-title = Možnosti prevodu
picker-heading = Previesť ({ $count }/{ $total })
picker-select-all = Vybrať všetko
picker-deselect-all = Zrušiť výber
picker-reset-order = Obnoviť poradie
picker-hint-empty = Vyberte aspoň 1 možnosť · 1: priamo · 2+: ponuka
picker-hint-default = 1 spustí priamo · 2+ otvorí ponuku · Alt+↑↓ zmena poradia
picker-done = Hotovo

# Text Transforms
transform-upper = VEĽKÉ PÍSMENÁ
transform-lower = malé písmená
transform-title = Začiatočné Veľké Písmená
transform-sentence = Veľké písmeno na začiatku vety
transform-swap = Prehodiť veľkosť písmen
transform-trim = Odstrániť okrajové medzery
transform-collapse = Zlúčiť opakované medzery
transform-remove-blank-lines = Odstrániť prázdne riadky
transform-remove-breaks = Odstrániť zalomenia riadkov
transform-join-lines = Spojiť riadky
transform-unique-lines = Odstrániť duplicitné riadky
transform-sort-lines = Zoradiť riadky
transform-reverse-lines = Obrátiť poradie riadkov
transform-normalize = Normalizovať Unicode (NFC)
transform-url-encode = Kódovať URL
transform-url-decode = Dekódovať URL
transform-html-escape = Escapovať HTML
transform-html-unescape = Odescapovať HTML
transform-base64-encode = Kódovať Base64
transform-base64-decode = Dekódovať Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · O aplikácii a právne údaje
about-heading = O aplikácii a právne informácie
about-subtitle = Oficiálna firemná identita, právne odkazy a záväzok bezpečnosti údajov spoločnosti Vellium Teknoloji Anonim Şirketi
about-entity = Právnická osoba
about-website = Oficiálna webstránka
about-github = Oficiálny GitHub
about-channel = Distribučný kanál
about-sponsor = Podporiť projekt
about-msix-publisher = Vydavateľ Windows MSIX
about-version = Verzia aplikácie
about-copy = Kopírovať
about-copied = Skopírované
about-privacy-title = Súkromie a lokálna bezpečnosť
about-privacy-body = Aplikácia beží lokálne a predvolene offline. Žiadna sieťová prevádzka na pozadí, telemetria, záznam klávesov ani snímky obrazovky. Voliteľná história schránky v RAM je predvolene vypnutá a nikdy nezapisuje na disk. Polia hesiel lištu automaticky skryjú. Hľadanie a preklad sa otvoria až po kliknutí.
about-store-source-title = Microsoft Store a právny zdroj
about-store-source-link = Informácie o spoločnosti (Oficiálne) →
about-contacts-title = Oficiálne firemné kontaktné adresy
about-contact-0 = Všeobecný firemný kontakt a partnerstvá
about-contact-1 = Používateľská podpora a pomoc
about-contact-2 = Zásady ochrany súkromia, žiadosti KVKK a GDPR
about-contact-3 = Podmienky používania, EULA, autorské práva a ochranné známky
about-contact-4 = Zásady bezpečnosti a hlásenie zraniteľností
about-contact-5 = Fakturácia, platby a predplatné
about-legal-title = Aktuálne právne dokumenty (vellium.dev)
about-legal-0 = Právne centrum
about-legal-1 = Informácie o spoločnosti
about-legal-2 = Zásady ochrany súkromia
about-legal-3 = Podmienky služby (EULA)
about-legal-4 = Zásady podpory
about-legal-5 = Bezpečnostný prístup
about-legal-6 = Hlásenie zraniteľností
about-legal-7 = Oznámenie o súkromí KVKK
about-legal-8 = Zásady súborov cookie
about-legal-9 = Prijateľné používanie
about-legal-10 = Oznámenie o používaní AI
about-legal-11 = Zásady ochranných známok
about-legal-12 = Žiadosti o osobné údaje
about-legal-13 = Právne centrum produktu
about-legal-14 = Kontakt
about-social-title = Oficiálne sociálne siete a komunita
about-msrefs-title = Oficiálne referenčné zdroje Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Licencie open source tretích strán
about-licenses-subtitle = Skutočné Rust závislosti a licenčné oznámenia použité v tejto aplikácii
about-third-party-notice = Oznámenie tretej strany

# Setup & Uninstall (640x420)
installer-setup-title = Inštalácia Vellium Text Actions
installer-uninstall-title = Odinštalovať Vellium Text Actions
installer-welcome-install = Sprievodca nainštaluje Vellium Text Actions { $ver } na tento počítač.
installer-welcome-upgrade = Sprievodca aktualizuje Vellium Text Actions z verzie { $old } na { $ver }.
installer-cta-install = Inštalovať
installer-cta-update = Aktualizovať
installer-options-btn = Možnosti
installer-hide-btn = Skryť
installer-footer-caption = 100% lokálny beh · Nulová telemetria a úplné súkromie.
installer-language-label = Jazyk
installer-dir-label = Inštalačný priečinok
installer-browse-btn = Zmeniť...
installer-opt-desktop = Vytvoriť odkaz na ploche
installer-opt-start-menu = Vytvoriť odkaz v ponuke Štart
installer-opt-autostart = Spustiť Vellium Text Actions po prihlásení
installer-options-hint = Tieto nastavenia môžete neskôr zmeniť v Nastaveniach aplikácie.
installer-disk-space = Vellium Text Actions vyžaduje približne { $mb } MB miesta na disku.
installer-installing-title = Inštaluje sa Vellium Text Actions...
installer-updating-title = Aktualizuje sa Vellium Text Actions...
installer-uninstalling-title = Odstraňuje sa Vellium Text Actions...
installer-stage-validate = Overuje sa cieľový priečinok...
installer-stage-stop = Zatvára sa spustená inštancia aplikácie...
installer-stage-copy = Kopírujú sa súbory aplikácie...
installer-stage-shortcuts = Vytvárajú sa odkazy a registrácia vo Windows...
installer-stage-finalize = Dokončuje sa inštalácia...
installer-stage-remove-shortcuts = Odstraňujú sa odkazy a registrácia vo Windows...
installer-stage-remove-files = Čistia sa súbory aplikácie...
installer-done-title = Vellium Text Actions je pripravený
installer-done-desc = Inštalácia je dokončená. Označte ľubovoľný text a ihneď použite plávajúci panel.
installer-close-btn = Zavrieť
installer-launch-btn = Spustiť Vellium Text Actions
installer-uninstall-heading = Odinštalovať Vellium Text Actions
installer-uninstall-desc = Týmto odstránite Vellium Text Actions { $ver } a odkazy z plochy a ponuky Štart.
installer-uninstall-data-label = Odstrániť aj uložené predvoľby a nastavenia aplikácie
installer-uninstall-data-hint = Uložené v HKCU\Software\Vellium\Vellium Text Actions. Ponechajte ich pri neskoršej reinštalácii.
installer-cancel-btn = Zrušiť
installer-uninstall-btn = Odinštalovať
installer-uninstalled-title = Vellium Text Actions bol odstránený
installer-uninstalled-kept-desc = Aplikácia bola odstránená. Vaše nastavenia zostali zachované pre budúcu inštaláciu.
installer-uninstalled-deleted-desc = Aplikácia a všetky vaše lokálne nastavenia boli odstránené z tohto počítača.
installer-failed-install-title = Inštalácia sa nedokončila
installer-failed-uninstall-title = Odinštalácia sa nedokončila
installer-copy-details-btn = Kopírovať podrobnosti
installer-copied-btn = Skopírované
installer-err-dir-access = Cieľový priečinok nemožno vytvoriť alebo doň zapisovať. Vyberte iný priečinok a skúste to znova.
installer-err-copy-files = Súbory aplikácie sa nepodarilo skopírovať. Zavrite spustený Vellium Text Actions a skúste to znova.
installer-err-shortcuts = Odkazy alebo registráciu Windows sa nepodarilo aktualizovať. Zmeny boli vrátené späť.
installer-err-remove-files = Súbory aplikácie sa nepodarilo odstrániť. Súbor môže byť používaný alebo bol prístup odmietnutý.
installer-err-generic-install = Inštaláciu nebolo možné dokončiť z dôvodu systémovej chyby.
installer-err-details-prefix = Podrobnosti:
installer-val-empty = Inštalačný priečinok nemôže byť prázdny.
installer-val-control = Inštalačný priečinok nesmie obsahovať riadiace znaky.
installer-val-absolute = Inštalačný priečinok musí byť absolútna cesta.
installer-val-local-drive = Inštalačný priečinok musí byť na lokálnom disku (napr. C:\...).
installer-val-relative = Inštalačný priečinok nesmie obsahovať relatívne segmenty (. alebo ..).
installer-val-trailing = Názvy priečinkov nesmú končiť bodkou ani medzerou.
installer-val-illegal-chars = Inštalačný priečinok obsahuje nepovolené znaky ciest Windows.
installer-val-reserved-device = Inštalačný priečinok nesmie obsahovať vyhradené názvy zariadení Windows.
installer-val-system-dir = Systémové priečinky nemožno použiť ako cieľ inštalácie.
installer-val-subfolder = Namiesto koreňového priečinka disku vyberte vyhradený podpriečinok aplikácie.
installer-val-reparse = Cieľ inštalácie nesmie prechádzať cez symbolický odkaz alebo prepojenie priečinkov.

# Accent Color & Customizable More Menu
toast-appended-copied = Vybraný text bol pridaný do schránky.
panel-append-clipboard = Pridať do schránky
panel-append-clipboard-radial =
    Pridať do
    schránky
panel-send-email = Odoslať e-mail
panel-send-email-radial =
    Odoslať
    e-mail
panel-wrap-quotes = Ohraničiť úvodzovkami
panel-wrap-quotes-radial =
    Ohraničiť
    úvodzov.
panel-wrap-code = Ohraničiť ako kód
panel-wrap-code-radial =
    Ohraničiť
    ako kód
settings-field-accent = Farba zvýraznenia
settings-field-more = Tlačidlo Viac
accent-system = Predvolená systémová
settings-more-none = Žiadne (0) · Prispôsobiť
settings-more-all = Všetky ({ $total }) · Prispôsobiť
settings-more-selected = Vybrané { $count } · { $first }
accent-picker-title = Farba zvýraznenia
accent-picker-heading = Farba zvýraznenia
accent-picker-system = Farba systému
accent-picker-apply = Použiť
accent-picker-hint = Zadajte kód #RRGGBB alebo vyberte z palety
accent-picker-invalid = Neplatný kód farby · Príklad: #0078D4
accent-picker-status-system = Používa sa systémová farba Windows
more-picker-title = Možnosti tlačidla Viac
more-picker-heading = Viac ({ $count }/{ $total })
more-picker-smart-badge = Chytré
more-picker-smart-tip-calc = Zobrazí sa iba pri výbere matematického výrazu (napr. 125 * 4).
more-picker-smart-tip-link = Zobrazí sa iba pri výbere odkazu http:// alebo https://.
more-picker-smart-tip-email = Zobrazí sa iba pri výbere platnej e-mailovej adresy.
more-picker-hint-empty = Vyberte aspoň 1 možnosť na zobrazenie ponuky
more-picker-hint-default = Chytré položky sa zobrazia len pri zhodnom texte · Alt+↑↓ poradie
more-item-quick-calc = Rýchly výpočet (= výsledok)
more-item-transform = Ponuka Previesť
more-item-stats = Počet slov a znakov

# Search & Translation Pickers
settings-search-none = Žiadny (0) · Upraviť
settings-search-selected = Vybrané { $count } · { $first }
settings-translate-none = Bez jazyka
settings-translate-selected = { $provider } · { $count } jazykov
search-picker-title = Vellium Text Actions · Vyhľadávač
search-picker-heading = Vyhľadávače
search-picker-custom-heading = Pridať vlastný vyhľadávač
search-picker-name-placeholder = Názov (napr. MDN)
search-picker-url-hint = Použite {"{query}"} v adrese URL
search-picker-add = Pridať
search-picker-https-note = Povolené sú iba adresy HTTPS.
search-picker-err-name = Zadajte platný názov (najviac 40 znakov).
search-picker-err-https = Adresa musí začínať reťazcom https://.
search-picker-err-placeholder = Adresa URL musí obsahovať {"{query}"}.
search-picker-err-url = Zadajte platnú doménu a adresu HTTPS.
search-picker-err-limit = Možno pridať najviac 5 vlastných vyhľadávačov.
search-picker-hint-none = Nič nie je vybrané: tlačidlo Hľadať je neaktívne
search-picker-hint-direct = Vybraný 1: tlačidlo Hľadať otvorí priamo
search-picker-hint-menu = Vybrané { $count }: Hľadať otvorí ponuku v tomto poradí
translate-picker-title = Vellium Text Actions · Preklad
translate-picker-heading = Prekladová služba a jazyky
translate-picker-selected-tab = Vybrané
translate-target-auto = Jazyk aplikácie (Automaticky)
translate-picker-unsupported = Nepodporované
translate-picker-hint-none = Nie je vybraný jazyk: tlačidlo Preložiť je neaktívne
translate-picker-hint-direct = Vybraný 1 jazyk: tlačidlo Preložiť otvorí priamo
translate-picker-hint-menu = Vybraných { $count } jazykov: Preložiť otvorí ponuku v tomto poradí
translate-picker-hint-unsupported = Vybraná služba nepodporuje { $count } vybraných jazykov
translate-field-service = Prekladová služba
translate-field-source = Zdrojový jazyk
translate-source-auto = Rozpoznať automaticky
translate-field-targets = Cieľové jazyky
translate-add-custom = Pridať vlastnú službu
translate-custom-name-placeholder = Názov (napr. Kagi)
translate-custom-url-hint = Použite {"{text}"} (voliteľne {"{from}"}, {"{to}"})
translate-err-missing-text = Adresa URL musí obsahovať zástupný znak {"{text}"}.
translate-err-host-placeholder = Zástupné znaky nesmú byť v doméne.
translate-err-limit = Možno pridať najviac 5 vlastných prekladových služieb.
translate-custom-no-target-hint = Vlastná služba s pevným cieľom: Preklad sa otvorí priamo.

# Clipboard History (Opt-in, RAM-only)
action-history = História
settings-clipboard-off = Schránka · Vypnuté
settings-clipboard-on = Schránka · { $count }
clipboard-title = História schránky
clipboard-enable = Povoliť históriu schránky
clipboard-ram-note = Uložené iba v RAM · nikdy na disku
clipboard-memory-label = Pamäť schránky
clipboard-memory-off = Vypnuté
clipboard-memory-budget = { $count } / { $limit } položiek ({ $pct }%)
clipboard-memory-live = Využité: { $used } · Limit: { $max } ({ $per } / položka)
clipboard-memory-system = Aplikácia (privátna): { $app } · Systémová RAM: { $avail } / { $total } voľná
clipboard-custom = Vlastné
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = hod
clipboard-ttl-label = Doba uchovania
clipboard-ttl-session = Relácia
clipboard-limit-label = Maximum položiek
clipboard-types-label = Typy ukladaného obsahu
clipboard-type-text = Čistý text
clipboard-type-url = Odkazy (URL)
clipboard-type-path = Cesty k súborom / priečinkom
clipboard-type-email = E-mailové adresy
clipboard-type-code = Kód / identifikátor (slug)
clipboard-security-label = Bezpečnosť a súkromie
clipboard-skip-sensitive = Preskočiť heslá a kľúče
clipboard-clear-lock = Vymazať pri zamknutí obrazovky alebo spánku
clipboard-pm-note = Obsah chránený správcami hesiel je vždy blokovaný.
clipboard-clear-now = Vymazať históriu
clipboard-reset = Predvolené
clipboard-age-now = teraz
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } hod
toast-history-cleared = História schránky bola vymazaná.

theme-picker-title = Motív a priehľadnosť
theme-picker-opacity = Nepriehľadnosť
theme-picker-opacity-hint = Nižšie hodnoty zobrazia viac pozadia za panelom; 100 % použije plný povrch.
theme-picker-default-tag = Predvolené
theme-picker-solid-tag = Plný
theme-picker-reset-opacity = Predvolené motívu
theme-picker-wallpaper-hint = Automaticky sa prispôsobí hlavnej farbe tapety pracovnej plochy.
