# The page of a title: details, tabs, the chapter list and its tools, and what comes from AniList
# and MangaUpdates.

## Top of the page

title-back = Voltar
# The cover; it opens a larger view.
title-larger-cover = Capa maior
# The main button, with the name of the chapter, such as "Continue Chapter 12".
title-start = Começar { $chapter }
title-continue = Continuar { $chapter }
# Every chapter is read: from the last one again.
title-reread = Reler { $chapter }
title-in-library = Na biblioteca
title-remove = Remover
title-remove-question = Remover este título da sua biblioteca?
title-add = Adicionar à biblioteca
# Shown before adding a title that seems to be there already, with a list of those.
title-already-there = Parece que isto já está na sua biblioteca:
# After a title in that list: the source it is read from.
title-already-from = de { $source }
title-source-not-installed = fonte não instalada
title-compare = Comparar
title-refresh = Atualizar
title-refresh-hint = Pedir novos capítulos à fonte
title-share = Compartilhar
title-share-hint = Compartilhar ou copiar o link
title-source-gone = A fonte deste título não está mais instalada, então ele não recebe novos capítulos. Use Migrar para escolher outra.

## Tabs: About, Comments, Other

title-tabs = Mais sobre este título
title-tab-about = Sobre
title-tab-comments = Comentários
title-tab-other = Outros
# The state of the title and where it is read, such as "Ongoing on MangaDex".
title-status-on = { $status } no { $source }
title-no-tags = Nenhuma tag ainda.
title-tag-in-library = Títulos da sua biblioteca com a tag { $tag }
# A small search button after a tag.
title-tag-in-source = { $tag } nesta fonte
title-tag-in-source-hint = Procurar nesta fonte
# Unfolds the tags; $count is how many there are.
title-show-all = Mostrar todas as { $count }
title-show-fewer = Mostrar menos
# Unfold and fold a long text.
title-more = Mais
title-less = Menos
title-no-description = A fonte não fornece descrição.
title-loading = Carregando…
# $link is title-comments-off-link, a link to the settings.
title-comments-off = Notas, resenhas e tópicos do fórum podem vir do AniList. Ative isso em { $link }.
title-comments-off-link = Configurações, em Automação
title-move = Migrar para outra fonte
title-open-at-source = Abrir no site da fonte
title-new-cover = Nova capa
title-new-cover-hint = Pegar a capa que a fonte tem agora
title-categories = Categorias
title-note = Nota
title-note-hint = Uma nota sua sobre este título
title-edit-note = Editar
title-add-note = Adicionar uma nota
title-note-example = Por exemplo: parei no torneio
title-note-kept = Guardada no Suwayomi, então todos os dispositivos a mostram. A busca da biblioteca também procura nas notas.
title-cancel = Cancelar
title-save = Salvar
title-done = Pronto
# The larger cover.
title-cover-of = Capa de { $title }
# The name of the file when the cover is saved.
title-cover-file = Capa de { $title }

## Where the text comes from, such as "From AniList"

title-from = Do { $source }

## AniList: names and facts in the About tab

title-also-called = Também chamado
title-all-names = Todos os nomes
title-fewer-names = Menos nomes
# Facts at a glance, such as "Manhwa from 2018, still coming out." $kind is the kind of title from AniList.
# The first facts about a title from AniList: what kind of comic it is ($kind, such as Manhwa), its
# first year and whether it is still coming out ($status, or $status_alone when nothing comes
# before it). $shape says which of them there are: k for the kind, y for the year, s for the status.
title-facts-first = { $shape ->
    [kys] { $kind } de { $year }, { $status }
    [ky] { $kind } de { $year }
    [ks] { $kind }, { $status }
    [ys] De { $year }, { $status }
    [y] De { $year }
    [s] { $status_alone }
   *[k] { $kind }
}
title-facts-story-art = História e arte de { $names }
title-facts-story-and-art = História de { $story }, arte de { $art }
title-facts-story = História de { $names }
title-facts-art = Arte de { $names }
title-more-from-anilist = Mais do AniList
title-description = Descrição
title-tags = Tags
title-related = Títulos relacionados
title-similar = Títulos parecidos
title-search-sources = Buscar nas suas fontes
title-name-opens-search = Um nome abre uma busca nas suas fontes.

## AniList and MangaUpdates: finding the title there

