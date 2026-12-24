# Vellium Text Actions - Српски (sr)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Паузирано)
tray-settings = Подешавања
tray-enabled = Омогућено
tray-about = О апликацији
tray-exit = Излаз
toast-save-failed = Подешавање није могло да се сачува.
toast-hotkey-conflict = Пречицу Ctrl+Alt+Shift+Space већ користи друга апликација.
toast-startup-failed = Покретање са системом Windows није могло да се ажурира.
toast-replace-copied = Претворени текст је копиран у привремену меморију. Притисните Ctrl+V за лепљење.
toast-replace-failed = Текст није могао да се замени нити копира.
toast-plain-copied = Обични текст је копиран у привремену меморију.
toast-plain-failed = Текст није могао да се копира у привремену меморију.
toast-lang-preflight-failed = Изабрани језички пакет није могао да се провери. Задржава се тренутни језик.
toast-lang-restart-failed = Vellium Text Actions није могао аутоматски да се поново покрене. Враћен је претходни језик.

# Toolbar & Radial Wheel Actions
action-cut = Исеци
action-copy = Копирај
action-copied = Копирано
action-paste = Налепи
action-delete = Обриши
action-search = Претражи
action-translate = Преведи
action-transform = Претвори
action-more = Више

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Назад
panel-prev = ‹ Претходно
panel-next = Следеће ›
panel-copy-plain = Копирај обични текст
panel-copy-plain-radial =
    Копирај
    чист текст
panel-transform-more = Претвори ›
panel-open-link = Отвори везу
panel-open-link-radial =
    Отвори
    везу
panel-translate-online = Преведи (онлајн)
panel-settings = Подешавања
panel-stats = { $words } { $words ->
    [one] реч
    [few] речи
   *[other] речи
} · { $chars } { $chars ->
    [one] знак
    [few] знака
   *[other] знакова
} · { $lines } { $lines ->
    [one] ред
    [few] реда
   *[other] редова
}
panel-stats-radial =
    { $words } { $words ->
        [one] реч
       *[other] речи
    }
    { $chars } зн · { $lines } р

# Settings Window
settings-window-title = Vellium Text Actions · Подешавања
settings-section-appearance = Изглед
settings-section-behavior = Понашање
settings-section-visible = Видљиве радње
settings-section-preview = Преглед
settings-auto-saved = Чува се аутоматски
settings-backdrop = Позадина
settings-field-theme = Тема
settings-field-language = Језик
settings-field-layout = Распоред
settings-field-content = Садржај дугмета
settings-field-size = Величина
settings-field-search = Претраживач
settings-field-translation = Услуга и језик превођења
settings-field-transform = Дугме Претвори
settings-theme-wallpaper = Позадина
settings-theme-glass = Стакло
settings-theme-light-glass = Светло стакло
settings-theme-mono = Монохром
settings-theme-ocean = Океан
settings-theme-forest = Шума
settings-theme-sunset = Залазак
settings-theme-rose = Ружа
settings-theme-violet = Љубичаста
settings-theme-amoled = AMOLED Црна
settings-theme-white = Чиста Бела
settings-theme-gray = Тамно сива
settings-theme-smoked-glass = Димљено стакло
settings-theme-midnight = Поноћ
settings-theme-nord = Nord
settings-theme-amber = Ћилибар
settings-layout-horizontal = Хоризонтално
settings-layout-vertical-list = Усправно (листа)
settings-layout-vertical-stack = Усправно (колона)
settings-layout-radial = Кружно
settings-content-both = Иконица и текст
settings-content-icon = Само иконица
settings-content-label = Само текст
settings-size-xs = Веома мало
settings-size-sm = Мало
settings-size-md = Нормално
settings-size-lg = Велико
settings-size-xl = Веома велико
settings-transform-none = Ниједна (0) · Прилагоди
settings-transform-all = Све ({ $total }) · Прилагоди
settings-transform-selected = Изабрано { $count } · { $first }
settings-enabled = Омогућено
settings-startup = Покрени са системом Windows
settings-restore = Врати подразумевано
settings-about = О апликацији
settings-exit = Излаз

