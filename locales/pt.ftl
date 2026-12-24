# Vellium Text Actions - Português (pt)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Em pausa)
tray-settings = Definições
tray-enabled = Ativo
tray-about = Acerca
tray-exit = Sair
toast-save-failed = Não foi possível guardar a preferência.
toast-hotkey-conflict = O atalho Ctrl+Alt+Shift+Space já está a ser utilizado por outra aplicação.
toast-startup-failed = Não foi possível atualizar a preferência de arranque do Windows.
toast-replace-copied = Texto convertido copiado para a área de transferência. Prima Ctrl+V para colar.
toast-replace-failed = Não foi possível substituir nem copiar o texto.
toast-plain-copied = Texto simples copiado para a área de transferência.
toast-plain-failed = Não foi possível copiar o texto para a área de transferência.
toast-lang-preflight-failed = Não foi possível verificar o pacote de idioma selecionado. A manter o idioma atual.
toast-lang-restart-failed = Não foi possível reiniciar o Vellium Text Actions automaticamente. O idioma anterior foi restaurado.

# Toolbar & Radial Wheel Actions
action-cut = Cortar
action-copy = Copiar
action-copied = Copiado
action-paste = Colar
action-delete = Eliminar
action-search = Pesquisar
action-translate = Traduzir
action-transform = Transformar
action-more = Mais

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Voltar
panel-prev = ‹ Anterior
panel-next = Seguinte ›
panel-copy-plain = Copiar texto simples
panel-copy-plain-radial =
    Copiar texto
    simples
panel-transform-more = Transformar ›
panel-open-link = Abrir ligação
panel-open-link-radial =
    Abrir
    ligação
panel-translate-online = Traduzir (online)
panel-settings = Definições
panel-stats = { $words } { $words ->
    [one] palavra
   *[other] palavras
} · { $chars } { $chars ->
    [one] caráter
   *[other] carateres
} · { $lines } { $lines ->
    [one] linha
   *[other] linhas
}
panel-stats-radial =
    { $words } { $words ->
        [one] palavra
       *[other] palavras
    }
    { $chars } car · { $lines } lin

# Settings Window
settings-window-title = Vellium Text Actions · Definições
settings-section-appearance = Aspeto
settings-section-behavior = Comportamento
settings-section-visible = Ações visíveis
settings-section-preview = Pré-visualização
settings-auto-saved = Guardado automaticamente
settings-backdrop = Fundo
settings-field-theme = Tema
settings-field-language = Idioma
settings-field-layout = Esquema
settings-field-content = Conteúdo do botão
settings-field-size = Tamanho
settings-field-search = Motor de pesquisa
settings-field-translation = Serviço e idioma de tradução
settings-field-transform = Botão Transformar
settings-theme-wallpaper = Fundo
settings-theme-glass = Vidro
settings-theme-light-glass = Vidro claro
settings-theme-mono = Monocromático
settings-theme-ocean = Oceano
settings-theme-forest = Floresta
settings-theme-sunset = Pôr do sol
settings-theme-rose = Rosa
settings-theme-violet = Violeta
settings-theme-amoled = Preto AMOLED
settings-theme-white = Branco Puro
settings-theme-gray = Cinzento Escuro
settings-theme-smoked-glass = Vidro fumado
settings-theme-midnight = Meia-noite
settings-theme-nord = Nord
settings-theme-amber = Âmbar
settings-layout-horizontal = Horizontal
settings-layout-vertical-list = Vertical (lista)
settings-layout-vertical-stack = Vertical (empilhado)
settings-layout-radial = Circular
settings-content-both = Ícone e texto
settings-content-icon = Apenas ícone
settings-content-label = Apenas texto
settings-size-xs = Muito pequeno
settings-size-sm = Pequeno
settings-size-md = Normal
settings-size-lg = Grande
settings-size-xl = Muito grande
settings-transform-none = Nenhuma (0) · Personalizar
settings-transform-all = Todas ({ $total }) · Personalizar
settings-transform-selected = { $count } selecionadas · { $first }
settings-enabled = Ativo
settings-startup = Iniciar com o Windows
settings-restore = Repor predefinições
settings-about = Acerca
settings-exit = Sair

