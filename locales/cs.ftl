# Vellium Text Actions - Čeština (cs)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pozastaveno)
tray-settings = Nastavení
tray-enabled = Povoleno
tray-about = O aplikaci
tray-exit = Ukončit
toast-save-failed = Nastavení se nepodařilo uložit.
toast-hotkey-conflict = Zkratku Ctrl+Alt+Shift+Space již používá jiná aplikace.
toast-startup-failed = Nepodařilo se aktualizovat spuštění s Windows.
toast-replace-copied = Převedený text byl zkopírován do schránky. Vložte jej pomocí Ctrl+V.
toast-replace-failed = Text se nepodařilo nahradit ani zkopírovat.
toast-plain-copied = Prostý text byl zkopírován do schránky.
toast-plain-failed = Text se nepodařilo zkopírovat do schránky.
toast-lang-preflight-failed = Vybraný jazykový balíček nelze ověřit. Zůstává aktuální jazyk.
toast-lang-restart-failed = Vellium Text Actions se nepodařilo automaticky restartovat. Byl obnoven předchozí jazyk.

# Toolbar & Radial Wheel Actions
action-cut = Vyjmout
action-copy = Kopírovat
action-copied = Zkopírováno
action-paste = Vložit
action-delete = Smazat
action-search = Hledat
action-translate = Přeložit
action-transform = Převést
action-more = Další

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Zpět
panel-prev = ‹ Předchozí
panel-next = Další ›
panel-copy-plain = Kopírovat prostý text
panel-copy-plain-radial =
    Kopírovat
    prostý text
panel-transform-more = Převést ›
panel-open-link = Otevřít odkaz
panel-open-link-radial =
    Otevřít
    odkaz
panel-translate-online = Přeložit (online)
panel-settings = Nastavení
panel-stats = { $words } { $words ->
    [one] slovo
    [few] slova
   *[other] slov
} · { $chars } { $chars ->
    [one] znak
    [few] znaky
   *[other] znaků
} · { $lines } { $lines ->
    [one] řádek
    [few] řádky
   *[other] řádků
}
panel-stats-radial =
    { $words } { $words ->
        [one] slovo
        [few] slova
       *[other] slov
    }
    { $chars } zn · { $lines } ř

# Settings Window
settings-window-title = Vellium Text Actions · Nastavení
settings-section-appearance = Vzhled
settings-section-behavior = Chování
settings-section-visible = Viditelné akce
settings-section-preview = Náhled
settings-auto-saved = Ukládá se automaticky
settings-backdrop = Pozadí
settings-field-theme = Motiv
settings-field-language = Jazyk
settings-field-layout = Rozložení
settings-field-content = Obsah tlačítek
settings-field-size = Velikost
settings-field-search = Vyhledávač
settings-field-translation = Překladová služba a jazyk
settings-field-transform = Tlačítko Převést
settings-theme-wallpaper = Tapeta
settings-theme-glass = Sklo
settings-theme-light-glass = Světlé sklo
settings-theme-mono = Monochrom
settings-theme-ocean = Oceán
settings-theme-forest = Les
settings-theme-sunset = Západ slunce
settings-theme-rose = Růže
settings-theme-violet = Fialová
settings-theme-amoled = AMOLED Černá
settings-theme-white = Čistá Bílá
settings-theme-gray = Tmavě Šedá
settings-theme-smoked-glass = Kouřové sklo
settings-theme-midnight = Půlnoc
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Vodorovné
settings-layout-vertical-list = Svislé (seznam)
settings-layout-vertical-stack = Svislé (sloupec)
settings-layout-radial = Kruhové
settings-content-both = Ikona a text
settings-content-icon = Pouze ikona
settings-content-label = Pouze text
settings-size-xs = Velmi malá
settings-size-sm = Malá
settings-size-md = Normální
settings-size-lg = Velká
settings-size-xl = Velmi velká
settings-transform-none = Žádná (0) · Upravit
settings-transform-all = Vše ({ $total }) · Upravit
settings-transform-selected = Vybráno { $count } · { $first }
settings-enabled = Povoleno
settings-startup = Spouštět s Windows
settings-restore = Obnovit výchozí
settings-about = O aplikaci
settings-exit = Ukončit

