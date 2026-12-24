# Vellium Text Actions - Português (Brasil) (pt-BR)

# Tray & Notifications
tray-paused-tip = Vellium Text Actions (Pausado)
tray-settings = Configurações
tray-enabled = Ativado
tray-about = Sobre
tray-exit = Sair
toast-save-failed = Não foi possível salvar a preferência.
toast-hotkey-conflict = O atalho Ctrl+Alt+Shift+Espaço já está sendo usado por outro aplicativo.
toast-startup-failed = Não foi possível atualizar a inicialização com o Windows.
toast-replace-copied = Texto convertido copiado para a área de transferência. Pressione Ctrl+V para colar.
toast-replace-failed = Não foi possível substituir nem copiar o texto.
toast-plain-copied = Texto simples copiado para a área de transferência.
toast-plain-failed = Não foi possível copiar o texto para a área de transferência.
toast-lang-preflight-failed = Não foi possível verificar o pacote de idioma selecionado. Mantendo o idioma atual.
toast-lang-restart-failed = Não foi possível reiniciar o Vellium Text Actions automaticamente. Idioma anterior restaurado.

# Toolbar & Radial Wheel Actions
action-cut = Recortar
action-copy = Copiar
action-copied = Copiado
action-paste = Colar
action-delete = Excluir
action-search = Pesquisar
action-translate = Traduzir
action-transform = Transformar
action-more = Mais

# Sub-panels & Radial Sub-wheel
panel-back = ‹ Voltar
panel-prev = ‹ Anterior
panel-next = Próxima ›
panel-copy-plain = Copiar como texto simples
panel-copy-plain-radial =
    Copiar texto
    simples
panel-transform-more = Transformar ›
panel-open-link = Abrir link
panel-open-link-radial =
    Abrir
    link
panel-translate-online = Traduzir (online)
panel-settings = Configurações
panel-stats = { $words } { $words ->
    [one] palavra
   *[other] palavras
} · { $chars } { $chars ->
    [one] caractere
   *[other] caracteres
} · { $lines } { $lines ->
    [one] linha
   *[other] linhas
}
panel-stats-radial =
    { $words } { $words ->
        [one] palavra
       *[other] palavras
    }
    { $chars } car. · { $lines } lin.

# Settings Window
settings-window-title = Vellium Text Actions · Configurações
settings-section-appearance = Aparência
settings-section-behavior = Comportamento
settings-section-visible = Ações visíveis
settings-section-preview = Prévia
settings-auto-saved = Salvo automaticamente
settings-backdrop = Fundo
settings-field-theme = Tema
settings-field-language = Idioma
settings-field-layout = Layout
settings-field-content = Conteúdo do botão
settings-field-size = Tamanho
settings-field-search = Mecanismo de pesquisa
settings-field-translation = Serviço e idioma de tradução
settings-field-transform = Botão Transformar
settings-theme-wallpaper = Papel de parede
settings-theme-glass = Vidro
settings-theme-light-glass = Vidro claro
settings-theme-mono = Monocromático
settings-theme-ocean = Oceano
settings-theme-forest = Floresta
settings-theme-sunset = Pôr do sol
settings-theme-rose = Rosa
settings-theme-violet = Violeta
settings-theme-amoled = Preto AMOLED
settings-theme-white = Branco puro
settings-theme-gray = Cinza escuro
settings-theme-smoked-glass = Vidro fumê
settings-theme-midnight = Meia-noite
settings-theme-nord = Nord
settings-theme-amber = Âmbar
settings-layout-horizontal = Horizontal
settings-layout-vertical-list = Vertical (lista)
settings-layout-vertical-stack = Vertical (empilhado)
settings-layout-radial = Roda radial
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
settings-enabled = Ativado
settings-startup = Iniciar com o Windows
settings-restore = Restaurar padrões
settings-about = Sobre
settings-exit = Sair

# Global Language Picker & Continents
lang-picker-title = Idioma
lang-picker-heading = Idioma global ({ $total })
lang-picker-restart-note = Alterar o idioma reinicia o aplicativo automaticamente e carrega apenas o idioma escolhido.
lang-picker-system = Sistema (Automático)
lang-picker-system-detected = Sistema · { $name }
lang-picker-close = Fechar
lang-picker-rtl-badge = RTL
continent-all = Todos
continent-europe = Europa
continent-americas = Américas
continent-asia = Ásia
continent-africa = África
continent-oceania = Oceania

# Transform Picker Dialog
picker-title = Opções de transformação
picker-heading = Transformar ({ $count }/{ $total })
picker-select-all = Selecionar tudo
picker-deselect-all = Desmarcar tudo
picker-reset-order = Redefinir ordem
picker-hint-empty = Escolha ao menos 1 opção · 1: direto · 2+: menu
picker-hint-default = 1 executa direto · 2+ abre menu · Alt+↑↓ reordenar
picker-done = Concluir

