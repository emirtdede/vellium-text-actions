# Vellium Text Actions - Italiano (it)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (In pausa)
tray-settings = Impostazioni
tray-enabled = Attivo
tray-about = Informazioni
tray-exit = Esci
toast-save-failed = Impossibile salvare la preferenza.
toast-hotkey-conflict = La scorciatoia Ctrl+Alt+Maiusc+Spazio è già utilizzata da un'altra app.
toast-startup-failed = Impossibile aggiornare l'avvio automatico con Windows.
toast-replace-copied = Testo convertito copiato negli appunti. Premi Ctrl+V per incollare.
toast-replace-failed = Impossibile sostituire o copiare il testo.
toast-plain-copied = Testo normale copiato negli appunti.
toast-plain-failed = Impossibile copiare il testo negli appunti.
toast-lang-preflight-failed = Impossibile verificare il pacchetto lingua selezionato. Viene mantenuta la lingua attuale.
toast-lang-restart-failed = Impossibile riavviare automaticamente Vellium Text Actions. Lingua precedente ripristinata.

# Toolbar & Radial Wheel Actions
action-cut = Taglia
action-copy = Copia
action-copied = Copiato
action-paste = Incolla
action-delete = Elimina
action-search = Cerca
action-translate = Traduci
action-transform = Trasforma
action-more = Altro

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Indietro
panel-prev = ‹ Precedente
panel-next = Successivo ›
panel-copy-plain = Copia come testo normale
panel-copy-plain-radial =
    Copia testo
    normale
panel-transform-more = Trasforma ›
panel-open-link = Apri collegamento
panel-open-link-radial =
    Apri
    link
panel-translate-online = Traduci (online)
panel-settings = Impostazioni
panel-stats = { $words } { $words ->
    [one] parola
   *[other] parole
} · { $chars } { $chars ->
    [one] carattere
   *[other] caratteri
} · { $lines } { $lines ->
    [one] riga
   *[other] righe
}
panel-stats-radial =
    { $words } { $words ->
        [one] parola
       *[other] parole
    }
    { $chars } car. · { $lines } rig.

# Settings Window
settings-window-title = Vellium Text Actions · Impostazioni
settings-section-appearance = Aspetto
settings-section-behavior = Comportamento
settings-section-visible = Azioni visibili
settings-section-preview = Anteprima
settings-auto-saved = Salvataggio automatico
settings-backdrop = Sfondo
settings-field-theme = Tema
settings-field-language = Lingua
settings-field-layout = Layout
settings-field-content = Contenuto pulsanti
settings-field-size = Dimensione
settings-field-search = Motore di ricerca
settings-field-translation = Servizio e lingua di traduzione
settings-field-transform = Pulsante Trasforma
settings-theme-wallpaper = Sfondo
settings-theme-glass = Vetro
settings-theme-light-glass = Vetro chiaro
settings-theme-mono = Monocromo
settings-theme-ocean = Oceano
settings-theme-forest = Foresta
settings-theme-sunset = Tramonto
settings-theme-rose = Rosa
settings-theme-violet = Viola
settings-theme-amoled = Nero AMOLED
settings-theme-white = Bianco puro
settings-theme-gray = Grigio scuro
settings-theme-smoked-glass = Vetro fumé
settings-theme-midnight = Mezzanotte
settings-theme-nord = Nord
settings-theme-amber = Ambra
settings-layout-horizontal = Orizzontale
settings-layout-vertical-list = Verticale (elenco)
settings-layout-vertical-stack = Verticale (in colonna)
settings-layout-radial = Ruota radiale
settings-content-both = Icona e testo
settings-content-icon = Solo icona
settings-content-label = Solo testo
settings-size-xs = Molto piccolo
settings-size-sm = Piccolo
settings-size-md = Normale
settings-size-lg = Grande
settings-size-xl = Molto grande
settings-transform-none = Nessuna (0) · Personalizza
settings-transform-all = Tutte ({ $total }) · Personalizza
settings-transform-selected = { $count } selezionate · { $first }
settings-enabled = Attivo
settings-startup = Avvia con Windows
settings-restore = Ripristina predefiniti
settings-about = Informazioni
settings-exit = Esci

