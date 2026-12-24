# Vellium Text Actions - Français (fr)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (En pause)
tray-settings = Paramètres
tray-enabled = Activé
tray-about = À propos
tray-exit = Quitter
toast-save-failed = Impossible d'enregistrer la préférence.
toast-hotkey-conflict = Le raccourci Ctrl+Alt+Maj+Espace est déjà utilisé par une autre application.
toast-startup-failed = Impossible de mettre à jour le démarrage avec Windows.
toast-replace-copied = Texte converti copié dans le presse-papiers. Appuyez sur Ctrl+V pour coller.
toast-replace-failed = Impossible de remplacer ou de copier le texte.
toast-plain-copied = Texte brut copié dans le presse-papiers.
toast-plain-failed = Impossible de copier le texte dans le presse-papiers.
toast-lang-preflight-failed = Impossible de vérifier le pack de langue sélectionné. La langue actuelle est conservée.
toast-lang-restart-failed = Impossible de redémarrer Vellium Text Actions automatiquement. La langue précédente a été restaurée.

# Toolbar & Radial Wheel Actions
action-cut = Couper
action-copy = Copier
action-copied = Copié
action-paste = Coller
action-delete = Supprimer
action-search = Rechercher
action-translate = Traduire
action-transform = Transformer
action-more = Plus

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Retour
panel-prev = ‹ Précédent
panel-next = Suivant ›
panel-copy-plain = Copier en texte brut
panel-copy-plain-radial =
    Copier en
    texte brut
panel-transform-more = Transformer ›
panel-open-link = Ouvrir le lien
panel-open-link-radial =
    Ouvrir
    le lien
panel-translate-online = Traduire (en ligne)
panel-settings = Paramètres
panel-stats = { $words } { $words ->
    [one] mot
   *[other] mots
} · { $chars } { $chars ->
    [one] caractère
   *[other] caractères
} · { $lines } { $lines ->
    [one] ligne
   *[other] lignes
}
panel-stats-radial =
    { $words } { $words ->
        [one] mot
       *[other] mots
    }
    { $chars } car. · { $lines } lig.

# Settings Window
settings-window-title = Vellium Text Actions · Paramètres
settings-section-appearance = Apparence
settings-section-behavior = Comportement
settings-section-visible = Actions visibles
settings-section-preview = Aperçu
settings-auto-saved = Enregistrement automatique
settings-backdrop = Arrière-plan
settings-field-theme = Thème
settings-field-language = Langue
settings-field-layout = Disposition
settings-field-content = Contenu des boutons
settings-field-size = Taille
settings-field-search = Moteur de recherche
settings-field-translation = Service et langue de traduction
settings-field-transform = Bouton Transformer
settings-theme-wallpaper = Fond d'écran
settings-theme-glass = Verre
settings-theme-light-glass = Verre clair
settings-theme-mono = Monochrome
settings-theme-ocean = Océan
settings-theme-forest = Forêt
settings-theme-sunset = Coucher de soleil
settings-theme-rose = Rose
settings-theme-violet = Violet
settings-theme-amoled = Noir AMOLED
settings-theme-white = Blanc pur
settings-theme-gray = Gris foncé
settings-theme-smoked-glass = Verre fumé
settings-theme-midnight = Minuit
settings-theme-nord = Nord
settings-theme-amber = Ambre
settings-layout-horizontal = Horizontale
settings-layout-vertical-list = Verticale (liste)
settings-layout-vertical-stack = Verticale (empilée)
settings-layout-radial = Roue radiale
settings-content-both = Icône et texte
settings-content-icon = Icône uniquement
settings-content-label = Texte uniquement
settings-size-xs = Très petite
settings-size-sm = Petite
settings-size-md = Normale
settings-size-lg = Grande
settings-size-xl = Très grande
settings-transform-none = Aucune (0) · Personnaliser
settings-transform-all = Toutes ({ $total }) · Personnaliser
settings-transform-selected = { $count } sélectionnées · { $first }
settings-enabled = Activé
settings-startup = Lancer avec Windows
settings-restore = Rétablir par défaut
settings-about = À propos
settings-exit = Quitter

