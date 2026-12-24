# Vellium Text Actions - Kiswahili (sw)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Imesitishwa)
tray-settings = Mipangilio
tray-enabled = Imewashwa
tray-about = Kuhusu
tray-exit = Ondoka
toast-save-failed = Haikuweza kuhifadhi upendeleo.
toast-hotkey-conflict = Njia ya mkato Ctrl+Alt+Shift+Space inatumiwa na programu nyingine.
toast-startup-failed = Haikuweza kusasisha chaguo la kuanza na Windows.
toast-replace-copied = Maandishi yaliyobadilishwa yamenakiliwa. Bonyeza Ctrl+V kubandika.
toast-replace-failed = Maandishi hayakuweza kubadilishwa au kunakiliwa.
toast-plain-copied = Maandishi wazi yamenakiliwa kwenye ubao wa kunakili.
toast-plain-failed = Haikuweza kunakili maandishi kwenye ubao wa kunakili.
toast-lang-preflight-failed = Haikuweza kuthibitisha kifurushi cha lugha kilichochaguliwa. Lugha ya sasa imehifadhiwa.
toast-lang-restart-failed = Haikuweza kuanzisha upya Vellium Text Actions kiotomatiki. Lugha ya awali imerejeshwa.

# Toolbar & Radial Wheel Actions
action-cut = Kata
action-copy = Nakili
action-copied = Imenakiliwa
action-paste = Bandika
action-delete = Futa
action-search = Tafuta
action-translate = Tafsiri
action-transform = Badilisha
action-more = Zaidi

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Rudi
panel-prev = ‹ Iliyopita
panel-next = Inayofuata ›
panel-copy-plain = Nakili kama maandishi wazi
panel-copy-plain-radial =
    Nakili
    maandishi wazi
panel-transform-more = Badilisha ›
panel-open-link = Fungua kiungo
panel-open-link-radial =
    Fungua
    kiungo
panel-translate-online = Tafsiri (mtandaoni)
panel-settings = Mipangilio
panel-stats = { $words } { $words ->
    [one] neno
   *[other] maneno
} · { $chars } { $chars ->
    [one] herufi
   *[other] herufi
} · { $lines } { $lines ->
    [one] mstari
   *[other] mistari
}
panel-stats-radial =
    { $words } man.
    { $chars } her. · { $lines } mst.

# Settings Window
settings-window-title = Vellium Text Actions · Mipangilio
settings-section-appearance = Mwonekano
settings-section-behavior = Tabia
settings-section-visible = Vitendo vinavyoonekana
settings-section-preview = Hakikisho
settings-auto-saved = Huhifadhiwa kiotomatiki
settings-backdrop = Mandharinyuma
settings-field-theme = Mandhari
settings-field-language = Lugha
settings-field-layout = Mpangilio
settings-field-content = Maudhui ya kitufe
settings-field-size = Ukubwa
settings-field-search = Injini ya utafutaji
settings-field-translation = Huduma na lugha ya tafsiri
settings-field-transform = Kitufe cha Badilisha
settings-theme-wallpaper = Mandhari ya skrini
settings-theme-glass = Kioo
settings-theme-light-glass = Kioo cheupe
settings-theme-mono = Rangi moja
settings-theme-ocean = Bahari
settings-theme-forest = Msitu
settings-theme-sunset = Machweo
settings-theme-rose = Waridi
settings-theme-violet = Zambarau
settings-theme-amoled = Nyeusi AMOLED
settings-theme-white = Nyeupe safi
settings-theme-gray = Kijivu kilichokolea
settings-theme-smoked-glass = Kioo cha moshi
settings-theme-midnight = Usiku wa manane
settings-theme-nord = Nord
settings-theme-amber = Kahawia-dhahabu
settings-layout-horizontal = Mlalo
settings-layout-vertical-list = Wima (orodha)
settings-layout-vertical-stack = Wima (safu)
settings-layout-radial = Gurudumu la duara
settings-content-both = Aikoni na lebo
settings-content-icon = Aikoni pekee
settings-content-label = Lebo pekee
settings-size-xs = Ndogo sana
settings-size-sm = Ndogo
settings-size-md = Kawaida
settings-size-lg = Kubwa
settings-size-xl = Kubwa sana
settings-transform-none = Hakuna (0) · Weka upendavyo
settings-transform-all = Zote ({ $total }) · Weka upendavyo
settings-transform-selected = { $count } zimechaguliwa · { $first }
settings-enabled = Imewashwa
settings-startup = Anza pamoja na Windows
settings-restore = Rejesha chaguo-msingi
settings-about = Kuhusu
settings-exit = Ondoka