# Text Transforms
transform-upper = MAIÚSCULAS
transform-lower = minúsculas
transform-title = Formato de Título
transform-sentence = Formato de frase
transform-swap = Inverter maiúsculas/minúsculas
transform-trim = Remover espaços das bordas
transform-collapse = Recolher espaços repetidos
transform-remove-blank-lines = Remover linhas em branco
transform-remove-breaks = Remover quebras de linha
transform-join-lines = Unir linhas
transform-unique-lines = Remover linhas duplicadas
transform-sort-lines = Ordenar linhas
transform-reverse-lines = Inverter ordem das linhas
transform-normalize = Normalizar Unicode (NFC)
transform-url-encode = Codificar URL
transform-url-decode = Decodificar URL
transform-html-escape = Escapar HTML
transform-html-unescape = Desescapar HTML
transform-base64-encode = Codificar Base64
transform-base64-decode = Decodificar Base64

# About & Legal Dialog
about-window-title = Vellium Text Actions · Sobre e informações legais
about-heading = Sobre e informações legais
about-subtitle = Identidade corporativa oficial, links legais e compromisso de segurança de dados da Vellium Teknoloji Anonim Şirketi
about-entity = Razão social
about-website = Site oficial
about-github = GitHub oficial
about-channel = Canal de distribuição
about-sponsor = Apoiar o projeto
about-msix-publisher = Editor Windows MSIX
about-version = Versão do aplicativo
about-copy = Copiar
about-copied = Copiado
about-privacy-title = Privacidade e segurança local
about-privacy-body = Este aplicativo funciona localmente e offline por padrão. Não há tráfego de rede em segundo plano, telemetria, registro de teclas nem capturas de tela. O histórico opcional na RAM vem desativado por padrão e nunca grava em disco. Campos de senha ocultam a barra automaticamente. Pesquisar e Traduzir só abrem ao clicar.
about-store-source-title = Microsoft Store e fonte legal oficial
about-store-source-link = Informações da empresa (oficial) →
about-contacts-title = Endereços oficiais de contato
about-contact-0 = Contato corporativo geral e parcerias
about-contact-1 = Suporte ao usuário e ajuda
about-contact-2 = Privacidade, solicitações KVKK e GDPR
about-contact-3 = Termos de uso, EULA, direitos autorais e marca
about-contact-4 = Política de segurança e relato de vulnerabilidades
about-contact-5 = Cobrança, pagamentos e assinaturas
about-legal-title = Documentos legais online (vellium.dev)
about-legal-0 = Central jurídica
about-legal-1 = Informações da empresa
about-legal-2 = Política de privacidade
about-legal-3 = Termos de serviço (EULA)
about-legal-4 = Política de suporte
about-legal-5 = Abordagem de segurança
about-legal-6 = Divulgação de vulnerabilidades
about-legal-7 = Aviso de privacidade KVKK
about-legal-8 = Política de cookies
about-legal-9 = Uso aceitável
about-legal-10 = Aviso de uso de IA
about-legal-11 = Política de marcas
about-legal-12 = Solicitações de dados pessoais
about-legal-13 = Central jurídica de produtos
about-legal-14 = Contato
about-social-title = Redes sociais oficiais e comunidade
about-msrefs-title = Recursos oficiais da Microsoft
about-msref-0 = Microsoft Learn · Windows UI Automation
about-msref-1 = Microsoft Learn · Camada visual Windows Composition
about-msref-2 = Microsoft Learn · Direct2D e DirectWrite
about-msref-3 = Microsoft Learn · Desktop Window Manager (DWM)
about-msref-4 = Microsoft Learn · API Windows para Rust (windows-rs)
about-licenses-title = Licenças de código aberto de terceiros
about-licenses-subtitle = Dependências reais em Rust e avisos de licença usados neste aplicativo
about-third-party-notice = Aviso de terceiros

