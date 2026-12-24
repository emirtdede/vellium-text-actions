# Vellium Text Actions - Español (México) (es-MX)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (En pausa)
tray-settings = Configuración
tray-enabled = Activado
tray-about = Acerca de
tray-exit = Salir
toast-save-failed = No se pudo guardar la preferencia.
toast-hotkey-conflict = El atajo Ctrl+Alt+Shift+Space ya lo usa otra aplicación.
toast-startup-failed = No se pudo actualizar el inicio con Windows.
toast-replace-copied = Texto convertido copiado al portapapeles. Presiona Ctrl+V para pegar.
toast-replace-failed = No se pudo reemplazar ni copiar el texto.
toast-plain-copied = Texto sin formato copiado al portapapeles.
toast-plain-failed = No se pudo copiar el texto al portapapeles.
toast-lang-preflight-failed = No se pudo verificar el paquete de idioma seleccionado. Se mantiene el idioma actual.
toast-lang-restart-failed = No se pudo reiniciar Vellium Text Actions automáticamente. Se restauró el idioma anterior.

# Toolbar & Radial Wheel Actions
action-cut = Cortar
action-copy = Copiar
action-copied = Copiado
action-paste = Pegar
action-delete = Eliminar
action-search = Buscar
action-translate = Traducir
action-transform = Convertir
action-more = Más

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Atrás
panel-prev = ‹ Anterior
panel-next = Siguiente ›
panel-copy-plain = Copiar sin formato
panel-copy-plain-radial =
    Copiar sin
    formato
panel-transform-more = Convertir ›
panel-open-link = Abrir enlace
panel-open-link-radial =
    Abrir
    enlace
panel-translate-online = Traducir (en línea)
panel-settings = Configuración
panel-stats = { $words } { $words ->
    [one] palabra
   *[other] palabras
} · { $chars } { $chars ->
    [one] carácter
   *[other] caracteres
} · { $lines } { $lines ->
    [one] línea
   *[other] líneas
}
panel-stats-radial =
    { $words } { $words ->
        [one] palabra
       *[other] palabras
    }
    { $chars } car · { $lines } lín

# Settings Window
settings-window-title = Vellium Text Actions · Configuración
settings-section-appearance = Apariencia
settings-section-behavior = Comportamiento
settings-section-visible = Acciones visibles
settings-section-preview = Vista previa
settings-auto-saved = Guardado automático
settings-backdrop = Fondo
settings-field-theme = Tema
settings-field-language = Idioma
settings-field-layout = Diseño
settings-field-content = Contenido del botón
settings-field-size = Tamaño
settings-field-search = Buscador
settings-field-translation = Servicio e idioma de traducción
settings-field-transform = Botón Convertir
settings-theme-wallpaper = Fondo de pantalla
settings-theme-glass = Cristal
settings-theme-light-glass = Cristal claro
settings-theme-mono = Monocromo
settings-theme-ocean = Océano
settings-theme-forest = Bosque
settings-theme-sunset = Atardecer
settings-theme-rose = Rosa
settings-theme-violet = Violeta
settings-theme-amoled = Negro AMOLED
settings-theme-white = Blanco Puro
settings-theme-gray = Gris Oscuro
settings-theme-smoked-glass = Cristal ahumado
settings-theme-midnight = Medianoche
settings-theme-nord = Nord
settings-theme-amber = Ámbar
settings-layout-horizontal = Horizontal
settings-layout-vertical-list = Vertical (lista)
settings-layout-vertical-stack = Vertical (apilado)
settings-layout-radial = Circular
settings-content-both = Ícono y texto
settings-content-icon = Solo ícono
settings-content-label = Solo texto
settings-size-xs = Muy pequeño
settings-size-sm = Pequeño
settings-size-md = Normal
settings-size-lg = Grande
settings-size-xl = Muy grande
settings-transform-none = Ninguna (0) · Personalizar
settings-transform-all = Todas ({ $total }) · Personalizar
settings-transform-selected = { $count } seleccionadas · { $first }
settings-enabled = Activado
settings-startup = Iniciar con Windows
settings-restore = Restablecer valores
settings-about = Acerca de
settings-exit = Salir