# Global Language Picker & Continents
lang-picker-title = Langue
lang-picker-heading = Langues mondiales ({ $total })
lang-picker-restart-note = Le changement de langue redémarre automatiquement l'application et ne charge que cette langue.
lang-picker-system = Système (Automatique)
lang-picker-system-detected = Système · { $name }
lang-picker-close = Fermer
lang-picker-rtl-badge = RTL
continent-all = Toutes
continent-europe = Europe
continent-americas = Amériques
continent-asia = Asie
continent-africa = Afrique
continent-oceania = Océanie

# Transform Picker Dialog
picker-title = Options de transformation
picker-heading = Transformer ({ $count }/{ $total })
picker-select-all = Tout sélectionner
picker-deselect-all = Tout désélectionner
picker-reset-order = Réinitialiser l'ordre
picker-hint-empty = Sélectionnez au moins 1 option · 1 : direct · 2+ : menu
picker-hint-default = 1 s'exécute directement · 2+ ouvre le menu · Alt+↑↓ réorganiser
picker-done = Terminé

# Text Transforms
transform-upper = MAJUSCULES
transform-lower = minuscules
transform-title = Casse de titre
transform-sentence = Casse de phrase
transform-swap = Inverser la casse
transform-trim = Supprimer les espaces aux bords
transform-collapse = Réduire les espaces répétés
transform-remove-blank-lines = Supprimer les lignes vides
transform-remove-breaks = Supprimer les sauts de ligne
transform-join-lines = Fusionner les lignes
transform-unique-lines = Supprimer les lignes en double
transform-sort-lines = Trier les lignes
transform-reverse-lines = Inverser l'ordre des lignes
transform-normalize = Normaliser Unicode (NFC)
transform-url-encode = Encoder en URL
transform-url-decode = Décoder l'URL
transform-html-escape = Échapper le HTML
transform-html-unescape = Déséchapper le HTML
transform-base64-encode = Encoder en Base64
transform-base64-decode = Décoder le Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · À propos et mentions légales
about-heading = À propos et mentions légales
about-subtitle = Identité officielle, liens juridiques et engagement de sécurité des données de Vellium Teknoloji Anonim Şirketi
about-entity = Entité juridique
about-website = Site officiel
about-github = GitHub officiel
about-channel = Canal de distribution
about-sponsor = Soutenir le projet
about-msix-publisher = Éditeur Windows MSIX
about-version = Version de l'application
about-copy = Copier
about-copied = Copié
about-privacy-title = Confidentialité et sécurité locale
about-privacy-body = Cette application fonctionne localement et hors ligne par défaut. Aucun trafic réseau en arrière-plan, aucune télémétrie, aucune capture de frappe ni d'écran. L'historique facultatif du presse-papiers en RAM est désactivé par défaut et n'écrit jamais sur le disque. Les champs de mot de passe masquent la barre automatiquement. Rechercher et Traduire ne s'ouvrent qu'au clic.
about-store-source-title = Microsoft Store et source juridique officielle
about-store-source-link = Informations sur l'entreprise (source officielle) →
about-contacts-title = Adresses de contact officielles
about-contact-0 = Contact général et partenariats
about-contact-1 = Assistance utilisateurs et aide
about-contact-2 = Confidentialité, demandes KVKK et RGPD
about-contact-3 = Conditions d'utilisation, CLUF, droits d'auteur et marques
about-contact-4 = Politique de sécurité et divulgation de vulnérabilités
about-contact-5 = Facturation, paiements et abonnements
about-legal-title = Documents juridiques en ligne (vellium.dev)
about-legal-0 = Centre juridique
about-legal-1 = Informations sur l'entreprise
about-legal-2 = Politique de confidentialité
about-legal-3 = Conditions d'utilisation (CLUF)
about-legal-4 = Politique d'assistance
about-legal-5 = Approche de sécurité
about-legal-6 = Divulgation de vulnérabilités
about-legal-7 = Avis de confidentialité KVKK
about-legal-8 = Politique relative aux cookies
about-legal-9 = Utilisation acceptable
about-legal-10 = Avis sur l'utilisation de l'IA
about-legal-11 = Politique relative aux marques
about-legal-12 = Demandes de données personnelles
about-legal-13 = Centre juridique des produits
about-legal-14 = Contact
about-social-title = Réseaux sociaux officiels et communauté
about-msrefs-title = Ressources officielles Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Couche visuelle Windows Composition
about-msref-2 = Microsoft Learn · Direct2D et DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · API Windows pour Rust (windows-rs)
about-licenses-title = Licences open source tierces
about-licenses-subtitle = Dépendances Rust réelles et avis de licence utilisés dans cette application
about-third-party-notice = Avis tiers

