# Shared texts: the frame of every page, dialogs, errors, dates and languages.
# Comments before a text say where it shows when that is not clear by itself.

## Dates. Variables: $day, $month (full name), $mon (short), $weekday, $wd (short), $year, $time (14:05).

# 1 December
date-day-month = { $day } de { $month }
# 1 Dec
date-day-mon = { $day } de { $mon }
# 1 Dec, 14:05
date-day-mon-time = { $day } de { $mon }, { $time }
# Tue 1 Dec
date-wd-day-mon = { $wd }, { $day } de { $mon }
# 1 December 2026
date-day-month-year = { $day } de { $month } de { $year }
# 1 Dec 2026
date-day-mon-year = { $day } de { $mon } de { $year }
# December 2026
date-month-year = { $month } de { $year }
# Tuesday, 1 December
date-weekday-day-month = { $weekday }, { $day } de { $month }

month-1 = janeiro
month-2 = fevereiro
month-3 = março
month-4 = abril
month-5 = maio
month-6 = junho
month-7 = julho
month-8 = agosto
month-9 = setembro
month-10 = outubro
month-11 = novembro
month-12 = dezembro
# The month standing alone, as in a heading or "December 2026"; as month-N where the language has one form.
month-alone-1 = janeiro
month-alone-2 = fevereiro
month-alone-3 = março
month-alone-4 = abril
month-alone-5 = maio
month-alone-6 = junho
month-alone-7 = julho
month-alone-8 = agosto
month-alone-9 = setembro
month-alone-10 = outubro
month-alone-11 = novembro
month-alone-12 = dezembro
month-short-1 = jan.
month-short-2 = fev.
month-short-3 = mar.
month-short-4 = abr.
month-short-5 = mai.
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = ago.
month-short-9 = set.
month-short-10 = out.
month-short-11 = nov.
month-short-12 = dez.

# Monday is 1.
weekday-1 = segunda-feira
weekday-2 = terça-feira
weekday-3 = quarta-feira
weekday-4 = quinta-feira
weekday-5 = sexta-feira
weekday-6 = sábado
weekday-7 = domingo
weekday-short-1 = seg.
weekday-short-2 = ter.
weekday-short-3 = qua.
weekday-short-4 = qui.
weekday-short-5 = sex.
weekday-short-6 = sáb.
weekday-short-7 = dom.

## Words shared by many pages

common-library = Biblioteca
common-settings = Configurações
common-to-top = Voltar ao topo
common-about = Sobre
common-signed-in = Conectado como { $user }.
common-sign-out = Sair
common-cancel = Cancelar
common-ok = OK
common-show = Mostrar
common-close = Fechar
common-try-again = Tentar de novo
common-go-to-library = Ir para a biblioteca
common-titles = { $count ->
    [one] { $count } título
   *[other] { $count } títulos
}
common-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
common-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
# On a cover: how many chapters are unread. $count is the number in bold; $number is the same
# number, to choose words by.
common-unread = { $number ->
    [one] { $count } não lido
   *[other] { $count } não lidos
}

## The menu: a sidebar on wide screens, a bottom bar on phones

common-skip = Pular para o conteúdo
# Names the menu for screen readers.
common-nav-main = Principal
common-show-categories = Mostrar categorias
common-show-categories-title = Mostrar ou ocultar as categorias
# A tooltip next to Downloads in the menu.
common-downloads-waiting-failed = { $waiting } na fila, { $failed } com falha
common-downloads-failed = { $count } com falha
# On phones: the button and the dialog with the places that do not fit in the bottom bar.
common-more = Mais

# Places in the menu, after Library. Also the choices of Settings, This device, Open the app on.
place-browse = Navegar
place-updates = Atualizações
place-history = Histórico
place-bookmarks = Marcadores
place-downloads = Downloads
place-device = Neste dispositivo
place-device-short = Dispositivo
place-calendar = Calendário
place-stats = Estatísticas
place-favourites = Favoritos

## Private categories and blurred covers, switched in the menu

common-hide-private = Ocultar privadas
common-hide-private-title = Esconder as categorias privadas de novo
common-show-private = Mostrar privadas
common-show-private-title = Mostrar categorias privadas
common-blur-switch = Desfocar capas
common-blur-switch-title = Desfocar todas as capas, ou mostrá-las de novo
# The dialog that shows private categories: for how long.
common-show-private-for = Por
common-show-private-visit = Esta visita
# A title from a private category, opened while those are out of sight.
common-out-of-sight = Oculto
common-out-of-sight-text = Isto está em uma categoria privada. Mostre as categorias privadas para abrir.

