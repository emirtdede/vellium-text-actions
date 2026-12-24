# Vellium Text Actions - Română (ro)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (În pauză)
tray-settings = Setări
tray-enabled = Activat
tray-about = Despre
tray-exit = Ieșire
toast-save-failed = Preferința nu a putut fi salvată.
toast-hotkey-conflict = Comanda rapidă Ctrl+Alt+Shift+Space este deja utilizată de o altă aplicație.
toast-startup-failed = Nu s-a putut actualiza preferința de pornire cu Windows.
toast-replace-copied = Textul convertit a fost copiat în clipboard. Apăsați Ctrl+V pentru a lipi.
toast-replace-failed = Textul nu a putut fi înlocuit sau copiat.
toast-plain-copied = Textul simplu a fost copiat în clipboard.
toast-plain-failed = Textul nu a putut fi copiat în clipboard.
toast-lang-preflight-failed = Pachetul lingvistic selectat nu a putut fi verificat. Se păstrează limba curentă.
toast-lang-restart-failed = Vellium Text Actions nu a putut reporni automat. S-a restaurat limba anterioară.

# Toolbar & Radial Wheel Actions
action-cut = Decupare
action-copy = Copiere
action-copied = Copiat
action-paste = Lipire
action-delete = Ștergere
action-search = Căutare
action-translate = Traducere
action-transform = Transformare
action-more = Mai mult

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Înapoi
panel-prev = ‹ Înapoi
panel-next = Înainte ›
panel-copy-plain = Copiază text simplu
panel-copy-plain-radial =
    Copiază
    text simplu
panel-transform-more = Transformare ›
panel-open-link = Deschide link
panel-open-link-radial =
    Deschide
    link
panel-translate-online = Traduce (online)
panel-settings = Setări
panel-stats = { $words } { $words ->
    [one] cuvânt
   *[other] cuvinte
} · { $chars } { $chars ->
    [one] caracter
   *[other] caractere
} · { $lines } { $lines ->
    [one] linie
   *[other] linii
}
panel-stats-radial =
    { $words } { $words ->
        [one] cuvânt
       *[other] cuvinte
    }
    { $chars } car · { $lines } lin

# Settings Window
settings-window-title = Vellium Text Actions · Setări
settings-section-appearance = Aspect
settings-section-behavior = Comportament
settings-section-visible = Acțiuni vizibile
settings-section-preview = Previzualizare
settings-auto-saved = Salvat automat
settings-backdrop = Fundal
settings-field-theme = Temă
settings-field-language = Limbă
settings-field-layout = Aspect
settings-field-content = Conținut buton
settings-field-size = Dimensiune
settings-field-search = Motor de căutare
settings-field-translation = Serviciu și limbă de traducere
settings-field-transform = Buton Transformare
settings-theme-wallpaper = Fundal
settings-theme-glass = Sticlă
settings-theme-light-glass = Sticlă deschisă
settings-theme-mono = Monocrom
settings-theme-ocean = Ocean
settings-theme-forest = Pădure
settings-theme-sunset = Apus
settings-theme-rose = Trandafir
settings-theme-violet = Violet
settings-theme-amoled = Negru AMOLED
settings-theme-white = Alb Pur
settings-theme-gray = Gri Închis
settings-theme-smoked-glass = Sticlă fumurie
settings-theme-midnight = Miezul nopții
settings-theme-nord = Nord
settings-theme-amber = Chihlimbar
settings-layout-horizontal = Orizontal
settings-layout-vertical-list = Vertical (listă)
settings-layout-vertical-stack = Vertical (coloană)
settings-layout-radial = Radial
settings-content-both = Pictogramă și text
settings-content-icon = Doar pictogramă
settings-content-label = Doar text
settings-size-xs = Foarte mic
settings-size-sm = Mic
settings-size-md = Normal
settings-size-lg = Mare
settings-size-xl = Foarte mare
settings-transform-none = Niciuna (0) · Personalizează
settings-transform-all = Toate ({ $total }) · Personalizează
settings-transform-selected = { $count } selectate · { $first }
settings-enabled = Activat
settings-startup = Pornește cu Windows
settings-restore = Resetează implicit
settings-about = Despre
settings-exit = Ieșire