# Global Language Picker & Continents
lang-picker-title = Lugha
lang-picker-heading = Lugha za Dunia ({ $total })
lang-picker-restart-note = Kubadilisha lugha huanzisha upya programu kiotomatiki na kupakia lugha hiyo pekee.
lang-picker-system = Mfumo (Otomatiki)
lang-picker-system-detected = Mfumo · { $name }
lang-picker-close = Funga
lang-picker-rtl-badge = RTL
continent-all = Zote
continent-europe = Ulaya
continent-americas = Amerika
continent-asia = Asia
continent-africa = Afrika
continent-oceania = Oceania

# Transform Picker Dialog
picker-title = Chaguo za kubadilisha
picker-heading = Badilisha ({ $count }/{ $total })
picker-select-all = Chagua zote
picker-deselect-all = Ondoa zote
picker-reset-order = Weka upya mpangilio
picker-hint-empty = Chagua angalau chaguo 1 · 1: moja kwa moja · 2+: menyu
picker-hint-default = 1 hutekelezwa moja kwa moja · 2+ menyu · Alt+↑↓ panga
picker-done = Imekamilika

# Text Transforms
transform-upper = HERUFI KUBWA
transform-lower = herufi ndogo
transform-title = Herufi Kubwa za Kichwa
transform-sentence = Muundo wa sentensi
transform-swap = Geuza ukubwa wa herufi
transform-trim = Ondoa nafasi za pembeni
transform-collapse = Unganisha nafasi zinazojirudia
transform-remove-blank-lines = Ondoa mistari tupu
transform-remove-breaks = Ondoa mapumziko ya mistari
transform-join-lines = Unganisha mistari
transform-unique-lines = Ondoa mistari iliyojirudia
transform-sort-lines = Panga mistari
transform-reverse-lines = Geuza mpangilio wa mistari
transform-normalize = Sawazisha Unicode (NFC)
transform-url-encode = Simba URL
transform-url-decode = Simbua URL
transform-html-escape = Epuka HTML
transform-html-unescape = Rejesha HTML
transform-base64-encode = Simba Base64
transform-base64-decode = Simbua Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Kuhusu na Sheria
about-heading = Kuhusu na Sheria
about-subtitle = Utambulisho rasmi wa kampuni, viungo vya kisheria na ahadi ya usalama wa data ya Vellium Teknoloji Anonim Şirketi
about-entity = Chombo cha Kisheria
about-website = Tovuti Rasmi
about-github = GitHub Rasmi
about-channel = Njia ya Usambazaji
about-sponsor = Saidia Mradi
about-msix-publisher = Mchapishaji wa Windows MSIX
about-version = Toleo la Programu
about-copy = Nakili
about-copied = Imenakiliwa
about-privacy-title = Faragha na Usalama wa Ndani
about-privacy-body = Programu hii inafanya kazi ndani ya kifaa na nje ya mtandao kwa chaguo-msingi. Hakuna trafiki ya mtandao ya chinichini, telemetria, kurekodi vibonye wala picha za skrini. Historia ya hiari ya RAM imezimwa kwa chaguo-msingi na haiandikwi kwenye diski.
about-store-source-title = Microsoft Store na Chanzo Rasmi cha Kisheria
about-store-source-link = Maelezo ya Kampuni (Rasmi) →
about-contacts-title = Anwani Rasmi za Mawasiliano
about-contact-0 = Mawasiliano ya jumla ya kampuni na ushirikiano
about-contact-1 = Usaidizi wa watumiaji na msaada
about-contact-2 = Sera ya faragha, maombi ya KVKK na GDPR
about-contact-3 = Masharti ya matumizi, EULA, hakimiliki na alama ya biashara
about-contact-4 = Sera ya usalama na taarifa za udhaifu
about-contact-5 = Bili, malipo na usajili
about-legal-title = Nyaraka za Kisheria Mtandaoni (vellium.dev)
about-legal-0 = Kituo cha Kisheria
about-legal-1 = Maelezo ya Kampuni
about-legal-2 = Sera ya Faragha
about-legal-3 = Masharti ya Huduma (EULA)
about-legal-4 = Sera ya Usaidizi
about-legal-5 = Mbinu ya Usalama
about-legal-6 = Ufichuzi wa Usalama
about-legal-7 = Taarifa ya Faragha KVKK
about-legal-8 = Sera ya Vidakuzi
about-legal-9 = Matumizi Yanayokubalika
about-legal-10 = Taarifa ya Matumizi ya AI
about-legal-11 = Sera ya Alama ya Biashara
about-legal-12 = Maombi ya Data Binafsi
about-legal-13 = Kituo cha Kisheria cha Bidhaa
about-legal-14 = Mawasiliano
about-social-title = Mitandao Rasmi ya Kijamii na Jamii
about-msrefs-title = Vyanzo Rasmi vya Marejeleo ya Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Safu ya Kuona ya Windows Composition
about-msref-2 = Microsoft Learn · Direct2D na DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API ya Rust (windows-rs)
about-licenses-title = Leseni za Chanzo Huria za Wahusika Wengine
about-licenses-subtitle = Maktaba halisi za Rust na taarifa za leseni katika programu hii
about-third-party-notice = Taarifa ya Mhusika wa Tatu

