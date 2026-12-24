# Vellium Text Actions - Polski (pl)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Wstrzymano)
tray-settings = Ustawienia
tray-enabled = Włączono
tray-about = Informacje
tray-exit = Zakończ
toast-save-failed = Nie udało się zapisać preferencji.
toast-hotkey-conflict = Skrót Ctrl+Alt+Shift+Spacja jest już używany przez inną aplikację.
toast-startup-failed = Nie udało się zaktualizować autostartu z systemem Windows.
toast-replace-copied = Przekształcony tekst skopiowano do schowka. Naciśnij Ctrl+V, aby wkleić.
toast-replace-failed = Nie udało się zamienić ani skopiować tekstu.
toast-plain-copied = Zwykły tekst skopiowano do schowka.
toast-plain-failed = Nie udało się skopiować tekstu do schowka.
toast-lang-preflight-failed = Nie udało się zweryfikować wybranego pakietu językowego. Zachowano obecny język.
toast-lang-restart-failed = Nie udało się automatycznie uruchomić ponownie. Przywrócono poprzedni język.

# Toolbar & Radial Wheel Actions
action-cut = Wytnij
action-copy = Kopiuj
action-copied = Skopiowano
action-paste = Wklej
action-delete = Usuń
action-search = Szukaj
action-translate = Tłumacz
action-transform = Przekształć
action-more = Więcej

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Wstecz
panel-prev = ‹ Poprzednia
panel-next = Następna ›
panel-copy-plain = Kopiuj jako zwykły tekst
panel-copy-plain-radial =
    Kopiuj zwykły
    tekst
panel-transform-more = Przekształć ›
panel-open-link = Otwórz link
panel-open-link-radial =
    Otwórz
    link
panel-translate-online = Tłumacz (online)
panel-settings = Ustawienia
panel-stats = { $words } { $words ->
    [one] słowo
    [few] słowa
   *[other] słów
} · { $chars } { $chars ->
    [one] znak
    [few] znaki
   *[other] znaków
} · { $lines } { $lines ->
    [one] wiersz
    [few] wiersze
   *[other] wierszy
}
panel-stats-radial =
    { $words } sł.
    { $chars } zn. · { $lines } w.

# Settings Window
settings-window-title = Vellium Text Actions · Ustawienia
settings-section-appearance = Wygląd
settings-section-behavior = Zachowanie
settings-section-visible = Widoczne akcje
settings-section-preview = Podgląd
settings-auto-saved = Zapisywane automatycznie
settings-backdrop = Tło
settings-field-theme = Motyw
settings-field-language = Język
settings-field-layout = Układ
settings-field-content = Zawartość przycisków
settings-field-size = Rozmiar
settings-field-search = Wyszukiwarka
settings-field-translation = Usługa i język tłumaczenia
settings-field-transform = Przycisk Przekształć
settings-theme-wallpaper = Tapeta
settings-theme-glass = Szkło
settings-theme-light-glass = Jasne szkło
settings-theme-mono = Monochrom
settings-theme-ocean = Ocean
settings-theme-forest = Las
settings-theme-sunset = Zachód słońca
settings-theme-rose = Róża
settings-theme-violet = Fiolet
settings-theme-amoled = Czerń AMOLED
settings-theme-white = Czysta biel
settings-theme-gray = Ciemnoszary
settings-theme-smoked-glass = Szkło dymne
settings-theme-midnight = Północ
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Poziomy
settings-layout-vertical-list = Pionowy (lista)
settings-layout-vertical-stack = Pionowy (kolumna)
settings-layout-radial = Koło radialne
settings-content-both = Ikona i tekst
settings-content-icon = Tylko ikona
settings-content-label = Tylko tekst
settings-size-xs = Bardzo mały
settings-size-sm = Mały
settings-size-md = Normalny
settings-size-lg = Duży
settings-size-xl = Bardzo duży
settings-transform-none = Brak (0) · Dostosuj
settings-transform-all = Wszystkie ({ $total }) · Dostosuj
settings-transform-selected = Wybrano { $count } · { $first }
settings-enabled = Włączono
settings-startup = Uruchamiaj z Windows
settings-restore = Przywróć domyślne
settings-about = Informacje
settings-exit = Zakończ