# Setup & Uninstall (640x420)
installer-setup-title = Installation de Vellium Text Actions
installer-uninstall-title = Désinstaller Vellium Text Actions
installer-welcome-install = Le programme va installer Vellium Text Actions { $ver } sur cet ordinateur.
installer-welcome-upgrade = Le programme va mettre à jour Vellium Text Actions de la version { $old } vers { $ver }.
installer-cta-install = Installer
installer-cta-update = Mettre à jour
installer-options-btn = Options
installer-hide-btn = Masquer
installer-footer-caption = Exécution 100 % locale · Zéro télémétrie, confidentialité totale.
installer-language-label = Langue
installer-dir-label = Dossier d'installation
installer-browse-btn = Modifier...
installer-opt-desktop = Créer un raccourci sur le bureau
installer-opt-start-menu = Créer un raccourci dans le menu Démarrer
installer-opt-autostart = Démarrer Vellium Text Actions à l'ouverture de session
installer-options-hint = Vous pourrez modifier ces préférences plus tard dans les Paramètres de l'application.
installer-disk-space = Vellium Text Actions nécessite environ { $mb } Mo d'espace disque.
installer-installing-title = Installation de Vellium Text Actions...
installer-updating-title = Mise à jour de Vellium Text Actions...
installer-uninstalling-title = Suppression de Vellium Text Actions...
installer-stage-validate = Vérification du dossier de destination...
installer-stage-stop = Fermeture de l'instance en cours...
installer-stage-copy = Copie des fichiers de l'application...
installer-stage-shortcuts = Création des raccourcis et inscription Windows...
installer-stage-finalize = Finalisation de l'installation...
installer-stage-remove-shortcuts = Suppression des raccourcis et des entrées Windows...
installer-stage-remove-files = Nettoyage des fichiers de l'application...
installer-done-title = Vellium Text Actions est prêt
installer-done-desc = L'installation est terminée. Sélectionnez n'importe quel texte pour utiliser la barre flottante.
installer-close-btn = Fermer
installer-launch-btn = Lancer Vellium Text Actions
installer-uninstall-heading = Désinstaller Vellium Text Actions
installer-uninstall-desc = Cette action supprimera Vellium Text Actions { $ver } ainsi que les raccourcis du bureau et du menu Démarrer.
installer-uninstall-data-label = Supprimer également mes préférences et paramètres enregistrés
installer-uninstall-data-hint = Stockés dans HKCU\Software\Vellium\Vellium Text Actions. Conservez-les pour une réinstallation ultérieure.
installer-cancel-btn = Annuler
installer-uninstall-btn = Désinstaller
installer-uninstalled-title = Vellium Text Actions a été supprimé
installer-uninstalled-kept-desc = L'application a été supprimée. Vos préférences ont été conservées.
installer-uninstalled-deleted-desc = L'application et toutes vos préférences locales ont été supprimées.
installer-failed-install-title = L'installation a échoué
installer-failed-uninstall-title = La désinstallation a échoué
installer-copy-details-btn = Copier les détails
installer-copied-btn = Copié
installer-err-dir-access = Impossible de créer ou d'écrire dans le dossier de destination. Choisissez un autre dossier.
installer-err-copy-files = Impossible de copier les fichiers de l'application. Fermez Vellium Text Actions et réessayez.
installer-err-shortcuts = Impossible de mettre à jour les raccourcis ou l'inscription Windows. Les modifications ont été annulées.
installer-err-remove-files = Impossible de supprimer les fichiers. Un fichier est peut-être utilisé ou l'accès est refusé.
installer-err-generic-install = L'installation n'a pas pu aboutir en raison d'une erreur système.
installer-err-details-prefix = Détails :
installer-val-empty = Le dossier d'installation ne peut pas être vide.
installer-val-control = Le chemin d'installation ne peut pas contenir de caractères de contrôle.
installer-val-absolute = Le dossier d'installation doit être un chemin absolu.
installer-val-local-drive = Le dossier d'installation doit être sur un lecteur local (ex. C:\...).
installer-val-relative = Le chemin d'installation ne peut pas contenir de segments relatifs (. ou ..).
installer-val-trailing = Les noms de dossier ne peuvent pas se terminer par un point ou un espace.
installer-val-illegal-chars = Le dossier d'installation contient des caractères de chemin Windows non valides.
installer-val-reserved-device = Le chemin ne peut pas contenir de noms de périphériques Windows réservés.
installer-val-system-dir = Les répertoires système ne peuvent pas servir de destination d'installation.
installer-val-subfolder = Choisissez un sous-dossier dédié plutôt que la racine d'un lecteur.
installer-val-reparse = La destination ne peut pas traverser un lien symbolique ou une jonction de répertoire.