# Global Language Picker & Continents
lang-picker-title = Idioma
lang-picker-heading = Idioma global ({ $total })
lang-picker-restart-note = Cambiar el idioma reinicia la app automáticamente y carga solo el idioma elegido.
lang-picker-system = Sistema (Automático)
lang-picker-system-detected = Sistema · { $name }
lang-picker-close = Cerrar
lang-picker-rtl-badge = RTL
continent-all = Todos
continent-europe = Europa
continent-americas = América
continent-asia = Asia
continent-africa = África
continent-oceania = Oceanía

# Transform Picker Dialog
picker-title = Opciones de conversión
picker-heading = Convertir ({ $count }/{ $total })
picker-select-all = Seleccionar todo
picker-deselect-all = Quitar selección
picker-reset-order = Restablecer orden
picker-hint-empty = Selecciona al menos 1 opción · 1: directo · 2+: menú
picker-hint-default = 1 se ejecuta directo · 2+ abre menú · Alt+↑↓ reordenar
picker-done = Listo

# Text Transforms
transform-upper = MAYÚSCULAS
transform-lower = minúsculas
transform-title = Tipo Título
transform-sentence = Tipo oración
transform-swap = Invertir mayúsculas/minúsculas
transform-trim = Recortar espacios extremos
transform-collapse = Compactar espacios repetidos
transform-remove-blank-lines = Quitar líneas en blanco
transform-remove-breaks = Quitar saltos de línea
transform-join-lines = Unir líneas
transform-unique-lines = Quitar líneas duplicadas
transform-sort-lines = Ordenar líneas
transform-reverse-lines = Invertir orden de líneas
transform-normalize = Normalizar Unicode (NFC)
transform-url-encode = Codificar URL
transform-url-decode = Decodificar URL
transform-html-escape = Escapar HTML
transform-html-unescape = Desescapar HTML
transform-base64-encode = Codificar Base64
transform-base64-decode = Decodificar Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Acerca de y legal
about-heading = Acerca de e información legal
about-subtitle = Identidad corporativa oficial, enlaces legales y compromiso de seguridad de datos de Vellium Teknoloji Anonim Şirketi
about-entity = Entidad legal
about-website = Sitio web oficial
about-github = GitHub oficial
about-channel = Canal de distribución
about-sponsor = Apoyar el proyecto
about-msix-publisher = Editor Windows MSIX
about-version = Versión de la app
about-copy = Copiar
about-copied = Copiado
about-privacy-title = Privacidad y seguridad local
about-privacy-body = Esta aplicación funciona localmente y sin conexión por defecto. No realiza tráfico de red en segundo plano, telemetría, registro de teclas ni capturas. El historial opcional del portapapeles en RAM está apagado por defecto y nunca se escribe en disco. Los campos de contraseña ocultan la barra automáticamente.
about-store-source-title = Microsoft Store y fuente legal
about-store-source-link = Información de la empresa (Oficial) →
about-contacts-title = Correos oficiales de contacto corporativo
about-contact-0 = Contacto corporativo general y alianzas
about-contact-1 = Soporte a usuarios y solicitudes de ayuda
about-contact-2 = Política de privacidad, solicitudes KVKK y RGPD
about-contact-3 = Términos de uso, EULA, derechos de autor y marcas
about-contact-4 = Política de seguridad y reporte de vulnerabilidades
about-contact-5 = Facturación, pagos y suscripciones
about-legal-title = Documentos legales vigentes (vellium.dev)
about-legal-0 = Centro legal
about-legal-1 = Información de la empresa
about-legal-2 = Política de privacidad
about-legal-3 = Términos del servicio (EULA)
about-legal-4 = Política de soporte
about-legal-5 = Enfoque de seguridad
about-legal-6 = Divulgación de seguridad
about-legal-7 = Aviso de privacidad KVKK
about-legal-8 = Política de cookies
about-legal-9 = Uso aceptable
about-legal-10 = Aviso de uso de IA
about-legal-11 = Política de marcas registradas
about-legal-12 = Solicitudes de datos personales
about-legal-13 = Centro legal del producto
about-legal-14 = Contacto
about-social-title = Redes sociales y comunidad oficiales
about-msrefs-title = Recursos oficiales de referencia de Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Licencias de código abierto de terceros
about-licenses-subtitle = Dependencias reales de Rust y avisos de licencia utilizados en esta app
about-third-party-notice = Aviso de terceros