# Global Language Picker & Continents
lang-picker-title = Limbă
lang-picker-heading = Limbă globală ({ $total })
lang-picker-restart-note = Schimbarea limbii repornește automat aplicația și încarcă doar limba aleasă.
lang-picker-system = Sistem (Automat)
lang-picker-system-detected = Sistem · { $name }
lang-picker-close = Închide
lang-picker-rtl-badge = RTL
continent-all = Toate
continent-europe = Europa
continent-americas = America
continent-asia = Asia
continent-africa = Africa
continent-oceania = Oceania

# Transform Picker Dialog
picker-title = Opțiuni de transformare
picker-heading = Transformare ({ $count }/{ $total })
picker-select-all = Selectează tot
picker-deselect-all = Deselectează tot
picker-reset-order = Resetează ordinea
picker-hint-empty = Selectați cel puțin 1 opțiune · 1: direct · 2+: meniu
picker-hint-default = 1 rulează direct · 2+ deschide meniul · Alt+↑↓ reordonare
picker-done = Gata

# Text Transforms
transform-upper = MAJUSCULE
transform-lower = minuscule
transform-title = Inițiale Majuscule
transform-sentence = Majusculă la început de propoziție
transform-swap = Inversează majuscule/minuscule
transform-trim = Elimină spațiile de la capete
transform-collapse = Comprimă spațiile repetate
transform-remove-blank-lines = Elimină liniile goale
transform-remove-breaks = Elimină întreruperile de linie
transform-join-lines = Unește liniile
transform-unique-lines = Elimină liniile duplicate
transform-sort-lines = Sortează liniile
transform-reverse-lines = Inversează ordinea liniilor
transform-normalize = Normalizează Unicode (NFC)
transform-url-encode = Codifică URL
transform-url-decode = Decodifică URL
transform-html-escape = Escape HTML
transform-html-unescape = Unescape HTML
transform-base64-encode = Codifică Base64
transform-base64-decode = Decodifică Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Despre și legal
about-heading = Despre și informații legale
about-subtitle = Identitatea corporativă oficială, linkurile legale și angajamentul de securitate a datelor al Vellium Teknoloji Anonim Şirketi
about-entity = Entitate juridică
about-website = Site oficial
about-github = GitHub oficial
about-channel = Canal de distribuție
about-sponsor = Susține proiectul
about-msix-publisher = Editor Windows MSIX
about-version = Versiunea aplicației
about-copy = Copiază
about-copied = Copiat
about-privacy-title = Confidențialitate și securitate locală
about-privacy-body = Aplicația rulează local și offline în mod implicit. Nu există trafic de rețea în fundal, telemetrie, înregistrare de taste sau capturi de ecran. Istoricul opțional din RAM este oprit implicit și nu scrie niciodată pe disc. Câmpurile de parolă ascund automat bara. Căutarea și traducerea se deschid doar la clic.
about-store-source-title = Microsoft Store și sursă legală
about-store-source-link = Informații despre companie (Oficial) →
about-contacts-title = Adrese oficiale de contact corporativ
about-contact-0 = Contact corporativ general și parteneriate
about-contact-1 = Asistență utilizatori și cereri de ajutor
about-contact-2 = Politica de confidențialitate, cereri KVKK și GDPR
about-contact-3 = Termeni de utilizare, EULA, drepturi de autor și mărci
about-contact-4 = Politica de securitate și raportare vulnerabilități
about-contact-5 = Facturare, plăți și abonamente
about-legal-title = Documente legale online (vellium.dev)
about-legal-0 = Centru legal
about-legal-1 = Informații despre companie
about-legal-2 = Politica de confidențialitate
about-legal-3 = Termeni de serviciu (EULA)
about-legal-4 = Politica de asistență
about-legal-5 = Abordarea de securitate
about-legal-6 = Raportare vulnerabilități
about-legal-7 = Notificare de confidențialitate KVKK
about-legal-8 = Politica de cookie-uri
about-legal-9 = Utilizare acceptabilă
about-legal-10 = Notificare privind utilizarea AI
about-legal-11 = Politica mărcilor comerciale
about-legal-12 = Solicitări de date personale
about-legal-13 = Centrul legal al produsului
about-legal-14 = Contact
about-social-title = Rețele sociale și comunitate oficială
about-msrefs-title = Resurse oficiale de referință Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Licențe open source terțe
about-licenses-subtitle = Dependențele Rust reale și notificările de licență utilizate în această aplicație
about-third-party-notice = Notificare terți

