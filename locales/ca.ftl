# Vellium Text Actions - Català (ca)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (En pausa)
tray-settings = Configuració
tray-enabled = Activat
tray-about = Quant a
tray-exit = Surt
toast-save-failed = No s'ha pogut desar la preferència.
toast-hotkey-conflict = La drecera Ctrl+Alt+Shift+Space ja l'està fent servir una altra aplicació.
toast-startup-failed = No s'ha pogut actualitzar l'inici amb Windows.
toast-replace-copied = El text convertit s'ha copiat al porta-retalls. Premeu Ctrl+V per enganxar-lo.
toast-replace-failed = No s'ha pogut substituir ni copiar el text.
toast-plain-copied = El text pla s'ha copiat al porta-retalls.
toast-plain-failed = No s'ha pogut copiar el text al porta-retalls.
toast-lang-preflight-failed = No s'ha pogut verificar el paquet d'idioma seleccionat. Es manté l'idioma actual.
toast-lang-restart-failed = No s'ha pogut reiniciar Vellium Text Actions automàticament. S'ha restaurat l'idioma anterior.

# Toolbar & Radial Wheel Actions
action-cut = Retalla
action-copy = Copia
action-copied = Copiat
action-paste = Enganxa
action-delete = Suprimeix
action-search = Cerca
action-translate = Tradueix
action-transform = Transforma
action-more = Més

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Enrere
panel-prev = ‹ Anterior
panel-next = Següent ›
panel-copy-plain = Copia text pla
panel-copy-plain-radial =
    Copia text
    pla
panel-transform-more = Transforma ›
panel-open-link = Obre l'enllaç
panel-open-link-radial =
    Obre
    l'enllaç
panel-translate-online = Tradueix (en línia)
panel-settings = Configuració
panel-stats = { $words } { $words ->
    [one] paraula
   *[other] paraules
} · { $chars } { $chars ->
    [one] caràcter
   *[other] caràcters
} · { $lines } { $lines ->
    [one] línia
   *[other] línies
}
panel-stats-radial =
    { $words } par.
    { $chars } car · { $lines } lín

# Settings Window
settings-window-title = Vellium Text Actions · Configuració
settings-section-appearance = Aparença
settings-section-behavior = Comportament
settings-section-visible = Accions visibles
settings-section-preview = Previsualització
settings-auto-saved = Es desa automàticament
settings-backdrop = Fons
settings-field-theme = Tema
settings-field-language = Idioma
settings-field-layout = Disposició
settings-field-content = Contingut del botó
settings-field-size = Mida
settings-field-search = Cercador
settings-field-translation = Servei i idioma de traducció
settings-field-transform = Botó Transforma
settings-theme-wallpaper = Fons de pantalla
settings-theme-glass = Vidre
settings-theme-light-glass = Vidre clar
settings-theme-mono = Monocrom
settings-theme-ocean = Oceà
settings-theme-forest = Bosc
settings-theme-sunset = Posta de sol
settings-theme-rose = Rosa
settings-theme-violet = Violeta
settings-theme-amoled = Negre AMOLED
settings-theme-white = Blanc Pur
settings-theme-gray = Gris Fosc
settings-theme-smoked-glass = Vidre fumat
settings-theme-midnight = Mitjanit
settings-theme-nord = Nord
settings-theme-amber = Ambre
settings-layout-horizontal = Horitzontal
settings-layout-vertical-list = Vertical (llista)
settings-layout-vertical-stack = Vertical (apilat)
settings-layout-radial = Circular
settings-content-both = Icona i text
settings-content-icon = Només icona
settings-content-label = Només text
settings-size-xs = Molt petit
settings-size-sm = Petit
settings-size-md = Normal
settings-size-lg = Gran
settings-size-xl = Molt gran
settings-transform-none = Cap (0) · Personalitza
settings-transform-all = Totes ({ $total }) · Personalitza
settings-transform-selected = { $count } seleccionades · { $first }
settings-enabled = Activat
settings-startup = Inicia amb Windows
settings-restore = Restaura valors
settings-about = Quant a
settings-exit = Surt

