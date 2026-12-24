# Vellium Text Actions - Suomi (fi)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Keskeytetty)
tray-settings = Asetukset
tray-enabled = Käytössä
tray-about = Tietoja
tray-exit = Lopeta
toast-save-failed = Asetusta ei voitu tallentaa.
toast-hotkey-conflict = Pikanäppäin Ctrl+Alt+Shift+Space on jo toisen sovelluksen käytössä.
toast-startup-failed = Windows-käynnistysasetusta ei voitu päivittää.
toast-replace-copied = Muunnettu teksti kopioitiin leikepöydälle. Liitä painamalla Ctrl+V.
toast-replace-failed = Tekstiä ei voitu korvata tai kopioida.
toast-plain-copied = Pelkkä teksti kopioitiin leikepöydälle.
toast-plain-failed = Tekstiä ei voitu kopioida leikepöydälle.
toast-lang-preflight-failed = Valittua kielipakettia ei voitu vahvistaa. Nykyinen kieli säilytetään.
toast-lang-restart-failed = Vellium Text Actions -sovellusta ei voitu käynnistää uudelleen automaattisesti. Edellinen kieli palautettiin.

# Toolbar & Radial Wheel Actions
action-cut = Leikkaa
action-copy = Kopioi
action-copied = Kopioitu
action-paste = Liitä
action-delete = Poista
action-search = Hae
action-translate = Käännä
action-transform = Muunna
action-more = Lisää

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Takaisin
panel-prev = ‹ Edellinen
panel-next = Seuraava ›
panel-copy-plain = Kopioi pelkkä teksti
panel-copy-plain-radial =
    Kopioi
    pelkkänä
panel-transform-more = Muunna ›
panel-open-link = Avaa linkki
panel-open-link-radial =
    Avaa
    linkki
panel-translate-online = Käännä (verkossa)
panel-settings = Asetukset
panel-stats = { $words } { $words ->
    [one] sana
   *[other] sanaa
} · { $chars } { $chars ->
    [one] merkki
   *[other] merkkiä
} · { $lines } { $lines ->
    [one] rivi
   *[other] riviä
}
panel-stats-radial =
    { $words } { $words ->
        [one] sana
       *[other] sanaa
    }
    { $chars } mrk · { $lines } rv

# Settings Window
settings-window-title = Vellium Text Actions · Asetukset
settings-section-appearance = Ulkoasu
settings-section-behavior = Toiminta
settings-section-visible = Näkyvät toiminnot
settings-section-preview = Esikatselu
settings-auto-saved = Tallentuu automaattisesti
settings-backdrop = Tausta
settings-field-theme = Teema
settings-field-language = Kieli
settings-field-layout = Asettelu
settings-field-content = Painikkeen sisältö
settings-field-size = Koko
settings-field-search = Hakukone
settings-field-translation = Käännöspalvelu ja kieli
settings-field-transform = Muunna-painike
settings-theme-wallpaper = Taustakuva
settings-theme-glass = Lasi
settings-theme-light-glass = Vaalea lasi
settings-theme-mono = Yksivärinen
settings-theme-ocean = Valtameri
settings-theme-forest = Metsä
settings-theme-sunset = Auringonlasku
settings-theme-rose = Ruusu
settings-theme-violet = Violetti
settings-theme-amoled = AMOLED Musta
settings-theme-white = Puhdas Valkoinen
settings-theme-gray = Tummanharmaa
settings-theme-smoked-glass = Savulasi
settings-theme-midnight = Keskiyö
settings-theme-nord = Nord
settings-theme-amber = Meripihka
settings-layout-horizontal = Vaaka
settings-layout-vertical-list = Pysty (luettelo)
settings-layout-vertical-stack = Pysty (pinottu)
settings-layout-radial = Pyöreä
settings-content-both = Kuvake ja teksti
settings-content-icon = Vain kuvake
settings-content-label = Vain teksti
settings-size-xs = Erittäin pieni
settings-size-sm = Pieni
settings-size-md = Normaali
settings-size-lg = Suuri
settings-size-xl = Erittäin suuri
settings-transform-none = Ei mitään (0) · Mukauta
settings-transform-all = Kaikki ({ $total }) · Mukauta
settings-transform-selected = { $count } valittu · { $first }
settings-enabled = Käytössä
settings-startup = Käynnistä Windowsin mukana
settings-restore = Palauta oletukset
settings-about = Tietoja
settings-exit = Lopeta

