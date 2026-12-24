# Vellium Text Actions - Български (bg)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (На пауза)
tray-settings = Настройки
tray-enabled = Активно
tray-about = Относно
tray-exit = Изход
toast-save-failed = Предпочитанието не можа да бъде запазено.
toast-hotkey-conflict = Комбинацията Ctrl+Alt+Shift+Space вече се използва от друго приложение.
toast-startup-failed = Настройката за стартиране с Windows не можа да бъде обновена.
toast-replace-copied = Преобразуваният текст е копиран в клипборда. Натиснете Ctrl+V за поставяне.
toast-replace-failed = Текстът не можа да бъде заменен или копиран.
toast-plain-copied = Обикновеният текст е копиран в клипборда.
toast-plain-failed = Текстът не можа да бъде копиран в клипборда.
toast-lang-preflight-failed = Избраният езиков пакет не можа да бъде проверен. Текущият език остава активен.
toast-lang-restart-failed = Vellium Text Actions не можа да се рестартира автоматично. Предишният език е възстановен.

# Toolbar & Radial Wheel Actions
action-cut = Изрежи
action-copy = Копирай
action-copied = Копирано
action-paste = Постави
action-delete = Изтрий
action-search = Търси
action-translate = Преведи
action-transform = Преобразувай
action-more = Още

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Назад
panel-prev = ‹ Предишна
panel-next = Следваща ›
panel-copy-plain = Копирай обикновен текст
panel-copy-plain-radial =
    Копирай
    чист текст
panel-transform-more = Преобразувай ›
panel-open-link = Отвори връзка
panel-open-link-radial =
    Отвори
    връзка
panel-translate-online = Преведи (онлайн)
panel-settings = Настройки
panel-stats = { $words } { $words ->
    [one] дума
   *[other] думи
} · { $chars } { $chars ->
    [one] знак
   *[other] знака
} · { $lines } { $lines ->
    [one] ред
   *[other] реда
}
panel-stats-radial =
    { $words } { $words ->
        [one] дума
       *[other] думи
    }
    { $chars } зн · { $lines } р

# Settings Window
settings-window-title = Vellium Text Actions · Настройки
settings-section-appearance = Външен вид
settings-section-behavior = Поведение
settings-section-visible = Видими действия
settings-section-preview = Преглед
settings-auto-saved = Запазва се автоматично
settings-backdrop = Фон
settings-field-theme = Тема
settings-field-language = Език
settings-field-layout = Оформление
settings-field-content = Съдържание на бутона
settings-field-size = Размер
settings-field-search = Търсачка
settings-field-translation = Услуга и език за превод
settings-field-transform = Бутон Преобразувай
settings-theme-wallpaper = Тапет
settings-theme-glass = Стъкло
settings-theme-light-glass = Светло стъкло
settings-theme-mono = Монохром
settings-theme-ocean = Океан
settings-theme-forest = Гора
settings-theme-sunset = Залез
settings-theme-rose = Роза
settings-theme-violet = Виолетов
settings-theme-amoled = AMOLED Черно
settings-theme-white = Чисто Бяло
settings-theme-gray = Тъмносиво
settings-theme-smoked-glass = Опушено стъкло
settings-theme-midnight = Полунощ
settings-theme-nord = Nord
settings-theme-amber = Кехлибар
settings-layout-horizontal = Хоризонтално
settings-layout-vertical-list = Вертикално (списък)
settings-layout-vertical-stack = Вертикално (колона)
settings-layout-radial = Кръгло
settings-content-both = Икона и текст
settings-content-icon = Само икона
settings-content-label = Само текст
settings-size-xs = Много малък
settings-size-sm = Малък
settings-size-md = Нормален
settings-size-lg = Голям
settings-size-xl = Много голям
settings-transform-none = Няма (0) · Персонализирай
settings-transform-all = Всички ({ $total }) · Персонализирай
settings-transform-selected = { $count } избрани · { $first }
settings-enabled = Активно
settings-startup = Стартирай с Windows
settings-restore = По подразбиране
settings-about = Относно
settings-exit = Изход