title-anilist-ask = Notas, resenhas e tópicos do fórum sobre este título. Procurar envia o nome dele ao AniList.
title-find-on-anilist = Procurar no AniList
title-mu-ask = O capítulo mais recente lançado em qualquer lugar, e quais grupos traduzem este título. Procurar envia o nome dele ao MangaUpdates.
title-find-on-mu = Procurar no MangaUpdates
# $name is the name that was looked for.
title-anilist-none = O AniList não conhece nenhum título chamado { $name }.
title-mu-none = O MangaUpdates não conhece nenhum título chamado { $name }.
title-which = Qual destes é?
# After a title found on AniList: how many chapters it has.
title-candidate-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# After a title found: other names it has.
title-candidate-also = também { $names }
# A title found on MangaUpdates: its kind, such as Manhwa, and the year.
title-mu-kind-year = { $kind } de { $year }
title-this-one = Este
title-another-name = Outro nome para procurar
title-another-name-mu = Outro nome para procurar no MangaUpdates
title-look-for-name = Procurar este nome
title-not-on-anilist = Não está no AniList
title-not-on-mu = Não está no MangaUpdates
title-open-on-anilist = Abrir no AniList
title-open-on-mu = Abrir no MangaUpdates
title-not-this = Não é este título?
title-marked-not-on-anilist = Marcado como fora do AniList.
title-marked-not-on-mu = Marcado como fora do MangaUpdates.
title-look-again = Procurar de novo
title-anilist-down = O AniList não respondeu. O resto do Mangarove funciona normalmente; tente de novo mais tarde.
title-mu-down = O MangaUpdates não respondeu. O resto do Mangarove funciona normalmente; tente de novo mais tarde.
title-try-again = Tentar de novo

## AniList: the Comments tab

# $score is the score with a % sign.
title-average-score = Nota média: { $score }
title-readers = { $count ->
    [one] { $count } leitor
   *[other] { $count } leitores
}
title-reviews = Resenhas
title-review = { $score }/100 por { $user }
title-review-helpful = { $score }/100 por { $user }, { $helpful } de { $rated } acharam útil
title-forum = Fórum
# A forum thread: replies, and when the last one was written (title-ago-...).
title-thread = { $replies ->
    [one] { $replies } resposta, a última { $when }
   *[other] { $replies } respostas, a última { $when }
}
title-ago-today = hoje
title-ago-yesterday = ontem
title-ago-days = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}
title-ago-months = { $count ->
    [one] há { $count } mês
   *[other] há { $count } meses
}
title-no-discussion = Nenhuma resenha ou tópico ainda.

## MangaUpdates: the newest chapter out anywhere

# $number is the chapter number.
title-mu-newest = Capítulo mais recente lançado: { $number }.
title-mu-newest-complete = Capítulo mais recente lançado: { $number }, completo.
# $behind is title-mu-behind-by; $newest is the newest chapter the source has.
title-mu-behind = { $behind }, no { $newest }.
title-mu-behind-by = { $count ->
    [one] Sua fonte está { $count } capítulo atrás
   *[other] Sua fonte está { $count } capítulos atrás
}
title-mu-has-it = Sua fonte já tem.
title-mu-no-number = O MangaUpdates ainda não conhece nenhum número de capítulo.
# $groups is the list of groups.
title-mu-translated-by = Traduzido por { $groups }
# A group that no longer translates the title.
title-mu-group-gone = { $name } (não mais)
title-mu-releases = Lançamentos recentes
title-mu-release = Capítulo { $chapter }
title-mu-release-by = Capítulo { $chapter } por { $groups }

## A chapter with no web page

title-not-on-web = Fora da web
title-no-web-page = Nenhuma página web para este capítulo
title-no-web-address = A fonte dele não fornece um endereço na web.
title-back-to-chapter = Voltar ao capítulo

## The chapter list

title-chapter-count = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# After the number of chapters, when filters leave some out.
title-chapters-shown = { $count ->
    [one] { $count } exibido
   *[other] { $count } exibidos
}
title-newest-first = Mais recentes primeiro
title-oldest-first = Mais antigos primeiro
title-groups = Grupos
title-groups-hint = Escolher e ordenar os grupos que traduzem este título
title-next-5 = Próximos 5
title-next-5-hint = Baixar os próximos 5 capítulos não lidos
title-all-unread = Todos os não lidos
title-all-unread-hint = Baixar todos os capítulos não lidos
title-no-chapters = A fonte não retornou nenhum capítulo. Use Atualizar para pedir de novo.
# Followed by a button to the groups.
title-hidden-groups = { $count ->
    [one] { $count } capítulo de grupos ocultos não listado.
   *[other] { $count } capítulos de grupos ocultos não listados.
}
# A chapter from several groups is listed once.
title-copies-left-out = { $count ->
    [one] { $count } cópia de outro grupo não listada.
   *[other] { $count } cópias de outros grupos não listadas.
}
# Notes between chapters: short texts a group puts out between two chapters.
title-notes-left-out = { $count ->
    [one] { $count } aviso entre capítulos ignorado.
   *[other] { $count } avisos entre capítulos ignorados.
}
title-show-notes = Mostrar
title-keep-notes = Sempre listar aqui
title-notes-kept = Os avisos entre capítulos são sempre listados para este título.
title-leave-notes-out = Ignorar conforme configurado
title-all-read = Você leu todos os capítulos.
title-none-match = Nenhum capítulo corresponde a esses filtros.
# Where a chapter is missing.
title-look-elsewhere = Procurar em outras fontes