# Global Language Picker & Continents
lang-picker-title = Језик
lang-picker-heading = Глобални језик ({ $total })
lang-picker-restart-note = Промена језика аутоматски поново покреће апликацију и учитава само изабрани језик.
lang-picker-system = Систем (Аутоматски)
lang-picker-system-detected = Систем · { $name }
lang-picker-close = Затвори
lang-picker-rtl-badge = RTL
continent-all = Све
continent-europe = Европа
continent-americas = Америка
continent-asia = Азија
continent-africa = Африка
continent-oceania = Океанија

# Transform Picker Dialog
picker-title = Опције претварања
picker-heading = Претвори ({ $count }/{ $total })
picker-select-all = Изабери све
picker-deselect-all = Поништи избор
picker-reset-order = Ресетуј редослед
picker-hint-empty = Изаберите најмање 1 опцију · 1: директно · 2+: мени
picker-hint-default = 1 покреће директно · 2+ отвара мени · Alt+↑↓ редослед
picker-done = Готово

# Text Transforms
transform-upper = ВЕЛИКА СЛОВА
transform-lower = мала слова
transform-title = Почетна Велика Слова
transform-sentence = Велико слово на почетку реченице
transform-swap = Замени велика/мала слова
transform-trim = Уклони рубне размаке
transform-collapse = Сажми поновљене размаке
transform-remove-blank-lines = Уклони празне редове
transform-remove-breaks = Уклони преломе редова
transform-join-lines = Споји редове
transform-unique-lines = Уклони дупле редове
transform-sort-lines = Сортирај редове
transform-reverse-lines = Обрни редослед редова
transform-normalize = Нормализуј Unicode (NFC)
transform-url-encode = Кодирај URL
transform-url-decode = Декодирај URL
transform-html-escape = Ескејпуј HTML
transform-html-unescape = Деескејпуј HTML
transform-base64-encode = Кодирај Base64
transform-base64-decode = Декодирај Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · О апликацији и правно
about-heading = О апликацији и правне информације
about-subtitle = Званични корпоративни идентитет, правне везе и посвећеност безбедности података компаније Vellium Teknoloji Anonim Şirketi
about-entity = Правно лице
about-website = Званични веб-сајт
about-github = Званични GitHub
about-channel = Канал дистрибуције
about-sponsor = Подржи пројекат
about-msix-publisher = Издавач Windows MSIX
about-version = Верзија апликације
about-copy = Копирај
about-copied = Копирано
about-privacy-title = Приватност и локална безбедност
about-privacy-body = Апликација подразумевано ради локално и ван мреже. Нема позадинског мрежног саобраћаја, телеметрије, снимања тастера ни снимака екрана. Опциона историја оставе у RAM-у је подразумевано искључена и никад не пише на диск. Поља за лозинку аутоматски скривају траку.
about-store-source-title = Microsoft Store и правни извор
about-store-source-link = Информације о компанији (Званично) →
about-contacts-title = Званичне корпоративне адресе за контакт
about-contact-0 = Општи корпоративни контакт и партнерства
about-contact-1 = Корисничка подршка и помоћ
about-contact-2 = Политика приватности, KVKK и GDPR захтеви
about-contact-3 = Услови коришћења, EULA, ауторска права и жигови
about-contact-4 = Политика безбедности и пријава рањивости
about-contact-5 = Наплата, плаћања и претплате
about-legal-title = Актуелни правни документи (vellium.dev)
about-legal-0 = Правни центар
about-legal-1 = Информације о компанији
about-legal-2 = Политика приватности
about-legal-3 = Услови коришћења (EULA)
about-legal-4 = Политика подршке
about-legal-5 = Приступ безбедности
about-legal-6 = Пријава рањивости
about-legal-7 = KVKK обавештење о приватности
about-legal-8 = Политика колачића
about-legal-9 = Прихватљива употреба
about-legal-10 = Обавештење о употреби AI
about-legal-11 = Политика заштитних знакова
about-legal-12 = Захтеви за личне податке
about-legal-13 = Правни центар производа
about-legal-14 = Контакт
about-social-title = Званичне друштвене мреже и заједница
about-msrefs-title = Званични Microsoft референтни ресурси
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Лиценце отвореног кода трећих страна
about-licenses-subtitle = Стварне Rust зависности и обавештења о лиценцама коришћена у овој апликацији
about-third-party-notice = Обавештење треће стране