# Global Language Picker & Continents
lang-picker-title = Език
lang-picker-heading = Глобален език ({ $total })
lang-picker-restart-note = Промяната на езика автоматично рестартира приложението и зарежда само избрания език.
lang-picker-system = Системен (Автоматично)
lang-picker-system-detected = Системен · { $name }
lang-picker-close = Затвори
lang-picker-rtl-badge = RTL
continent-all = Всички
continent-europe = Европа
continent-americas = Америка
continent-asia = Азия
continent-africa = Африка
continent-oceania = Океания

# Transform Picker Dialog
picker-title = Опции за преобразуване
picker-heading = Преобразувай ({ $count }/{ $total })
picker-select-all = Избери всички
picker-deselect-all = Премахни избора
picker-reset-order = Нулирай реда
picker-hint-empty = Изберете поне 1 опция · 1: директно · 2+: меню
picker-hint-default = 1 изпълнява директно · 2+ отваря меню · Alt+↑↓ преподреждане
picker-done = Готово

# Text Transforms
transform-upper = ГЛАВНИ БУКВИ
transform-lower = малки букви
transform-title = Заглавен Регистър
transform-sentence = Главна буква в началото
transform-swap = Обърни регистъра
transform-trim = Премахни крайните интервали
transform-collapse = Свий повтарящите се интервали
transform-remove-blank-lines = Премахни празните редове
transform-remove-breaks = Премахни прекъсванията на ред
transform-join-lines = Обедини редовете
transform-unique-lines = Премахни дублираните редове
transform-sort-lines = Сортирай редовете
transform-reverse-lines = Обърни реда на редовете
transform-normalize = Нормализирай Unicode (NFC)
transform-url-encode = URL кодиране
transform-url-decode = URL декодиране
transform-html-escape = HTML екраниране
transform-html-unescape = HTML деекраниране
transform-base64-encode = Base64 кодиране
transform-base64-decode = Base64 декодиране

# About & Legal Dialog
about-window-title = Vellium Text Actions · Относно и правни данни
about-heading = Относно и правни сведения
about-subtitle = Официална корпоративна идентичност, правни връзки и ангажимент за сигурност на данните на Vellium Teknoloji Anonim Şirketi
about-entity = Юридическо лице
about-website = Официален уебсайт
about-github = Официален GitHub
about-channel = Канал за разпространение
about-sponsor = Подкрепи проекта
about-msix-publisher = Издател на Windows MSIX
about-version = Версия на приложението
about-copy = Копирай
about-copied = Копирано
about-privacy-title = Поверителност и локална сигурност
about-privacy-body = Приложението работи локално и офлайн по подразбиране. Няма фонов мрежов трафик, телеметрия, запис на клавиши или снимки на екрана. Допълнителната история на клипборда в RAM е изключена по подразбиране и никога не записва на диска. Полетата за парола скриват лентата автоматично. Търсене и Превод се отварят само при кликване.
about-store-source-title = Microsoft Store и правен източник
about-store-source-link = Информация за компанията (Официален) →
about-contacts-title = Официални корпоративни адреси за контакт
about-contact-0 = Общи корпоративни контакти и партньорства
about-contact-1 = Потребителска поддръжка и помощ
about-contact-2 = Политика за поверителност, заявки по KVKK и GDPR
about-contact-3 = Условия за ползване, EULA, авторски права и търговски марки
about-contact-4 = Политика за сигурност и докладване на уязвимости
about-contact-5 = Фактуриране, плащания и абонаменти
about-legal-title = Актуални правни документи (vellium.dev)
about-legal-0 = Правен център
about-legal-1 = Информация за компанията
about-legal-2 = Политика за поверителност
about-legal-3 = Условия за ползване (EULA)
about-legal-4 = Политика за поддръжка
about-legal-5 = Подход за сигурност
about-legal-6 = Разкриване на уязвимости
about-legal-7 = Уведомление за поверителност KVKK
about-legal-8 = Политика за бисквитки
about-legal-9 = Приемлива употреба
about-legal-10 = Уведомление за използване на ИИ
about-legal-11 = Политика за търговски марки
about-legal-12 = Заявки за лични данни
about-legal-13 = Правен център на продукта
about-legal-14 = Контакт
about-social-title = Официални социални мрежи и общност
about-msrefs-title = Официални справочни ресурси на Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Лицензи с отворен код на трети страни
about-licenses-subtitle = Действителни Rust зависимости и лицензни бележки, използвани в това приложение
about-third-party-notice = Известие на трета страна