# Global Language Picker & Continents
lang-picker-title = Jazyk
lang-picker-heading = Globální jazyk ({ $total })
lang-picker-restart-note = Změna jazyka aplikaci automaticky restartuje a načte pouze vybraný jazyk.
lang-picker-system = Systém (Automaticky)
lang-picker-system-detected = Systém · { $name }
lang-picker-close = Zavřít
lang-picker-rtl-badge = RTL
continent-all = Vše
continent-europe = Evropa
continent-americas = Amerika
continent-asia = Asie
continent-africa = Afrika
continent-oceania = Oceánie

# Transform Picker Dialog
picker-title = Možnosti převodu
picker-heading = Převést ({ $count }/{ $total })
picker-select-all = Vybrat vše
picker-deselect-all = Zrušit výběr
picker-reset-order = Obnovit pořadí
picker-hint-empty = Vyberte alespoň 1 možnost · 1: přímo · 2+: nabídka
picker-hint-default = 1 spustí přímo · 2+ otevře nabídku · Alt+↑↓ změna pořadí
picker-done = Hotovo

# Text Transforms
transform-upper = VELKÁ PÍSMENA
transform-lower = malá písmena
transform-title = Počáteční Velká Písmena
transform-sentence = Velké písmeno na začátku věty
transform-swap = Prohodit velikost písmen
transform-trim = Odstranit okrajové mezery
transform-collapse = Sloučit opakované mezery
transform-remove-blank-lines = Odstranit prázdné řádky
transform-remove-breaks = Odstranit zalomení řádků
transform-join-lines = Spojit řádky
transform-unique-lines = Odstranit duplicitní řádky
transform-sort-lines = Seřadit řádky
transform-reverse-lines = Obrátit pořadí řádků
transform-normalize = Normalizovat Unicode (NFC)
transform-url-encode = Kódovat URL
transform-url-decode = Dekódovat URL
transform-html-escape = Escapovat HTML
transform-html-unescape = Odescapovat HTML
transform-base64-encode = Kódovat Base64
transform-base64-decode = Dekódovat Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · O aplikaci a právní informace
about-heading = O aplikaci a právní informace
about-subtitle = Oficiální firemní identita, právní odkazy a závazek zabezpečení dat společnosti Vellium Teknoloji Anonim Şirketi
about-entity = Právnická osoba
about-website = Oficiální web
about-github = Oficiální GitHub
about-channel = Distribuční kanál
about-sponsor = Podpořit projekt
about-msix-publisher = Vydavatel Windows MSIX
about-version = Verze aplikace
about-copy = Kopírovat
about-copied = Zkopírováno
about-privacy-title = Soukromí a lokální zabezpečení
about-privacy-body = Aplikace běží lokálně a ve výchozím nastavení offline. Žádný síťový provoz na pozadí, telemetrie, záznam kláves ani snímky obrazovky. Volitelná historie schránky v RAM je ve výchozím stavu vypnutá a nikdy nezapisuje na disk. Pole pro hesla automaticky skryjí lištu. Hledání a překlad se otevírají až po kliknutí.
about-store-source-title = Microsoft Store a právní zdroj
about-store-source-link = Informace o společnosti (Oficiální) →
about-contacts-title = Oficiální firemní kontaktní adresy
about-contact-0 = Obecný firemní kontakt a partnerství
about-contact-1 = Uživatelská podpora a žádosti o pomoc
about-contact-2 = Zásady ochrany soukromí, žádosti KVKK a GDPR
about-contact-3 = Podmínky použití, EULA, autorská práva a ochranné známky
about-contact-4 = Zásady zabezpečení a hlášení zranitelností
about-contact-5 = Fakturace, platby a předplatné
about-legal-title = Online právní dokumenty (vellium.dev)
about-legal-0 = Právní centrum
about-legal-1 = Informace o společnosti
about-legal-2 = Zásady ochrany soukromí
about-legal-3 = Podmínky služby (EULA)
about-legal-4 = Zásady podpory
about-legal-5 = Přístup k zabezpečení
about-legal-6 = Hlášení zranitelností
about-legal-7 = Oznámení o soukromí KVKK
about-legal-8 = Zásady souborů cookie
about-legal-9 = Přijatelné používání
about-legal-10 = Oznámení o používání AI
about-legal-11 = Zásady ochranných známek
about-legal-12 = Žádosti o osobní údaje
about-legal-13 = Právní centrum produktu
about-legal-14 = Kontakt
about-social-title = Oficiální sociální sítě a komunita
about-msrefs-title = Oficiální referenční zdroje Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Licence open source třetích stran
about-licenses-subtitle = Skutečné Rust závislosti a licenční oznámení použité v této aplikaci
about-third-party-notice = Oznámení třetí strany

