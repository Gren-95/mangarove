# The library: titles by category, search, filters, tags and choosing several titles.

## The tools above the covers

# Heading when no category is chosen.
library-title = Biblioteca
# In the search field; English keeps "titles" for every number.
library-search = { $count ->
    [one] Buscar em { $count } título
   *[other] Buscar em { $count } títulos
}
library-search-label = Buscar títulos
# Button on phones that opens the filters, and the name of the row of filters.
# The first category chip: titles of every category.
library-all = Todos
library-categories = Categorias
library-edit-categories = Editar categorias
library-select = Selecionar
library-select-hint = Escolha vários títulos para alterar de uma vez
library-favourites = Favoritos
library-other-titles = Outros títulos
library-favourite = Favoritar
library-favourite-hint = Marcar todos os títulos selecionados como favoritos
library-unfavourite = Tirar dos favoritos
library-unfavourite-hint = Tirar a marca de favorito de todos os títulos selecionados
library-unread = Não lidos
library-not-started = Não iniciados
library-downloaded = Baixados
# Name of the filter menu of publishing status.
library-status = Status
# Name of the filter menu of sources.
library-source = Fonte
library-tags = Tags
library-sort-by = Ordenar por
library-sort-recent = Lido por último
library-sort-unread = Mais não lidos
library-sort-added = Adicionados
library-sort-title = Título

## The covers

library-duplicates = { $count ->
    [one] Um título pode estar duas vezes na sua biblioteca
   *[other] { $count } títulos podem estar duas vezes na sua biblioteca
}
# Under a cover: chapters downloaded to the server.
library-download-count = { $count ->
    [one] { $count } baixado
   *[other] { $count } baixados
}
library-tags-hint = Toque uma vez para títulos com uma tag, de novo para títulos sem ela.

## Choosing several titles: the bar at the bottom and its dialogs

library-selected = Títulos selecionados
library-select-all = Selecionar todos os títulos exibidos
library-all-shown = Todos exibidos
library-mark-read-hint = Marcar todos os capítulos como lidos
library-mark-read = Lido
library-mark-unread-hint = Marcar todos os capítulos como não lidos
library-mark-unread = Não lido
library-download-hint = Baixar capítulos não lidos
library-download = Baixar
library-delete-downloads-hint = Excluir capítulos baixados
library-delete-downloads = Excluir downloads
library-refresh-hint = Pedir novos capítulos às fontes
library-refresh = Atualizar
library-move-hint = Migrar para outras fontes
library-move = Migrar
library-compare-hint = Comparar de dois a seis títulos lado a lado
library-compare = Comparar
library-remove-hint = Remover da biblioteca
library-remove = Remover
library-done = Pronto
library-categories-hint = Para cada título selecionado. Uma caixa meio marcada: só alguns a têm.
library-download-text = Os próximos capítulos não lidos de cada título selecionado.
library-next-5 = Próximos 5
library-next-10 = Próximos 10
library-all-unread = Todos os não lidos

## An empty library, and searches that find nothing

library-empty = Sua biblioteca está vazia
library-empty-text = Encontre títulos nas suas fontes e adicione-os, ou recupere uma biblioteca que você tinha.
library-find = Encontrar títulos em Navegar
library-restore = Já tinha uma biblioteca? Restaure um backup do Suwayomi na própria página do Suwayomi, em Configurações, Backup.
library-none-filtered = Nenhum título corresponde a esses filtros.
library-none = Nenhum título corresponde. Tente menos palavras ou outra categoria.

## Publishing status of a title, from its source

status-ongoing = Em andamento
status-completed = Completo
status-hiatus = Em hiato
status-cancelled = Cancelado
status-licensed = Licenciado
status-unknown = Status desconhecido

## The chapter list of a title: its order and filters (src/chapters.rs)

library-chapters-unread = Não lidos
library-chapters-bookmarked = Com marcador
library-chapters-downloaded = Baixados
library-chapters-device = Neste dispositivo
library-chapters-by-source = Ordem da fonte
library-chapters-by-number = Número
library-chapters-by-date = Data de envio

## Texts the library's script fills in

js-library-selected = Selecionados: { $n }
js-library-undo = Desfazer
js-library-undo-failed = Não foi possível desfazer.
js-library-failed = Não funcionou. Tente de novo.
# Some of the chosen titles could not be changed; $reason is why, as the server says it.
js-library-not-changed = { $count ->
    [one] { $count } título não pôde ser alterado: { $reason }
   *[other] { $count } títulos não puderam ser alterados: { $reason }
}
js-library-not-refreshed = { $count ->
    [one] { $count } título não pôde ser atualizado: { $reason }
   *[other] { $count } títulos não puderam ser atualizados: { $reason }
}
js-library-not-removed = { $count ->
    [one] { $count } título não pôde ser removido: { $reason }
   *[other] { $count } títulos não puderam ser removidos: { $reason }
}
js-library-not-queued = { $count ->
    [one] { $count } título não pôde ser colocado na fila: { $reason }
   *[other] { $count } títulos não puderam ser colocados na fila: { $reason }
}
js-library-mark-read-question = { $count ->
    [one] Marcar todos os capítulos de { $count } título como lidos?
   *[other] Marcar todos os capítulos de { $count } títulos como lidos?
}
js-library-mark-read = Marcar como lido
js-library-mark-unread-question = { $count ->
    [one] Marcar todos os capítulos de { $count } título como não lidos?
   *[other] Marcar todos os capítulos de { $count } títulos como não lidos?
}
js-library-mark-unread = Marcar como não lido
js-library-delete-question = { $count ->
    [one] Excluir do servidor os capítulos baixados de { $count } título?
   *[other] Excluir do servidor os capítulos baixados de { $count } títulos?
}
js-library-delete = Excluir
js-library-compare-count = Escolha de dois a seis títulos para comparar.
js-library-refreshing = { $count ->
    [one] Atualizando um título em segundo plano. O menu mostra o progresso.
   *[other] Atualizando { $count } títulos em segundo plano. O menu mostra o progresso.
}
js-library-removed = { $count ->
    [one] { $count } título removido da biblioteca.
   *[other] { $count } títulos removidos da biblioteca.
}
# $name is the category.
js-library-added-to = { $count ->
    [one] { $count } título adicionado a { $name }.
   *[other] { $count } títulos adicionados a { $name }.
}
js-library-removed-from = { $count ->
    [one] { $count } título removido de { $name }.
   *[other] { $count } títulos removidos de { $name }.
}
js-library-downloading = { $count ->
    [one] Baixando para { $count } título. Veja em Downloads.
   *[other] Baixando para { $count } títulos. Veja em Downloads.
}
library-continue-reading = Continuar lendo
library-resume-unread = { $count ->
    [one] Um capítulo não lido
   *[other] { $count } capítulos não lidos
}

## Finished titles: complete, and read to the end

# The name of the category made for them. $shelf below is its name.
finished-shelf = Terminados
finished-title = Títulos terminados
finished-count = { $count ->
    [one] { $count } título terminado pode ir para { $shelf }
   *[other] { $count } títulos terminados podem ir para { $shelf }
}
finished-explain = Você leu todos até o fim, e eles estão completos. Eles saem das categorias em que estão agora.
finished-why = Você leu tudo, e o título está completo.
# A hint on the button that moves one title.
finished-leaves = Ele sai das categorias em que está agora
finished-move = Mover para { $shelf }
finished-moved = Movido para { $shelf }.
finished-stay = Deixar aqui
finished-stay-all = Deixar todos onde estão