# Accent Color & Customizable More Menu
toast-appended-copied = Texte sélectionné ajouté au presse-papiers.
panel-append-clipboard = Ajouter au presse-papiers
panel-append-clipboard-radial =
    Ajouter au
    presse-pap.
panel-send-email = Envoyer un e-mail
panel-send-email-radial =
    Envoyer
    un e-mail
panel-wrap-quotes = Mettre entre guillemets
panel-wrap-quotes-radial =
    Entre
    guillemets
panel-wrap-code = Mettre en bloc de code
panel-wrap-code-radial =
    Mettre
    en code
settings-field-accent = Couleur d'accentuation
settings-field-more = Bouton Plus
accent-system = Couleur du système
settings-more-none = Aucun (0) · Personnaliser
settings-more-all = Tout ({ $total }) · Personnaliser
settings-more-selected = { $count } sélectionnés · { $first }
accent-picker-title = Couleur d'accentuation
accent-picker-heading = Couleur d'accentuation
accent-picker-system = Couleur du système
accent-picker-apply = Appliquer
accent-picker-hint = Saisissez un code #RRGGBB ou choisissez dans la palette
accent-picker-invalid = Code couleur invalide · Exemple : #0078D4
accent-picker-status-system = Couleur système Windows utilisée
more-picker-title = Options de Plus
more-picker-heading = Plus ({ $count }/{ $total })
more-picker-smart-badge = Contextuel
more-picker-smart-tip-calc = Affiché uniquement lorsqu'une expression mathématique est sélectionnée (ex. 125 * 4).
more-picker-smart-tip-link = Affiché uniquement lorsqu'un lien http:// ou https:// est sélectionné.
more-picker-smart-tip-email = Affiché uniquement lorsqu'une adresse e-mail valide est sélectionnée.
more-picker-hint-empty = Sélectionnez au moins 1 option pour afficher le menu
more-picker-hint-default = Les éléments contextuels n'apparaissent que si le texte correspond · Alt+↑↓ ordre
more-item-quick-calc = Calcul rapide (= résultat)
more-item-transform = Menu Transformer
more-item-stats = Nombre de mots et de caractères