# Setup & Uninstall (640x420)
installer-setup-title = Инсталација Vellium Text Actions
installer-uninstall-title = Деинсталација Vellium Text Actions
installer-welcome-install = Инсталатер ће инсталирати Vellium Text Actions { $ver } на овај рачунар.
installer-welcome-upgrade = Инсталатер ће ажурирати Vellium Text Actions са верзије { $old } на { $ver }.
installer-cta-install = Инсталирај
installer-cta-update = Ажурирај
installer-options-btn = Опције
installer-hide-btn = Сакриј
installer-footer-caption = 100% локално извршавање · Нула телеметрије и потпуна приватност.
installer-language-label = Језик
installer-dir-label = Фасцикла инсталације
installer-browse-btn = Промени...
installer-opt-desktop = Направи пречицу на радној површини
installer-opt-start-menu = Направи пречицу у менију Старт
installer-opt-autostart = Покрени Vellium Text Actions при пријављивању
installer-options-hint = Ове поставке можете касније променити у Подешавањима апликације.
installer-disk-space = Vellium Text Actions захтева око { $mb } MB простора на диску.
installer-installing-title = Инсталирање Vellium Text Actions...
installer-updating-title = Ажурирање Vellium Text Actions...
installer-uninstalling-title = Уклањање Vellium Text Actions...
installer-stage-validate = Провера одредишне фасцикле...
installer-stage-stop = Затварање покренуте инстанце апликације...
installer-stage-copy = Копирање датотека апликације...
installer-stage-shortcuts = Креирање пречица и Windows регистрације...
installer-stage-finalize = Завршавање инсталације...
installer-stage-remove-shortcuts = Уклањање пречица и Windows регистрације...
installer-stage-remove-files = Чишћење датотека апликације...
installer-done-title = Vellium Text Actions је спреман
installer-done-desc = Инсталација је завршена. Означите било који текст да одмах користите плутајућу траку.
installer-close-btn = Затвори
installer-launch-btn = Покрени Vellium Text Actions
installer-uninstall-heading = Деинсталација Vellium Text Actions
installer-uninstall-desc = Ово ће уклонити Vellium Text Actions { $ver } и пречице са радне површине и менија Старт.
installer-uninstall-data-label = Обриши и сачуване поставке и подешавања апликације
installer-uninstall-data-hint = Сачувано у HKCU\Software\Vellium\Vellium Text Actions. Задржите их за каснију инсталацију.
installer-cancel-btn = Откажи
installer-uninstall-btn = Деинсталирај
installer-uninstalled-title = Vellium Text Actions је уклоњен
installer-uninstalled-kept-desc = Апликација је уклоњена. Ваша подешавања су сачувана за будућу инсталацију.
installer-uninstalled-deleted-desc = Апликација и сва локална подешавања уклоњени су са овог рачунара.
installer-failed-install-title = Инсталација није довршена
installer-failed-uninstall-title = Деинсталација није довршена
installer-copy-details-btn = Копирај детаље
installer-copied-btn = Копирано
installer-err-dir-access = Одредишна фасцикла не може да се креира или запише. Изаберите другу фасциклу и покушајте поново.
installer-err-copy-files = Датотеке апликације не могу да се копирају. Затворите Vellium Text Actions ако ради и покушајте поново.
installer-err-shortcuts = Пречице или Windows регистрација не могу да се ажурирају. Измене су поништене.
installer-err-remove-files = Датотеке апликације не могу да се уклоне. Датотека је можда у употреби или је приступ одбијен.
installer-err-generic-install = Инсталација није могла да се доврши због системске грешке.
installer-err-details-prefix = Детаљи:
installer-val-empty = Фасцикла инсталације не може бити празна.
installer-val-control = Фасцикла инсталације не може садржати контролне знакове.
installer-val-absolute = Фасцикла инсталације мора бити апсолутна путања.
installer-val-local-drive = Фасцикла инсталације мора бити на локалном диску (нпр. C:\...).
installer-val-relative = Фасцикла инсталације не може садржати релативне сегменте (. или ..).
installer-val-trailing = Имена фасцикли не могу се завршавати тачком или размаком.
installer-val-illegal-chars = Фасцикла инсталације садржи неважеће знакове путање Windows.
installer-val-reserved-device = Фасцикла инсталације не може садржати резервисана имена уређаја Windows.
installer-val-system-dir = Системске фасцикле не могу бити одредиште инсталације.
installer-val-subfolder = Изаберите посебну подфасциклу апликације уместо корена диска.
installer-val-reparse = Одредиште инсталације не може пролазити кроз симболичку везу или спојницу директоријума.