# Global Language Picker & Continents
lang-picker-title = Lingua
lang-picker-heading = Lingua globale ({ $total })
lang-picker-restart-note = Cambiando lingua l'app si riavvia automaticamente e carica solo quella lingua.
lang-picker-system = Sistema (Automatico)
lang-picker-system-detected = Sistema · { $name }
lang-picker-close = Chiudi
lang-picker-rtl-badge = RTL
continent-all = Tutte
continent-europe = Europa
continent-americas = Americhe
continent-asia = Asia
continent-africa = Africa
continent-oceania = Oceania

# Transform Picker Dialog
picker-title = Opzioni di trasformazione
picker-heading = Trasforma ({ $count }/{ $total })
picker-select-all = Seleziona tutto
picker-deselect-all = Deseleziona tutto
picker-reset-order = Ripristina ordine
picker-hint-empty = Scegli almeno 1 opzione · 1: diretto · 2+: menu
picker-hint-default = 1 esegue subito · 2+ apre il menu · Alt+↑↓ riordina
picker-done = Fatto

# Text Transforms
transform-upper = MAIUSCOLO
transform-lower = minuscolo
transform-title = Iniziali Maiuscole
transform-sentence = Stile frase
transform-swap = Inverti maiuscole/minuscole
transform-trim = Rimuovi spazi esterni
transform-collapse = Comprimi spazi ripetuti
transform-remove-blank-lines = Rimuovi righe vuote
transform-remove-breaks = Rimuovi interruzioni di riga
transform-join-lines = Unisci righe
transform-unique-lines = Rimuovi righe duplicate
transform-sort-lines = Ordina righe
transform-reverse-lines = Inverti ordine righe
transform-normalize = Normalizza Unicode (NFC)
transform-url-encode = Codifica URL
transform-url-decode = Decodifica URL
transform-html-escape = Escape HTML
transform-html-unescape = Unescape HTML
transform-base64-encode = Codifica Base64
transform-base64-decode = Decodifica Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Informazioni e note legali
about-heading = Informazioni e note legali
about-subtitle = Identità aziendale ufficiale, collegamenti legali e impegno per la sicurezza dei dati di Vellium Teknoloji Anonim Şirketi
about-entity = Entità legale
about-website = Sito ufficiale
about-github = GitHub ufficiale
about-channel = Canale di distribuzione
about-sponsor = Sostieni il progetto
about-msix-publisher = Editore Windows MSIX
about-version = Versione applicazione
about-copy = Copia
about-copied = Copiato
about-privacy-title = Privacy e sicurezza locale
about-privacy-body = Questa app funziona localmente e offline per impostazione predefinita. Nessun traffico di rete in background, nessuna telemetria, nessun keylogging né screenshot. La cronologia opzionale degli appunti in RAM è disattivata per default e non scrive mai su disco. Nei campi password la barra si nasconde automaticamente. Cerca e Traduci si aprono solo al clic.
about-store-source-title = Microsoft Store e fonte legale ufficiale
about-store-source-link = Informazioni aziendali (ufficiali) →
about-contacts-title = Indirizzi di contatto ufficiali
about-contact-0 = Contatti aziendali generali e partnership
about-contact-1 = Assistenza utenti e supporto
about-contact-2 = Privacy, richieste KVKK e GDPR
about-contact-3 = Termini d'uso, EULA, copyright e marchi
about-contact-4 = Politica di sicurezza e segnalazione vulnerabilità
about-contact-5 = Fatturazione, pagamenti e abbonamenti
about-legal-title = Documenti legali online (vellium.dev)
about-legal-0 = Centro legale
about-legal-1 = Informazioni aziendali
about-legal-2 = Informativa sulla privacy
about-legal-3 = Termini di servizio (EULA)
about-legal-4 = Politica di supporto
about-legal-5 = Approccio alla sicurezza
about-legal-6 = Segnalazione vulnerabilità
about-legal-7 = Informativa privacy KVKK
about-legal-8 = Politica sui cookie
about-legal-9 = Uso accettabile
about-legal-10 = Informativa sull'uso dell'IA
about-legal-11 = Politica sui marchi
about-legal-12 = Richieste sui dati personali
about-legal-13 = Centro legale dei prodotti
about-legal-14 = Contatti
about-social-title = Social ufficiali e community
about-msrefs-title = Risorse ufficiali Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Livello visivo Windows Composition
about-msref-2 = Microsoft Learn · Direct2D e DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · API Windows per Rust (windows-rs)
about-licenses-title = Licenze open source di terze parti
about-licenses-subtitle = Dipendenze Rust reali e note di licenza utilizzate in questa app
about-third-party-notice = Avviso di terze parti

