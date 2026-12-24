# Vellium Text Actions - Русский (ru)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Приостановлено)
tray-settings = Настройки
tray-enabled = Включено
tray-about = О программе
tray-exit = Выход
toast-save-failed = Не удалось сохранить настройку.
toast-hotkey-conflict = Сочетание клавиш Ctrl+Alt+Shift+Пробел уже используется другим приложением.
toast-startup-failed = Не удалось обновить параметр автозапуска Windows.
toast-replace-copied = Преобразованный текст скопирован в буфер обмена. Нажмите Ctrl+V для вставки.
toast-replace-failed = Не удалось заменить или скопировать текст.
toast-plain-copied = Обычный текст скопирован в буфер обмена.
toast-plain-failed = Не удалось скопировать текст в буфер обмена.
toast-lang-preflight-failed = Не удалось проверить выбранный языковой пакет. Текущий язык сохранен.
toast-lang-restart-failed = Не удалось автоматически перезапустить Vellium Text Actions. Восстановлен предыдущий язык.

# Toolbar & Radial Wheel Actions
action-cut = Вырезать
action-copy = Копировать
action-copied = Скопировано
action-paste = Вставить
action-delete = Удалить
action-search = Поиск
action-translate = Перевести
action-transform = Изменить
action-more = Ещё

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Назад
panel-prev = ‹ Назад
panel-next = Далее ›
panel-copy-plain = Копировать как обычный текст
panel-copy-plain-radial =
    Копировать
    без формата
panel-transform-more = Изменить ›
panel-open-link = Открыть ссылку
panel-open-link-radial =
    Открыть
    ссылку
panel-translate-online = Перевести (онлайн)
panel-settings = Настройки
panel-stats = { $words } { $words ->
    [one] слово
    [few] слова
   *[other] слов
} · { $chars } { $chars ->
    [one] символ
    [few] символа
   *[other] символов
} · { $lines } { $lines ->
    [one] строка
    [few] строки
   *[other] строк
}
panel-stats-radial =
    { $words } сл.
    { $chars } зн. · { $lines } ст.

# Settings Window
settings-window-title = Vellium Text Actions · Настройки
settings-section-appearance = Внешний вид
settings-section-behavior = Поведение
settings-section-visible = Видимые действия
settings-section-preview = Предпросмотр
settings-auto-saved = Сохраняется автоматически
settings-backdrop = Фон
settings-field-theme = Тема
settings-field-language = Язык
settings-field-layout = Макет
settings-field-content = Содержимое кнопок
settings-field-size = Размер
settings-field-search = Поисковая система
settings-field-translation = Сервис и язык перевода
settings-field-transform = Кнопка «Изменить»
settings-theme-wallpaper = Обои
settings-theme-glass = Стекло
settings-theme-light-glass = Светлое стекло
settings-theme-mono = Монохром
settings-theme-ocean = Океан
settings-theme-forest = Лес
settings-theme-sunset = Закат
settings-theme-rose = Роза
settings-theme-violet = Фиолет
settings-theme-amoled = Чёрный AMOLED
settings-theme-white = Чистый белый
settings-theme-gray = Тёмно-серый
settings-theme-smoked-glass = Дымчатое стекло
settings-theme-midnight = Полночь
settings-theme-nord = Nord
settings-theme-amber = Янтарь
settings-layout-horizontal = Горизонтальный
settings-layout-vertical-list = Вертикальный (список)
settings-layout-vertical-stack = Вертикальный (столбец)
settings-layout-radial = Круговое меню
settings-content-both = Значок и текст
settings-content-icon = Только значок
settings-content-label = Только текст
settings-size-xs = Очень маленький
settings-size-sm = Маленький
settings-size-md = Обычный
settings-size-lg = Крупный
settings-size-xl = Очень крупный
settings-transform-none = Нет (0) · Настроить
settings-transform-all = Все ({ $total }) · Настроить
settings-transform-selected = Выбрано { $count } · { $first }
settings-enabled = Включено
settings-startup = Запускать с Windows
settings-restore = Сбросить настройки
settings-about = О программе
settings-exit = Выход