# Accent Color & Customizable More Menu
toast-appended-copied = Изабрани текст је додат у привремену меморију.
panel-append-clipboard = Додај у привремену меморију
panel-append-clipboard-radial =
    Додај у
    меморију
panel-send-email = Пошаљи имејл
panel-send-email-radial =
    Пошаљи
    имејл
panel-wrap-quotes = Стави под наводнике
panel-wrap-quotes-radial =
    Стави под
    наводнике
panel-wrap-code = Стави као кôд
panel-wrap-code-radial =
    Стави
    као кôд
settings-field-accent = Боја истицања
settings-field-more = Дугме Више
accent-system = Системски подразумевано
settings-more-none = Ништа (0) · Прилагоди
settings-more-all = Све ({ $total }) · Прилагоди
settings-more-selected = Изабрано { $count } · { $first }
accent-picker-title = Боја истицања
accent-picker-heading = Боја истицања
accent-picker-system = Боја система
accent-picker-apply = Примени
accent-picker-hint = Унесите #RRGGBB кôд или изаберите из палете
accent-picker-invalid = Неисправан кôд боје · Пример: #0078D4
accent-picker-status-system = Користи се системска боја Windows-а
more-picker-title = Опције за Више
more-picker-heading = Више ({ $count }/{ $total })
more-picker-smart-badge = Паметно
more-picker-smart-tip-calc = Приказује се само кад је изабран математички израз (нпр. 125 * 4).
more-picker-smart-tip-link = Приказује се само кад је изабран линк http:// или https://.
more-picker-smart-tip-email = Приказује се само кад је изабрана исправна адреса е-поште.
more-picker-hint-empty = Изаберите бар 1 опцију да би се приказао мени
more-picker-hint-default = Паметне ставке се појављују само уз одговарајући текст · Alt+↑↓ редослед
more-item-quick-calc = Брзо рачунање (= резултат)
more-item-transform = Мени Претвори
more-item-stats = Број речи и знакова