# Setup & Uninstall (640x420)
installer-setup-title = Инсталация на Vellium Text Actions
installer-uninstall-title = Деинсталиране на Vellium Text Actions
installer-welcome-install = Инсталаторът ще инсталира Vellium Text Actions { $ver } на този компютър.
installer-welcome-upgrade = Инсталаторът ще актуализира Vellium Text Actions от версия { $old } до { $ver }.
installer-cta-install = Инсталирай
installer-cta-update = Актуализирай
installer-options-btn = Опции
installer-hide-btn = Скрий
installer-footer-caption = 100% локално изпълнение · Нулева телеметрия и пълна поверителност.
installer-language-label = Език
installer-dir-label = Папка за инсталиране
installer-browse-btn = Промени...
installer-opt-desktop = Създай пряк път на работния плот
installer-opt-start-menu = Създай пряк път в менюто Старт
installer-opt-autostart = Стартирай Vellium Text Actions при влизане
installer-options-hint = Можете да промените тези настройки по-късно в Настройки на приложението.
installer-disk-space = Vellium Text Actions изисква около { $mb } MB дисково пространство.
installer-installing-title = Инсталиране на Vellium Text Actions...
installer-updating-title = Актуализиране на Vellium Text Actions...
installer-uninstalling-title = Премахване на Vellium Text Actions...
installer-stage-validate = Проверка на целевата папка...
installer-stage-stop = Затваряне на работещото приложение...
installer-stage-copy = Копиране на файловете на приложението...
installer-stage-shortcuts = Създаване на преки пътища и регистрация в Windows...
installer-stage-finalize = Завършване на инсталацията...
installer-stage-remove-shortcuts = Премахване на преки пътища и регистрация в Windows...
installer-stage-remove-files = Изчистване на файловете на приложението...
installer-done-title = Vellium Text Actions е готов
installer-done-desc = Инсталацията завърши. Изберете произволен текст, за да използвате плаващата лента веднага.
installer-close-btn = Затвори
installer-launch-btn = Стартирай Vellium Text Actions
installer-uninstall-heading = Деинсталиране на Vellium Text Actions
installer-uninstall-desc = Това ще премахне Vellium Text Actions { $ver } и преките пътища от работния плот и менюто Старт.
installer-uninstall-data-label = Изтрий също запазените ми предпочитания и настройки
installer-uninstall-data-hint = Съхраняват се в HKCU\Software\Vellium\Vellium Text Actions. Запазете ги, ако планирате повторна инсталация.
installer-cancel-btn = Отказ
installer-uninstall-btn = Деинсталирай
installer-uninstalled-title = Vellium Text Actions беше премахнат
installer-uninstalled-kept-desc = Приложението беше премахнато. Настройките ви бяха запазени за бъдеща инсталация.
installer-uninstalled-deleted-desc = Приложението и всички локални настройки бяха премахнати от този компютър.
installer-failed-install-title = Инсталацията не завърши
installer-failed-uninstall-title = Деинсталацията не завърши
installer-copy-details-btn = Копирай подробности
installer-copied-btn = Копирано
installer-err-dir-access = Неуспешно създаване или запис в целевата папка. Изберете друга папка и опитайте отново.
installer-err-copy-files = Неуспешно копиране на файловете. Затворете Vellium Text Actions, ако работи, и опитайте отново.
installer-err-shortcuts = Неуспешно обновяване на преките пътища или регистрацията в Windows. Промените са отменени.
installer-err-remove-files = Неуспешно премахване на файловете. Файл може да се използва или достъпът е отказан.
installer-err-generic-install = Инсталацията не можа да завърши поради системна грешка.
installer-err-details-prefix = Подробности:
installer-val-empty = Папката за инсталиране не може да бъде празна.
installer-val-control = Папката за инсталиране не може да съдържа контролни знаци.
installer-val-absolute = Папката за инсталиране трябва да бъде абсолютен път.
installer-val-local-drive = Папката за инсталиране трябва да бъде на локален диск (напр. C:\...).
installer-val-relative = Папката за инсталиране не може да съдържа относителни сегменти (. или ..).
installer-val-trailing = Имената на папките не могат да завършват с точка или интервал.
installer-val-illegal-chars = Папката за инсталиране съдържа невалидни знаци за път в Windows.
installer-val-reserved-device = Папката за инсталиране не може да съдържа запазени имена на устройства в Windows.
installer-val-system-dir = Системните директории не могат да се използват за инсталация.
installer-val-subfolder = Изберете отделна подпапка за приложението вместо корена на диска.
installer-val-reparse = Целевата папка не може да преминава през символна връзка или директорийна връзка.

