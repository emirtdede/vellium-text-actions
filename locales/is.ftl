# Vellium Text Actions - Íslenska (is)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Í bið)
tray-settings = Stillingar
tray-enabled = Virkt
tray-about = Um forritið
tray-exit = Hætta
toast-save-failed = Ekki tókst að vista stillinguna.
toast-hotkey-conflict = Flýtilykillinn Ctrl+Alt+Shift+Space er þegar í notkun hjá öðru forriti.
toast-startup-failed = Ekki tókst að uppfæra ræsingu með Windows.
toast-replace-copied = Breyttur texti afritaður á klippiborð. Ýttu á Ctrl+V til að líma.
toast-replace-failed = Ekki tókst að skipta út eða afrita textann.
toast-plain-copied = Hreinn texti afritaður á klippiborð.
toast-plain-failed = Ekki tókst að afrita texta á klippiborð.
toast-lang-preflight-failed = Ekki tókst að staðfesta valinn tungumálapakka. Núverandi tungumál helst.
toast-lang-restart-failed = Ekki tókst að endurræsa Vellium Text Actions sjálfkrafa. Fyrra tungumál var endurheimt.

# Toolbar & Radial Wheel Actions
action-cut = Klippa
action-copy = Afrita
action-copied = Afritað
action-paste = Líma
action-delete = Eyða
action-search = Leita
action-translate = Þýða
action-transform = Umbreyta
action-more = Meira

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Til baka
panel-prev = ‹ Fyrri
panel-next = Næsta ›
panel-copy-plain = Afrita hreinan texta
panel-copy-plain-radial =
    Afrita
    hreinan
panel-transform-more = Umbreyta ›
panel-open-link = Opna tengil
panel-open-link-radial =
    Opna
    tengil
panel-translate-online = Þýða (á netinu)
panel-settings = Stillingar
panel-stats = { $words } orð · { $chars } { $chars ->
    [one] stafur
   *[other] stafir
} · { $lines } { $lines ->
    [one] lína
   *[other] línur
}
panel-stats-radial =
    { $words } orð
    { $chars } st · { $lines } ln

# Settings Window
settings-window-title = Vellium Text Actions · Stillingar
settings-section-appearance = Útlit
settings-section-behavior = Hegðun
settings-section-visible = Sýnilegar aðgerðir
settings-section-preview = Forskoðun
settings-auto-saved = Vistast sjálfkrafa
settings-backdrop = Bakgrunnur
settings-field-theme = Þema
settings-field-language = Tungumál
settings-field-layout = Uppsetning
settings-field-content = Innihald hnapps
settings-field-size = Stærð
settings-field-search = Leitarvél
settings-field-translation = Þýðingarþjónusta og tungumál
settings-field-transform = Umbreytingarhnappur
settings-theme-wallpaper = Veggfóður
settings-theme-glass = Gler
settings-theme-light-glass = Ljóst gler
settings-theme-mono = Einslitt
settings-theme-ocean = Haf
settings-theme-forest = Skógur
settings-theme-sunset = Sólsetur
settings-theme-rose = Rós
settings-theme-violet = Fjólublátt
settings-theme-amoled = AMOLED Svart
settings-theme-white = Hreint Hvítt
settings-theme-gray = Dökkgrátt
settings-theme-smoked-glass = Reykgler
settings-theme-midnight = Miðnætti
settings-theme-nord = Nord
settings-theme-amber = Amber
settings-layout-horizontal = Lárétt
settings-layout-vertical-list = Lóðrétt (listi)
settings-layout-vertical-stack = Lóðrétt (staflað)
settings-layout-radial = Hringlaga
settings-content-both = Tákn og texti
settings-content-icon = Aðeins tákn
settings-content-label = Aðeins texti
settings-size-xs = Mjög lítið
settings-size-sm = Lítið
settings-size-md = Venjulegt
settings-size-lg = Stórt
settings-size-xl = Mjög stórt
settings-transform-none = Engin (0) · Sérsníða
settings-transform-all = Allt ({ $total }) · Sérsníða
settings-transform-selected = { $count } valið · { $first }
settings-enabled = Virkt
settings-startup = Ræsa með Windows
settings-restore = Endurstilla sjálfgefið
settings-about = Um forritið
settings-exit = Hætta