# Setup & Uninstall (640x420)
installer-setup-title = Instalace Vellium Text Actions
installer-uninstall-title = Odinstalovat Vellium Text Actions
installer-welcome-install = Průvodce nainstaluje Vellium Text Actions { $ver } na tento počítač.
installer-welcome-upgrade = Průvodce aktualizuje Vellium Text Actions z verze { $old } na { $ver }.
installer-cta-install = Nainstalovat
installer-cta-update = Aktualizovat
installer-options-btn = Možnosti
installer-hide-btn = Skrýt
installer-footer-caption = 100% lokální běh · Nulová telemetrie a naprosté soukromí.
installer-language-label = Jazyk
installer-dir-label = Instalační složka
installer-browse-btn = Změnit...
installer-opt-desktop = Vytvořit zástupce na ploše
installer-opt-start-menu = Vytvořit zástupce v nabídce Start
installer-opt-autostart = Spustit Vellium Text Actions po přihlášení
installer-options-hint = Tato nastavení můžete kdykoli změnit v Nastavení aplikace.
installer-disk-space = Vellium Text Actions vyžaduje přibližně { $mb } MB místa na disku.
installer-installing-title = Instalace Vellium Text Actions...
installer-updating-title = Aktualizace Vellium Text Actions...
installer-uninstalling-title = Odstraňování Vellium Text Actions...
installer-stage-validate = Ověřování cílové složky...
installer-stage-stop = Zavírání běžící instance aplikace...
installer-stage-copy = Kopírování souborů aplikace...
installer-stage-shortcuts = Vytváření zástupců a registrace ve Windows...
installer-stage-finalize = Dokončování instalace...
installer-stage-remove-shortcuts = Odstraňování zástupců a registrace ve Windows...
installer-stage-remove-files = Čištění souborů aplikace...
installer-done-title = Vellium Text Actions je připraven
installer-done-desc = Instalace je dokončena. Označte libovolný text a ihned použijte plovoucí panel.
installer-close-btn = Zavřít
installer-launch-btn = Spustit Vellium Text Actions
installer-uninstall-heading = Odinstalovat Vellium Text Actions
installer-uninstall-desc = Tímto odstraníte Vellium Text Actions { $ver } a zástupce z plochy a nabídky Start.
installer-uninstall-data-label = Smazat také uložené předvolby a nastavení aplikace
installer-uninstall-data-hint = Uloženo v HKCU\Software\Vellium\Vellium Text Actions. Ponechte je, pokud plánujete opětovnou instalaci.
installer-cancel-btn = Zrušit
installer-uninstall-btn = Odinstalovat
installer-uninstalled-title = Vellium Text Actions byl odstraněn
installer-uninstalled-kept-desc = Aplikace byla odstraněna. Vaše nastavení bylo zachováno pro budoucí instalaci.
installer-uninstalled-deleted-desc = Aplikace a všechna vaše lokální nastavení byla z tohoto počítače odstraněna.
installer-failed-install-title = Instalace nebyla dokončena
installer-failed-uninstall-title = Odinstalace nebyla dokončena
installer-copy-details-btn = Kopírovat podrobnosti
installer-copied-btn = Zkopírováno
installer-err-dir-access = Cílovou složku nelze vytvořit nebo do ní zapisovat. Vyberte jinou složku a zkuste to znovu.
installer-err-copy-files = Soubory aplikace nelze zkopírovat. Zavřete běžící Vellium Text Actions a zkuste to znovu.
installer-err-shortcuts = Nelze aktualizovat zástupce nebo registraci Windows. Změny byly vráceny zpět.
installer-err-remove-files = Soubory aplikace nelze odstranit. Soubor může být používán nebo byl přístup odepřen.
installer-err-generic-install = Instalaci nelze dokončit kvůli systémové chybě.
installer-err-details-prefix = Podrobnosti:
installer-val-empty = Instalační složka nesmí být prázdná.
installer-val-control = Instalační složka nesmí obsahovat řídicí znaky.
installer-val-absolute = Instalační složka musí být absolutní cesta.
installer-val-local-drive = Instalační složka musí být na místním disku (např. C:\...).
installer-val-relative = Instalační složka nesmí obsahovat relativní segmenty (. nebo ..).
installer-val-trailing = Názvy složek nesmí končit tečkou ani mezerou.
installer-val-illegal-chars = Instalační složka obsahuje nepovolené znaky cest Windows.
installer-val-reserved-device = Instalační složka nesmí obsahovat vyhrazené názvy zařízení Windows.
installer-val-system-dir = Systémové složky nelze použít jako cíl instalace.
installer-val-subfolder = Místo kořenového adresáře disku vyberte vyhrazenou podsložku aplikace.
installer-val-reparse = Cílová cesta instalace nesmí procházet symbolickým odkazem ani propojením složek.