# Setup & Uninstall (640x420)
installer-setup-title = Instalare Vellium Text Actions
installer-uninstall-title = Dezinstalare Vellium Text Actions
installer-welcome-install = Programul de instalare va instala Vellium Text Actions { $ver } pe acest computer.
installer-welcome-upgrade = Programul de instalare va actualiza Vellium Text Actions de la versiunea { $old } la { $ver }.
installer-cta-install = Instalează
installer-cta-update = Actualizează
installer-options-btn = Opțiuni
installer-hide-btn = Ascunde
installer-footer-caption = Execuție 100% locală · Zero telemetrie și confidențialitate deplină.
installer-language-label = Limbă
installer-dir-label = Folder de instalare
installer-browse-btn = Schimbă...
installer-opt-desktop = Creează comandă rapidă pe desktop
installer-opt-start-menu = Creează comandă rapidă în meniul Start
installer-opt-autostart = Pornește Vellium Text Actions la conectare
installer-options-hint = Puteți modifica aceste preferințe ulterior în Setările aplicației.
installer-disk-space = Vellium Text Actions necesită aproximativ { $mb } MB de spațiu pe disc.
installer-installing-title = Se instalează Vellium Text Actions...
installer-updating-title = Se actualizează Vellium Text Actions...
installer-uninstalling-title = Se elimină Vellium Text Actions...
installer-stage-validate = Se validează folderul de destinație...
installer-stage-stop = Se închide instanța activă a aplicației...
installer-stage-copy = Se copiază fișierele aplicației...
installer-stage-shortcuts = Se creează comenzile rapide și înregistrarea Windows...
installer-stage-finalize = Se finalizează instalarea...
installer-stage-remove-shortcuts = Se elimină comenzile rapide și înregistrarea Windows...
installer-stage-remove-files = Se curăță fișierele aplicației...
installer-done-title = Vellium Text Actions este gata
installer-done-desc = Instalarea s-a încheiat. Selectați orice text pentru a utiliza imediat bara flotantă.
installer-close-btn = Închide
installer-launch-btn = Pornește Vellium Text Actions
installer-uninstall-heading = Dezinstalare Vellium Text Actions
installer-uninstall-desc = Aceasta va elimina Vellium Text Actions { $ver } și comenzile rapide de pe desktop și din meniul Start.
installer-uninstall-data-label = Șterge și preferințele și setările salvate ale aplicației
installer-uninstall-data-hint = Stocate în HKCU\Software\Vellium\Vellium Text Actions. Păstrați-le dacă intenționați să reinstalați.
installer-cancel-btn = Anulează
installer-uninstall-btn = Dezinstalează
installer-uninstalled-title = Vellium Text Actions a fost eliminat
installer-uninstalled-kept-desc = Aplicația a fost eliminată. Preferințele dvs. au fost păstrate pentru o reinstalare viitoare.
installer-uninstalled-deleted-desc = Aplicația și toate preferințele dvs. locale au fost eliminate de pe acest computer.
installer-failed-install-title = Instalarea nu s-a finalizat
installer-failed-uninstall-title = Dezinstalarea nu s-a finalizat
installer-copy-details-btn = Copiază detaliile
installer-copied-btn = Copiat
installer-err-dir-access = Nu s-a putut crea sau scrie în folderul de destinație. Alegeți alt folder și încercați din nou.
installer-err-copy-files = Nu s-au putut copia fișierele aplicației. Închideți Vellium Text Actions dacă rulează și încercați din nou.
installer-err-shortcuts = Nu s-au putut actualiza comenzile rapide sau înregistrarea Windows. Modificările au fost anulate.
installer-err-remove-files = Nu s-au putut elimina fișierele aplicației. Un fișier poate fi utilizat sau accesul a fost refuzat.
installer-err-generic-install = Instalarea nu a putut fi finalizată din cauza unei erori de sistem.
installer-err-details-prefix = Detalii:
installer-val-empty = Folderul de instalare nu poate fi gol.
installer-val-control = Folderul de instalare nu poate conține caractere de control.
installer-val-absolute = Folderul de instalare trebuie să fie o cale absolută.
installer-val-local-drive = Folderul de instalare trebuie să fie pe o unitate locală (ex. C:\...).
installer-val-relative = Folderul de instalare nu poate conține segmente relative (. sau ..).
installer-val-trailing = Numele folderelor nu se pot termina cu punct sau spațiu.
installer-val-illegal-chars = Folderul de instalare conține caractere nevalide pentru Windows.
installer-val-reserved-device = Folderul de instalare nu poate conține nume de dispozitive rezervate Windows.
installer-val-system-dir = Folderele de sistem nu pot fi utilizate ca destinație de instalare.
installer-val-subfolder = Alegeți un subfolder dedicat aplicației, nu rădăcina unei unități.
installer-val-reparse = Destinația instalării nu poate traversa legături simbolice sau joncțiuni de directoare.