# Global Language Picker & Continents
lang-picker-title = Tungumál
lang-picker-heading = Alþjóðleg tungumál ({ $total })
lang-picker-restart-note = Breyting á tungumáli endurræsir forritið sjálfkrafa og hleður aðeins völdu tungumáli.
lang-picker-system = Kerfi (Sjálfvirkt)
lang-picker-system-detected = Kerfi · { $name }
lang-picker-close = Loka
lang-picker-rtl-badge = RTL
continent-all = Öll
continent-europe = Evrópa
continent-americas = Ameríka
continent-asia = Asía
continent-africa = Afríka
continent-oceania = Eyjaálfa

# Transform Picker Dialog
picker-title = Umbreytingarvalkostir
picker-heading = Umbreyta ({ $count }/{ $total })
picker-select-all = Velja allt
picker-deselect-all = Afvelja allt
picker-reset-order = Endurstilla röð
picker-hint-empty = Veldu að minnsta kosti 1 valkost · 1: beint · 2+: valmynd
picker-hint-default = 1 keyrir beint · 2+ opnar valmynd · Alt+↑↓ endurraða
picker-done = Lokið

# Text Transforms
transform-upper = HÁSTAFIR
transform-lower = lágstafir
transform-title = Titilstafir
transform-sentence = Stór stafur í setningu
transform-swap = Víxla há- og lágstöfum
transform-trim = Fjarlægja jaðarbil
transform-collapse = Þjappa endurteknum bilum
transform-remove-blank-lines = Fjarlægja auðar línur
transform-remove-breaks = Fjarlægja línuskil
transform-join-lines = Sameina línur
transform-unique-lines = Fjarlægja tvíteknar línur
transform-sort-lines = Raða línum
transform-reverse-lines = Snúa línuröð við
transform-normalize = Staðla Unicode (NFC)
transform-url-encode = URL-kóða
transform-url-decode = URL-afkóða
transform-html-escape = HTML-varnarstafa
transform-html-unescape = Afkóða HTML-varnarstafi
transform-base64-encode = Base64-kóða
transform-base64-decode = Base64-afkóða

# About & Legal Dialog
about-window-title = Vellium Text Actions · Um og lagalegt
about-heading = Um forritið og lagalegar upplýsingar
about-subtitle = Opinber fyrirtækisauðkenni, lagalegir tenglar og gagnaöryggisskuldbinding Vellium Teknoloji Anonim Şirketi
about-entity = Lögaðili
about-website = Opinber vefsíða
about-github = Opinber GitHub
about-channel = Dreifingarleið
about-sponsor = Styðja verkefnið
about-msix-publisher = Windows MSIX útgefandi
about-version = Útgáfa forrits
about-copy = Afrita
about-copied = Afritað
about-privacy-title = Persónuvernd og staðbundið öryggi
about-privacy-body = Þetta forrit keyrir staðbundið og utan nets sjálfgefið. Engin bakgrunnsnetumferð, fjarmælingar, ásláttarskráning eða skjámyndir. Valfrjáls klippiborðsferill í vinnsluminni er slökktur sjálfgefið og skrifar aldrei á disk. Lykilorðareitir fela stikuna sjálfkrafa.
about-store-source-title = Microsoft Store og lagaleg heimild
about-store-source-link = Fyrirtækisupplýsingar (Opinbert) →
about-contacts-title = Opinber netföng fyrirtækisins
about-contact-0 = Almenn fyrirtækissamskipti og samstarf
about-contact-1 = Notendaaðstoð og hjálparbeiðnir
about-contact-2 = Persónuverndarstefna, KVKK og GDPR beiðnir
about-contact-3 = Notkunarskilmálar, EULA, höfundarréttur og vörumerki
about-contact-4 = Öryggisstefna og tilkynningar um veikleika
about-contact-5 = Reikningar, greiðslur og áskriftir
about-legal-title = Virk lagaskjöl (vellium.dev)
about-legal-0 = Lagamiðstöð
about-legal-1 = Fyrirtækisupplýsingar
about-legal-2 = Persónuverndarstefna
about-legal-3 = Þjónustuskilmálar (EULA)
about-legal-4 = Stuðningsstefna
about-legal-5 = Öryggisnálgun
about-legal-6 = Tilkynning um veikleika
about-legal-7 = KVKK persónuverndartilkynning
about-legal-8 = Vafrakökustefna
about-legal-9 = Ásættanleg notkun
about-legal-10 = Tilkynning um gervigreind
about-legal-11 = Vörumerkjastefna
about-legal-12 = Beiðnir um persónuupplýsingar
about-legal-13 = Lagamiðstöð vöru
about-legal-14 = Hafa samband
about-social-title = Opinberir samfélagsmiðlar
about-msrefs-title = Opinberar heimildir Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Opin hugbúnaðarleyfi þriðja aðila
about-licenses-subtitle = Raunveruleg Rust-tengsl og leyfistilkynningar sem notaðar eru í þessu forriti
about-third-party-notice = Tilkynning þriðja aðila