# Setup & Uninstall (640x420)
installer-setup-title = Installazione di Vellium Text Actions
installer-uninstall-title = Disinstalla Vellium Text Actions
installer-welcome-install = Il programma installerà Vellium Text Actions { $ver } su questo computer.
installer-welcome-upgrade = Il programma aggiornerà Vellium Text Actions dalla versione { $old } alla { $ver }.
installer-cta-install = Installa
installer-cta-update = Aggiorna
installer-options-btn = Opzioni
installer-hide-btn = Nascondi
installer-footer-caption = Esecuzione 100% locale · Zero telemetria e privacy completa.
installer-language-label = Lingua
installer-dir-label = Cartella di installazione
installer-browse-btn = Cambia...
installer-opt-desktop = Crea collegamento sul desktop
installer-opt-start-menu = Crea collegamento nel menu Start
installer-opt-autostart = Avvia Vellium Text Actions all'accesso
installer-options-hint = Puoi modificare queste preferenze in seguito nelle Impostazioni dell'app.
installer-disk-space = Vellium Text Actions richiede circa { $mb } MB di spazio su disco.
installer-installing-title = Installazione di Vellium Text Actions...
installer-updating-title = Aggiornamento di Vellium Text Actions...
installer-uninstalling-title = Rimozione di Vellium Text Actions...
installer-stage-validate = Verifica della cartella di destinazione...
installer-stage-stop = Chiusura dell'istanza in esecuzione...
installer-stage-copy = Copia dei file dell'applicazione...
installer-stage-shortcuts = Creazione collegamenti e registrazione Windows...
installer-stage-finalize = Completamento dell'installazione...
installer-stage-remove-shortcuts = Rimozione collegamenti e voci di registro...
installer-stage-remove-files = Pulizia dei file dell'applicazione...
installer-done-title = Vellium Text Actions è pronto
installer-done-desc = Installazione completata. Seleziona qualsiasi testo per usare subito la barra flottante.
installer-close-btn = Chiudi
installer-launch-btn = Avvia Vellium Text Actions
installer-uninstall-heading = Disinstalla Vellium Text Actions
installer-uninstall-desc = Verranno rimossi Vellium Text Actions { $ver } e i collegamenti dal desktop e dal menu Start.
installer-uninstall-data-label = Elimina anche le mie preferenze e impostazioni salvate
installer-uninstall-data-hint = Salvate in HKCU\Software\Vellium\Vellium Text Actions. Conservale se pensi di reinstallare.
installer-cancel-btn = Annulla
installer-uninstall-btn = Disinstalla
installer-uninstalled-title = Vellium Text Actions è stato rimosso
installer-uninstalled-kept-desc = L'applicazione è stata rimossa. Le tue preferenze sono state conservate.
installer-uninstalled-deleted-desc = L'applicazione e tutte le preferenze locali sono state rimosse.
installer-failed-install-title = Installazione non completata
installer-failed-uninstall-title = Disinstallazione non completata
installer-copy-details-btn = Copia dettagli
installer-copied-btn = Copiato
installer-err-dir-access = Impossibile creare o scrivere nella cartella di destinazione. Scegli un'altra cartella.
installer-err-copy-files = Impossibile copiare i file dell'app. Chiudi Vellium Text Actions se è aperto e riprova.
installer-err-shortcuts = Impossibile aggiornare collegamenti o registro Windows. Le modifiche sono state annullate.
installer-err-remove-files = Impossibile rimuovere i file. Un file potrebbe essere in uso o l'accesso è negato.
installer-err-generic-install = Impossibile completare l'installazione a causa di un errore di sistema.
installer-err-details-prefix = Dettagli:
installer-val-empty = La cartella di installazione non può essere vuota.
installer-val-control = Il percorso non può contenere caratteri di controllo.
installer-val-absolute = La cartella di installazione deve essere un percorso assoluto.
installer-val-local-drive = La cartella di installazione deve trovarsi su un'unità locale (es. C:\...).
installer-val-relative = Il percorso non può contenere segmenti relativi (. o ..).
installer-val-trailing = I nomi delle cartelle non possono terminare con un punto o uno spazio.
installer-val-illegal-chars = La cartella contiene caratteri non validi per Windows.
installer-val-reserved-device = Il percorso non può contenere nomi di dispositivi Windows riservati.
installer-val-system-dir = Le directory di sistema non possono essere usate come destinazione.
installer-val-subfolder = Scegli una sottocartella dedicata invece della radice dell'unità.
installer-val-reparse = La destinazione non può attraversare un collegamento simbolico o una giunzione.