# Setup & Uninstall (640x420)
installer-setup-title = Instalação do Vellium Text Actions
installer-uninstall-title = Desinstalar Vellium Text Actions
installer-welcome-install = A instalação instalará o Vellium Text Actions { $ver } neste computador.
installer-welcome-upgrade = A instalação atualizará o Vellium Text Actions da versão { $old } para { $ver }.
installer-cta-install = Instalar
installer-cta-update = Atualizar
installer-options-btn = Opções
installer-hide-btn = Ocultar
installer-footer-caption = Execução 100% local · Zero telemetria e privacidade completa.
installer-language-label = Idioma
installer-dir-label = Pasta de instalação
installer-browse-btn = Alterar...
installer-opt-desktop = Criar atalho na área de trabalho
installer-opt-start-menu = Criar atalho no menu Iniciar
installer-opt-autostart = Iniciar o Vellium Text Actions ao entrar no Windows
installer-options-hint = Você pode alterar essas preferências depois nas Configurações do aplicativo.
installer-disk-space = O Vellium Text Actions precisa de cerca de { $mb } MB de espaço em disco.
installer-installing-title = Instalando Vellium Text Actions...
installer-updating-title = Atualizando Vellium Text Actions...
installer-uninstalling-title = Removendo Vellium Text Actions...
installer-stage-validate = Validando pasta de destino...
installer-stage-stop = Encerrando instância em execução...
installer-stage-copy = Copiando arquivos do aplicativo...
installer-stage-shortcuts = Criando atalhos e registro do Windows...
installer-stage-finalize = Finalizando instalação...
installer-stage-remove-shortcuts = Removendo atalhos e registros do Windows...
installer-stage-remove-files = Limpando arquivos do aplicativo...
installer-done-title = Vellium Text Actions está pronto
installer-done-desc = Instalação concluída. Selecione qualquer texto para usar a barra flutuante agora mesmo.
installer-close-btn = Fechar
installer-launch-btn = Abrir Vellium Text Actions
installer-uninstall-heading = Desinstalar Vellium Text Actions
installer-uninstall-desc = Isso removerá o Vellium Text Actions { $ver } e os atalhos da área de trabalho e menu Iniciar.
installer-uninstall-data-label = Excluir também minhas preferências e configurações salvas
installer-uninstall-data-hint = Armazenadas em HKCU\Software\Vellium\Vellium Text Actions. Mantenha-as para reinstalar depois.
installer-cancel-btn = Cancelar
installer-uninstall-btn = Desinstalar
installer-uninstalled-title = Vellium Text Actions foi removido
installer-uninstalled-kept-desc = O aplicativo foi removido. Suas preferências foram preservadas.
installer-uninstalled-deleted-desc = O aplicativo e todas as preferências locais foram removidos.
installer-failed-install-title = A instalação não foi concluída
installer-failed-uninstall-title = A desinstalação não foi concluída
installer-copy-details-btn = Copiar detalhes
installer-copied-btn = Copiado
installer-err-dir-access = Não foi possível criar ou gravar na pasta de destino. Escolha outra pasta.
installer-err-copy-files = Não foi possível copiar os arquivos. Feche o Vellium Text Actions se estiver aberto e tente novamente.
installer-err-shortcuts = Não foi possível atualizar atalhos ou registro do Windows. As alterações foram revertidas.
installer-err-remove-files = Não foi possível remover os arquivos. Um arquivo pode estar em uso ou sem permissão.
installer-err-generic-install = A instalação não pôde ser concluída devido a um erro do sistema.
installer-err-details-prefix = Detalhes:
installer-val-empty = A pasta de instalação não pode ficar vazia.
installer-val-control = O caminho de instalação não pode conter caracteres de controle.
installer-val-absolute = A pasta de instalação deve ser um caminho absoluto.
installer-val-local-drive = A pasta de instalação deve estar em uma unidade local (ex.: C:\...).
installer-val-relative = O caminho não pode conter segmentos relativos (. ou ..).
installer-val-trailing = Nomes de pastas não podem terminar com ponto ou espaço.
installer-val-illegal-chars = A pasta contém caracteres inválidos para caminhos do Windows.
installer-val-reserved-device = O caminho não pode conter nomes de dispositivos reservados do Windows.
installer-val-system-dir = Diretórios do sistema não podem ser usados como destino de instalação.
installer-val-subfolder = Escolha uma subpasta própria do aplicativo em vez da raiz da unidade.
installer-val-reparse = O destino de instalação não pode atravessar um link simbólico ou junção de diretório.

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
accent-system = Padrão do sistema
settings-more-none = Nenhum (0) · Personalizar
settings-more-all = Todos ({ $total }) · Personalizar
settings-more-selected = { $count } selecionados · { $first }
accent-picker-title = Cor de destaque
accent-picker-heading = Cor de destaque
accent-picker-system = Cor do sistema
accent-picker-apply = Aplicar
accent-picker-hint = Digite um código #RRGGBB ou escolha na paleta
accent-picker-invalid = Código de cor inválido · Exemplo: #0078D4
accent-picker-status-system = Usando a cor do sistema do Windows
more-picker-title = Opções de Mais
more-picker-heading = Mais ({ $count }/{ $total })
more-picker-smart-badge = Inteligente
more-picker-smart-tip-calc = Exibido apenas ao selecionar uma expressão matemática (ex. 125 * 4).
more-picker-smart-tip-link = Exibido apenas ao selecionar um link http:// ou https://.
more-picker-smart-tip-email = Exibido apenas ao selecionar um endereço de e-mail válido.
more-picker-hint-empty = Selecione pelo menos 1 opção para exibir o menu
more-picker-hint-default = Itens inteligentes aparecem apenas em texto compatível · Alt+↑↓ ordenar
more-item-quick-calc = Cálculo rápido (= resultado)
more-item-transform = Menu Transformar
more-item-stats = Contagem de palavras e caracteres