# Global Language Picker & Continents
lang-picker-title = Язык
lang-picker-heading = Языки мира ({ $total })
lang-picker-restart-note = При смене языка приложение автоматически перезапустится и загрузит только выбранный язык.
lang-picker-system = Системный (Авто)
lang-picker-system-detected = Система · { $name }
lang-picker-close = Закрыть
lang-picker-rtl-badge = RTL
continent-all = Все
continent-europe = Европа
continent-americas = Америка
continent-asia = Азия
continent-africa = Африка
continent-oceania = Океания

# Transform Picker Dialog
picker-title = Параметры преобразования
picker-heading = Преобразовать ({ $count }/{ $total })
picker-select-all = Выбрать все
picker-deselect-all = Снять выбор
picker-reset-order = Сбросить порядок
picker-hint-empty = Выберите хотя бы 1 пункт · 1: сразу · 2+: меню
picker-hint-default = 1 запускается сразу · 2+ открывает меню · Alt+↑↓ порядок
picker-done = Готово

# Text Transforms
transform-upper = ПРОПИСНЫЕ
transform-lower = строчные
transform-title = Как В Заголовках
transform-sentence = Как в предложениях
transform-swap = Инвертировать регистр
transform-trim = Убрать пробелы по краям
transform-collapse = Свернуть повторяющиеся пробелы
transform-remove-blank-lines = Удалить пустые строки
transform-remove-breaks = Удалить переносы строк
transform-join-lines = Объединить строки
transform-unique-lines = Удалить дубликаты строк
transform-sort-lines = Сортировать строки
transform-reverse-lines = Обратный порядок строк
transform-normalize = Нормализовать Unicode (NFC)
transform-url-encode = Кодировать URL
transform-url-decode = Декодировать URL
transform-html-escape = Экранировать HTML
transform-html-unescape = Декодировать HTML
transform-base64-encode = Кодировать Base64
transform-base64-decode = Декодировать Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · О программе и правовая информация
about-heading = О программе и правовая информация
about-subtitle = Официальные реквизиты, правовые ссылки и обязательства по защите данных Vellium Teknoloji Anonim Şirketi
about-entity = Юридическое лицо
about-website = Официальный сайт
about-github = Официальный GitHub
about-channel = Канал распространения
about-sponsor = Поддержать проект
about-msix-publisher = Издатель Windows MSIX
about-version = Версия приложения
about-copy = Копировать
about-copied = Скопировано
about-privacy-title = Конфиденциальность и локальная безопасность
about-privacy-body = Приложение работает локально и офлайн по умолчанию. Нет фонового сетевого трафика, телеметрии, перехвата клавиш и снимков экрана. Дополнительная история буфера обмена в ОЗУ по умолчанию выключена и никогда не сохраняется на диск. Поля паролей скрывают панель автоматически. Поиск и перевод открываются только по клику.
about-store-source-title = Microsoft Store и официальный источник
about-store-source-link = Сведения о компании (официально) →
about-contacts-title = Официальные контакты компании
about-contact-0 = Общие корпоративные вопросы и партнёрство
about-contact-1 = Поддержка пользователей и помощь
about-contact-2 = Конфиденциальность, запросы KVKK и GDPR
about-contact-3 = Условия использования, EULA, авторские права и бренды
about-contact-4 = Политика безопасности и сообщения об уязвимостях
about-contact-5 = Оплата, счета и подписки
about-legal-title = Актуальные правовые документы (vellium.dev)
about-legal-0 = Правовой центр
about-legal-1 = Сведения о компании
about-legal-2 = Политика конфиденциальности
about-legal-3 = Условия обслуживания (EULA)
about-legal-4 = Политика поддержки
about-legal-5 = Подход к безопасности
about-legal-6 = Сообщение об уязвимостях
about-legal-7 = Уведомление о конфиденциальности KVKK
about-legal-8 = Политика файлов cookie
about-legal-9 = Допустимое использование
about-legal-10 = Уведомление об использовании ИИ
about-legal-11 = Политика товарных знаков
about-legal-12 = Запросы по персональным данным
about-legal-13 = Правовой центр продуктов
about-legal-14 = Контакты
about-social-title = Официальные соцсети и сообщество
about-msrefs-title = Официальные ресурсы Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Визуальный слой Windows Composition
about-msref-2 = Microsoft Learn · Direct2D и DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API для Rust (windows-rs)
about-licenses-title = Лицензии стороннего открытого ПО
about-licenses-subtitle = Фактические зависимости Rust и уведомления о лицензиях в этом приложении
about-third-party-notice = Уведомление третьей стороны