# Setup & Uninstall (640x420)
installer-setup-title = Uppsetning Vellium Text Actions
installer-uninstall-title = Fjarlægja Vellium Text Actions
installer-welcome-install = Uppsetningarforritið setur upp Vellium Text Actions { $ver } á þessari tölvu.
installer-welcome-upgrade = Uppsetningarforritið uppfærir Vellium Text Actions úr útgáfu { $old } í { $ver }.
installer-cta-install = Setja upp
installer-cta-update = Uppfæra
installer-options-btn = Valkostir
installer-hide-btn = Fela
installer-footer-caption = 100% staðbundin keyrsla · Núll fjarmæling og full persónuvernd.
installer-language-label = Tungumál
installer-dir-label = Uppsetningarmappa
installer-browse-btn = Breyta...
installer-opt-desktop = Búa til flýtileið á skjáborði
installer-opt-start-menu = Búa til flýtileið í Start-valmynd
installer-opt-autostart = Ræsa Vellium Text Actions við innskráningu
installer-options-hint = Þú getur breytt þessum stillingum síðar í Stillingum forritsins.
installer-disk-space = Vellium Text Actions þarf um { $mb } MB af diskplássi.
installer-installing-title = Set upp Vellium Text Actions...
installer-updating-title = Uppfæri Vellium Text Actions...
installer-uninstalling-title = Fjarlægi Vellium Text Actions...
installer-stage-validate = Staðfesti áfangamöppu...
installer-stage-stop = Loka keyrandi eintaki forritsins...
installer-stage-copy = Afrita skrár forritsins...
installer-stage-shortcuts = Bý til flýtileiðir og Windows-skráningu...
installer-stage-finalize = Ljúka uppsetningu...
installer-stage-remove-shortcuts = Fjarlægi flýtileiðir og Windows-skráningu...
installer-stage-remove-files = Hreinsa skrár forritsins...
installer-done-title = Vellium Text Actions er tilbúið
installer-done-desc = Uppsetningu er lokið. Veldu hvaða texta sem er til að nota fljótandi tækjastikuna strax.
installer-close-btn = Loka
installer-launch-btn = Ræsa Vellium Text Actions
installer-uninstall-heading = Fjarlægja Vellium Text Actions
installer-uninstall-desc = Þetta fjarlægir Vellium Text Actions { $ver } og flýtileiðir af skjáborði og í Start-valmynd.
installer-uninstall-data-label = Eyða einnig vistuðum stillingum og kjörstillingum
installer-uninstall-data-hint = Vistað í HKCU\Software\Vellium\Vellium Text Actions. Haltu þeim ef þú setur upp aftur.
installer-cancel-btn = Hætta við
installer-uninstall-btn = Fjarlægja
installer-uninstalled-title = Vellium Text Actions var fjarlægt
installer-uninstalled-kept-desc = Forritið var fjarlægt. Stillingar þínar voru geymdar fyrir síðari uppsetningu.
installer-uninstalled-deleted-desc = Forritið og allar staðbundnar stillingar voru fjarlægðar af þessari tölvu.
installer-failed-install-title = Uppsetningu lauk ekki
installer-failed-uninstall-title = Fjarlægingu lauk ekki
installer-copy-details-btn = Afrita nánar
installer-copied-btn = Afritað
installer-err-dir-access = Ekki tókst að búa til eða skrifa í áfangamöppu. Veldu aðra möppu og reyndu aftur.
installer-err-copy-files = Ekki tókst að afrita skrár forritsins. Lokaðu Vellium Text Actions ef það keyrir og reyndu aftur.
installer-err-shortcuts = Ekki tókst að uppfæra flýtileiðir eða Windows-skráningu. Breytingar voru afturkallaðar.
installer-err-remove-files = Ekki tókst að fjarlægja skrár forritsins. Skrá gæti verið í notkun eða aðgangi hafnað.
installer-err-generic-install = Ekki tókst að ljúka uppsetningu vegna kerfisvillu.
installer-err-details-prefix = Nánar:
installer-val-empty = Uppsetningarmappa má ekki vera tóm.
installer-val-control = Uppsetningarmappa má ekki innihalda stýritákn.
installer-val-absolute = Uppsetningarmappa verður að vera full slóð.
installer-val-local-drive = Uppsetningarmappa verður að vera á staðbundnu drifi (t.d. C:\...).
installer-val-relative = Uppsetningarmappa má ekki innihalda hlutfallslega hluta (. eða ..).
installer-val-trailing = Möppunöfn mega ekki enda á punkti eða bili.
installer-val-illegal-chars = Uppsetningarmappa inniheldur ólögleg Windows-slóðartákn.
installer-val-reserved-device = Uppsetningarmappa má ekki innihalda frátekna Windows-tækjaheiti.
installer-val-system-dir = Kerfismöppur má ekki nota sem uppsetningarstað.
installer-val-subfolder = Veldu sérstaka undirmöppu forrits í stað drifrótar.
installer-val-reparse = Uppsetningarstaður má ekki fara í gegnum táknrænan tengil eða möppumót.