# Accent Color & Customizable More Menu
toast-appended-copied = Избраният текст е добавен в клипборда.
panel-append-clipboard = Добави към клипборда
panel-append-clipboard-radial =
    Добави в
    клипборда
panel-send-email = Изпрати имейл
panel-send-email-radial =
    Изпрати
    имейл
panel-wrap-quotes = Огради в кавички
panel-wrap-quotes-radial =
    Огради в
    кавички
panel-wrap-code = Огради като код
panel-wrap-code-radial =
    Огради
    като код
settings-field-accent = Акцентен цвят
settings-field-more = Бутон Още
accent-system = Системен цвят
settings-more-none = Нищо (0) · Персонализиране
settings-more-all = Всички ({ $total }) · Персонализиране
settings-more-selected = Избрани { $count } · { $first }
accent-picker-title = Акцентен цвят
accent-picker-heading = Акцентен цвят
accent-picker-system = Системен цвят
accent-picker-apply = Приложи
accent-picker-hint = Въведете #RRGGBB код или изберете от палитрата
accent-picker-invalid = Невалиден код на цвят · Пример: #0078D4
accent-picker-status-system = Използва се системният цвят на Windows
more-picker-title = Опции за Още
more-picker-heading = Още ({ $count }/{ $total })
more-picker-smart-badge = Умно
more-picker-smart-tip-calc = Показва се само при избран математически израз (напр. 125 * 4).
more-picker-smart-tip-link = Показва се само при избрана връзка http:// или https://.
more-picker-smart-tip-email = Показва се само при избран валиден имейл адрес.
more-picker-hint-empty = Изберете поне 1 опция за показване на менюто
more-picker-hint-default = Умните елементи се появяват при съвпадащ текст · Alt+↑↓ ред
more-item-quick-calc = Бързо изчисление (= резултат)
more-item-transform = Меню за преобразуване
more-item-stats = Брой думи и знаци