# Setup & Uninstall (640x420)
installer-setup-title = Установка Vellium Text Actions
installer-uninstall-title = Удаление Vellium Text Actions
installer-welcome-install = Установщик установит Vellium Text Actions { $ver } на этот компьютер.
installer-welcome-upgrade = Установщик обновит Vellium Text Actions с версии { $old } до { $ver }.
installer-cta-install = Установить
installer-cta-update = Обновить
installer-options-btn = Параметры
installer-hide-btn = Скрыть
installer-footer-caption = 100% локальная работа · Без телеметрии и с полной приватностью.
installer-language-label = Язык
installer-dir-label = Папка установки
installer-browse-btn = Изменить...
installer-opt-desktop = Создать ярлык на рабочем столе
installer-opt-start-menu = Создать ярлык в меню «Пуск»
installer-opt-autostart = Запускать Vellium Text Actions при входе в систему
installer-options-hint = Вы сможете изменить эти параметры позже в настройках приложения.
installer-disk-space = Для Vellium Text Actions требуется около { $mb } МБ на диске.
installer-installing-title = Установка Vellium Text Actions...
installer-updating-title = Обновление Vellium Text Actions...
installer-uninstalling-title = Удаление Vellium Text Actions...
installer-stage-validate = Проверка папки назначения...
installer-stage-stop = Закрытие запущенной копии...
installer-stage-copy = Копирование файлов приложения...
installer-stage-shortcuts = Создание ярлыков и регистрация в Windows...
installer-stage-finalize = Завершение установки...
installer-stage-remove-shortcuts = Удаление ярлыков и записей реестра...
installer-stage-remove-files = Очистка файлов приложения...
installer-done-title = Vellium Text Actions готов к работе
installer-done-desc = Установка завершена. Выделите любой текст, чтобы сразу открыть плавающую панель.
installer-close-btn = Закрыть
installer-launch-btn = Запустить Vellium Text Actions
installer-uninstall-heading = Удалить Vellium Text Actions
installer-uninstall-desc = Будут удалены Vellium Text Actions { $ver } и ярлыки на рабочем столе и в меню «Пуск».
installer-uninstall-data-label = Также удалить сохранённые настройки и предпочтения
installer-uninstall-data-hint = Хранятся в HKCU\Software\Vellium\Vellium Text Actions. Оставьте их для повторной установки.
installer-cancel-btn = Отмена
installer-uninstall-btn = Удалить
installer-uninstalled-title = Vellium Text Actions удалён
installer-uninstalled-kept-desc = Приложение удалено. Ваши настройки сохранены для будущей переустановки.
installer-uninstalled-deleted-desc = Приложение и все локальные настройки удалены с этого компьютера.
installer-failed-install-title = Установка не завершена
installer-failed-uninstall-title = Удаление не завершено
installer-copy-details-btn = Копировать детали
installer-copied-btn = Скопировано
installer-err-dir-access = Не удалось создать папку назначения или записать в неё. Выберите другую папку.
installer-err-copy-files = Не удалось скопировать файлы. Закройте Vellium Text Actions, если он запущен, и повторите.
installer-err-shortcuts = Не удалось обновить ярлыки или реестр Windows. Изменения отменены.
installer-err-remove-files = Не удалось удалить файлы. Возможно, файл занят или доступ запрещён.
installer-err-generic-install = Не удалось завершить установку из-за системной ошибки.
installer-err-details-prefix = Подробности:
installer-val-empty = Папка установки не может быть пустой.
installer-val-control = Путь установки не может содержать управляющие символы.
installer-val-absolute = Папка установки должна быть абсолютным путём.
installer-val-local-drive = Папка установки должна находиться на локальном диске (например, C:\...).
installer-val-relative = Путь не может содержать относительные сегменты (. или ..).
installer-val-trailing = Имена папок не могут оканчиваться точкой или пробелом.
installer-val-illegal-chars = Папка содержит недопустимые символы пути Windows.
installer-val-reserved-device = Путь не может содержать зарезервированные имена устройств Windows.
installer-val-system-dir = Системные каталоги нельзя использовать для установки.
installer-val-subfolder = Выберите отдельную подпапку вместо корня диска.
installer-val-reparse = Путь установки не может проходить через символическую ссылку или точку соединения.