# Setup & Uninstall (640x420)
installer-setup-title = Instalación de Vellium Text Actions
installer-uninstall-title = Desinstalar Vellium Text Actions
installer-welcome-install = El instalador instalará Vellium Text Actions { $ver } en esta computadora.
installer-welcome-upgrade = El instalador actualizará Vellium Text Actions de la versión { $old } a la { $ver }.
installer-cta-install = Instalar
installer-cta-update = Actualizar
installer-options-btn = Opciones
installer-hide-btn = Ocultar
installer-footer-caption = Ejecución 100% local · Cero telemetría y privacidad total.
installer-language-label = Idioma
installer-dir-label = Carpeta de instalación
installer-browse-btn = Cambiar...
installer-opt-desktop = Crear acceso directo en el escritorio
installer-opt-start-menu = Crear acceso directo en el menú Inicio
installer-opt-autostart = Iniciar Vellium Text Actions al iniciar sesión
installer-options-hint = Puedes cambiar estas preferencias después en Configuración de la app.
installer-disk-space = Vellium Text Actions necesita alrededor de { $mb } MB de espacio en disco.
installer-installing-title = Instalando Vellium Text Actions...
installer-updating-title = Actualizando Vellium Text Actions...
installer-uninstalling-title = Eliminando Vellium Text Actions...
installer-stage-validate = Validando carpeta de destino...
installer-stage-stop = Cerrando instancia en ejecución...
installer-stage-copy = Copiando archivos de la aplicación...
installer-stage-shortcuts = Creando accesos directos y registro de Windows...
installer-stage-finalize = Finalizando instalación...
installer-stage-remove-shortcuts = Eliminando accesos directos y registro de Windows...
installer-stage-remove-files = Limpiando archivos de la aplicación...
installer-done-title = Vellium Text Actions está listo
installer-done-desc = La instalación terminó. Selecciona cualquier texto para usar la barra flotante de inmediato.
installer-close-btn = Cerrar
installer-launch-btn = Abrir Vellium Text Actions
installer-uninstall-heading = Desinstalar Vellium Text Actions
installer-uninstall-desc = Esto quitará Vellium Text Actions { $ver } y los accesos directos del escritorio y menú Inicio.
installer-uninstall-data-label = Eliminar también mis preferencias y configuración guardadas
installer-uninstall-data-hint = Guardado en HKCU\Software\Vellium\Vellium Text Actions. Consérvalo si piensas reinstalar.
installer-cancel-btn = Cancelar
installer-uninstall-btn = Desinstalar
installer-uninstalled-title = Vellium Text Actions fue eliminado
installer-uninstalled-kept-desc = La aplicación se eliminó. Tus preferencias se conservaron para futuras instalaciones.
installer-uninstalled-deleted-desc = La aplicación y todas tus preferencias locales se eliminaron de esta computadora.
installer-failed-install-title = La instalación no se completó
installer-failed-uninstall-title = La desinstalación no se completó
installer-copy-details-btn = Copiar detalles
installer-copied-btn = Copiado
installer-err-dir-access = No se pudo crear ni escribir en la carpeta de destino. Elige otra carpeta e inténtalo de nuevo.
installer-err-copy-files = No se pudieron copiar los archivos. Cierra Vellium Text Actions si está abierto e inténtalo de nuevo.
installer-err-shortcuts = No se pudieron actualizar los accesos directos o el registro de Windows. Se revirtieron los cambios.
installer-err-remove-files = No se pudieron eliminar los archivos. Un archivo puede estar en uso o sin permisos.
installer-err-generic-install = La instalación no pudo completarse debido a un error del sistema.
installer-err-details-prefix = Detalles:
installer-val-empty = La carpeta de instalación no puede estar vacía.
installer-val-control = La carpeta de instalación no puede contener caracteres de control.
installer-val-absolute = La carpeta de instalación debe ser una ruta absoluta.
installer-val-local-drive = La carpeta de instalación debe estar en una unidad local (p. ej. C:\...).
installer-val-relative = La carpeta de instalación no puede contener segmentos relativos (. o ..).
installer-val-trailing = Los nombres de carpeta no pueden terminar con punto o espacio.
installer-val-illegal-chars = La carpeta de instalación contiene caracteres de ruta no válidos en Windows.
installer-val-reserved-device = La carpeta de instalación no puede contener nombres de dispositivos reservados de Windows.
installer-val-system-dir = Las carpetas del sistema no pueden usarse como destino de instalación.
installer-val-subfolder = Elige una subcarpeta dedicada en lugar de la raíz de una unidad.
installer-val-reparse = El destino de instalación no puede atravesar enlaces simbólicos ni puntos de unión.