# Global Language Picker & Continents
lang-picker-title = Kieli
lang-picker-heading = Maailman kielet ({ $total })
lang-picker-restart-note = Kielen vaihtaminen käynnistää sovelluksen automaattisesti uudelleen ja lataa vain valitun kielen.
lang-picker-system = Järjestelmä (Automaattinen)
lang-picker-system-detected = Järjestelmä · { $name }
lang-picker-close = Sulje
lang-picker-rtl-badge = RTL
continent-all = Kaikki
continent-europe = Eurooppa
continent-americas = Amerikka
continent-asia = Aasia
continent-africa = Afrikka
continent-oceania = Oseania

# Transform Picker Dialog
picker-title = Muunnosvaihtoehdot
picker-heading = Muunna ({ $count }/{ $total })
picker-select-all = Valitse kaikki
picker-deselect-all = Poista valinnat
picker-reset-order = Palauta järjestys
picker-hint-empty = Valitse vähintään 1 vaihtoehto · 1: suora · 2+: valikko
picker-hint-default = 1 suorittaa suoraan · 2+ avaa valikon · Alt+↑↓ järjestä
picker-done = Valmis

# Text Transforms
transform-upper = SUURAAKKOSET
transform-lower = pienaakkoset
transform-title = Otsikkotyyli
transform-sentence = Virkkeen iso alkukirjain
transform-swap = Vaihda kirjainkoko
transform-trim = Poista reunan välilyönnit
transform-collapse = Yhdistä toistuvat välilyönnit
transform-remove-blank-lines = Poista tyhjät rivit
transform-remove-breaks = Poista rivinvaihdot
transform-join-lines = Yhdistä rivit
transform-unique-lines = Poista kaksoisrivit
transform-sort-lines = Lajittele rivit
transform-reverse-lines = Käännä rivijärjestys
transform-normalize = Normalisoi Unicode (NFC)
transform-url-encode = URL-koodaa
transform-url-decode = URL-pura
transform-html-escape = HTML-suojaa
transform-html-unescape = HTML-pura suojaus
transform-base64-encode = Base64-koodaa
transform-base64-decode = Base64-pura

# About & Legal Dialog
about-window-title = Vellium Text Actions · Tietoja ja lakiasiat
about-heading = Tietoja ja lakitiedot
about-subtitle = Vellium Teknoloji Anonim Şirketi -yhtiön virallinen yritystieto, lakilinkit ja tietoturvasitoumus
about-entity = Oikeushenkilö
about-website = Virallinen verkkosivusto
about-github = Virallinen GitHub
about-channel = Jakelukanava
about-sponsor = Tue projektia
about-msix-publisher = Windows MSIX -julkaisija
about-version = Sovelluksen versio
about-copy = Kopioi
about-copied = Kopioitu
about-privacy-title = Yksityisyys ja paikallinen tietoturva
about-privacy-body = Sovellus toimii oletuksena paikallisesti ja offline-tilassa. Ei taustaverkkoliikennettä, telemetriaa, näppäintallennusta tai kuvakaappauksia. Valinnainen RAM-leikepöytähistoria on oletuksena pois päältä eikä kirjoita levylle. Salasanakentät piilottavat työkalurivin automaattisesti. Haku ja Käännös avautuvat vasta napsauttaessa.
about-store-source-title = Microsoft Store ja lakilähde
about-store-source-link = Yritystiedot (Virallinen) →
about-contacts-title = Viralliset yrityksen yhteystiedot
about-contact-0 = Yleiset yritysasiat ja kumppanuudet
about-contact-1 = Käyttäjätuki ja avunpyynnöt
about-contact-2 = Tietosuojakäytäntö, KVKK- ja GDPR-pyynnöt
about-contact-3 = Käyttöehdot, EULA, tekijänoikeudet ja tavaramerkit
about-contact-4 = Tietoturvakäytäntö ja haavoittuvuusilmoitukset
about-contact-5 = Laskutus, maksut ja tilaukset
about-legal-title = Ajantasaiset lakiasiakirjat (vellium.dev)
about-legal-0 = Lakikeskus
about-legal-1 = Yritystiedot
about-legal-2 = Tietosuojakäytäntö
about-legal-3 = Palveluehdot (EULA)
about-legal-4 = Tukikäytäntö
about-legal-5 = Tietoturvakäytäntö
about-legal-6 = Haavoittuvuusilmoitus
about-legal-7 = KVKK-tietosuojailmoitus
about-legal-8 = Evästekäytäntö
about-legal-9 = Hyväksyttävä käyttö
about-legal-10 = Tekoälyn käyttöilmoitus
about-legal-11 = Tavaramerkkikäytäntö
about-legal-12 = Henkilötietopyynnöt
about-legal-13 = Tuotteen lakikeskus
about-legal-14 = Yhteystiedot
about-social-title = Viralliset somekanavat ja yhteisö
about-msrefs-title = Viralliset Microsoft-viiteresurssit
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Kolmannen osapuolen avoimen lähdekoodin lisenssit
about-licenses-subtitle = Tässä sovelluksessa käytetyt todelliset Rust-riippuvuudet ja lisenssi-ilmoitukset
about-third-party-notice = Kolmannen osapuolen ilmoitus