# Accent Color & Customizable More Menu
toast-appended-copied = Выделенный текст добавлен в буфер обмена.
panel-append-clipboard = Добавить в буфер обмена
panel-append-clipboard-radial =
    Добавить
    в буфер
panel-send-email = Отправить письмо
panel-send-email-radial =
    Отправить
    письмо
panel-wrap-quotes = Взять в кавычки
panel-wrap-quotes-radial =
    Взять в
    кавычки
panel-wrap-code = Оформить как код
panel-wrap-code-radial =
    Оформить
    как код
settings-field-accent = Цвет акцента
settings-field-more = Кнопка Ещё
accent-system = Системный цвет
settings-more-none = Нет (0) · Настроить
settings-more-all = Все ({ $total }) · Настроить
settings-more-selected = Выбрано { $count } · { $first }
accent-picker-title = Цвет акцента
accent-picker-heading = Цвет акцента
accent-picker-system = Системный цвет
accent-picker-apply = Применить
accent-picker-hint = Введите код #RRGGBB или выберите из палитры
accent-picker-invalid = Неверный код цвета · Пример: #0078D4
accent-picker-status-system = Используется системный цвет Windows
more-picker-title = Параметры «Ещё»
more-picker-heading = Ещё ({ $count }/{ $total })
more-picker-smart-badge = Умный
more-picker-smart-tip-calc = Показывается только при выборе математического выражения (напр. 125 * 4).
more-picker-smart-tip-link = Показывается только при выборе ссылки http:// или https://.
more-picker-smart-tip-email = Показывается только при выборе корректного адреса эл. почты.
more-picker-hint-empty = Выберите хотя бы 1 пункт для показа меню
more-picker-hint-default = Умные пункты появляются только при подходящем тексте · Alt+↑↓ порядок
more-item-quick-calc = Быстрый расчёт (= результат)
more-item-transform = Меню преобразования
more-item-stats = Счётчик слов и символов