# Accent Color & Customizable More Menu
toast-appended-copied = Vybraný text byl přidán do schránky.
panel-append-clipboard = Přidat do schránky
panel-append-clipboard-radial =
    Přidat do
    schránky
panel-send-email = Poslat e-mail
panel-send-email-radial =
    Poslat
    e-mail
panel-wrap-quotes = Obalit uvozovkami
panel-wrap-quotes-radial =
    Obalit
    uvozovkami
panel-wrap-code = Obalit jako kód
panel-wrap-code-radial =
    Obalit
    jako kód
settings-field-accent = Barva zvýraznění
settings-field-more = Tlačítko Další
accent-system = Výchozí systémová
settings-more-none = Nic (0) · Přizpůsobit
settings-more-all = Vše ({ $total }) · Přizpůsobit
settings-more-selected = Vybráno { $count } · { $first }
accent-picker-title = Barva zvýraznění
accent-picker-heading = Barva zvýraznění
accent-picker-system = Systémová barva
accent-picker-apply = Použít
accent-picker-hint = Zadejte kód #RRGGBB nebo vyberte z palety
accent-picker-invalid = Neplatný kód barvy · Příklad: #0078D4
accent-picker-status-system = Používá se systémová barva Windows
more-picker-title = Možnosti tlačítka Další
more-picker-heading = Další ({ $count }/{ $total })
more-picker-smart-badge = Chytré
more-picker-smart-tip-calc = Zobrazí se jen při výběru matematického výrazu (např. 125 * 4).
more-picker-smart-tip-link = Zobrazí se jen při výběru odkazu http:// nebo https://.
more-picker-smart-tip-email = Zobrazí se jen při výběru platné e-mailové adresy.
more-picker-hint-empty = Vyberte alespoň 1 možnost pro zobrazení nabídky
more-picker-hint-default = Chytré položky se zobrazí jen u shodného textu · Alt+↑↓ pořadí
more-item-quick-calc = Rychlý výpočet (= výsledek)
more-item-transform = Nabídka Převést
more-item-stats = Počet slov a znaků

