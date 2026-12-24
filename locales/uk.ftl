# Vellium Text Actions - Українська (uk)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Призупинено)
tray-settings = Налаштування
tray-enabled = Увімкнено
tray-about = Про програму
tray-exit = Вихід
toast-save-failed = Не вдалося зберегти налаштування.
toast-hotkey-conflict = Комбінація Ctrl+Alt+Shift+Пробіл вже використовується іншою програмою.
toast-startup-failed = Не вдалося оновити параметр автозапуску Windows.
toast-replace-copied = Перетворений текст скопійовано в буфер обміну. Натисніть Ctrl+V, щоб вставити.
toast-replace-failed = Не вдалося замінити або скопіювати текст.
toast-plain-copied = Звичайний текст скопійовано в буфер обміну.
toast-plain-failed = Не вдалося скопіювати текст у буфер обміну.
toast-lang-preflight-failed = Не вдалося перевірити вибраний мовний пакет. Поточну мову збережено.
toast-lang-restart-failed = Не вдалося автоматично перезапустити Vellium Text Actions. Попередню мову відновлено.

# Toolbar & Radial Wheel Actions
action-cut = Вирізати
action-copy = Копіювати
action-copied = Скопійовано
action-paste = Вставити
action-delete = Видалити
action-search = Пошук
action-translate = Перекласти
action-transform = Змінити
action-more = Більше

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Назад
panel-prev = ‹ Назад
panel-next = Далі ›
panel-copy-plain = Копіювати як звичайний текст
panel-copy-plain-radial =
    Копіювати
    без формату
panel-transform-more = Змінити ›
panel-open-link = Відкрити посилання
panel-open-link-radial =
    Відкрити
    посилання
panel-translate-online = Перекласти (онлайн)
panel-settings = Налаштування
panel-stats = { $words } { $words ->
    [one] слово
    [few] слова
   *[other] слів
} · { $chars } { $chars ->
    [one] символ
    [few] символи
   *[other] символів
} · { $lines } { $lines ->
    [one] рядок
    [few] рядки
   *[other] рядків
}
panel-stats-radial =
    { $words } сл.
    { $chars } зн. · { $lines } р.

# Settings Window
settings-window-title = Vellium Text Actions · Налаштування
settings-section-appearance = Вигляд
settings-section-behavior = Поведінка
settings-section-visible = Видимі дії
settings-section-preview = Попередній перегляд
settings-auto-saved = Зберігається автоматично
settings-backdrop = Тло
settings-field-theme = Тема
settings-field-language = Мова
settings-field-layout = Макет
settings-field-content = Вміст кнопок
settings-field-size = Розмір
settings-field-search = Пошукова система
settings-field-translation = Сервіс і мова перекладу
settings-field-transform = Кнопка «Змінити»
settings-theme-wallpaper = Шпалери
settings-theme-glass = Скло
settings-theme-light-glass = Світле скло
settings-theme-mono = Монохром
settings-theme-ocean = Океан
settings-theme-forest = Ліс
settings-theme-sunset = Захід сонця
settings-theme-rose = Троянда
settings-theme-violet = Фіолет
settings-theme-amoled = Чорний AMOLED
settings-theme-white = Чистий білий
settings-theme-gray = Темно-сірий
settings-theme-smoked-glass = Димчасте скло
settings-theme-midnight = Північ
settings-theme-nord = Nord
settings-theme-amber = Бурштин
settings-layout-horizontal = Горизонтальний
settings-layout-vertical-list = Вертикальний (список)
settings-layout-vertical-stack = Вертикальний (стовпець)
settings-layout-radial = Кругове меню
settings-content-both = Іконка і текст
settings-content-icon = Лише іконка
settings-content-label = Лише текст
settings-size-xs = Дуже малий
settings-size-sm = Малий
settings-size-md = Звичайний
settings-size-lg = Великий
settings-size-xl = Дуже великий
settings-transform-none = Жодної (0) · Налаштувати
settings-transform-all = Усі ({ $total }) · Налаштувати
settings-transform-selected = Вибрано { $count } · { $first }
settings-enabled = Увімкнено
settings-startup = Запускати з Windows
settings-restore = Скинути налаштування
settings-about = Про програму
settings-exit = Вихід