# Global Language Picker & Continents
lang-picker-title = Idioma
lang-picker-heading = Idioma global ({ $total })
lang-picker-restart-note = Canviar l'idioma reinicia l'aplicació automàticament i carrega només aquest idioma.
lang-picker-system = Sistema (Automàtic)
lang-picker-system-detected = Sistema · { $name }
lang-picker-close = Tanca
lang-picker-rtl-badge = RTL
continent-all = Tots
continent-europe = Europa
continent-americas = Amèrica
continent-asia = Àsia
continent-africa = Àfrica
continent-oceania = Oceania

# Transform Picker Dialog
picker-title = Opcions de transformació
picker-heading = Transforma ({ $count }/{ $total })
picker-select-all = Selecciona-ho tot
picker-deselect-all = Desselecciona-ho tot
picker-reset-order = Restableix l'ordre
picker-hint-empty = Seleccioneu almenys 1 opció · 1: directe · 2+: menú
picker-hint-default = 1 s'executa directament · 2+ obre menú · Alt+↑↓ reordena
picker-done = Fet

# Text Transforms
transform-upper = MAJÚSCULES
transform-lower = minúscules
transform-title = Inicials En Majúscula
transform-sentence = Majúscula inicial de frase
transform-swap = Inverteix majúscules/minúscules
transform-trim = Retalla espais extrems
transform-collapse = Redueix espais repetits
transform-remove-blank-lines = Suprimeix línies en blanc
transform-remove-breaks = Suprimeix salts de línia
transform-join-lines = Uneix línies
transform-unique-lines = Suprimeix línies duplicades
transform-sort-lines = Ordena línies
transform-reverse-lines = Inverteix l'ordre de línies
transform-normalize = Normalitza Unicode (NFC)
transform-url-encode = Codifica URL
transform-url-decode = Descodifica URL
transform-html-escape = Escapa HTML
transform-html-unescape = Desescapa HTML
transform-base64-encode = Codifica Base64
transform-base64-decode = Descodifica Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Quant a i legal
about-heading = Quant a i informació legal
about-subtitle = Identitat corporativa oficial, enllaços legals i compromís de seguretat de dades de Vellium Teknoloji Anonim Şirketi
about-entity = Entitat jurídica
about-website = Lloc web oficial
about-github = GitHub oficial
about-channel = Canal de distribució
about-sponsor = Dóna suport al projecte
about-msix-publisher = Editor Windows MSIX
about-version = Versió de l'aplicació
about-copy = Copia
about-copied = Copiat
about-privacy-title = Privadesa i seguretat local
about-privacy-body = Aquesta aplicació funciona localment i fora de línia per defecte. No hi ha trànsit de xarxa en segon pla, telemetria, registre de tecles ni captures de pantalla. L'historial opcional del porta-retalls a la RAM està desactivat per defecte i mai s'escriu al disc. Els camps de contrasenya amaguen la barra automàticament.
about-store-source-title = Microsoft Store i font legal
about-store-source-link = Informació de l'empresa (Oficial) →
about-contacts-title = Adreces oficials de contacte corporatiu
about-contact-0 = Contacte corporatiu general i col·laboracions
about-contact-1 = Suport a usuaris i ajuda
about-contact-2 = Política de privadesa, sol·licituds KVKK i RGPD
about-contact-3 = Condicions d'ús, EULA, drets d'autor i marques
about-contact-4 = Política de seguretat i comunicació de vulnerabilitats
about-contact-5 = Facturació, pagaments i subscripcions
about-legal-title = Documents legals en línia (vellium.dev)
about-legal-0 = Centre legal
about-legal-1 = Informació de l'empresa
about-legal-2 = Política de privadesa
about-legal-3 = Condicions del servei (EULA)
about-legal-4 = Política de suport
about-legal-5 = Enfocament de seguretat
about-legal-6 = Divulgació de seguretat
about-legal-7 = Avís de privadesa KVKK
about-legal-8 = Política de galetes
about-legal-9 = Ús acceptable
about-legal-10 = Avís d'ús d'IA
about-legal-11 = Política de marques registrades
about-legal-12 = Sol·licituds de dades personals
about-legal-13 = Centre legal del producte
about-legal-14 = Contacte
about-social-title = Xarxes socials i comunitat oficials
about-msrefs-title = Recursos oficials de referència de Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Llicències de codi obert de tercers
about-licenses-subtitle = Dependències Rust reals i avisos de llicència utilitzats en aquesta aplicació
about-third-party-notice = Avís de tercers