# Global Language Picker & Continents
lang-picker-title = Idioma
lang-picker-heading = Idioma Global ({ $total })
lang-picker-restart-note = Alterar o idioma reinicia automaticamente a aplicação e carrega apenas esse idioma.
lang-picker-system = Sistema (Automático)
lang-picker-system-detected = Sistema · { $name }
lang-picker-close = Fechar
lang-picker-rtl-badge = RTL
continent-all = Todos
continent-europe = Europa
continent-americas = Américas
continent-asia = Ásia
continent-africa = África
continent-oceania = Oceânia

# Transform Picker Dialog
picker-title = Opções de transformação
picker-heading = Transformar ({ $count }/{ $total })
picker-select-all = Selecionar tudo
picker-deselect-all = Desmarcar tudo
picker-reset-order = Repor ordem
picker-hint-empty = Selecione pelo menos 1 opção · 1: direto · 2+: menu
picker-hint-default = 1 executa diretamente · 2+ abre menu · Alt+↑↓ reordenar
picker-done = Concluído

# Text Transforms
transform-upper = MAIÚSCULAS
transform-lower = minúsculas
transform-title = Iniciais Maiúsculas
transform-sentence = Maiúscula inicial da frase
transform-swap = Inverter maiúsculas/minúsculas
transform-trim = Remover espaços nas extremidades
transform-collapse = Reduzir espaços repetidos
transform-remove-blank-lines = Remover linhas em branco
transform-remove-breaks = Remover quebras de linha
transform-join-lines = Unir linhas
transform-unique-lines = Remover linhas duplicadas
transform-sort-lines = Ordenar linhas
transform-reverse-lines = Inverter ordem das linhas
transform-normalize = Normalizar Unicode (NFC)
transform-url-encode = Codificar URL
transform-url-decode = Descodificar URL
transform-html-escape = Escapar HTML
transform-html-unescape = Desescapar HTML
transform-base64-encode = Codificar Base64
transform-base64-decode = Descodificar Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Acerca e Legal
about-heading = Acerca e Informações Legais
about-subtitle = Identidade corporativa oficial, ligações legais e compromisso de segurança de dados da Vellium Teknoloji Anonim Şirketi
about-entity = Entidade Legal
about-website = Sítio Web Oficial
about-github = GitHub Oficial
about-channel = Canal de Distribuição
about-sponsor = Apoiar o Projeto
about-msix-publisher = Publicador MSIX do Windows
about-version = Versão da Aplicação
about-copy = Copiar
about-copied = Copiado
about-privacy-title = Privacidade e Segurança Local
about-privacy-body = Esta aplicação funciona localmente e offline por predefinição. Não existe tráfego de rede em segundo plano, telemetria, registo de teclas nem capturas de ecrã. O histórico opcional na RAM está desativado por predefinição e nunca escreve em disco. Os campos de palavra-passe ocultam a barra automaticamente. Pesquisar e Traduzir só abrem ao clicar.
about-store-source-title = Microsoft Store e Fonte Legal
about-store-source-link = Informações da Empresa (Oficial) →
about-contacts-title = Endereços Oficiais de Contacto Corporativo
about-contact-0 = Contacto corporativo geral e parcerias
about-contact-1 = Apoio ao utilizador e pedidos de ajuda
about-contact-2 = Política de privacidade, pedidos KVKK e RGPD
about-contact-3 = Termos de utilização, EULA, direitos de autor e marcas
about-contact-4 = Política de segurança e divulgação de vulnerabilidades
about-contact-5 = Faturação, pagamentos e subscrições
about-legal-title = Documentos Legais Online (vellium.dev)
about-legal-0 = Centro Legal
about-legal-1 = Informações da Empresa
about-legal-2 = Política de Privacidade
about-legal-3 = Termos de Serviço (EULA)
about-legal-4 = Política de Apoio
about-legal-5 = Abordagem de Segurança
about-legal-6 = Divulgação de Segurança
about-legal-7 = Aviso de Privacidade KVKK
about-legal-8 = Política de Cookies
about-legal-9 = Utilização Aceitável
about-legal-10 = Aviso de Utilização de IA
about-legal-11 = Política de Marcas Registadas
about-legal-12 = Pedidos de Dados Pessoais
about-legal-13 = Centro Legal do Produto
about-legal-14 = Contacto
about-social-title = Redes Sociais e Comunidade Oficiais
about-msrefs-title = Recursos Oficiais de Referência Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Windows Composition Visual Layer
about-msref-2 = Microsoft Learn · Direct2D & DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · Windows API for Rust (windows-rs)
about-licenses-title = Licenças de Código Aberto de Terceiros
about-licenses-subtitle = Dependências Rust reais e avisos de licença utilizados nesta aplicação
about-third-party-notice = Aviso de terceiros