# Global Language Picker & Continents
lang-picker-title = Język
lang-picker-heading = Języki świata ({ $total })
lang-picker-restart-note = Zmiana języka automatycznie uruchamia aplikację ponownie i ładuje tylko wybrany język.
lang-picker-system = System (Automatyczny)
lang-picker-system-detected = System · { $name }
lang-picker-close = Zamknij
lang-picker-rtl-badge = RTL
continent-all = Wszystkie
continent-europe = Europa
continent-americas = Ameryka
continent-asia = Azja
continent-africa = Afryka
continent-oceania = Oceania

# Transform Picker Dialog
picker-title = Opcje przekształcania
picker-heading = Przekształć ({ $count }/{ $total })
picker-select-all = Zaznacz wszystko
picker-deselect-all = Odznacz wszystko
picker-reset-order = Resetuj kolejność
picker-hint-empty = Wybierz co najmniej 1 opcję · 1: bezpośrednio · 2+: menu
picker-hint-default = 1 działa od razu · 2+ otwiera menu · Alt+↑↓ zmiana kolejności
picker-done = Gotowe

# Text Transforms
transform-upper = WIELKIE LITERY
transform-lower = małe litery
transform-title = Wielkość Tytułowa
transform-sentence = Jak w zdaniu
transform-swap = Odwróć wielkość liter
transform-trim = Usuń spacje brzegowe
transform-collapse = Zwiń powtarzające się spacje
transform-remove-blank-lines = Usuń puste wiersze
transform-remove-breaks = Usuń podziały wierszy
transform-join-lines = Połącz wiersze
transform-unique-lines = Usuń duplikaty wierszy
transform-sort-lines = Sortuj wiersze
transform-reverse-lines = Odwróć kolejność wierszy
transform-normalize = Normalizuj Unicode (NFC)
transform-url-encode = Koduj URL
transform-url-decode = Dekoduj URL
transform-html-escape = Koduj encje HTML
transform-html-unescape = Dekoduj encje HTML
transform-base64-encode = Koduj Base64
transform-base64-decode = Dekoduj Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Informacje i kwestie prawne
about-heading = Informacje i kwestie prawne
about-subtitle = Oficjalna tożsamość firmowa, linki prawne i zobowiązanie bezpieczeństwa danych Vellium Teknoloji Anonim Şirketi
about-entity = Podmiot prawny
about-website = Oficjalna strona
about-github = Oficjalny GitHub
about-channel = Kanał dystrybucji
about-sponsor = Wesprzyj projekt
about-msix-publisher = Wydawca Windows MSIX
about-version = Wersja aplikacji
about-copy = Kopiuj
about-copied = Skopiowano
about-privacy-title = Prywatność i lokalne bezpieczeństwo
about-privacy-body = Aplikacja działa lokalnie i domyślnie w trybie offline. Brak ruchu sieciowego w tle, telemetrii, keyloggera i zrzutów ekranu. Opcjonalna historia schowka w RAM jest domyślnie wyłączona i nigdy nie zapisuje danych na dysku. Pola haseł automatycznie ukrywają pasek. Wyszukiwanie i tłumaczenie otwierają się dopiero po kliknięciu.
about-store-source-title = Microsoft Store i oficjalne źródło prawne
about-store-source-link = Informacje o firmie (oficjalne) →
about-contacts-title = Oficjalne adresy kontaktowe
about-contact-0 = Ogólny kontakt firmowy i partnerstwa
about-contact-1 = Pomoc techniczna i wsparcie użytkowników
about-contact-2 = Polityka prywatności, wnioski KVKK i RODO
about-contact-3 = Warunki użytkowania, EULA, prawa autorskie i znaki towarowe
about-contact-4 = Polityka bezpieczeństwa i zgłaszanie podatności
about-contact-5 = Rozliczenia, płatności i subskrypcje
about-legal-title = Aktualne dokumenty prawne (vellium.dev)
about-legal-0 = Centrum prawne
about-legal-1 = Informacje o firmie
about-legal-2 = Polityka prywatności
about-legal-3 = Warunki świadczenia usług (EULA)
about-legal-4 = Polityka wsparcia
about-legal-5 = Podejście do bezpieczeństwa
about-legal-6 = Zgłaszanie podatności
about-legal-7 = Informacja o prywatności KVKK
about-legal-8 = Polityka plików cookie
about-legal-9 = Dozwolone użytkowanie
about-legal-10 = Informacja o użyciu AI
about-legal-11 = Polityka znaków towarowych
about-legal-12 = Wnioski o dane osobowe
about-legal-13 = Centrum prawne produktów
about-legal-14 = Kontakt
about-social-title = Oficjalne media społecznościowe i społeczność
about-msrefs-title = Oficjalne zasoby Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Warstwa wizualna Windows Composition
about-msref-2 = Microsoft Learn · Direct2D i DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API dla Rust (windows-rs)
about-licenses-title = Licencje open source firm trzecich
about-licenses-subtitle = Rzeczywiste zależności Rust i informacje licencyjne tej aplikacji
about-third-party-notice = Nota strony trzeciej