## The warning when Mangarove is open to anyone. $first is the first sentence, in bold.

common-open-warning-first = Qualquer pessoa que acesse este endereço pode usar o Mangarove.
common-open-warning = { $first } Defina AUTH_USER e AUTH_PASSWORD_HASH para ter um login próprio, ou coloque na frente um proxy que peça login. O arquivo docs/reverse-proxy.md no repositório do Mangarove explica como.
common-open-warning-ok = Entendi

## Filter menus. $menu is the name of the menu.

common-filters = Filtros
common-filters-clear = Limpar filtros
common-filter-any = Todos
common-filter-only = Só estes
common-filter-hide = Ocultar
common-filter-show = Mostrar
common-filter-hidden = { $name }: ocultos
common-filter-remove = Remover filtro: { $name }
# Sorting in the filters of a source. $name is the source's own name for the order.
common-filter-default = Padrão
common-filter-descending = { $name }, decrescente
common-filter-ascending = { $name }, crescente

## Keys, as About and the reader list them

common-key-right = Seta para a direita
common-key-left = Seta para a esquerda
common-key-down = Seta para baixo
common-key-up = Seta para cima
# Two keys that do the same. $first and $second are the keys.
common-key-either = { $first } ou { $second }
# The keys for slower and faster, shown together as one key.
common-key-minus-and-plus = - e +
# The Escape key, as written on keyboards.
common-key-esc = Esc
common-shortcut-search = Buscar na biblioteca
common-shortcut-next = Próximo capítulo
common-shortcut-previous = Capítulo anterior
common-shortcut-scroll = Rolar sozinho, ou parar
common-shortcut-speed = Mais devagar e mais rápido durante a rolagem
common-shortcut-leave = Sair do leitor
common-letters-off = As teclas de uma letra ou símbolo estão desativadas nas configurações. As setas, Espaço, Page Up, Page Down e Esc continuam funcionando.

## About, in Settings

common-about-text = Um leitor web rápido para a sua biblioteca do Suwayomi.
common-about-keyboard = Teclado
common-about-website = Site
# What changed in this version.
common-about-new = O que há de novo
common-about-source = Código-fonte
common-about-report = Relatar um problema
common-about-donate = Apoiar o Mangarove
common-about-license = Software livre sob a licença GPL-3.0.
# In place of Suwayomi's version.
common-about-not-answering = Sem resposta
common-about-untested = O Mangarove foi testado com as versões { $oldest } a { $newest } do Suwayomi, não com a { $version }. Quase tudo deve funcionar; se algo falhar, relate o problema.
# $fields: names from Suwayomi's API, as they are.
common-about-not-understood = O Suwayomi não entendeu: { $fields }. A API dele mudou; relate o problema.

## How a source answered when it was last asked: a coloured dot, with this as its tooltip

common-dot-unknown = Ainda não verificada
common-dot-answering = Responde
common-dot-slow = Responde devagar
common-dot-unsure = Não respondeu uma vez
common-dot-failing = Não responde
# $state is one of the texts above, or it with more said already.
common-dot-took = { $state }, em { $seconds } s
# $error is one of the common-said- texts, or what the source said in its own words.
common-dot-error = { $state }: { $error }
common-dot-checked = { $state }. Verificada em { $date }

## Pages that did not load

common-failure-title = Esta página não carregou
common-failure-unreachable = O Mangarove não consegue acessar o Suwayomi
# $address is the address Mangarove asked, as code.
common-failure-down = O Mangarove lê tudo pelo Suwayomi e o chamou em { $address } sem resposta. Normalmente:
common-failure-down-starting = O Suwayomi não está rodando, ou ainda está iniciando: isso pode levar um minuto.
common-failure-down-address = SUWAYOMI_URL aponta para outro lugar. Dentro de um contêiner, localhost é o próprio contêiner: use o nome ou endereço do contêiner do Suwayomi.
common-failure-down-login = O Suwayomi pede login: defina SUWAYOMI_AUTH, SUWAYOMI_USER e SUWAYOMI_PASSWORD.