# Setup & Uninstall (640x420)
installer-setup-title = Usakinishaji wa Vellium Text Actions
installer-uninstall-title = Ondoa Vellium Text Actions
installer-welcome-install = Kisakinishaji kitasakinisha Vellium Text Actions { $ver } kwenye kompyuta hii.
installer-welcome-upgrade = Kisakinishaji kitasasisha Vellium Text Actions kutoka toleo { $old } hadi { $ver }.
installer-cta-install = Sakinisha
installer-cta-update = Sasisha
installer-options-btn = Chaguo
installer-hide-btn = Ficha
installer-footer-caption = Utendaji wa ndani 100% · Hakuna telemetria na faragha kamili.
installer-language-label = Lugha
installer-dir-label = Folda ya usakinishaji
installer-browse-btn = Badilisha...
installer-opt-desktop = Unda njia ya mkato kwenye eneo-kazi
installer-opt-start-menu = Unda njia ya mkato kwenye menyu ya Anza
installer-opt-autostart = Anzisha Vellium Text Actions ninapoingia
installer-options-hint = Unaweza kubadilisha chaguo hizi baadaye katika Mipangilio ndani ya programu.
installer-disk-space = Vellium Text Actions inahitaji takriban MB { $mb } za nafasi ya diski.
installer-installing-title = Inasakinisha Vellium Text Actions...
installer-updating-title = Inasasisha Vellium Text Actions...
installer-uninstalling-title = Inaondoa Vellium Text Actions...
installer-stage-validate = Inathibitisha folda lengwa...
installer-stage-stop = Inafunga programu inayoendelea...
installer-stage-copy = Inanakili faili za programu...
installer-stage-shortcuts = Inaunda njia za mkato na usajili wa Windows...
installer-stage-finalize = Inakamilisha usakinishaji...
installer-stage-remove-shortcuts = Inaondoa njia za mkato na usajili wa Windows...
installer-stage-remove-files = Inasafisha faili za programu...
installer-done-title = Vellium Text Actions iko tayari
installer-done-desc = Usakinishaji umekamilika. Chagua maandishi yoyote kutumia mwambaa zana mara moja.
installer-close-btn = Funga
installer-launch-btn = Fungua Vellium Text Actions
installer-uninstall-heading = Ondoa Vellium Text Actions
installer-uninstall-desc = Hii itaondoa Vellium Text Actions { $ver } na njia za mkato za eneo-kazi na menyu ya Anza.
installer-uninstall-data-label = Futa pia mapendeleo na mipangilio yangu iliyohifadhiwa
installer-uninstall-data-hint = Huhifadhiwa katika HKCU\Software\Vellium\Vellium Text Actions. Zihifadhi ikiwa utasakinisha tena.
installer-cancel-btn = Ghairi
installer-uninstall-btn = Ondoa
installer-uninstalled-title = Vellium Text Actions imeondolewa
installer-uninstalled-kept-desc = Programu imeondolewa. Mapendeleo yako yamehifadhiwa kwa usakinishaji ujao.
installer-uninstalled-deleted-desc = Programu na mapendeleo yako yote ya ndani yameondolewa kwenye kompyuta hii.
installer-failed-install-title = Usakinishaji haukukamilika
installer-failed-uninstall-title = Uondoaji haukukamilika
installer-copy-details-btn = Nakili maelezo
installer-copied-btn = Imenakiliwa
installer-err-dir-access = Haikuweza kuunda au kuandika kwenye folda lengwa. Chagua folda nyingine ujaribu tena.
installer-err-copy-files = Haikuweza kunakili faili za programu. Funga Vellium Text Actions ikiwa imefunguliwa kisha jaribu tena.
installer-err-shortcuts = Haikuweza kusasisha njia za mkato au usajili wa Windows. Mabadiliko yamerudishwa.
installer-err-remove-files = Haikuweza kuondoa faili za programu. Faili inaweza kuwa inatumika au ruhusa imekataliwa.
installer-err-generic-install = Usakinishaji haukukamilika kutokana na hitilafu ya mfumo.
installer-err-details-prefix = Maelezo:
installer-val-empty = Folda ya usakinishaji haiwezi kuwa tupu.
installer-val-control = Njia ya usakinishaji haiwezi kuwa na vibambo vya udhibiti.
installer-val-absolute = Folda ya usakinishaji lazima iwe njia kamili.
installer-val-local-drive = Folda ya usakinishaji lazima iwe kwenye kiendeshi cha ndani (k.m. C:\...).
installer-val-relative = Njia haiwezi kuwa na vipande linganishi (. au ..).
installer-val-trailing = Majina ya folda hayawezi kuishia na nukta au nafasi.
installer-val-illegal-chars = Folda ina vibambo visivyo halali vya njia ya Windows.
installer-val-reserved-device = Njia haiwezi kuwa na majina yaliyohifadhiwa ya vifaa vya Windows.
installer-val-system-dir = Folda za mfumo haziwezi kutumika kama lengo la usakinishaji.
installer-val-subfolder = Chagua folda ndogo maalum badala ya mzizi wa kiendeshi.
installer-val-reparse = Lengo la usakinishaji haliwezi kupitia kiungo cha ishara au kiunganishi cha folda.