# Accent Color & Customizable More Menu
toast-appended-copied = Testo selezionato aggiunto agli appunti.
panel-append-clipboard = Aggiungi agli appunti
panel-append-clipboard-radial =
    Aggiungi
    appunti
panel-send-email = Invia e-mail
panel-send-email-radial =
    Invia
    e-mail
panel-wrap-quotes = Racchiudi tra virgolette
panel-wrap-quotes-radial =
    Tra
    virgolette
panel-wrap-code = Racchiudi come codice
panel-wrap-code-radial =
    Come
    codice
settings-field-accent = Colore principale
settings-field-more = Pulsante Altro
accent-system = Predefinito di sistema
settings-more-none = Nessuno (0) · Personalizza
settings-more-all = Tutti ({ $total }) · Personalizza
settings-more-selected = { $count } selezionati · { $first }
accent-picker-title = Colore principale
accent-picker-heading = Colore principale
accent-picker-system = Colore di sistema
accent-picker-apply = Applica
accent-picker-hint = Inserisci un codice #RRGGBB o scegli dalla tavolozza
accent-picker-invalid = Codice colore non valido · Esempio: #0078D4
accent-picker-status-system = Uso del colore di sistema di Windows
more-picker-title = Opzioni di Altro
more-picker-heading = Altro ({ $count }/{ $total })
more-picker-smart-badge = Intelligente
more-picker-smart-tip-calc = Mostrato solo quando si seleziona un'espressione matematica (es. 125 * 4).
more-picker-smart-tip-link = Mostrato solo quando si seleziona un link http:// o https://.
more-picker-smart-tip-email = Mostrato solo quando si seleziona un indirizzo e-mail valido.
more-picker-hint-empty = Seleziona almeno 1 opzione per mostrare il menu
more-picker-hint-default = Gli elementi intelligenti appaiono solo sul testo compatibile · Alt+↑↓ ordine
more-item-quick-calc = Calcolo rapido (= risultato)
more-item-transform = Menu Trasforma
more-item-stats = Conteggio parole e caratteri

