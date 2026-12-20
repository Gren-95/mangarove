# The reader: the bars, the chapter drawer, the page dialog, keys, and why a chapter does not open.

## The bars at the top and bottom

reader-back = Voltar
reader-chapters = Capítulos
reader-auto = Rolagem automática
# Tooltip; (s) is the key for it.
reader-auto-key = Rolagem automática (s)
reader-bookmark = Adicionar marcador a este capítulo
# Tooltip of the bookmark button.
reader-bookmark-short = Adicionar marcador
reader-keep = Manter neste dispositivo
reader-full = Tela cheia
# Tooltip; (f) is the key for it.
reader-full-key = Tela cheia (f)
reader-settings = Configurações
reader-previous = Capítulo anterior
reader-next = Próximo capítulo
# Name of the page count in the bottom bar, which opens the chapters.
reader-count = Capítulos e páginas
# Tooltip of the page count; (c) is the key for it.
reader-count-key = Capítulos (c)

## At the end of the last chapter

reader-end-finished = Você terminou este título.
reader-end-latest = Esse foi o capítulo mais recente.

## Pages and chapters that did not load

reader-failed-page = Página que não carregou
reader-try-again = Tentar de novo
reader-try-all-again = Tentar todas de novo
reader-stuck = O próximo capítulo não carregou.

## Scrolling by itself: the small bar that stays while it scrolls

reader-auto-bar = Rolando automaticamente
reader-auto-stop = Parar a rolagem
# Tooltips; the key is in brackets.
reader-auto-stop-key = Parar (s)
reader-slower = Mais devagar
reader-slower-key = Mais devagar (-)
reader-faster = Mais rápido
reader-faster-key = Mais rápido (+)

## Hints, shown the first time the reader opens on a device

reader-hints-title = Lendo aqui
reader-hint-bars = Toque na página para mostrar ou ocultar as barras.
reader-hint-count = Toque no contador de páginas para ver os capítulos.
reader-hint-gear = A engrenagem tem as configurações e a opção de manter capítulos neste dispositivo.
reader-hints-done = Entendi

## The chapter drawer and the page dialog

# Tooltip of the Page button in the chapter drawer; (g) is the key for it.
reader-page-key = Ir para uma página, salvá-la ou compartilhá-la (g)
reader-page = Página
reader-close = Fechar
reader-go-to-page = Ir para a página
reader-go = Ir
reader-save-page = Salvar esta página
reader-share-page = Compartilhar esta página
reader-page-error = Não foi possível buscar a página. Tente de novo.

## Keyboard shortcuts, the list opened with ?

reader-keys = Atalhos de teclado
reader-key-next = Próximo capítulo
reader-key-previous = Capítulo anterior
reader-key-turn = No modo páginas: virar a página
reader-key-down = Rolar para baixo
reader-key-zoom = Aumentar zoom, diminuir, voltar
reader-key-auto = Rolagem automática, ou parar
reader-key-speed = Na rolagem automática: mais rápido, mais devagar
reader-key-chapters = Capítulos
reader-key-page = Ir para uma página
reader-key-full = Tela cheia
reader-key-bookmark = Adicionar marcador ao capítulo
reader-key-back = Voltar ao título
reader-key-list = Esta lista
reader-zoom-note = Dê zoom também com dois dedos, um toque duplo, ou Ctrl e a roda do mouse.

## A chapter in the reader

# A chapter whose scanlation group has no name.
reader-no-group = Grupo sem nome
# Before the names of other groups that have this chapter too, each a link.
reader-also-from = Também de
# Description of a page picture for screen readers.
reader-page-alt = Página { $page } de { $total }
# Before going on to the next chapter, when chapters between are missing.
reader-gap-one = O capítulo { $first } está faltando nesta fonte.
reader-gap-many = Os capítulos { $first } a { $last } estão faltando nesta fonte.
reader-other-sources = Procurar em outras fontes

## A chapter that did not open

reader-source-said = A fonte disse: { $cause }
reader-update-offer = Há uma atualização disponível para esta fonte. Ela costuma resolver isso.
reader-update = Atualizar
reader-refresh = Atualizar a lista de capítulos
reader-open-title = Abrir o título
reader-move = Migrar para outra fonte
# Back to the title's page.
reader-title = Título
reader-library = Ir para a biblioteca
reader-skip = Pular para o capítulo seguinte
reader-refresh-on-title = Atualizar a lista de capítulos na página do título

## Texts the reader's script fills in

js-reader-page-retrying = A página { $n } não carregou. Tentando de novo…
js-reader-page-failed = A página { $n } não carregou
js-reader-page-loading = Carregando a página { $n }…
js-reader-not-on-device = O próximo capítulo não está neste dispositivo.
# Spoken name of the page count: $shown is what it shows, such as "3 / 20".
js-reader-count-one = { $shown }: página { $page } de { $total }, capítulos
js-reader-count-pair = { $shown }: páginas { $first } e { $second } de { $total }, capítulos
js-reader-bookmarked = Marcador adicionado
js-reader-bookmark-removed = Marcador removido
js-reader-failed = Não funcionou. Tente de novo.
# Scrolling speed, in screens a minute.
js-reader-speed = { $n }/min
# In the chapter drawer, under the title.
js-reader-drawer-where = { $name }, página { $page } de { $total }
js-reader-go-to-page = Ir para a página (1 a { $total })