# Accent Color & Customizable More Menu
toast-appended-copied = Maandishi yaliyochaguliwa yameongezwa kwenye ubao wa kunakili.
panel-append-clipboard = Ongeza kwenye ubao wa kunakili
panel-append-clipboard-radial =
    Ongeza
    ubao nak.
panel-send-email = Tuma barua pepe
panel-send-email-radial =
    Tuma
    barua
panel-wrap-quotes = Weka katika alama za nukuu
panel-wrap-quotes-radial =
    Weka
    nukuu
panel-wrap-code = Weka kama msimbo
panel-wrap-code-radial =
    Weka
    msimbo
settings-field-accent = Rangi ya lafudhi
settings-field-more = Kitufe cha Zaidi
accent-system = Chaguo-msingi la mfumo
settings-more-none = Hakuna (0) · Binafsisha
settings-more-all = Zote ({ $total }) · Binafsisha
settings-more-selected = { $count } zimechaguliwa · { $first }
accent-picker-title = Rangi ya lafudhi
accent-picker-heading = Rangi ya lafudhi
accent-picker-system = Rangi ya mfumo
accent-picker-apply = Tumia
accent-picker-hint = Weka msimbo #RRGGBB au chagua kutoka kwenye paleti
accent-picker-invalid = Msimbo wa rangi si sahihi · Mfano: #0078D4
accent-picker-status-system = Inatumia rangi ya mfumo wa Windows
more-picker-title = Chaguo za Zaidi
more-picker-heading = Zaidi ({ $count }/{ $total })
more-picker-smart-badge = Mahiri
more-picker-smart-tip-calc = Huonekana tu unapochagua mlinganyo wa hesabu (k.m. 125 * 4).
more-picker-smart-tip-link = Huonekana tu unapochagua kiungo cha http:// au https://.
more-picker-smart-tip-email = Huonekana tu unapochagua barua pepe sahihi.
more-picker-hint-empty = Chagua angalau chaguo 1 ili kuonyesha menyu
more-picker-hint-default = Vipengee mahiri huonekana tu kwa maandishi yanayolingana · Alt+↑↓ panga
more-item-quick-calc = Hesabu ya haraka (= tokeo)
more-item-transform = Menyu ya Badilisha
more-item-stats = Idadi ya maneno na herufi