# Global Language Picker & Continents
lang-picker-title = Мова
lang-picker-heading = Мови світу ({ $total })
lang-picker-restart-note = Зміна мови автоматично перезапускає застосунок і завантажує лише обрану мову.
lang-picker-system = Системна (Авто)
lang-picker-system-detected = Система · { $name }
lang-picker-close = Закрити
lang-picker-rtl-badge = RTL
continent-all = Усі
continent-europe = Європа
continent-americas = Америка
continent-asia = Азія
continent-africa = Африка
continent-oceania = Океанія

# Transform Picker Dialog
picker-title = Параметри перетворення
picker-heading = Перетворити ({ $count }/{ $total })
picker-select-all = Вибрати все
picker-deselect-all = Зняти вибір
picker-reset-order = Скинути порядок
picker-hint-empty = Виберіть щонайменше 1 пункт · 1: одразу · 2+: меню
picker-hint-default = 1 запускається одразу · 2+ відкриває меню · Alt+↑↓ порядок
picker-done = Готово

# Text Transforms
transform-upper = ВЕЛИКІ ЛІТЕРИ
transform-lower = малі літери
transform-title = Як У Заголовках
transform-sentence = Як у реченні
transform-swap = Інвертувати регістр
transform-trim = Обрізати пробіли по краях
transform-collapse = Згорнути зайві пробіли
transform-remove-blank-lines = Видалити порожні рядки
transform-remove-breaks = Видалити розриви рядків
transform-join-lines = Об'єднати рядки
transform-unique-lines = Видалити дублікати рядків
transform-sort-lines = Сортувати рядки
transform-reverse-lines = Зворотний порядок рядків
transform-normalize = Нормалізувати Unicode (NFC)
transform-url-encode = Кодувати URL
transform-url-decode = Декодувати URL
transform-html-escape = Екранувати HTML
transform-html-unescape = Декодувати HTML
transform-base64-encode = Кодувати Base64
transform-base64-decode = Декодувати Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Про програму та правові відомості
about-heading = Про програму та правові відомості
about-subtitle = Офіційні реквізити, правові посилання та зобов'язання безпеки даних Vellium Teknoloji Anonim Şirketi
about-entity = Юридична особа
about-website = Офіційний вебсайт
about-github = Офіційний GitHub
about-channel = Канал розповсюдження
about-sponsor = Підтримати проєкт
about-msix-publisher = Видавець Windows MSIX
about-version = Версія застосунку
about-copy = Копіювати
about-copied = Скопійовано
about-privacy-title = Конфіденційність та локальна безпека
about-privacy-body = Додаток працює локально й офлайн за замовчуванням. Немає фонового мережевого трафіку, телеметрії, запису натискань чи знімків екрана. Додаткова історія буфера обміну в ОЗП вимкнена за замовчуванням і ніколи не записується на диск. Поля паролів автоматично приховують панель. Пошук і переклад відкриваються лише після кліку.
about-store-source-title = Microsoft Store та офіційне джерело
about-store-source-link = Відомості про компанію (офіційно) →
about-contacts-title = Офіційні контакти компанії
about-contact-0 = Загальний корпоративний контакт і партнерство
about-contact-1 = Підтримка користувачів і допомога
about-contact-2 = Конфіденційність, запити KVKK і GDPR
about-contact-3 = Умови використання, EULA, авторські права й торговельні марки
about-contact-4 = Політика безпеки та повідомлення про вразливості
about-contact-5 = Оплата, рахунки та підписки
about-legal-title = Актуальні правові документи (vellium.dev)
about-legal-0 = Правовий центр
about-legal-1 = Відомості про компанію
about-legal-2 = Політика конфіденційності
about-legal-3 = Умови обслуговування (EULA)
about-legal-4 = Політика підтримки
about-legal-5 = Підхід до безпеки
about-legal-6 = Повідомлення про вразливості
about-legal-7 = Повідомлення KVKK
about-legal-8 = Політика файлів cookie
about-legal-9 = Прийнятне використання
about-legal-10 = Повідомлення про використання ШІ
about-legal-11 = Політика торговельних марок
about-legal-12 = Запити щодо персональних даних
about-legal-13 = Правовий центр продуктів
about-legal-14 = Контакти
about-social-title = Офіційні соцмережі та спільнота
about-msrefs-title = Офіційні ресурси Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Візуальний шар Windows Composition
about-msref-2 = Microsoft Learn · Direct2D та DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API для Rust (windows-rs)
about-licenses-title = Ліцензії стороннього відкритого ПЗ
about-licenses-subtitle = Фактичні залежності Rust та повідомлення про ліцензії у цьому застосунку
about-third-party-notice = Повідомлення третьої сторони