# Search & Translation Pickers
settings-search-none = Žádný (0) · Upravit
settings-search-selected = Vybráno { $count } · { $first }
settings-translate-none = Bez cíle
settings-translate-selected = { $provider } · { $count } jazyků
search-picker-title = Vellium Text Actions · Vyhledávač
search-picker-heading = Vyhledávače
search-picker-custom-heading = Přidat vlastní vyhledávač
search-picker-name-placeholder = Název (např. MDN)
search-picker-url-hint = Použijte {"{query}"} v adrese URL
search-picker-add = Přidat
search-picker-https-note = Povoleny jsou pouze adresy HTTPS.
search-picker-err-name = Zadejte platný název (nejvýše 40 znaků).
search-picker-err-https = Adresa musí začínat na https://.
search-picker-err-placeholder = Adresa URL musí obsahovat zástupný symbol {"{query}"}.
search-picker-err-url = Zadejte platnou doménu a adresu HTTPS.
search-picker-err-limit = Lze přidat nejvýše 5 vlastních vyhledávačů.
search-picker-hint-none = Nic nevybráno: tlačítko Hledat je neaktivní
search-picker-hint-direct = Vybrán 1: tlačítko Hledat otevře přímo
search-picker-hint-menu = Vybráno { $count }: tlačítko Hledat otevře nabídku v tomto pořadí
translate-picker-title = Vellium Text Actions · Překlad
translate-picker-heading = Překladová služba a jazyky
translate-picker-selected-tab = Vybrané
translate-target-auto = Jazyk aplikace (Automaticky)
translate-picker-unsupported = Nepodporováno
translate-picker-hint-none = Nevybrán jazyk: tlačítko Přeložit je neaktivní
translate-picker-hint-direct = Vybrán 1 jazyk: tlačítko Přeložit otevře přímo
translate-picker-hint-menu = Vybráno { $count } jazyků: tlačítko Přeložit otevře nabídku v tomto pořadí
translate-picker-hint-unsupported = Vybraná služba nepodporuje { $count } vybraných jazyků
translate-field-service = Překladová služba
translate-field-source = Zdrojový jazyk
translate-source-auto = Rozpoznat automaticky
translate-field-targets = Cílové jazyky
translate-add-custom = Přidat vlastní službu
translate-custom-name-placeholder = Název (např. Kagi)
translate-custom-url-hint = Použijte {"{text}"} (volitelně {"{from}"}, {"{to}"})
translate-err-missing-text = Adresa URL musí obsahovat zástupný znak {"{text}"}.
translate-err-host-placeholder = Zástupné znaky nesmí být v doméně.
translate-err-limit = Lze přidat nejvýše 5 vlastních překladových služeb.
translate-custom-no-target-hint = Vlastní služba s pevným cílem: Překlad se otevře přímo.

# Clipboard History (Opt-in, RAM-only)
action-history = Historie
settings-clipboard-off = Schránka · Vypnuto
settings-clipboard-on = Schránka · { $count }
clipboard-title = Historie schránky
clipboard-enable = Povolit historii schránky
clipboard-ram-note = Uloženo jen v RAM · nikdy na disku
clipboard-memory-label = Paměť schránky
clipboard-memory-off = Vypnuto
clipboard-memory-budget = { $count } / { $limit } položek ({ $pct }%)
clipboard-memory-live = Využito: { $used } · Limit: { $max } ({ $per } / položka)
clipboard-memory-system = Aplikace (privátní): { $app } · Systémová RAM: { $avail } / { $total } volná
clipboard-custom = Vlastní
clipboard-unit-sec = sek
clipboard-unit-min = min
clipboard-unit-hour = hod
clipboard-ttl-label = Doba uchování
clipboard-ttl-session = Relace
clipboard-limit-label = Maximum položek
clipboard-types-label = Typy ukládaného obsahu
clipboard-type-text = Prostý text
clipboard-type-url = Odkazy (URL)
clipboard-type-path = Cesty k souborům / složkám
clipboard-type-email = E-mailové adresy
clipboard-type-code = Kód / identifikátor (slug)
clipboard-security-label = Zabezpečení a soukromí
clipboard-skip-sensitive = Přeskočit hesla a klíče
clipboard-clear-lock = Vymazat při zamknutí obrazovky či spánku
clipboard-pm-note = Obsah chráněný správci hesel je vždy blokován.
clipboard-clear-now = Vymazat historii
clipboard-reset = Výchozí
clipboard-age-now = nyní
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } hod
toast-history-cleared = Historie schránky byla vymazána.

theme-picker-title = Motiv a průhlednost
theme-picker-opacity = Neprůhlednost
theme-picker-opacity-hint = Nižší hodnoty zobrazí více pozadí za panelem; 100 % použije plný povrch.
theme-picker-default-tag = Výchozí
theme-picker-solid-tag = Plný
theme-picker-reset-opacity = Výchozí motivu
theme-picker-wallpaper-hint = Automaticky se přizpůsobí hlavní barvě tapety plochy.