# Setup & Uninstall (640x420)
installer-setup-title = Vellium Text Actions -asennus
installer-uninstall-title = Poista Vellium Text Actions
installer-welcome-install = Ohjelma asentaa Vellium Text Actions { $ver } -version tälle tietokoneelle.
installer-welcome-upgrade = Ohjelma päivittää Vellium Text Actions -sovelluksen versiosta { $old } versioon { $ver }.
installer-cta-install = Asenna
installer-cta-update = Päivitä
installer-options-btn = Valinnat
installer-hide-btn = Piilota
installer-footer-caption = 100% paikallinen suoritus · Nolla telemetriaa ja täysi yksityisyys.
installer-language-label = Kieli
installer-dir-label = Asennuskansio
installer-browse-btn = Vaihda...
installer-opt-desktop = Luo työpöytäpikakuvake
installer-opt-start-menu = Luo Käynnistä-valikon pikakuvake
installer-opt-autostart = Käynnistä Vellium Text Actions kirjautuessa
installer-options-hint = Voit muuttaa näitä asetuksia myöhemmin sovelluksen Asetuksissa.
installer-disk-space = Vellium Text Actions vaatii noin { $mb } Mt levytilaa.
installer-installing-title = Asennetaan Vellium Text Actions...
installer-updating-title = Päivitetään Vellium Text Actions...
installer-uninstalling-title = Poistetaan Vellium Text Actions...
installer-stage-validate = Tarkistetaan kohdekansiota...
installer-stage-stop = Suljetaan käynnissä oleva sovellus...
installer-stage-copy = Kopioidaan sovellustiedostoja...
installer-stage-shortcuts = Luodaan pikakuvakkeita ja Windows-rekisteröintiä...
installer-stage-finalize = Viimeistellään asennusta...
installer-stage-remove-shortcuts = Poistetaan pikakuvakkeita ja Windows-rekisteröintiä...
installer-stage-remove-files = Siivotaan sovellustiedostoja...
installer-done-title = Vellium Text Actions on valmis
installer-done-desc = Asennus on valmis. Valitse mikä tahansa teksti käyttääksesi kelluvaa työkalupalkkia heti.
installer-close-btn = Sulje
installer-launch-btn = Käynnistä Vellium Text Actions
installer-uninstall-heading = Poista Vellium Text Actions
installer-uninstall-desc = Tämä poistaa Vellium Text Actions { $ver } -sovelluksen sekä työpöydän ja Käynnistä-valikon pikakuvakkeet.
installer-uninstall-data-label = Poista myös tallennetut asetukset ja mieltymykset
installer-uninstall-data-hint = Tallennettu sijaintiin HKCU\Software\Vellium\Vellium Text Actions. Säilytä, jos asennat uudelleen.
installer-cancel-btn = Peruuta
installer-uninstall-btn = Poista asennus
installer-uninstalled-title = Vellium Text Actions poistettiin
installer-uninstalled-kept-desc = Sovellus on poistettu. Asetuksesi säilytettiin mahdollista uudelleenasennusta varten.
installer-uninstalled-deleted-desc = Sovellus ja kaikki paikalliset asetuksesi on poistettu tältä tietokoneelta.
installer-failed-install-title = Asennus ei valmistunut
installer-failed-uninstall-title = Poisto ei valmistunut
installer-copy-details-btn = Kopioi tiedot
installer-copied-btn = Kopioitu
installer-err-dir-access = Kohdekansiota ei voitu luoda tai siihen ei voitu kirjoittaa. Valitse toinen kansio ja yritä uudelleen.
installer-err-copy-files = Sovellustiedostoja ei voitu kopioida. Sulje käynnissä oleva Vellium Text Actions ja yritä uudelleen.
installer-err-shortcuts = Pikakuvakkeita tai Windows-rekisteröintiä ei voitu päivittää. Muutokset peruttiin.
installer-err-remove-files = Sovellustiedostoja ei voitu poistaa. Tiedosto voi olla käytössä tai pääsy estetty.
installer-err-generic-install = Asennusta ei voitu suorittaa järjestelmävirheen vuoksi.
installer-err-details-prefix = Tiedot:
installer-val-empty = Asennuskansio ei voi olla tyhjä.
installer-val-control = Asennuskansio ei voi sisältää ohjausmerkkejä.
installer-val-absolute = Asennuskansion on oltava absoluuttinen polku.
installer-val-local-drive = Asennuskansion on oltava paikallisella asemalla (esim. C:\...).
installer-val-relative = Asennuskansio ei voi sisältää suhteellisia osia (. tai ..).
installer-val-trailing = Kansionimet eivät voi päättyä pisteeseen tai välilyöntiin.
installer-val-illegal-chars = Asennuskansio sisältää virheellisiä Windows-polkumerkkejä.
installer-val-reserved-device = Asennuskansio ei voi sisältää varattuja Windows-laitenimiä.
installer-val-system-dir = Järjestelmäkansioita ei voi käyttää asennuskohteena.
installer-val-subfolder = Valitse oma sovellusalikansio aseman juurikansion sijaan.
installer-val-reparse = Asennuskohde ei voi kulkea symbolisen linkin tai kansioliitoksen kautta.