# Setup & Uninstall (640x420)
installer-setup-title = Instal·lació de Vellium Text Actions
installer-uninstall-title = Desinstal·la Vellium Text Actions
installer-welcome-install = L'assistent instal·larà Vellium Text Actions { $ver } en aquest ordinador.
installer-welcome-upgrade = L'assistent actualitzarà Vellium Text Actions de la versió { $old } a la { $ver }.
installer-cta-install = Instal·la
installer-cta-update = Actualitza
installer-options-btn = Opcions
installer-hide-btn = Amaga
installer-footer-caption = Execució 100% local · Zero telemetria i privadesa total.
installer-language-label = Idioma
installer-dir-label = Carpeta d'instal·lació
installer-browse-btn = Canvia...
installer-opt-desktop = Crea una drecera a l'escriptori
installer-opt-start-menu = Crea una drecera al menú Inici
installer-opt-autostart = Inicia Vellium Text Actions en iniciar sessió
installer-options-hint = Podeu canviar aquestes preferències més tard a la Configuració de l'aplicació.
installer-disk-space = Vellium Text Actions necessita uns { $mb } MB d'espai en disc.
installer-installing-title = S'està instal·lant Vellium Text Actions...
installer-updating-title = S'està actualitzant Vellium Text Actions...
installer-uninstalling-title = S'està suprimint Vellium Text Actions...
installer-stage-validate = S'està validant la carpeta de destinació...
installer-stage-stop = S'està tancant la instància en execució...
installer-stage-copy = S'estan copiant els fitxers de l'aplicació...
installer-stage-shortcuts = S'estan creant dreceres i el registre de Windows...
installer-stage-finalize = S'està finalitzant la instal·lació...
installer-stage-remove-shortcuts = S'estan suprimint dreceres i el registre de Windows...
installer-stage-remove-files = S'estan netejant els fitxers de l'aplicació...
installer-done-title = Vellium Text Actions està a punt
installer-done-desc = La instal·lació s'ha completat. Seleccioneu qualsevol text per usar la barra flotant immediatament.
installer-close-btn = Tanca
installer-launch-btn = Obre Vellium Text Actions
installer-uninstall-heading = Desinstal·la Vellium Text Actions
installer-uninstall-desc = Això suprimirà Vellium Text Actions { $ver } i les dreceres de l'escriptori i del menú Inici.
installer-uninstall-data-label = Suprimeix també les preferències i la configuració desades
installer-uninstall-data-hint = Desat a HKCU\Software\Vellium\Vellium Text Actions. Conserveu-ho si voleu reinstal·lar.
installer-cancel-btn = Cancel·la
installer-uninstall-btn = Desinstal·la
installer-uninstalled-title = S'ha suprimit Vellium Text Actions
installer-uninstalled-kept-desc = L'aplicació s'ha suprimit. Les vostres preferències s'han conservat per a futures instal·lacions.
installer-uninstalled-deleted-desc = L'aplicació i totes les preferències locals s'han suprimit d'aquest ordinador.
installer-failed-install-title = La instal·lació no s'ha completat
installer-failed-uninstall-title = La desinstal·lació no s'ha completat
installer-copy-details-btn = Copia els detalls
installer-copied-btn = Copiat
installer-err-dir-access = No s'ha pogut crear o escriure a la carpeta de destinació. Trieu-ne una altra i torneu-ho a provar.
installer-err-copy-files = No s'han pogut copiar els fitxers. Tanqueu Vellium Text Actions si està obert i torneu-ho a provar.
installer-err-shortcuts = No s'han pogut actualitzar les dreceres o el registre de Windows. Els canvis s'han revertit.
installer-err-remove-files = No s'han pogut suprimir els fitxers. Un fitxer pot estar en ús o l'accés denegat.
installer-err-generic-install = No s'ha pogut completar la instal·lació per un error del sistema.
installer-err-details-prefix = Detalls:
installer-val-empty = La carpeta d'instal·lació no pot estar buida.
installer-val-control = La carpeta d'instal·lació no pot contenir caràcters de control.
installer-val-absolute = La carpeta d'instal·lació ha de ser un camí absolut.
installer-val-local-drive = La carpeta d'instal·lació ha d'estar en una unitat local (p. ex. C:\...).
installer-val-relative = La carpeta d'instal·lació no pot contenir segments relatius (. o ..).
installer-val-trailing = Els noms de carpeta no poden acabar amb punt ni espai.
installer-val-illegal-chars = La carpeta d'instal·lació conté caràcters de camí no vàlids de Windows.
installer-val-reserved-device = La carpeta d'instal·lació no pot contenir noms de dispositius reservats de Windows.
installer-val-system-dir = Les carpetes del sistema no es poden usar com a destinació d'instal·lació.
installer-val-subfolder = Trieu una subcarpeta dedicada en lloc de l'arrel d'una unitat.
installer-val-reparse = La destinació d'instal·lació no pot travessar enllaços simbòlics ni punts d'unió.