# Search & Translation Pickers
settings-search-none = Нет (0) · Настроить
settings-search-selected = Выбрано { $count } · { $first }
settings-translate-none = Язык не выбран
settings-translate-selected = { $provider } · { $count } яз.
search-picker-title = Vellium Text Actions · Поисковая система
search-picker-heading = Поисковые системы
search-picker-custom-heading = Добавить свой поисковик
search-picker-name-placeholder = Название (напр. MDN)
search-picker-url-hint = Используйте {"{query}"} в адресе
search-picker-add = Добавить
search-picker-https-note = Допускаются только адреса HTTPS.
search-picker-err-name = Введите корректное название (до 40 символов).
search-picker-err-https = Адрес должен начинаться с https://.
search-picker-err-placeholder = URL должен содержать {"{query}"}.
search-picker-err-url = Введите корректный домен и URL HTTPS.
search-picker-err-limit = Можно добавить до 5 своих поисковиков.
search-picker-hint-none = Ничего не выбрано: кнопка «Найти» отключена
search-picker-hint-direct = Выбран 1: кнопка «Найти» открывает сразу
search-picker-hint-menu = Выбрано { $count }: кнопка «Найти» открывает меню в этом порядке
translate-picker-title = Vellium Text Actions · Перевод
translate-picker-heading = Сервис перевода и языки
translate-picker-selected-tab = Выбранные
translate-target-auto = Язык приложения (Авто)
translate-picker-unsupported = Не поддерживается
translate-picker-hint-none = Язык не выбран: кнопка «Перевести» отключена
translate-picker-hint-direct = Выбран 1 язык: кнопка «Перевести» открывает сразу
translate-picker-hint-menu = Выбрано { $count } яз.: «Перевести» открывает меню в этом порядке
translate-picker-hint-unsupported = Выбранный сервис не поддерживает { $count } выбранных языков
translate-field-service = Сервис перевода
translate-field-source = Исходный язык
translate-source-auto = Определить автоматически
translate-field-targets = Языки перевода
translate-add-custom = Добавить свой сервис
translate-custom-name-placeholder = Название (напр. Kagi)
translate-custom-url-hint = Используйте {"{text}"} (необязательно {"{from}"}, {"{to}"})
translate-err-missing-text = URL должен содержать параметр {"{text}"}.
translate-err-host-placeholder = Параметры не могут находиться в домене.
translate-err-limit = Можно добавить до 5 своих сервисов перевода.
translate-custom-no-target-hint = Сервис с фиксированным языком: Перевести открывается сразу.

# Clipboard History (Opt-in, RAM-only)
action-history = История
settings-clipboard-off = Буфер обмена · Выкл.
settings-clipboard-on = Буфер обмена · { $count }
clipboard-title = История буфера обмена
clipboard-enable = Включить историю буфера обмена
clipboard-ram-note = Только в ОЗУ · никогда не записывается на диск
clipboard-memory-label = Память буфера обмена
clipboard-memory-off = Выкл.
clipboard-memory-budget = { $count } / { $limit } элем. ({ $pct }%)
clipboard-memory-live = Занято: { $used } · Предел: { $max } ({ $per } / элем.)
clipboard-memory-system = Приложение (частная): { $app } · RAM системы: { $avail } / { $total } свободно
clipboard-custom = Своё
clipboard-unit-sec = сек
clipboard-unit-min = мин
clipboard-unit-hour = ч
clipboard-ttl-label = Срок хранения
clipboard-ttl-session = Сеанс
clipboard-limit-label = Максимум записей
clipboard-types-label = Сохраняемые типы данных
clipboard-type-text = Обычный текст
clipboard-type-url = Ссылки (URL)
clipboard-type-path = Пути к файлам и папкам
clipboard-type-email = Адреса эл. почты
clipboard-type-code = Код / идентификатор (slug)
clipboard-security-label = Безопасность и приватность
clipboard-skip-sensitive = Пропускать пароли и ключи
clipboard-clear-lock = Очищать при блокировке экрана и сне
clipboard-pm-note = Данные из менеджеров паролей всегда блокируются.
clipboard-clear-now = Очистить историю
clipboard-reset = По умолчанию
clipboard-age-now = сейчас
clipboard-age-sec = { $n } сек
clipboard-age-min = { $n } мин
clipboard-age-hour = { $n } ч
toast-history-cleared = История буфера обмена очищена.

theme-picker-title = Тема и прозрачность
theme-picker-opacity = Непрозрачность
theme-picker-opacity-hint = Меньшее значение делает фон заметнее; 100% использует сплошную поверхность.
theme-picker-default-tag = По умолчанию
theme-picker-solid-tag = Сплошная
theme-picker-reset-opacity = По умолчанию темы
theme-picker-wallpaper-hint = Автоматически подстраивается под основной цвет обоев рабочего стола.