# Accent Color & Customizable More Menu
toast-appended-copied = Valittu teksti lisättiin leikepöydälle.
panel-append-clipboard = Lisää leikepöydälle
panel-append-clipboard-radial =
    Lisää
    leikepöyd.
panel-send-email = Lähetä sähköposti
panel-send-email-radial =
    Lähetä
    sähköposti
panel-wrap-quotes = Lisää lainausmerkit
panel-wrap-quotes-radial =
    Lainaus-
    merkkeihin
panel-wrap-code = Lisää koodimerkit
panel-wrap-code-radial =
    Koodi-
    merkkeihin
settings-field-accent = Korostusväri
settings-field-more = Lisää-painike
accent-system = Järjestelmän oletus
settings-more-none = Ei mitään (0) · Mukauta
settings-more-all = Kaikki ({ $total }) · Mukauta
settings-more-selected = { $count } valittu · { $first }
accent-picker-title = Korostusväri
accent-picker-heading = Korostusväri
accent-picker-system = Järjestelmäväri
accent-picker-apply = Käytä
accent-picker-hint = Syötä #RRGGBB-koodi tai valitse paletista
accent-picker-invalid = Virheellinen värikoodi · Esimerkki: #0078D4
accent-picker-status-system = Käytetään Windowsin järjestelmäväriä
more-picker-title = Lisää-valikon asetukset
more-picker-heading = Lisää ({ $count }/{ $total })
more-picker-smart-badge = Älykäs
more-picker-smart-tip-calc = Näkyy vain, kun matemaattinen lauseke on valittu (esim. 125 * 4).
more-picker-smart-tip-link = Näkyy vain, kun http://- tai https://-linkki on valittu.
more-picker-smart-tip-email = Näkyy vain, kun kelvollinen sähköpostiosoite on valittu.
more-picker-hint-empty = Valitse vähintään 1 vaihtoehto valikon näyttämiseksi
more-picker-hint-default = Älykkäät kohteet näkyvät vain osuvassa tekstissä · Alt+↑↓ järjestä
more-item-quick-calc = Pikalasku (= tulos)
more-item-transform = Muunna-valikko
more-item-stats = Sanojen ja merkkien määrä