# Accent Color & Customizable More Menu
toast-appended-copied = Texto seleccionado agregado al portapapeles.
panel-append-clipboard = Agregar al portapapeles
panel-append-clipboard-radial =
    Agregar al
    portapap.
panel-send-email = Enviar correo
panel-send-email-radial =
    Enviar
    correo
panel-wrap-quotes = Poner entre comillas
panel-wrap-quotes-radial =
    Entre
    comillas
panel-wrap-code = Envolver en código
panel-wrap-code-radial =
    Envolver
    en código
settings-field-accent = Color de énfasis
settings-field-more = Botón Más
accent-system = Predeterminado del sistema
settings-more-none = Ninguno (0) · Personalizar
settings-more-all = Todos ({ $total }) · Personalizar
settings-more-selected = { $count } seleccionados · { $first }
accent-picker-title = Color de énfasis
accent-picker-heading = Color de énfasis
accent-picker-system = Color del sistema
accent-picker-apply = Aplicar
accent-picker-hint = Ingresa un código #RRGGBB o elige de la paleta
accent-picker-invalid = Código de color no válido · Ejemplo: #0078D4
accent-picker-status-system = Usando el color del sistema de Windows
more-picker-title = Opciones de Más
more-picker-heading = Más ({ $count }/{ $total })
more-picker-smart-badge = Inteligente
more-picker-smart-tip-calc = Se muestra solo al seleccionar una expresión matemática (ej. 125 * 4).
more-picker-smart-tip-link = Se muestra solo al seleccionar un enlace http:// o https://.
more-picker-smart-tip-email = Se muestra solo al seleccionar un correo electrónico válido.
more-picker-hint-empty = Selecciona al menos 1 opción para mostrar el menú
more-picker-hint-default = Los elementos inteligentes solo aparecen al coincidir · Alt+↑↓ ordenar
more-item-quick-calc = Cálculo rápido (= resultado)
more-item-transform = Menú Transformar
more-item-stats = Conteo de palabras y caracteres