# Setup & Uninstall (640x420)
installer-setup-title = Встановлення Vellium Text Actions
installer-uninstall-title = Видалення Vellium Text Actions
installer-welcome-install = Інсталятор встановить Vellium Text Actions { $ver } на цей комп'ютер.
installer-welcome-upgrade = Інсталятор оновить Vellium Text Actions з версії { $old } до { $ver }.
installer-cta-install = Встановити
installer-cta-update = Оновити
installer-options-btn = Параметри
installer-hide-btn = Сховати
installer-footer-caption = 100% локальна робота · Нульова телеметрія та повна приватність.
installer-language-label = Мова
installer-dir-label = Папка встановлення
installer-browse-btn = Змінити...
installer-opt-desktop = Створити ярлик на робочому столі
installer-opt-start-menu = Створити ярлик у меню «Пуск»
installer-opt-autostart = Запускати Vellium Text Actions під час входу в систему
installer-options-hint = Ви зможете змінити ці параметри пізніше в Налаштуваннях застосунку.
installer-disk-space = Для Vellium Text Actions потрібно близько { $mb } МБ на диску.
installer-installing-title = Встановлення Vellium Text Actions...
installer-updating-title = Оновлення Vellium Text Actions...
installer-uninstalling-title = Видалення Vellium Text Actions...
installer-stage-validate = Перевірка папки призначення...
installer-stage-stop = Закриття запущеного примірника...
installer-stage-copy = Копіювання файлів застосунку...
installer-stage-shortcuts = Створення ярликів та реєстрація у Windows...
installer-stage-finalize = Завершення встановлення...
installer-stage-remove-shortcuts = Видалення ярликів та записів реєстру...
installer-stage-remove-files = Очищення файлів застосунку...
installer-done-title = Vellium Text Actions готовий до роботи
installer-done-desc = Встановлення завершено. Виділіть будь-який текст, щоб одразу скористатися панеллю.
installer-close-btn = Закрити
installer-launch-btn = Запустити Vellium Text Actions
installer-uninstall-heading = Видалити Vellium Text Actions
installer-uninstall-desc = Буде видалено Vellium Text Actions { $ver } і ярлики на робочому столі та в меню «Пуск».
installer-uninstall-data-label = Також видалити збережені налаштування та параметри
installer-uninstall-data-hint = Зберігаються в HKCU\Software\Vellium\Vellium Text Actions. Залиште їх для повторного встановлення.
installer-cancel-btn = Скасувати
installer-uninstall-btn = Видалити
installer-uninstalled-title = Vellium Text Actions видалено
installer-uninstalled-kept-desc = Застосунок видалено. Ваші налаштування збережено для повторного встановлення.
installer-uninstalled-deleted-desc = Застосунок і всі локальні налаштування видалено з цього комп'ютера.
installer-failed-install-title = Встановлення не завершено
installer-failed-uninstall-title = Видалення не завершено
installer-copy-details-btn = Копіювати деталі
installer-copied-btn = Скопійовано
installer-err-dir-access = Не вдалося створити папку призначення або записати в неї. Виберіть іншу папку.
installer-err-copy-files = Не вдалося скопіювати файли. Закрийте Vellium Text Actions і повторіть спробу.
installer-err-shortcuts = Не вдалося оновити ярлики або реєстр Windows. Зміни скасовано.
installer-err-remove-files = Не вдалося видалити файли. Файл може використовуватися або доступ заборонено.
installer-err-generic-install = Встановлення не завершено через системну помилку.
installer-err-details-prefix = Деталі:
installer-val-empty = Папка встановлення не може бути порожньою.
installer-val-control = Шлях встановлення не може містити керівні символи.
installer-val-absolute = Папка встановлення має бути абсолютним шляхом.
installer-val-local-drive = Папка встановлення має бути на локальному диску (напр. C:\...).
installer-val-relative = Шлях не може містити відносні сегменти (. або ..).
installer-val-trailing = Імена папок не можуть закінчуватися крапкою чи пробілом.
installer-val-illegal-chars = Папка містить недопустимі символи шляху Windows.
installer-val-reserved-device = Шлях не може містити зарезервовані імена пристроїв Windows.
installer-val-system-dir = Системні каталоги не можна використовувати для встановлення.
installer-val-subfolder = Виберіть окрему підпапку замість кореня диска.
installer-val-reparse = Місце встановлення не може проходити через символічне посилання або точку з'єднання.