# Setup & Uninstall (640x420)
installer-setup-title = Instalação do Vellium Text Actions
installer-uninstall-title = Desinstalar o Vellium Text Actions
installer-welcome-install = O assistente irá instalar o Vellium Text Actions { $ver } neste computador.
installer-welcome-upgrade = O assistente irá atualizar o Vellium Text Actions da versão { $old } para a { $ver }.
installer-cta-install = Instalar
installer-cta-update = Atualizar
installer-options-btn = Opções
installer-hide-btn = Ocultar
installer-footer-caption = Execução 100% local · Zero telemetria e privacidade total.
installer-language-label = Idioma
installer-dir-label = Pasta de instalação
installer-browse-btn = Alterar...
installer-opt-desktop = Criar atalho no ambiente de trabalho
installer-opt-start-menu = Criar atalho no menu Iniciar
installer-opt-autostart = Iniciar o Vellium Text Actions ao iniciar sessão
installer-options-hint = Pode alterar estas preferências mais tarde nas Definições da aplicação.
installer-disk-space = O Vellium Text Actions necessita de cerca de { $mb } MB de espaço em disco.
installer-installing-title = A instalar o Vellium Text Actions...
installer-updating-title = A atualizar o Vellium Text Actions...
installer-uninstalling-title = A remover o Vellium Text Actions...
installer-stage-validate = A validar a pasta de destino...
installer-stage-stop = A fechar a instância em execução...
installer-stage-copy = A copiar os ficheiros da aplicação...
installer-stage-shortcuts = A criar atalhos e registo do Windows...
installer-stage-finalize = A concluir a instalação...
installer-stage-remove-shortcuts = A remover atalhos e registo do Windows...
installer-stage-remove-files = A limpar os ficheiros da aplicação...
installer-done-title = O Vellium Text Actions está pronto
installer-done-desc = A instalação foi concluída. Selecione qualquer texto para utilizar a barra flutuante de imediato.
installer-close-btn = Fechar
installer-launch-btn = Abrir o Vellium Text Actions
installer-uninstall-heading = Desinstalar o Vellium Text Actions
installer-uninstall-desc = Isto irá remover o Vellium Text Actions { $ver } e os atalhos do ambiente de trabalho e do menu Iniciar deste computador.
installer-uninstall-data-label = Eliminar também as minhas preferências e definições guardadas
installer-uninstall-data-hint = Guardadas em HKCU\Software\Vellium\Vellium Text Actions. Mantenha-as se pretender reinstalar mais tarde.
installer-cancel-btn = Cancelar
installer-uninstall-btn = Desinstalar
installer-uninstalled-title = O Vellium Text Actions foi removido
installer-uninstalled-kept-desc = A aplicação foi removida. As suas preferências foram mantidas para futura reinstalação.
installer-uninstalled-deleted-desc = A aplicação e todas as suas preferências locais foram removidas deste computador.
installer-failed-install-title = A instalação não foi concluída
installer-failed-uninstall-title = A desinstalação não foi concluída
installer-copy-details-btn = Copiar detalhes
installer-copied-btn = Copiado
installer-err-dir-access = Não foi possível criar ou escrever na pasta de destino. Escolha outra pasta e tente novamente.
installer-err-copy-files = Não foi possível copiar os ficheiros da aplicação. Feche o Vellium Text Actions se estiver aberto e tente novamente.
installer-err-shortcuts = Não foi possível atualizar os atalhos ou o registo do Windows. As alterações foram revertidas.
installer-err-remove-files = Não foi possível remover os ficheiros da aplicação. Um ficheiro pode estar em utilização ou sem permissão.
installer-err-generic-install = Não foi possível concluir a instalação devido a um erro de sistema.
installer-err-details-prefix = Detalhes:
installer-val-empty = A pasta de instalação não pode estar vazia.
installer-val-control = A pasta de instalação não pode conter carateres de controlo.
installer-val-absolute = A pasta de instalação tem de ser um caminho absoluto.
installer-val-local-drive = A pasta de instalação tem de estar numa unidade local (ex.: C:\...).
installer-val-relative = A pasta de instalação não pode conter segmentos relativos (. ou ..).
installer-val-trailing = Os nomes de pastas não podem terminar com ponto nem espaço.
installer-val-illegal-chars = A pasta de instalação contém carateres inválidos para caminhos do Windows.
installer-val-reserved-device = A pasta de instalação não pode conter nomes de dispositivos reservados do Windows.
installer-val-system-dir = As pastas do sistema não podem ser usadas como destino de instalação.
installer-val-subfolder = Escolha uma subpasta dedicada da aplicação em vez da raiz de uma unidade.
installer-val-reparse = O destino de instalação não pode atravessar ligações simbólicas nem junções de diretório.