# Search & Translation Pickers
settings-search-none = Ei mitään (0) · Mukauta
settings-search-selected = { $count } valittu · { $first }
settings-translate-none = Ei kohdetta
settings-translate-selected = { $provider } · { $count } kieltä
search-picker-title = Vellium Text Actions · Hakukone
search-picker-heading = Hakukoneet
search-picker-custom-heading = Lisää oma hakukone
search-picker-name-placeholder = Nimi (esim. MDN)
search-picker-url-hint = Käytä {"{query}"}-paikkamerkkiä osoitteessa
search-picker-add = Lisää
search-picker-https-note = Vain HTTPS-osoitteet hyväksytään.
search-picker-err-name = Anna kelvollinen nimi (enintään 40 merkkiä).
search-picker-err-https = Osoitteen on alettava tekstillä https://.
search-picker-err-placeholder = Osoitteessa on oltava {"{query}"}-paikkamerkki.
search-picker-err-url = Anna kelvollinen HTTPS-verkkotunnus ja osoite.
search-picker-err-limit = Enintään 5 omaa hakukonetta voidaan lisätä.
search-picker-hint-none = Ei valintoja: Haku-painike on pois käytöstä
search-picker-hint-direct = 1 valittu: Haku-painike avaa suoraan
search-picker-hint-menu = { $count } valittu: Haku-painike avaa valikon tässä järjestyksessä
translate-picker-title = Vellium Text Actions · Käännös
translate-picker-heading = Käännöspalvelu ja kielet
translate-picker-selected-tab = Valitut
translate-target-auto = Sovelluksen kieli (Automaattinen)
translate-picker-unsupported = Ei tuettu
translate-picker-hint-none = Ei kieltä valittuna: Käännä-painike on pois käytöstä
translate-picker-hint-direct = 1 kieli valittu: Käännä-painike avaa suoraan
translate-picker-hint-menu = { $count } kieltä valittu: Käännä-painike avaa valikon tässä järjestyksessä
translate-picker-hint-unsupported = Valittu palvelu ei tue { $count } valittua kieltä
translate-field-service = Käännöspalvelu
translate-field-source = Lähdekieli
translate-source-auto = Tunnista automaattisesti
translate-field-targets = Kohdekielet
translate-add-custom = Lisää mukautettu palvelu
translate-custom-name-placeholder = Nimi (esim. Kagi)
translate-custom-url-hint = Käytä {"{text}"} (valinnainen {"{from}"}, {"{to}"})
translate-err-missing-text = URL-osoitteen on sisällettävä {"{text}"}-paikkamerkki.
translate-err-host-placeholder = Paikkamerkit eivät voi olla verkkotunnuksessa.
translate-err-limit = Enintään 5 mukautettua käännöspalvelua voidaan lisätä.
translate-custom-no-target-hint = Kiinteän kohteen palvelu: Käännä avautuu suoraan.

# Clipboard History (Opt-in, RAM-only)
action-history = Historia
settings-clipboard-off = Leikepöytä · Pois
settings-clipboard-on = Leikepöytä · { $count }
clipboard-title = Leikepöytähistoria
clipboard-enable = Ota leikepöytähistoria käyttöön
clipboard-ram-note = Tallennetaan vain RAM-muistiin · ei koskaan levylle
clipboard-memory-label = Leikepöydän muisti
clipboard-memory-off = Pois
clipboard-memory-budget = { $count } / { $limit } kohdetta ({ $pct }%)
clipboard-memory-live = Käytössä: { $used } · Raja: { $max } ({ $per } / kohde)
clipboard-memory-system = Sovellus (yksityinen): { $app } · Järjestelmän RAM: { $avail } / { $total } vapaana
clipboard-custom = Mukautettu
clipboard-unit-sec = s
clipboard-unit-min = min
clipboard-unit-hour = t
clipboard-ttl-label = Säilytysaika
clipboard-ttl-session = Istunto
clipboard-limit-label = Kohteiden enimmäismäärä
clipboard-types-label = Tallennettavat sisältötyypit
clipboard-type-text = Pelkkä teksti
clipboard-type-url = Linkit (URL)
clipboard-type-path = Tiedosto- / kansiopolkut
clipboard-type-email = Sähköpostiosoitteet
clipboard-type-code = Koodi / tunniste (slug)
clipboard-security-label = Turvallisuus ja tietosuoja
clipboard-skip-sensitive = Ohita salasanat ja avaimet
clipboard-clear-lock = Tyhjennä näytön lukituksessa tai lepotilassa
clipboard-pm-note = Salasananhallinnan suojaamat leikepöydät estetään aina.
clipboard-clear-now = Tyhjennä historia
clipboard-reset = Oletukset
clipboard-age-now = nyt
clipboard-age-sec = { $n } s
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } t
toast-history-cleared = Leikepöytähistoria tyhjennetty.

theme-picker-title = Teema ja läpinäkyvyys
theme-picker-opacity = Peittävyys
theme-picker-opacity-hint = Pienemmät arvot näyttävät enemmän taustaa; 100 % käyttää peittävää pintaa.
theme-picker-default-tag = Oletus
theme-picker-solid-tag = Peittävä
theme-picker-reset-opacity = Teeman oletus
theme-picker-wallpaper-hint = Mukautuu automaattisesti työpöydän taustakuvan pääväriin.