# Accent Color & Customizable More Menu
toast-appended-copied = Valinn texti bættist við klippiborðið.
panel-append-clipboard = Bæta á klippiborð
panel-append-clipboard-radial =
    Bæta á
    klippib.
panel-send-email = Senda tölvupóst
panel-send-email-radial =
    Senda
    póst
panel-wrap-quotes = Setja í gæsalappir
panel-wrap-quotes-radial =
    Í gæsa-
    lappir
panel-wrap-code = Setja í kóða
panel-wrap-code-radial =
    Setja í
    kóða
settings-field-accent = Áherslulitur
settings-field-more = Hnappurinn Meira
accent-system = Sjálfgefið kerfis
settings-more-none = Ekkert (0) · Sérsníða
settings-more-all = Allt ({ $total }) · Sérsníða
settings-more-selected = { $count } valið · { $first }
accent-picker-title = Áherslulitur
accent-picker-heading = Áherslulitur
accent-picker-system = Kerfislitur
accent-picker-apply = Virkja
accent-picker-hint = Sláðu inn #RRGGBB kóða eða veldu úr litaspjaldi
accent-picker-invalid = Ógildur litakóði · Dæmi: #0078D4
accent-picker-status-system = Notar kerfislit Windows
more-picker-title = Valkostir fyrir Meira
more-picker-heading = Meira ({ $count }/{ $total })
more-picker-smart-badge = Snjallt
more-picker-smart-tip-calc = Birtist aðeins þegar stærðfræðistæða er valin (t.d. 125 * 4).
more-picker-smart-tip-link = Birtist aðeins þegar http:// eða https:// tengill er valinn.
more-picker-smart-tip-email = Birtist aðeins þegar gilt netfang er valið.
more-picker-hint-empty = Veldu að minnsta kosti 1 kost til að sýna valmyndina
more-picker-hint-default = Snjallatriði birtast aðeins við samsvarandi texta · Alt+↑↓ röð
more-item-quick-calc = Flýtiútreikningur (= niðurstaða)
more-item-transform = Umbreytingarvalmynd
more-item-stats = Orða- og stafafjöldi