# Accent Color & Customizable More Menu
toast-appended-copied = S'ha afegit el text seleccionat al porta-retalls.
panel-append-clipboard = Afegeix al porta-retalls
panel-append-clipboard-radial =
    Afegeix al
    porta-ret.
panel-send-email = Envia un correu
panel-send-email-radial =
    Envia
    correu
panel-wrap-quotes = Posa entre cometes
panel-wrap-quotes-radial =
    Entre
    cometes
panel-wrap-code = Posa com a codi
panel-wrap-code-radial =
    Com a
    codi
settings-field-accent = Color d'accentuació
settings-field-more = Botó Més
accent-system = Valor del sistema
settings-more-none = Cap (0) · Personalitza
settings-more-all = Tots ({ $total }) · Personalitza
settings-more-selected = { $count } seleccionats · { $first }
accent-picker-title = Color d'accentuació
accent-picker-heading = Color d'accentuació
accent-picker-system = Color del sistema
accent-picker-apply = Aplica
accent-picker-hint = Introdueix un codi #RRGGBB o tria de la paleta
accent-picker-invalid = Codi de color no vàlid · Exemple: #0078D4
accent-picker-status-system = S'utilitza el color del sistema de Windows
more-picker-title = Opcions de Més
more-picker-heading = Més ({ $count }/{ $total })
more-picker-smart-badge = Intel·ligent
more-picker-smart-tip-calc = Es mostra només quan se selecciona una expressió matemàtica (p. ex. 125 * 4).
more-picker-smart-tip-link = Es mostra només quan se selecciona un enllaç http:// o https://.
more-picker-smart-tip-email = Es mostra només quan se selecciona una adreça electrònica vàlida.
more-picker-hint-empty = Selecciona almenys 1 opció per mostrar el menú
more-picker-hint-default = Els elements intel·ligents apareixen en text coincident · Alt+↑↓ ordre
more-item-quick-calc = Càlcul ràpid (= resultat)
more-item-transform = Menú Transforma
more-item-stats = Recompte de paraules i caràcters