# Search & Translation Pickers
settings-search-none = Няма (0) · Персонализирай
settings-search-selected = { $count } избрани · { $first }
settings-translate-none = Без език
settings-translate-selected = { $provider } · { $count } езика
search-picker-title = Vellium Text Actions · Търсачка
search-picker-heading = Търсачки
search-picker-custom-heading = Добави персонална търсачка
search-picker-name-placeholder = Име (напр. MDN)
search-picker-url-hint = Използвайте {"{query}"} в адреса
search-picker-add = Добави
search-picker-https-note = Приемат се само HTTPS адреси.
search-picker-err-name = Въведете валидно име (до 40 знака).
search-picker-err-https = Адресът трябва да започва с https://.
search-picker-err-placeholder = Адресът трябва да съдържа {"{query}"}.
search-picker-err-url = Въведете валиден HTTPS домейн и адрес.
search-picker-err-limit = Могат да се добавят до 5 персонални търсачки.
search-picker-hint-none = Няма избрани: бутонът Търси е неактивен
search-picker-hint-direct = 1 избрана: бутонът Търси отваря директно
search-picker-hint-menu = { $count } избрани: бутонът Търси отваря меню в този ред
translate-picker-title = Vellium Text Actions · Превод
translate-picker-heading = Услуга за превод и езици
translate-picker-selected-tab = Избрани
translate-target-auto = Език на приложението (Авто)
translate-picker-unsupported = Не се поддържа
translate-picker-hint-none = Няма избран език: бутонът Преведи е неактивен
translate-picker-hint-direct = 1 избран език: бутонът Преведи отваря директно
translate-picker-hint-menu = { $count } избрани езика: бутонът Преведи отваря меню в този ред
translate-picker-hint-unsupported = Избраната услуга не поддържа { $count } от избраните езици
translate-field-service = Услуга за превод
translate-field-source = Изходен език
translate-source-auto = Автоматично разпознаване
translate-field-targets = Целеви езици
translate-add-custom = Добави персонализирана услуга
translate-custom-name-placeholder = Име (напр. Kagi)
translate-custom-url-hint = Използвайте {"{text}"} (по избор {"{from}"}, {"{to}"})
translate-err-missing-text = URL адресът трябва да съдържа {"{text}"}.
translate-err-host-placeholder = Контейнерите не могат да бъдат в домейна.
translate-err-limit = Могат да се добавят до 5 персонализирани услуги за превод.
translate-custom-no-target-hint = Персонализирана услуга с фиксирана цел: Превод отваря директно.

# Clipboard History (Opt-in, RAM-only)
action-history = История
settings-clipboard-off = Клипборд · Изкл.
settings-clipboard-on = Клипборд · { $count }
clipboard-title = История на клипборда
clipboard-enable = Включване на историята на клипборда
clipboard-ram-note = Само в RAM паметта · никога на диска
clipboard-memory-label = Памет на клипборда
clipboard-memory-off = Изкл.
clipboard-memory-budget = { $count } / { $limit } елемента ({ $pct }%)
clipboard-memory-live = Използвани: { $used } · Лимит: { $max } ({ $per } / елемент)
clipboard-memory-system = Приложение (лична): { $app } · Системна RAM: { $avail } / { $total } свободна
clipboard-custom = По избор
clipboard-unit-sec = сек
clipboard-unit-min = мин
clipboard-unit-hour = ч
clipboard-ttl-label = Срок на съхранение
clipboard-ttl-session = Сесия
clipboard-limit-label = Максимум елементи
clipboard-types-label = Типове съдържание за запазване
clipboard-type-text = Обикновен текст
clipboard-type-url = Връзки (URL)
clipboard-type-path = Пътища до файлове / папки
clipboard-type-email = Имейл адреси
clipboard-type-code = Код / идентификатор (slug)
clipboard-security-label = Сигурност и поверителност
clipboard-skip-sensitive = Пропускане на пароли и ключове
clipboard-clear-lock = Изчистване при заключване или сън
clipboard-pm-note = Съдържанието от мениджъри на пароли винаги се блокира.
clipboard-clear-now = Изчисти историята
clipboard-reset = По подразбиране
clipboard-age-now = сега
clipboard-age-sec = { $n } сек
clipboard-age-min = { $n } мин
clipboard-age-hour = { $n } ч
toast-history-cleared = Историята на клипборда е изчистена.

theme-picker-title = Тема и прозрачност
theme-picker-opacity = Непрозрачност
theme-picker-opacity-hint = По-ниските стойности показват повече зад лентата; 100% използва плътна повърхност.
theme-picker-default-tag = По подразбиране
theme-picker-solid-tag = Плътен
theme-picker-reset-opacity = По подразбиране за темата
theme-picker-wallpaper-hint = Автоматично се адаптира към основния цвят на тапета.