# Search & Translation Pickers
settings-search-none = Ninguno (0) · Personalizar
settings-search-selected = { $count } seleccionados · { $first }
settings-translate-none = Sin destino
settings-translate-selected = { $provider } · { $count } idiomas
search-picker-title = Vellium Text Actions · Buscador
search-picker-heading = Buscadores
search-picker-custom-heading = Agregar buscador personalizado
search-picker-name-placeholder = Nombre (ej. MDN)
search-picker-url-hint = Usa {"{query}"} en la URL
search-picker-add = Agregar
search-picker-https-note = Solo se aceptan direcciones HTTPS.
search-picker-err-name = Ingresa un nombre válido (hasta 40 caracteres).
search-picker-err-https = La dirección debe empezar con https://.
search-picker-err-placeholder = La URL debe incluir {"{query}"}.
search-picker-err-url = Ingresa un dominio y una URL HTTPS válidos.
search-picker-err-limit = Puedes agregar hasta 5 buscadores personalizados.
search-picker-hint-none = Ninguno seleccionado: el botón Buscar está desactivado
search-picker-hint-direct = 1 seleccionado: el botón Buscar abre directamente
search-picker-hint-menu = { $count } seleccionados: Buscar abre un menú en este orden
translate-picker-title = Vellium Text Actions · Traducción
translate-picker-heading = Servicio de traducción e idiomas
translate-picker-selected-tab = Seleccionados
translate-target-auto = Idioma de la app (Automático)
translate-picker-unsupported = No compatible
translate-picker-hint-none = Sin idioma seleccionado: Traducir está desactivado
translate-picker-hint-direct = 1 idioma seleccionado: Traducir abre directamente
translate-picker-hint-menu = { $count } idiomas seleccionados: Traducir abre un menú en este orden
translate-picker-hint-unsupported = El servicio elegido no es compatible con { $count } idiomas seleccionados
translate-field-service = Servicio de traducción
translate-field-source = Idioma de origen
translate-source-auto = Detectar idioma
translate-field-targets = Idiomas de destino
translate-add-custom = Agregar servicio personalizado
translate-custom-name-placeholder = Nombre (ej. Kagi)
translate-custom-url-hint = Usa {"{text}"} (opcional {"{from}"}, {"{to}"})
translate-err-missing-text = La URL debe incluir el marcador {"{text}"}.
translate-err-host-placeholder = Los marcadores no pueden aparecer en el dominio.
translate-err-limit = Puedes agregar hasta 5 servicios de traducción personalizados.
translate-custom-no-target-hint = Servicio con destino fijo: Traducir abre directamente.

# Clipboard History (Opt-in, RAM-only)
action-history = Historial
settings-clipboard-off = Portapapeles · Desactivado
settings-clipboard-on = Portapapeles · { $count }
clipboard-title = Historial del portapapeles
clipboard-enable = Activar historial del portapapeles
clipboard-ram-note = Solo en memoria RAM · nunca se escribe en disco
clipboard-memory-label = Memoria del portapapeles
clipboard-memory-off = Desactivado
clipboard-memory-budget = { $count } / { $limit } elementos ({ $pct }%)
clipboard-memory-live = Usado: { $used } · Límite: { $max } ({ $per } / elemento)
clipboard-memory-system = App (privada): { $app } · RAM del sistema: { $avail } / { $total } libre
clipboard-custom = Personal.
clipboard-unit-sec = seg
clipboard-unit-min = min
clipboard-unit-hour = h
clipboard-ttl-label = Tiempo de retención
clipboard-ttl-session = Sesión
clipboard-limit-label = Máximo de elementos
clipboard-types-label = Tipos de contenido a guardar
clipboard-type-text = Texto sin formato
clipboard-type-url = Enlaces (URL)
clipboard-type-path = Rutas de archivos / carpetas
clipboard-type-email = Correos electrónicos
clipboard-type-code = Código / identificador (slug)
clipboard-security-label = Seguridad y privacidad
clipboard-skip-sensitive = Omitir contraseñas y claves
clipboard-clear-lock = Borrar al bloquear pantalla o suspender
clipboard-pm-note = El portapapeles protegido por administradores de contraseñas siempre se bloquea.
clipboard-clear-now = Borrar historial
clipboard-reset = Predeterminados
clipboard-age-now = ahora
clipboard-age-sec = { $n } seg
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } h
toast-history-cleared = Historial del portapapeles borrado.

theme-picker-title = Tema y transparencia
theme-picker-opacity = Opacidad
theme-picker-opacity-hint = Los valores más bajos muestran más detrás de la barra; 100 % usa un fondo sólido.
theme-picker-default-tag = Predeterminado
theme-picker-solid-tag = Sólido
theme-picker-reset-opacity = Valor del tema
theme-picker-wallpaper-hint = Se adapta automáticamente al color dominante del fondo de pantalla.