# Setup & Uninstall (640x420)
installer-setup-title = Instalator Vellium Text Actions
installer-uninstall-title = Odinstaluj Vellium Text Actions
installer-welcome-install = Instalator zainstaluje Vellium Text Actions { $ver } na tym komputerze.
installer-welcome-upgrade = Instalator zaktualizuje Vellium Text Actions z wersji { $old } do { $ver }.
installer-cta-install = Zainstaluj
installer-cta-update = Aktualizuj
installer-options-btn = Opcje
installer-hide-btn = Ukryj
installer-footer-caption = W 100% lokalne działanie · Zero telemetrii i pełna prywatność.
installer-language-label = Język
installer-dir-label = Folder instalacji
installer-browse-btn = Zmień...
installer-opt-desktop = Utwórz skrót na pulpicie
installer-opt-start-menu = Utwórz skrót w menu Start
installer-opt-autostart = Uruchamiaj Vellium Text Actions po zalogowaniu
installer-options-hint = Możesz później zmienić te preferencje w Ustawieniach aplikacji.
installer-disk-space = Vellium Text Actions wymaga około { $mb } MB wolnego miejsca.
installer-installing-title = Instalowanie Vellium Text Actions...
installer-updating-title = Aktualizowanie Vellium Text Actions...
installer-uninstalling-title = Usuwanie Vellium Text Actions...
installer-stage-validate = Sprawdzanie folderu docelowego...
installer-stage-stop = Zamykanie działającej instancji...
installer-stage-copy = Kopiowanie plików aplikacji...
installer-stage-shortcuts = Tworzenie skrótów i wpisów Windows...
installer-stage-finalize = Kończenie instalacji...
installer-stage-remove-shortcuts = Usuwanie skrótów i wpisów rejestru...
installer-stage-remove-files = Czyszczenie plików aplikacji...
installer-done-title = Vellium Text Actions jest gotowy
installer-done-desc = Instalacja zakończona. Zaznacz dowolny tekst, aby od razu używać pływającego paska.
installer-close-btn = Zamknij
installer-launch-btn = Uruchom Vellium Text Actions
installer-uninstall-heading = Odinstaluj Vellium Text Actions
installer-uninstall-desc = Spowoduje to usunięcie Vellium Text Actions { $ver } oraz skrótów z pulpitu i menu Start.
installer-uninstall-data-label = Usuń także zapisane preferencje i ustawienia aplikacji
installer-uninstall-data-hint = Zapisane w HKCU\Software\Vellium\Vellium Text Actions. Zachowaj je przed ponowną instalacją.
installer-cancel-btn = Anuluj
installer-uninstall-btn = Odinstaluj
installer-uninstalled-title = Vellium Text Actions został usunięty
installer-uninstalled-kept-desc = Aplikacja została usunięta. Twoje preferencje zostały zachowane.
installer-uninstalled-deleted-desc = Aplikacja oraz wszystkie lokalne preferencje zostały usunięte.
installer-failed-install-title = Instalacja nie została ukończona
installer-failed-uninstall-title = Odinstalowanie nie zostało ukończone
installer-copy-details-btn = Kopiuj szczegóły
installer-copied-btn = Skopiowano
installer-err-dir-access = Nie można utworzyć folderu docelowego ani zapisać w nim danych. Wybierz inny folder.
installer-err-copy-files = Nie udało się skopiować plików. Zamknij Vellium Text Actions, jeśli działa, i spróbuj ponownie.
installer-err-shortcuts = Nie udało się zaktualizować skrótów ani rejestru Windows. Zmiany zostały wycofane.
installer-err-remove-files = Nie udało się usunąć plików. Plik może być używany lub odmówiono dostępu.
installer-err-generic-install = Instalacja nie mogła zostać ukończona z powodu błędu systemu.
installer-err-details-prefix = Szczegóły:
installer-val-empty = Folder instalacji nie może być pusty.
installer-val-control = Ścieżka instalacji nie może zawierać znaków sterujących.
installer-val-absolute = Folder instalacji musi być ścieżką bezwzględną.
installer-val-local-drive = Folder instalacji musi znajdować się na dysku lokalnym (np. C:\...).
installer-val-relative = Ścieżka nie może zawierać segmentów względnych (. lub ..).
installer-val-trailing = Nazwy folderów nie mogą kończyć się kropką ani spacją.
installer-val-illegal-chars = Folder zawiera niedozwolone znaki ścieżki systemu Windows.
installer-val-reserved-device = Ścieżka nie może zawierać zastrzeżonych nazw urządzeń Windows.
installer-val-system-dir = Katalogi systemowe nie mogą być celem instalacji.
installer-val-subfolder = Wybierz dedykowany podfolder zamiast katalogu głównego dysku.
installer-val-reparse = Cel instalacji nie może przechodzić przez dowiązanie symboliczne ani punkt połączenia.