# Accent Color & Customizable More Menu
toast-appended-copied = Textul selectat a fost adăugat în clipboard.
panel-append-clipboard = Adaugă în clipboard
panel-append-clipboard-radial =
    Adaugă în
    clipboard
panel-send-email = Trimite e-mail
panel-send-email-radial =
    Trimite
    e-mail
panel-wrap-quotes = Încadrează în ghilimele
panel-wrap-quotes-radial =
    Între
    ghilimele
panel-wrap-code = Încadrează ca cod
panel-wrap-code-radial =
    Încadrează
    ca cod
settings-field-accent = Culoare de accent
settings-field-more = Butonul Mai mult
accent-system = Implicit sistem
settings-more-none = Niciunul (0) · Personalizează
settings-more-all = Toate ({ $total }) · Personalizează
settings-more-selected = { $count } selectate · { $first }
accent-picker-title = Culoare de accent
accent-picker-heading = Culoare de accent
accent-picker-system = Culoare de sistem
accent-picker-apply = Aplică
accent-picker-hint = Introdu un cod #RRGGBB sau alege din paletă
accent-picker-invalid = Cod de culoare invalid · Exemplu: #0078D4
accent-picker-status-system = Se folosește culoarea de sistem Windows
more-picker-title = Opțiuni Mai mult
more-picker-heading = Mai mult ({ $count }/{ $total })
more-picker-smart-badge = Inteligent
more-picker-smart-tip-calc = Apare doar când selectați o expresie matematică (ex. 125 * 4).
more-picker-smart-tip-link = Apare doar când selectați un link http:// sau https://.
more-picker-smart-tip-email = Apare doar când selectați o adresă de e-mail validă.
more-picker-hint-empty = Selectează cel puțin 1 opțiune pentru a afișa meniul
more-picker-hint-default = Elementele inteligente apar doar pe text potrivit · Alt+↑↓ ordine
more-item-quick-calc = Calcul rapid (= rezultat)
more-item-transform = Meniu Transformare
more-item-stats = Număr de cuvinte și caractere