# Accent Color & Customizable More Menu
toast-appended-copied = Виділений текст додано до буфера обміну.
panel-append-clipboard = Додати до буфера обміну
panel-append-clipboard-radial =
    Додати
    до буфера
panel-send-email = Надіслати лист
panel-send-email-radial =
    Надіслати
    лист
panel-wrap-quotes = Взяти в лапки
panel-wrap-quotes-radial =
    Взяти в
    лапки
panel-wrap-code = Оформити як код
panel-wrap-code-radial =
    Оформити
    як код
settings-field-accent = Колір акценту
settings-field-more = Кнопка Ще
accent-system = Системний колір
settings-more-none = Немає (0) · Налаштувати
settings-more-all = Усі ({ $total }) · Налаштувати
settings-more-selected = Вибрано { $count } · { $first }
accent-picker-title = Колір акценту
accent-picker-heading = Колір акценту
accent-picker-system = Системний колір
accent-picker-apply = Застосувати
accent-picker-hint = Введіть код #RRGGBB або виберіть із палітри
accent-picker-invalid = Некоректний код кольору · Приклад: #0078D4
accent-picker-status-system = Використовується системний колір Windows
more-picker-title = Параметри «Ще»
more-picker-heading = Ще ({ $count }/{ $total })
more-picker-smart-badge = Розумний
more-picker-smart-tip-calc = Показується лише при виборі математичного виразу (напр. 125 * 4).
more-picker-smart-tip-link = Показується лише при виборі посилання http:// або https://.
more-picker-smart-tip-email = Показується лише при виборі дійсної адреси ел. пошти.
more-picker-hint-empty = Виберіть щонайменше 1 пункт для показу меню
more-picker-hint-default = Розумні пункти з'являються лише на відповідному тексті · Alt+↑↓ порядок
more-item-quick-calc = Швидкий розрахунок (= результат)
more-item-transform = Меню перетворення
more-item-stats = Лічильник слів і символів