# Search & Translation Pickers
settings-search-none = Nenhum (0) · Personalizar
settings-search-selected = { $count } selecionados · { $first }
settings-translate-none = Sem idioma
settings-translate-selected = { $provider } · { $count } idiomas
search-picker-title = Vellium Text Actions · Mecanismo de busca
search-picker-heading = Mecanismos de busca
search-picker-custom-heading = Adicionar mecanismo personalizado
search-picker-name-placeholder = Nome (ex. MDN)
search-picker-url-hint = Use {"{query}"} na URL
search-picker-add = Adicionar
search-picker-https-note = Apenas endereços HTTPS são aceitos.
search-picker-err-name = Digite um nome válido (até 40 caracteres).
search-picker-err-https = O endereço deve começar com https://.
search-picker-err-placeholder = A URL deve incluir {"{query}"}.
search-picker-err-url = Digite um domínio e uma URL HTTPS válidos.
search-picker-err-limit = É possível adicionar até 5 mecanismos personalizados.
search-picker-hint-none = Nenhum selecionado: o botão Pesquisar fica desativado
search-picker-hint-direct = 1 selecionado: o botão Pesquisar abre diretamente
search-picker-hint-menu = { $count } selecionados: Pesquisar abre um menu nesta ordem
translate-picker-title = Vellium Text Actions · Tradução
translate-picker-heading = Serviço de tradução e idiomas
translate-picker-selected-tab = Selecionados
translate-target-auto = Idioma do aplicativo (Automático)
translate-picker-unsupported = Não compatível
translate-picker-hint-none = Nenhum idioma: o botão Traduzir fica desativado
translate-picker-hint-direct = 1 idioma selecionado: Traduzir abre diretamente
translate-picker-hint-menu = { $count } idiomas selecionados: Traduzir abre um menu nesta ordem
translate-picker-hint-unsupported = O serviço escolhido não é compatível com { $count } idiomas selecionados
translate-field-service = Serviço de tradução
translate-field-source = Idioma de origem
translate-source-auto = Detecção automática
translate-field-targets = Idiomas de destino
translate-add-custom = Adicionar serviço personalizado
translate-custom-name-placeholder = Nome (ex. Kagi)
translate-custom-url-hint = Use {"{text}"} (opcional {"{from}"}, {"{to}"})
translate-err-missing-text = A URL deve incluir o marcador {"{text}"}.
translate-err-host-placeholder = Os marcadores não podem aparecer no domínio.
translate-err-limit = É possível adicionar até 5 serviços de tradução personalizados.
translate-custom-no-target-hint = Serviço com destino fixo: Traduzir abre diretamente.

# Clipboard History (Opt-in, RAM-only)
action-history = Histórico
settings-clipboard-off = Área de transferência · Desativada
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
clipboard-types-label = Tipos de conteúdo para salvar
clipboard-type-text = Texto simples
clipboard-type-url = Links (URL)
clipboard-type-path = Caminhos de arquivos / pastas
clipboard-type-email = Endereços de e-mail
clipboard-type-code = Código / identificador (slug)
clipboard-security-label = Segurança e privacidade
clipboard-skip-sensitive = Ignorar senhas e chaves
clipboard-clear-lock = Limpar ao bloquear ou suspender
clipboard-pm-note = Itens protegidos por gerenciadores de senhas são sempre bloqueados.
clipboard-clear-now = Limpar histórico
clipboard-reset = Padrões
clipboard-age-now = agora
clipboard-age-sec = { $n } seg
clipboard-age-min = { $n } min
clipboard-age-hour = { $n } h
toast-history-cleared = Histórico da área de transferência limpo.

theme-picker-title = Tema e transparência
theme-picker-opacity = Opacidade
theme-picker-opacity-hint = Valores mais baixos mostram mais do fundo; 100% usa uma superfície sólida.
theme-picker-default-tag = Padrão
theme-picker-solid-tag = Sólido
theme-picker-reset-opacity = Padrão do tema
theme-picker-wallpaper-hint = Adapta-se automaticamente à cor dominante do papel de parede.