# Search & Translation Pickers
settings-search-none = Engin (0) · Sérsníða
settings-search-selected = { $count } valin · { $first }
settings-translate-none = Ekkert mál
settings-translate-selected = { $provider } · { $count } tungumál
search-picker-title = Vellium Text Actions · Leitarvél
search-picker-heading = Leitarvélar
search-picker-custom-heading = Bæta við sérsniðinni leitarvél
search-picker-name-placeholder = Heiti (t.d. MDN)
search-picker-url-hint = Notaðu {"{query}"} í vefslóðinni
search-picker-add = Bæta við
search-picker-https-note = Aðeins HTTPS-vefslóðir eru leyfðar.
search-picker-err-name = Sláðu inn gilt heiti (allt að 40 stafir).
search-picker-err-https = Vefslóð verður að byrja á https://.
search-picker-err-placeholder = Vefslóð verður að innihalda {"{query}"}.
search-picker-err-url = Sláðu inn gilt HTTPS-lén og vefslóð.
search-picker-err-limit = Hægt er að bæta við allt að 5 sérsniðnum leitarvélum.
search-picker-hint-none = Ekkert valið: Leita-hnappur er óvirkur
search-picker-hint-direct = 1 valin: Leita-hnappur opnast beint
search-picker-hint-menu = { $count } valin: Leita-hnappur opnar valmynd í þessari röð
translate-picker-title = Vellium Text Actions · Þýðing
translate-picker-heading = Þýðingarþjónusta og tungumál
translate-picker-selected-tab = Valið
translate-target-auto = Tungumál forrits (Sjálfvirkt)
translate-picker-unsupported = Ekki stutt
translate-picker-hint-none = Ekkert mál valið: Þýða-hnappur er óvirkur
translate-picker-hint-direct = 1 mál valið: Þýða-hnappur opnast beint
translate-picker-hint-menu = { $count } mál valin: Þýða-hnappur opnar valmynd í þessari röð
translate-picker-hint-unsupported = Valin þjónusta styður ekki { $count } valin tungumál
translate-field-service = Þýðingarþjónusta
translate-field-source = Frummál
translate-source-auto = Greina sjálfkrafa
translate-field-targets = Markmál
translate-add-custom = Bæta við sérsniðinni þjónustu
translate-custom-name-placeholder = Heiti (t.d. Kagi)
translate-custom-url-hint = Notaðu {"{text}"} (valfrjálst {"{from}"}, {"{to}"})
translate-err-missing-text = Vefslóð verður að innihalda {"{text}"} frátökumerkið.
translate-err-host-placeholder = Frátökumerki mega ekki vera í léninu.
translate-err-limit = Hægt er að bæta við allt að 5 sérsniðnum þýðingarþjónustum.
translate-custom-no-target-hint = Sérsniðin þjónusta með föstu marki: Þýða opnast beint.

# Clipboard History (Opt-in, RAM-only)
action-history = Ferill
settings-clipboard-off = Klippiborð · Slökkt
settings-clipboard-on = Klippiborð · { $count }
clipboard-title = Klippiborðsferill
clipboard-enable = Virkja klippiborðsferil
clipboard-ram-note = Geymt aðeins í vinnsluminni · aldrei á diski
clipboard-memory-label = Klippiborðsminni
clipboard-memory-off = Slökkt
clipboard-memory-budget = { $count } / { $limit } atriði ({ $pct }%)
clipboard-memory-live = Notað: { $used } · Hámark: { $max } ({ $per } / atriði)
clipboard-memory-system = Forrit (einkaminni): { $app } · Kerfis-RAM: { $avail } / { $total } laust
clipboard-custom = Sérsniðið
clipboard-unit-sec = sek
clipboard-unit-min = mín
clipboard-unit-hour = klst
clipboard-ttl-label = Geymslutími
clipboard-ttl-session = Lota
clipboard-limit-label = Hámarksfjöldi atriða
clipboard-types-label = Efnistegundir til að vista
clipboard-type-text = Venjulegur texti
clipboard-type-url = Tenglar (URL)
clipboard-type-path = Skráa- / möppuslóðir
clipboard-type-email = Netföng
clipboard-type-code = Kóði / auðkenni (slug)
clipboard-security-label = Öryggi og friðhelgi
clipboard-skip-sensitive = Sleppa lykilorðum og lyklum
clipboard-clear-lock = Hreinsa við skjálás eða svefn
clipboard-pm-note = Klippiborð vernduð af lykilorðastjórum eru alltaf útilokuð.
clipboard-clear-now = Hreinsa feril
clipboard-reset = Sjálfgefið
clipboard-age-now = núna
clipboard-age-sec = { $n } sek
clipboard-age-min = { $n } mín
clipboard-age-hour = { $n } klst
toast-history-cleared = Klippiborðsferill hreinsaður.

theme-picker-title = Þema og gegnsæi
theme-picker-opacity = Ógegnsæi
theme-picker-opacity-hint = Lægri gildi sýna meira á bak við stikuna; 100% notar heilan flöt.
theme-picker-default-tag = Sjálfgefið
theme-picker-solid-tag = Heilt
theme-picker-reset-opacity = Sjálfgefið þema
theme-picker-wallpaper-hint = Aðlagast sjálfkrafa aðallit veggfóðursins á skjáborðinu.