# Accent Color & Customizable More Menu
toast-appended-copied = Texto selecionado adicionado à área de transferência.
panel-append-clipboard = Adicionar à área de transferência
panel-append-clipboard-radial =
    Adicionar
    à área
panel-send-email = Enviar e-mail
panel-send-email-radial =
    Enviar
    e-mail
panel-wrap-quotes = Colocar entre aspas
panel-wrap-quotes-radial =
    Entre
    aspas
panel-wrap-code = Envolver em código
panel-wrap-code-radial =
    Envolver
    em código
settings-field-accent = Cor de destaque
settings-field-more = Botão Mais
accent-system = Predefinição do sistema
settings-more-none = Nenhum (0) · Personalizar
settings-more-all = Todos ({ $total }) · Personalizar
settings-more-selected = { $count } selecionados · { $first }
accent-picker-title = Cor de destaque
accent-picker-heading = Cor de destaque
accent-picker-system = Cor do sistema
accent-picker-apply = Aplicar
accent-picker-hint = Introduza um código #RRGGBB ou escolha na paleta
accent-picker-invalid = Código de cor inválido · Exemplo: #0078D4
accent-picker-status-system = A usar a cor do sistema do Windows
more-picker-title = Opções de Mais
more-picker-heading = Mais ({ $count }/{ $total })
more-picker-smart-badge = Inteligente
more-picker-smart-tip-calc = Apresentado apenas ao selecionar uma expressão matemática (ex. 125 * 4).
more-picker-smart-tip-link = Apresentado apenas ao selecionar uma ligação http:// ou https://.
more-picker-smart-tip-email = Apresentado apenas ao selecionar um endereço de e-mail válido.
more-picker-hint-empty = Selecione pelo menos 1 opção para mostrar o menu
more-picker-hint-default = Itens inteligentes só aparecem em texto compatível · Alt+↑↓ ordenar
more-item-quick-calc = Cálculo rápido (= resultado)
more-item-transform = Menu Transformar
more-item-stats = Contagem de palavras e caracteres