# Search & Translation Pickers
settings-search-none = Niciunul (0) · Personalizează
settings-search-selected = { $count } selectate · { $first }
settings-translate-none = Fără limbă
settings-translate-selected = { $provider } · { $count } limbi
search-picker-title = Vellium Text Actions · Motor de căutare
search-picker-heading = Motoare de căutare
search-picker-custom-heading = Adaugă motor personalizat
search-picker-name-placeholder = Nume (ex. MDN)
search-picker-url-hint = Folosește {"{query}"} în URL
search-picker-add = Adaugă
search-picker-https-note = Sunt acceptate doar adrese HTTPS.
search-picker-err-name = Introdu un nume valid (maxim 40 de caractere).
search-picker-err-https = Adresa trebuie să înceapă cu https://.
search-picker-err-placeholder = URL-ul trebuie să conțină {"{query}"}.
search-picker-err-url = Introdu un domeniu și un URL HTTPS valide.
search-picker-err-limit = Se pot adăuga cel mult 5 motoare personalizate.
search-picker-hint-none = Nimic selectat: butonul Caută este dezactivat
search-picker-hint-direct = 1 selectat: butonul Caută deschide direct
search-picker-hint-menu = { $count } selectate: Caută deschide un meniu în această ordine
translate-picker-title = Vellium Text Actions · Traducere
translate-picker-heading = Serviciu de traducere și limbi
translate-picker-selected-tab = Selectate
translate-target-auto = Limba aplicației (Automat)
translate-picker-unsupported = Neacceptată
translate-picker-hint-none = Nicio limbă: butonul Tradu este dezactivat
translate-picker-hint-direct = 1 limbă selectată: butonul Tradu deschide direct
translate-picker-hint-menu = { $count } limbi selectate: Tradu deschide un meniu în această ordine
translate-picker-hint-unsupported = Serviciul selectat nu acceptă { $count } limbi selectate
translate-field-service = Serviciu de traducere
translate-field-source = Limbă sursă
translate-source-auto = Detectare automată
translate-field-targets = Limbi țintă
translate-add-custom = Adaugă serviciu personalizat
translate-custom-name-placeholder = Nume (ex. Kagi)
translate-custom-url-hint = Folosește {"{text}"} (opțional {"{from}"}, {"{to}"})
translate-err-missing-text = Adresa URL trebuie să includă {"{text}"}.
translate-err-host-placeholder = Substituenții nu pot apărea în domeniu.
translate-err-limit = Se pot adăuga cel mult 5 servicii de traducere personalizate.
translate-custom-no-target-hint = Serviciu personalizat cu țintă fixă: Traducerea se deschide direct.

# Clipboard History (Opt-in, RAM-only)
action-history = Istoric
settings-clipboard-off = Clipboard · Oprit
settings-clipboard-on = Clipboard · { $count }
clipboard-title = Istoric clipboard
clipboard-enable = Activează istoricul clipboardului
clipboard-ram-note = Stocat doar în RAM · niciodată pe disc
clipboard-memory-label = Memorie clipboard
clipboard-memory-off = Oprit
clipboard-memory-budget = { $count } / { $limit } elemente ({ $pct }%)
clipboard-memory-live = Folosit: { $used } · Limită: { $max } ({ $per } / element)
clipboard-memory-system = Aplicație (privată): { $app } · RAM sistem: { $avail } / { $total } liber
clipboard-custom = Personal.
clipboard-unit-sec = sec
clipboard-unit-min = min
clipboard-unit-hour = ore
clipboard-ttl-label = Durată de păstrare
clipboard-ttl-session = Sesiune
clipboard-limit-label = Număr maxim de elemente
clipboard-types-label = Tipuri de conținut salvate
clipboard-type-text = Text simplu
clipboard-type-url = Linkuri (URL)
clipboard-type-path = Căi de fișiere / foldere
clipboard-type-email = Adrese de e-mail
clipboard-type-code = Cod / identificator (slug)
clipboard-security-label = Securitate și confidențialitate
clipboard-skip-sensitive = Omite parolele și cheile
clipboard-clear-lock = Golește la blocarea ecranului sau repaus
clipboard-pm-note = Conținutul protejat de managerii de parole este blocat întotdeauna.
clipboard-clear-now = Golește istoricul
clipboard-reset = Implicite
clipboard-age-now = acum
clipboard-age-sec = { $n } sec
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } ore
toast-history-cleared = Istoricul clipboardului a fost golit.

theme-picker-title = Temă și transparență
theme-picker-opacity = Opacitate
theme-picker-opacity-hint = Valorile mai mici arată mai mult din fundal; 100% folosește o suprafață solidă.
theme-picker-default-tag = Implicit
theme-picker-solid-tag = Solid
theme-picker-reset-opacity = Implicitul temei
theme-picker-wallpaper-hint = Se adaptează automat la culoarea dominantă a imaginii de fundal.