# Search & Translation Pickers
settings-search-none = Немає (0) · Налаштувати
settings-search-selected = Вибрано { $count } · { $first }
settings-translate-none = Мова не вибрана
settings-translate-selected = { $provider } · { $count } мов
search-picker-title = Vellium Text Actions · Пошукова система
search-picker-heading = Пошукові системи
search-picker-custom-heading = Додати власний пошуковик
search-picker-name-placeholder = Назва (напр. MDN)
search-picker-url-hint = Використовуйте {"{query}"} в URL
search-picker-add = Додати
search-picker-https-note = Приймаються лише адреси HTTPS.
search-picker-err-name = Введіть коректну назву (до 40 символів).
search-picker-err-https = Адреса має починатися з https://.
search-picker-err-placeholder = URL має містити {"{query}"}.
search-picker-err-url = Введіть коректний домен і URL HTTPS.
search-picker-err-limit = Можна додати до 5 власних пошуковиків.
search-picker-hint-none = Нічого не вибрано: кнопку «Пошук» вимкнено
search-picker-hint-direct = Вибрано 1: кнопка «Пошук» відкриває одразу
search-picker-hint-menu = Вибрано { $count }: кнопка «Пошук» відкриває меню в цьому порядку
translate-picker-title = Vellium Text Actions · Переклад
translate-picker-heading = Сервіс перекладу та мови
translate-picker-selected-tab = Вибрані
translate-target-auto = Мова застосунку (Авто)
translate-picker-unsupported = Не підтримується
translate-picker-hint-none = Мову не вибрано: кнопку «Перекласти» вимкнено
translate-picker-hint-direct = Вибрано 1 мову: кнопка «Перекласти» відкриває одразу
translate-picker-hint-menu = Вибрано { $count } мов: «Перекласти» відкриває меню в цьому порядку
translate-picker-hint-unsupported = Вибраний сервіс не підтримує { $count } вибраних мов
translate-field-service = Сервіс перекладу
translate-field-source = Мова оригіналу
translate-source-auto = Визначити автоматично
translate-field-targets = Мови перекладу
translate-add-custom = Додати власний сервіс
translate-custom-name-placeholder = Назва (напр. Kagi)
translate-custom-url-hint = Використовуйте {"{text}"} (необов'язково {"{from}"}, {"{to}"})
translate-err-missing-text = URL повинен містити параметр {"{text}"}.
translate-err-host-placeholder = Параметри не можуть бути в домені.
translate-err-limit = Можна додати до 5 власних сервісів перекладу.
translate-custom-no-target-hint = Власний сервіс із фіксованою мовою: Перекласти відкривається одразу.

# Clipboard History (Opt-in, RAM-only)
action-history = Історія
settings-clipboard-off = Буфер обміну · Вимк.
settings-clipboard-on = Буфер обміну · { $count }
clipboard-title = Історія буфера обміну
clipboard-enable = Увімкнути історію буфера обміну
clipboard-ram-note = Лише в ОЗП · ніколи не записується на диск
clipboard-memory-label = Пам'ять буфера обміну
clipboard-memory-off = Вимк.
clipboard-memory-budget = { $count } / { $limit } елементів ({ $pct }%)
clipboard-memory-live = Зайнято: { $used } · Ліміт: { $max } ({ $per } / елемент)
clipboard-memory-system = Програма (приватна): { $app } · RAM системи: { $avail } / { $total } вільно
clipboard-custom = Власне
clipboard-unit-sec = сек
clipboard-unit-min = хв
clipboard-unit-hour = год
clipboard-ttl-label = Термін зберігання
clipboard-ttl-session = Сеанс
clipboard-limit-label = Максимум записів
clipboard-types-label = Типи вмісту для збереження
clipboard-type-text = Звичайний текст
clipboard-type-url = Посилання (URL)
clipboard-type-path = Шляхи до файлів і папок
clipboard-type-email = Адреси ел. пошти
clipboard-type-code = Код / ідентифікатор (slug)
clipboard-security-label = Безпека та приватність
clipboard-skip-sensitive = Пропускати паролі та ключі
clipboard-clear-lock = Очищати при блокуванні екрана чи сні
clipboard-pm-note = Дані з менеджерів паролів завжди блокуються.
clipboard-clear-now = Очистити історію
clipboard-reset = Типові
clipboard-age-now = щойно
clipboard-age-sec = { $n } сек
clipboard-age-min = { $n } хв
clipboard-age-hour = { $n } год
toast-history-cleared = Історію буфера обміну очищено.

theme-picker-title = Тема та прозорість
theme-picker-opacity = Непрозорість
theme-picker-opacity-hint = Нижчі значення показують більше фону за панеллю; 100% дає суцільну поверхню.
theme-picker-default-tag = За замовчуванням
theme-picker-solid-tag = Суцільна
theme-picker-reset-opacity = Типово для теми
theme-picker-wallpaper-hint = Автоматично підлаштовується під основний колір шпалер робочого столу.