# Search & Translation Pickers
settings-search-none = Nenhum (0) · Personalizar
settings-search-selected = { $count } selecionados · { $first }
settings-translate-none = Sem idioma
settings-translate-selected = { $provider } · { $count } idiomas
search-picker-title = Vellium Text Actions · Motor de pesquisa
search-picker-heading = Motores de pesquisa
search-picker-custom-heading = Adicionar motor personalizado
search-picker-name-placeholder = Nome (ex. MDN)
search-picker-url-hint = Use {"{query}"} no URL
search-picker-add = Adicionar
search-picker-https-note = Apenas endereços HTTPS são aceites.
search-picker-err-name = Introduza um nome válido (até 40 caracteres).
search-picker-err-https = O endereço deve começar por https://.
search-picker-err-placeholder = O URL deve incluir {"{query}"}.
search-picker-err-url = Introduza um domínio e URL HTTPS válidos.
search-picker-err-limit = Podem ser adicionados até 5 motores personalizados.
search-picker-hint-none = Nenhum selecionado: o botão Pesquisar está desativado
search-picker-hint-direct = 1 selecionado: o botão Pesquisar abre diretamente
search-picker-hint-menu = { $count } selecionados: Pesquisar abre um menu por esta ordem
translate-picker-title = Vellium Text Actions · Tradução
translate-picker-heading = Serviço de tradução e idiomas
translate-picker-selected-tab = Selecionados
translate-target-auto = Idioma da aplicação (Automático)
translate-picker-unsupported = Não suportado
translate-picker-hint-none = Sem idioma selecionado: Traduzir está desativado
translate-picker-hint-direct = 1 idioma selecionado: Traduzir abre diretamente
translate-picker-hint-menu = { $count } idiomas selecionados: Traduzir abre um menu por esta ordem
translate-picker-hint-unsupported = O serviço selecionado não suporta { $count } idiomas selecionados
translate-field-service = Serviço de tradução
translate-field-source = Idioma de origem
translate-source-auto = Deteção automática
translate-field-targets = Idiomas de destino
translate-add-custom = Adicionar serviço personalizado
translate-custom-name-placeholder = Nome (ex. Kagi)
translate-custom-url-hint = Use {"{text}"} (opcional {"{from}"}, {"{to}"})
translate-err-missing-text = O URL deve incluir o marcador {"{text}"}.
translate-err-host-placeholder = Os marcadores não podem aparecer no domínio.
translate-err-limit = Podem ser adicionados até 5 serviços de tradução personalizados.
translate-custom-no-target-hint = Serviço de destino fixo: Traduzir abre diretamente.

# Clipboard History (Opt-in, RAM-only)
action-history = Histórico
settings-clipboard-off = Área de transferência · Inativa
settings-clipboard-on = Área de transferência · { $count }
clipboard-title = Histórico da área de transferência
clipboard-enable = Ativar histórico da área de transferência
clipboard-ram-note = Apenas na RAM · nunca gravado em disco
clipboard-memory-label = Memória da área de transferência
clipboard-memory-off = Desativado
clipboard-memory-budget = { $count } / { $limit } itens ({ $pct }%)
clipboard-memory-live = Usado: { $used } · Limite: { $max } ({ $per } / item)
clipboard-memory-system = App (privada): { $app } · RAM do sistema: { $avail } / { $total } livre
clipboard-custom = Personal.
clipboard-unit-sec = seg
clipboard-unit-min = min
clipboard-unit-hour = h
clipboard-ttl-label = Tempo de retenção
clipboard-ttl-session = Sessão
clipboard-limit-label = Máximo de itens
clipboard-types-label = Tipos de conteúdo a guardar
clipboard-type-text = Texto simples
clipboard-type-url = Ligações (URL)
clipboard-type-path = Caminhos de ficheiros / pastas
clipboard-type-email = Endereços de e-mail
clipboard-type-code = Código / identificador (slug)
clipboard-security-label = Segurança e privacidade
clipboard-skip-sensitive = Ignorar palavras-passe e chaves
clipboard-clear-lock = Limpar ao bloquear ou suspender
clipboard-pm-note = Conteúdos protegidos por gestores de palavras-passe são sempre bloqueados.
clipboard-clear-now = Limpar histórico
clipboard-reset = Predefinições
clipboard-age-now = agora
clipboard-age-sec = { $n } seg
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } h
toast-history-cleared = Histórico da área de transferência limpo.

theme-picker-title = Tema e transparência
theme-picker-opacity = Opacidade
theme-picker-opacity-hint = Valores mais baixos mostram mais do fundo; 100% utiliza uma superfície sólida.
theme-picker-default-tag = Predefinição
theme-picker-solid-tag = Sólido
theme-picker-reset-opacity = Predefinição do tema
theme-picker-wallpaper-hint = Adapta-se automaticamente à cor dominante do papel de parede.