# Search & Translation Pickers
settings-search-none = Aucun (0) · Personnaliser
settings-search-selected = { $count } sélectionnés · { $first }
settings-translate-none = Aucune langue
settings-translate-selected = { $provider } · { $count } langues
search-picker-title = Vellium Text Actions · Moteur de recherche
search-picker-heading = Moteurs de recherche
search-picker-custom-heading = Ajouter un moteur personnalisé
search-picker-name-placeholder = Nom (ex. MDN)
search-picker-url-hint = Utilisez {"{query}"} dans l'URL
search-picker-add = Ajouter
search-picker-https-note = Seules les adresses HTTPS sont acceptées.
search-picker-err-name = Saisissez un nom valide (40 caractères max.).
search-picker-err-https = L'adresse doit commencer par https://.
search-picker-err-placeholder = L'URL doit contenir {"{query}"}.
search-picker-err-url = Saisissez un domaine et une URL HTTPS valides.
search-picker-err-limit = Vous pouvez ajouter jusqu'à 5 moteurs personnalisés.
search-picker-hint-none = Aucun sélectionné : le bouton Rechercher est désactivé
search-picker-hint-direct = 1 sélectionné : le bouton Rechercher ouvre directement
search-picker-hint-menu = { $count } sélectionnés : Rechercher ouvre un menu dans cet ordre
translate-picker-title = Vellium Text Actions · Traduction
translate-picker-heading = Service de traduction et langues
translate-picker-selected-tab = Sélectionnées
translate-target-auto = Langue de l'application (Auto)
translate-picker-unsupported = Non pris en charge
translate-picker-hint-none = Aucune langue : le bouton Traduire est désactivé
translate-picker-hint-direct = 1 langue : le bouton Traduire ouvre directement
translate-picker-hint-menu = { $count } langues : Traduire ouvre un menu dans cet ordre
translate-picker-hint-unsupported = Le service choisi ne prend pas en charge { $count } langues choisies
translate-field-service = Service de traduction
translate-field-source = Langue source
translate-source-auto = Détection automatique
translate-field-targets = Langues cibles
translate-add-custom = Ajouter un service personnalisé
translate-custom-name-placeholder = Nom (ex. Kagi)
translate-custom-url-hint = Utilisez {"{text}"} (optionnel {"{from}"}, {"{to}"})
translate-err-missing-text = L'URL doit contenir le paramètre {"{text}"}.
translate-err-host-placeholder = Les paramètres ne peuvent pas figurer dans le domaine.
translate-err-limit = Vous pouvez ajouter jusqu'à 5 services de traduction personnalisés.
translate-custom-no-target-hint = Service à cible fixe : Traduire s'ouvre directement.

# Clipboard History (Opt-in, RAM-only)
action-history = Historique
settings-clipboard-off = Presse-papiers · Désactivé
settings-clipboard-on = Presse-papiers · { $count }
clipboard-title = Historique du presse-papiers
clipboard-enable = Activer l'historique du presse-papiers
clipboard-ram-note = Stocké en RAM uniquement · jamais écrit sur le disque
clipboard-memory-label = Mémoire du presse-papiers
clipboard-memory-off = Désactivé
clipboard-memory-budget = { $count } / { $limit } éléments ({ $pct }%)
clipboard-memory-live = Utilisé : { $used } · Plafond : { $max } ({ $per } / élément)
clipboard-memory-system = App (privée) : { $app } · RAM système : { $avail } / { $total } libre
clipboard-custom = Personn.
clipboard-unit-sec = s
clipboard-unit-min = min
clipboard-unit-hour = h
clipboard-ttl-label = Durée de conservation
clipboard-ttl-session = Session
clipboard-limit-label = Nombre maximal d'éléments
clipboard-types-label = Types de contenu à enregistrer
clipboard-type-text = Texte brut
clipboard-type-url = Liens (URL)
clipboard-type-path = Chemins de fichiers / dossiers
clipboard-type-email = Adresses e-mail
clipboard-type-code = Code / identifiant (slug)
clipboard-security-label = Sécurité et confidentialité
clipboard-skip-sensitive = Ignorer les mots de passe et clés
clipboard-clear-lock = Effacer au verrouillage ou à la veille
clipboard-pm-note = Les contenus protégés par un gestionnaire de mots de passe sont toujours bloqués.
clipboard-clear-now = Effacer l'historique
clipboard-reset = Par défaut
clipboard-age-now = à l'instant
clipboard-age-sec = { $n } s
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } h
toast-history-cleared = Historique du presse-papiers effacé.

theme-picker-title = Thème et transparence
theme-picker-opacity = Opacité
theme-picker-opacity-hint = Les valeurs basses laissent mieux voir l'arrière-plan ; 100 % rend la surface opaque.
theme-picker-default-tag = Par défaut
theme-picker-solid-tag = Opaque
theme-picker-reset-opacity = Défaut du thème
theme-picker-wallpaper-hint = S'adapte automatiquement à la couleur dominante de votre fond d'écran.