# Search & Translation Pickers
settings-search-none = Ништа (0) · Прилагоди
settings-search-selected = Изабрано { $count } · { $first }
settings-translate-none = Без језика
settings-translate-selected = { $provider } · { $count } језика
search-picker-title = Vellium Text Actions · Претраживач
search-picker-heading = Претраживачи
search-picker-custom-heading = Додај прилагођени претраживач
search-picker-name-placeholder = Назив (нпр. MDN)
search-picker-url-hint = Користите {"{query}"} у URL адреси
search-picker-add = Додај
search-picker-https-note = Прихватају се само HTTPS адресе.
search-picker-err-name = Унесите важећи назив (до 40 знакова).
search-picker-err-https = Адреса мора почињати са https://.
search-picker-err-placeholder = URL мора садржати {"{query}"}.
search-picker-err-url = Унесите важећи HTTPS домен и URL.
search-picker-err-limit = Може се додати највише 5 прилагођених претраживача.
search-picker-hint-none = Ништа није изабрано: дугме Претражи је онемогућено
search-picker-hint-direct = Изабран 1: дугме Претражи отвара директно
search-picker-hint-menu = Изабрано { $count }: Претражи отвара мени овим редоследом
translate-picker-title = Vellium Text Actions · Превод
translate-picker-heading = Услуга превођења и језици
translate-picker-selected-tab = Изабрани
translate-target-auto = Језик апликације (Аутоматски)
translate-picker-unsupported = Није подржано
translate-picker-hint-none = Није изабран језик: дугме Преведи је онемогућено
translate-picker-hint-direct = Изабран 1 језик: дугме Преведи отвара директно
translate-picker-hint-menu = Изабрано { $count } језика: Преведи отвара мени овим редоследом
translate-picker-hint-unsupported = Изабрана услуга не подржава { $count } изабраних језика
translate-field-service = Услуга превођења
translate-field-source = Изворни језик
translate-source-auto = Аутоматско препознавање
translate-field-targets = Циљни језици
translate-add-custom = Додај прилагођену услугу
translate-custom-name-placeholder = Назив (нпр. Kagi)
translate-custom-url-hint = Користите {"{text}"} (опционо {"{from}"}, {"{to}"})
translate-err-missing-text = URL мора да садржи ознаку {"{text}"}.
translate-err-host-placeholder = Ознаке не могу бити у домену.
translate-err-limit = Може се додати највише 5 прилагођених услуга превођења.
translate-custom-no-target-hint = Прилагођена услуга са фиксним циљем: Преведи се отвара директно.

# Clipboard History (Opt-in, RAM-only)
action-history = Историја
settings-clipboard-off = Остава · Искључено
settings-clipboard-on = Остава · { $count }
clipboard-title = Историја оставе
clipboard-enable = Омогући историју оставе
clipboard-ram-note = Чува се само у RAM меморији · никад на диску
clipboard-memory-label = Меморија клипборда
clipboard-memory-off = Искључено
clipboard-memory-budget = { $count } / { $limit } ставки ({ $pct }%)
clipboard-memory-live = Заузето: { $used } · Граница: { $max } ({ $per } / ставка)
clipboard-memory-system = Апликација (приватна): { $app } · Системски RAM: { $avail } / { $total } слободно
clipboard-custom = Прилагођено
clipboard-unit-sec = сек
clipboard-unit-min = мин
clipboard-unit-hour = сат
clipboard-ttl-label = Трајање чувања
clipboard-ttl-session = Сесија
clipboard-limit-label = Максимум ставки
clipboard-types-label = Типови садржаја за чување
clipboard-type-text = Обичан текст
clipboard-type-url = Везе (URL)
clipboard-type-path = Путање датотека / фасцикли
clipboard-type-email = Адресе е-поште
clipboard-type-code = Код / идентификатор (slug)
clipboard-security-label = Безбедност и приватност
clipboard-skip-sensitive = Прескочи лозинке и кључеве
clipboard-clear-lock = Обриши при закључавању екрана или спавању
clipboard-pm-note = Садржај заштићен менаџерима лозинки је увек блокиран.
clipboard-clear-now = Обриши историју
clipboard-reset = Подразумевано
clipboard-age-now = сад
clipboard-age-sec = { $n } сек
clipboard-age-min = { $n } мин
clipboard-age-hour = { $n } сат
toast-history-cleared = Историја оставе је обрисана.

theme-picker-title = Тема и провидност
theme-picker-opacity = Непровидност
theme-picker-opacity-hint = Ниже вредности приказују више позадине; 100% користи пуну површину.
theme-picker-default-tag = Подразумевано
theme-picker-solid-tag = Пуно
theme-picker-reset-opacity = Подразумевано теме
theme-picker-wallpaper-hint = Аутоматски се прилагођава главној боји позадине радне површине.