# Why a chapter did not open: a title, and what helps.
common-why-down = O Suwayomi não respondeu
common-why-down-advice = O Mangarove lê tudo pelo Suwayomi, que pode estar reiniciando. Tente de novo daqui a pouco.
common-why-login = O Suwayomi recusou o login
common-why-login-advice = O Suwayomi pede login e não aceitou o que o Mangarove tem. Verifique SUWAYOMI_AUTH, SUWAYOMI_USER e SUWAYOMI_PASSWORD no servidor e reinicie o Mangarove.
common-why-unknown = Este capítulo não existe mais
common-why-unknown-advice = A lista de capítulos deste título mudou desde que este link foi criado. Abra o título para encontrar o capítulo de novo.
common-why-gone = Este capítulo sumiu da fonte
common-why-gone-advice = A fonte o removeu ou renumerou. Atualizar a lista de capítulos geralmente o encontra de novo, com um novo número.
common-why-source = A fonte está com um problema
common-why-source-advice = Tente de novo mais tarde ou mova o título para outra fonte.
common-said-uninstalled = A extensão dela não está mais instalada. Instale de novo em Explorar ou mova o título para outra fonte.
common-said-slow = O site demorou demais para responder.
common-said-busy = O site pede uma pausa: visitas demais em pouco tempo.
common-said-blocked = O site recusou a visita, muitas vezes para verificar se é um robô.
common-said-login = O site pede login. Isso é feito nas configurações da fonte.
common-said-gone = O site não tem mais isto.
common-said-broken = O próprio site está com uma falha agora.
common-said-unreachable = O site não foi encontrado ou não pode ser alcançado. Pode estar fora do ar ou ter mudado de endereço.
common-said-empty = A fonte não tem capítulos deste título.
common-said-changed = O site mudou e a extensão não consegue lê-lo. Uma atualização da extensão costuma resolver.
common-said-unclear = Algo deu errado na fonte.
common-said-details = Detalhes técnicos

## Notifications

# The title of a push about new chapters, when Mangarove cannot be asked for more.
common-push-new-chapters = Novos capítulos

## Texts for scripts

js-common-ok = OK
js-common-cancel = Cancelar
js-common-failed = Não funcionou. Tente de novo.
js-common-pin-wrong = Esse PIN não está certo.
js-common-pin-too-many = Tentativas erradas demais. Espere alguns minutos.
# Under a search field: the searches made before on this device.
js-common-recent = Buscas recentes
js-common-recent-clear = Limpar
js-common-recent-remove = Remover { $search } das buscas recentes

## The app, as a phone installs it

# Under the app's name when installing it.
common-manifest-description = Sua biblioteca de mangás

## The built-in login (when AUTH_USER and AUTH_PASSWORD_HASH are set).
common-login-title = Entrar
common-login-user = Nome
common-login-password = Senha
common-login-button = Entrar
common-login-wrong = Esse nome e essa senha não conferem.
common-login-resting = { $minutes ->
    [one] Tentativas demais. Tente de novo em { $minutes } minuto.
   *[other] Tentativas demais. Tente de novo em { $minutes } minutos.
}
# The form was sent from another site.
common-login-elsewhere = Entre pela própria página do Mangarove.
common-login-failed = Não foi possível entrar: o servidor não conseguiu salvar a sessão. Veja o log dele.
# Answer to a script that is not signed in; rarely seen.
common-login-needed = Entre primeiro.
# Signing in through an identity provider (OIDC_ISSUER). $provider is its name, such as auth.example.com.
common-login-oidc = Entrar com { $provider }
common-login-oidc-down = { $provider } não respondeu, então entrar por ele não funciona agora. Tente de novo mais tarde.
common-login-oidc-refused = { $provider } não deixou você entrar, ou o login foi interrompido.
common-login-oidc-stale = Esse login foi iniciado em outro lugar ou há muito tempo. Comece de novo aqui.
common-login-oidc-token = { $provider } respondeu, mas a resposta não pôde ser validada. O log do servidor diz o porquê.
common-login-oidc-group = Você entrou lá, mas não está em um grupo que pode usar o Mangarove.
# On the login page after signing out.
common-login-signed-out = Você saiu.
common-updates-fresh = { $count ->
    [one] Um título tem capítulos novos
   *[other] { $count } títulos têm capítulos novos
}
common-find = Buscar em tudo
common-find-what = Títulos, páginas e configurações
js-common-find-sources = Buscar “{ $text }” em todas as fontes