# Accent Color & Customizable More Menu
toast-appended-copied = Zaznaczony tekst dodano do schowka.
panel-append-clipboard = Dodaj do schowka
panel-append-clipboard-radial =
    Dodaj do
    schowka
panel-send-email = Wyślij e-mail
panel-send-email-radial =
    Wyślij
    e-mail
panel-wrap-quotes = Ujmij w cudzysłów
panel-wrap-quotes-radial =
    Ujmij w
    cudzysłów
panel-wrap-code = Ujmij jako kod
panel-wrap-code-radial =
    Ujmij
    jako kod
settings-field-accent = Kolor wiodący
settings-field-more = Przycisk Więcej
accent-system = Domyślny systemowy
settings-more-none = Brak (0) · Dostosuj
settings-more-all = Wszystkie ({ $total }) · Dostosuj
settings-more-selected = Wybrano { $count } · { $first }
accent-picker-title = Kolor wiodący
accent-picker-heading = Kolor wiodący
accent-picker-system = Kolor systemowy
accent-picker-apply = Zastosuj
accent-picker-hint = Wpisz kod #RRGGBB lub wybierz z palety
accent-picker-invalid = Nieprawidłowy kod koloru · Przykład: #0078D4
accent-picker-status-system = Używany jest kolor systemowy Windows
more-picker-title = Opcje Więcej
more-picker-heading = Więcej ({ $count }/{ $total })
more-picker-smart-badge = Kontekst
more-picker-smart-tip-calc = Wyświetlane tylko po zaznaczeniu wyrażenia matematycznego (np. 125 * 4).
more-picker-smart-tip-link = Wyświetlane tylko po zaznaczeniu linku http:// lub https://.
more-picker-smart-tip-email = Wyświetlane tylko po zaznaczeniu prawidłowego adresu e-mail.
more-picker-hint-empty = Zaznacz co najmniej 1 opcję, aby wyświetlić menu
more-picker-hint-default = Elementy kontekstowe pojawiają się tylko dla pasującego tekstu · Alt+↑↓ kolejność
more-item-quick-calc = Szybkie obliczenie (= wynik)
more-item-transform = Menu Przekształć
more-item-stats = Liczba słów i znaków