## Order and filters of the chapter list

title-order = Ordem
title-order-by = Ordenar por
title-by-source = Pela ordem da fonte
title-by-number = Por número
title-by-date = Por data de envio
# A filter is off, on (only these), or reversed (these left out).
title-filter-unread = Não lidos
title-filter-bookmarked = Com marcador
title-filter-downloaded = Baixados
title-filter-device = Neste dispositivo
title-select = Selecionar
title-select-hint = Escolha vários capítulos para alterar de uma vez
title-where-stopped = Onde parei
title-where-stopped-hint = Rolar até o próximo capítulo a ler
# Short for chapter, in the field for a chapter number.
title-chapter-short = Cap.
title-go-to-number = Ir para o número do capítulo
title-go-to = Ir para o capítulo

## A chapter in the list

title-stopped-at-page = Parou na página { $page }
title-bookmarked = Com marcador
title-on-device = Neste dispositivo
title-on-server = No servidor
# A button that marks the chapter read or unread.
title-read-chapter = Lido: { $chapter }
title-read-or-unread = Lido ou não lido
title-more-for = Mais para { $chapter }

## Choosing several chapters

title-selected = Capítulos selecionados
title-all-shown = Todos exibidos
title-all-shown-hint = Selecionar todos os capítulos exibidos
title-read = Lido
title-mark-read = Marcar como lido
title-unread = Não lido
title-mark-unread = Marcar como não lido
title-bookmark = Marcador
title-unbookmark = Tirar marcador
title-remove-bookmarks = Remover marcadores
title-download = Baixar
title-download-to-server = Baixar no servidor
title-keep-here = Manter aqui
title-keep-on-device = Manter neste dispositivo
title-delete = Excluir
title-delete-from-server = Excluir do servidor

## The groups of a title

title-groups-about = Quando um capítulo vem de vários grupos, a leitura continua com o grupo lido por último. Se ele não tiver uma cópia, é escolhido o primeiro grupo desta lista. Grupos ocultos ficam fora da lista, da leitura e das contagens.
# Chapters with no group named by the source.
title-no-group = Grupo sem nome
title-group-up = Mover { $group } para cima
title-group-down = Mover { $group } para baixo
title-reset = Redefinir

## The menu of a chapter

title-chapter = Capítulo
title-remove-bookmark = Remover marcador
title-keep-next-5 = Manter este e os próximos 4 neste dispositivo
title-drop-from-device = Remover deste dispositivo
title-read-before = Marcar todos os capítulos anteriores como lidos

## In scripts

js-title-show-notes = Mostrar
js-title-hide-notes = Ocultar
js-title-failed = Não funcionou. Tente de novo.
js-title-added = Adicionado à biblioteca.
js-title-removed = Removido da biblioteca.
# Told to screen readers after a change to a chapter; $name is the chapter or a number of chapters (js-title-chapter-count).
js-title-done-read = Marcado como lido: { $name }
js-title-done-unread = Marcado como não lido: { $name }
js-title-done-bookmark = Marcador adicionado: { $name }
js-title-done-unbookmark = Marcador removido: { $name }
js-title-done-delete = Excluído do servidor: { $name }
js-title-done-download = Na fila de download: { $name }
js-title-marked-read = { $n ->
    [one] { $n } capítulo marcado como lido
   *[other] { $n } capítulos marcados como lidos
}
js-title-no-such-chapter = Esse capítulo não existe aqui.
# How many chapters are chosen.
js-title-chapter-count = { $n ->
    [one] { $n } capítulo
   *[other] { $n } capítulos
}
js-title-delete-question = { $n ->
    [one] Excluir { $n } capítulo do servidor?
   *[other] Excluir { $n } capítulos do servidor?
}
js-title-delete = Excluir
js-title-download-question = { $n ->
    [one] Baixar { $n } capítulo no servidor?
   *[other] Baixar { $n } capítulos no servidor?
}
js-title-download = Baixar
js-title-edit-note = Editar
js-title-add-note = Adicionar uma nota
js-title-note-saved = Nota salva
js-title-note-removed = Nota removida
js-title-link-copied = Link copiado
js-title-copy-link = Copie o link:
js-title-done = Pronto
js-title-new-cover = A capa foi atualizada
js-title-discussion-failed = A discussão não carregou.
js-title-mu-failed = As informações do MangaUpdates não carregaram.
# Trackers such as AniList: marking chapters read to match the progress kept there.
js-title-mark-them-read = Marcar como lidos
js-title-unlink-question = Desvincular este título do { $name }? O progresso não será mais enviado para lá.
js-title-unlink = Desvincular
js-title-remove-there-question = Também remover da sua lista no { $name }?
js-title-remove-there = Remover lá também
js-title-keep-there = Manter lá

## Favourites

title-favourite = Favorito
title-favourite-hint = Marcar ou desmarcar este título como favorito. Ele continua nas suas categorias.