# Search & Translation Pickers
settings-search-none = Hakuna (0) · Geuza kukufaa
settings-search-selected = { $count } zimechaguliwa · { $first }
settings-translate-none = Hakuna lugha
settings-translate-selected = { $provider } · Lugha { $count }
search-picker-title = Vellium Text Actions · Injini ya utafutaji
search-picker-heading = Injini za utafutaji
search-picker-custom-heading = Ongeza injini ya utafutaji maalum
search-picker-name-placeholder = Jina (k.m. MDN)
search-picker-url-hint = Tumia {"{query}"} ndani ya URL
search-picker-add = Ongeza
search-picker-https-note = Anwani za HTTPS pekee ndizo zinazokubaliwa.
search-picker-err-name = Weka jina halali (hadi herufi 40).
search-picker-err-https = Anwani lazima ianze na https://.
search-picker-err-placeholder = URL lazima iwe na {"{query}"}.
search-picker-err-url = Weka kikoa na URL halali ya HTTPS.
search-picker-err-limit = Unaweza kuongeza hadi injini 5 za utafutaji maalum.
search-picker-hint-none = Hakuna iliyochaguliwa: kitufe cha Tafuta kimezimwa
search-picker-hint-direct = 1 imechaguliwa: kitufe cha Tafuta hufungua moja kwa moja
search-picker-hint-menu = { $count } zimechaguliwa: Tafuta hufungua menyu kwa mpangilio huu
translate-picker-title = Vellium Text Actions · Tafsiri
translate-picker-heading = Huduma ya tafsiri na lugha
translate-picker-selected-tab = Zilizochaguliwa
translate-target-auto = Lugha ya programu (Otomatiki)
translate-picker-unsupported = Haitumiki
translate-picker-hint-none = Hakuna lugha: kitufe cha Tafsiri kimezimwa
translate-picker-hint-direct = Lugha 1 imechaguliwa: Tafsiri hufungua moja kwa moja
translate-picker-hint-menu = Lugha { $count } zimechaguliwa: Tafsiri hufungua menyu kwa mpangilio huu
translate-picker-hint-unsupported = Huduma iliyochaguliwa haitumii lugha { $count } zilizochaguliwa
translate-field-service = Huduma ya tafsiri
translate-field-source = Lugha chanzo
translate-source-auto = Tambua kiotomatiki
translate-field-targets = Lugha lengwa
translate-add-custom = Ongeza huduma maalum
translate-custom-name-placeholder = Jina (mf. Kagi)
translate-custom-url-hint = Tumia {"{text}"} (hiari {"{from}"}, {"{to}"})
translate-err-missing-text = URL lazima ijumuishe kiwakilishi {"{text}"}.
translate-err-host-placeholder = Viwakilishi haviwezi kuwekwa ndani ya kikoa.
translate-err-limit = Unaweza kuongeza hadi huduma 5 za tafsiri maalum.
translate-custom-no-target-hint = Huduma maalum ya lengo thabiti: Tafsiri hufunguka moja kwa moja.

# Clipboard History (Opt-in, RAM-only)
action-history = Historia
settings-clipboard-off = Ubao wa kunakili · Imezimwa
settings-clipboard-on = Ubao wa kunakili · { $count }
clipboard-title = Historia ya ubao wa kunakili
clipboard-enable = Washa historia ya ubao wa kunakili
clipboard-ram-note = Huhifadhiwa kwenye RAM pekee · haiandikwi kwenye diski
clipboard-memory-label = Kumbukumbu ya ubao wa kunakili
clipboard-memory-off = Imezimwa
clipboard-memory-budget = { $count } / { $limit } vipengee ({ $pct }%)
clipboard-memory-live = Imetumika: { $used } · Kikomo: { $max } ({ $per } / kipengee)
clipboard-memory-system = Programu (binafsi): { $app } · RAM ya mfumo: { $avail } / { $total } wazi
clipboard-custom = Maalum
clipboard-unit-sec = sek
clipboard-unit-min = dak
clipboard-unit-hour = saa
clipboard-ttl-label = Muda wa kuhifadhi
clipboard-ttl-session = Kikao
clipboard-limit-label = Idadi ya juu ya vipengee
clipboard-types-label = Aina za maudhui ya kuhifadhi
clipboard-type-text = Maandishi ya kawaida
clipboard-type-url = Viungo (URL)
clipboard-type-path = Njia za faili / folda
clipboard-type-email = Anwani za barua pepe
clipboard-type-code = Msimbo / kitambulisho (slug)
clipboard-security-label = Usalama na faragha
clipboard-skip-sensitive = Ruka maandishi yanayofanana na nywila na funguo
clipboard-clear-lock = Futa skrini inapofungwa au kulala
clipboard-pm-note = Ubao unaolindwa na wasimamizi wa nywila huzuiwa kila wakati.
clipboard-clear-now = Futa historia
clipboard-reset = Chaguo-msingi
clipboard-age-now = sasa
clipboard-age-sec = sek { $n }
clipboard-age-min = dak { $n }
clipboard-age-hour = saa { $n }
toast-history-cleared = Historia ya ubao wa kunakili imefutwa.

theme-picker-title = Mandhari na uwazi
theme-picker-opacity = Uwazi
theme-picker-opacity-hint = Thamani ndogo huonyesha nyuma zaidi; 100% hutumia uso usioona nyuma.
theme-picker-default-tag = Chaguomsingi
theme-picker-solid-tag = Thabiti
theme-picker-reset-opacity = Chaguomsingi cha mandhari
theme-picker-wallpaper-hint = Hujirekebisha kiotomatiki kulingana na rangi kuu ya picha ya skrini.