# Search & Translation Pickers
settings-search-none = Nessuno (0) · Personalizza
settings-search-selected = { $count } selezionati · { $first }
settings-translate-none = Nessuna lingua
settings-translate-selected = { $provider } · { $count } lingue
search-picker-title = Vellium Text Actions · Motore di ricerca
search-picker-heading = Motori di ricerca
search-picker-custom-heading = Aggiungi motore personalizzato
search-picker-name-placeholder = Nome (es. MDN)
search-picker-url-hint = Usa {"{query}"} nell'URL
search-picker-add = Aggiungi
search-picker-https-note = Sono accettati solo indirizzi HTTPS.
search-picker-err-name = Inserisci un nome valido (max 40 caratteri).
search-picker-err-https = L'indirizzo deve iniziare con https://.
search-picker-err-placeholder = L'URL deve includere {"{query}"}.
search-picker-err-url = Inserisci un dominio e un URL HTTPS validi.
search-picker-err-limit = Puoi aggiungere fino a 5 motori personalizzati.
search-picker-hint-none = Nessuno selezionato: il pulsante Cerca è disattivato
search-picker-hint-direct = 1 selezionato: il pulsante Cerca apre direttamente
search-picker-hint-menu = { $count } selezionati: Cerca apre un menu in questo ordine
translate-picker-title = Vellium Text Actions · Traduzione
translate-picker-heading = Servizio di traduzione e lingue
translate-picker-selected-tab = Selezionate
translate-target-auto = Lingua dell'app (Automatica)
translate-picker-unsupported = Non supportata
translate-picker-hint-none = Nessuna lingua: il pulsante Traduci è disattivato
translate-picker-hint-direct = 1 lingua: il pulsante Traduci apre direttamente
translate-picker-hint-menu = { $count } lingue: Traduci apre un menu in questo ordine
translate-picker-hint-unsupported = Il servizio scelto non supporta { $count } lingue selezionate
translate-field-service = Servizio di traduzione
translate-field-source = Lingua di origine
translate-source-auto = Rilevamento automatico
translate-field-targets = Lingue di destinazione
translate-add-custom = Aggiungi servizio personalizzato
translate-custom-name-placeholder = Nome (es. Kagi)
translate-custom-url-hint = Usa {"{text}"} (opzionali {"{from}"}, {"{to}"})
translate-err-missing-text = L'URL deve includere il segnaposto {"{text}"}.
translate-err-host-placeholder = I segnaposto non possono comparire nel dominio.
translate-err-limit = Puoi aggiungere fino a 5 servizi di traduzione personalizzati.
translate-custom-no-target-hint = Servizio a destinazione fissa: Traduci si apre direttamente.

# Clipboard History (Opt-in, RAM-only)
action-history = Cronologia
settings-clipboard-off = Appunti · Disattivata
settings-clipboard-on = Appunti · { $count }
clipboard-title = Cronologia appunti
clipboard-enable = Attiva cronologia appunti
clipboard-ram-note = Solo in RAM · mai scritta su disco
clipboard-memory-label = Memoria appunti
clipboard-memory-off = Disattivo
clipboard-memory-budget = { $count } / { $limit } elementi ({ $pct }%)
clipboard-memory-live = Usati: { $used } · Limite: { $max } ({ $per } / elemento)
clipboard-memory-system = App (privata): { $app } · RAM di sistema: { $avail } / { $total } libera
clipboard-custom = Personal.
clipboard-unit-sec = sec
clipboard-unit-min = min
clipboard-unit-hour = ore
clipboard-ttl-label = Durata di conservazione
clipboard-ttl-session = Sessione
clipboard-limit-label = Numero massimo di elementi
clipboard-types-label = Tipi di contenuto da salvare
clipboard-type-text = Testo semplice
clipboard-type-url = Collegamenti (URL)
clipboard-type-path = Percorsi di file / cartelle
clipboard-type-email = Indirizzi e-mail
clipboard-type-code = Codice / identificatore (slug)
clipboard-security-label = Sicurezza e privacy
clipboard-skip-sensitive = Salta password e chiavi simili
clipboard-clear-lock = Svuota al blocco schermo o sospensione
clipboard-pm-note = Gli appunti protetti dai gestori di password sono sempre bloccati.
clipboard-clear-now = Svuota cronologia
clipboard-reset = Predefiniti
clipboard-age-now = ora
clipboard-age-sec = { $n } sec
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } ore
toast-history-cleared = Cronologia appunti svuotata.

theme-picker-title = Tema e trasparenza
theme-picker-opacity = Opacità
theme-picker-opacity-hint = Valori più bassi mostrano di più dietro la barra; 100% usa una superficie piena.
theme-picker-default-tag = Predefinito
theme-picker-solid-tag = Pieno
theme-picker-reset-opacity = Predefinito tema
theme-picker-wallpaper-hint = Si adatta automaticamente al colore dominante dello sfondo del desktop.