# Search & Translation Pickers
settings-search-none = Brak (0) · Dostosuj
settings-search-selected = Wybrano { $count } · { $first }
settings-translate-none = Brak języka
settings-translate-selected = { $provider } · { $count } jęz.
search-picker-title = Vellium Text Actions · Wyszukiwarka
search-picker-heading = Wyszukiwarki
search-picker-custom-heading = Dodaj własną wyszukiwarkę
search-picker-name-placeholder = Nazwa (np. MDN)
search-picker-url-hint = Użyj {"{query}"} w adresie URL
search-picker-add = Dodaj
search-picker-https-note = Akceptowane są wyłącznie adresy HTTPS.
search-picker-err-name = Wpisz prawidłową nazwę (do 40 znaków).
search-picker-err-https = Adres musi zaczynać się od https://.
search-picker-err-placeholder = Adres URL musi zawierać {"{query}"}.
search-picker-err-url = Wpisz prawidłową domenę i adres URL HTTPS.
search-picker-err-limit = Można dodać maksymalnie 5 własnych wyszukiwarek.
search-picker-hint-none = Nic nie wybrano: przycisk Szukaj jest wyłączony
search-picker-hint-direct = Wybrano 1: przycisk Szukaj otwiera bezpośrednio
search-picker-hint-menu = Wybrano { $count }: przycisk Szukaj otwiera menu w tej kolejności
translate-picker-title = Vellium Text Actions · Tłumaczenie
translate-picker-heading = Usługa tłumaczenia i języki
translate-picker-selected-tab = Wybrane
translate-target-auto = Język aplikacji (Automatyczny)
translate-picker-unsupported = Nieobsługiwany
translate-picker-hint-none = Nie wybrano języka: przycisk Tłumacz jest wyłączony
translate-picker-hint-direct = Wybrano 1 język: przycisk Tłumacz otwiera bezpośrednio
translate-picker-hint-menu = Wybrano { $count } jęz.: przycisk Tłumacz otwiera menu w tej kolejności
translate-picker-hint-unsupported = Wybrana usługa nie obsługuje { $count } wybranych języków
translate-field-service = Usługa tłumaczenia
translate-field-source = Język źródłowy
translate-source-auto = Wykryj automatycznie
translate-field-targets = Języki docelowe
translate-add-custom = Dodaj własną usługę
translate-custom-name-placeholder = Nazwa (np. Kagi)
translate-custom-url-hint = Użyj {"{text}"} (opcjonalnie {"{from}"}, {"{to}"})
translate-err-missing-text = Adres URL musi zawierać symbol {"{text}"}.
translate-err-host-placeholder = Symbole zastępcze nie mogą występować w domenie.
translate-err-limit = Można dodać maksymalnie 5 własnych usług tłumaczenia.
translate-custom-no-target-hint = Własna usługa ze stałym celem: Tłumacz otwiera się bezpośrednio.

# Clipboard History (Opt-in, RAM-only)
action-history = Historia
settings-clipboard-off = Schowek · Wyłączony
settings-clipboard-on = Schowek · { $count }
clipboard-title = Historia schowka
clipboard-enable = Włącz historię schowka
clipboard-ram-note = Tylko w pamięci RAM · nigdy na dysku
clipboard-memory-label = Pamięć schowka
clipboard-memory-off = Wyłączono
clipboard-memory-budget = { $count } / { $limit } elem. ({ $pct }%)
clipboard-memory-live = Użyto: { $used } · Limit: { $max } ({ $per } / elem.)
clipboard-memory-system = Aplikacja (prywatna): { $app } · RAM systemu: { $avail } / { $total } wolnej
clipboard-custom = Własne
clipboard-unit-sec = sek.
clipboard-unit-min = min
clipboard-unit-hour = godz.
clipboard-ttl-label = Czas przechowywania
clipboard-ttl-session = Sesja
clipboard-limit-label = Maksymalna liczba wpisów
clipboard-types-label = Zapisywane typy treści
clipboard-type-text = Zwykły tekst
clipboard-type-url = Linki (URL)
clipboard-type-path = Ścieżki plików / folderów
clipboard-type-email = Adresy e-mail
clipboard-type-code = Kod / identyfikator (slug)
clipboard-security-label = Bezpieczeństwo i prywatność
clipboard-skip-sensitive = Pomijaj hasła i klucze dostępu
clipboard-clear-lock = Czyść przy blokadzie ekranu lub uśpieniu
clipboard-pm-note = Zawartość chroniona przez menedżery haseł jest zawsze blokowana.
clipboard-clear-now = Wyczyść historię
clipboard-reset = Domyślne
clipboard-age-now = teraz
clipboard-age-sec = { $n } sek.
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } godz.
toast-history-cleared = Historia schowka wyczyszczona.

theme-picker-title = Motyw i przezroczystość
theme-picker-opacity = Krycie
theme-picker-opacity-hint = Niższe wartości pokazują więcej tła za paskiem; 100% używa pełnej powierzchni.
theme-picker-default-tag = Domyślne
theme-picker-solid-tag = Pełne
theme-picker-reset-opacity = Domyślne motywu
theme-picker-wallpaper-hint = Automatycznie dopasowuje się do dominującego koloru tapety pulpitu.