# Search & Translation Pickers
settings-search-none = Cap (0) · Personalitza
settings-search-selected = { $count } seleccionats · { $first }
settings-translate-none = Cap destí
settings-translate-selected = { $provider } · { $count } idiomes
search-picker-title = Vellium Text Actions · Motor de cerca
search-picker-heading = Motors de cerca
search-picker-custom-heading = Afegeix un motor personalitzat
search-picker-name-placeholder = Nom (p. ex. MDN)
search-picker-url-hint = Usa {"{query}"} a l'URL
search-picker-add = Afegeix
search-picker-https-note = Només s'accepten adreces HTTPS.
search-picker-err-name = Introdueix un nom vàlid (fins a 40 caràcters).
search-picker-err-https = L'adreça ha de començar amb https://.
search-picker-err-placeholder = L'URL ha d'incloure {"{query}"}.
search-picker-err-url = Introdueix un domini i URL HTTPS vàlids.
search-picker-err-limit = Es poden afegir fins a 5 motors personalitzats.
search-picker-hint-none = Cap seleccionat: el botó Cerca està desactivat
search-picker-hint-direct = 1 seleccionat: el botó Cerca s'obre directament
search-picker-hint-menu = { $count } seleccionats: el botó Cerca obre un menú en aquest ordre
translate-picker-title = Vellium Text Actions · Traducció
translate-picker-heading = Servei de traducció i idiomes
translate-picker-selected-tab = Seleccionats
translate-target-auto = Idioma de l'app (Automàtic)
translate-picker-unsupported = No admès
translate-picker-hint-none = Cap idioma seleccionat: el botó Tradueix està desactivat
translate-picker-hint-direct = 1 idioma seleccionat: el botó Tradueix s'obre directament
translate-picker-hint-menu = { $count } idiomes seleccionats: el botó Tradueix obre un menú en aquest ordre
translate-picker-hint-unsupported = El servei seleccionat no admet { $count } idiomes seleccionats
translate-field-service = Servei de traducció
translate-field-source = Idioma d'origen
translate-source-auto = Detecció automàtica
translate-field-targets = Idiomes de destinació
translate-add-custom = Afegeix servei personalitzat
translate-custom-name-placeholder = Nom (p. ex. Kagi)
translate-custom-url-hint = Utilitza {"{text}"} (opcional {"{from}"}, {"{to}"})
translate-err-missing-text = L'URL ha d'incloure el marcador {"{text}"}.
translate-err-host-placeholder = Els marcadors no poden aparèixer al domini.
translate-err-limit = Es poden afegir fins a 5 serveis de traducció personalitzats.
translate-custom-no-target-hint = Servei personalitzat de destinació fixa: Tradueix s'obre directament.

# Clipboard History (Opt-in, RAM-only)
action-history = Historial
settings-clipboard-off = Porta-retalls · Desactivat
settings-clipboard-on = Porta-retalls · { $count }
clipboard-title = Historial del porta-retalls
clipboard-enable = Activa l'historial del porta-retalls
clipboard-ram-note = Només a la RAM · mai escrit al disc
clipboard-memory-label = Memòria del porta-retalls
clipboard-memory-off = Desactivat
clipboard-memory-budget = { $count } / { $limit } elements ({ $pct }%)
clipboard-memory-live = Usat: { $used } · Límit: { $max } ({ $per } / element)
clipboard-memory-system = App (privada): { $app } · RAM del sistema: { $avail } / { $total } lliure
clipboard-custom = Personalitzat
clipboard-unit-sec = seg
clipboard-unit-min = min
clipboard-unit-hour = h
clipboard-ttl-label = Temps de retenció
clipboard-ttl-session = Sessió
clipboard-limit-label = Màxim d'elements
clipboard-types-label = Tipus de contingut a desar
clipboard-type-text = Text pla
clipboard-type-url = Enllaços (URL)
clipboard-type-path = Rutes de fitxers / carpetes
clipboard-type-email = Adreces de correu
clipboard-type-code = Codi / identificador (slug)
clipboard-security-label = Seguretat i privadesa
clipboard-skip-sensitive = Omet contrasenyes i claus
clipboard-clear-lock = Neteja en bloquejar o suspendre
clipboard-pm-note = Els continguts protegits per gestors de contrasenyes sempre es bloquegen.
clipboard-clear-now = Neteja l'historial
clipboard-reset = Predeterminats
clipboard-age-now = ara
clipboard-age-sec = { $n } seg
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } h
toast-history-cleared = Historial del porta-retalls netejat.

theme-picker-title = Tema i transparència
theme-picker-opacity = Opacitat
theme-picker-opacity-hint = Els valors més baixos mostren més fons darrere la barra; 100% usa un fons sòlid.
theme-picker-default-tag = Predeterminat
theme-picker-solid-tag = Sòlid
theme-picker-reset-opacity = Valor del tema
theme-picker-wallpaper-hint = S'adapta automàticament al color dominant del fons d'escriptori.
