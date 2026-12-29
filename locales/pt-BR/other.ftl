# other

## Chapters, on a title's page and in the reader

# Whole chapter numbers that no chapter has, between two that are there. $count is how many.
other-chapters-missing = { $count ->
    [one] Falta o capítulo { $first }
   *[other] Faltam os capítulos { $first } a { $last }
}

## Saved searches, under Browse

other-search-needs-name = Uma busca salva precisa de um nome
other-searches-at-most = No máximo { $most } buscas podem ser salvas

## Favourites

favourites-title = Favoritos
favourites-shown-as = Mostrar favoritos
favourites-by-category = Por categoria
favourites-together = Todos juntos
favourites-none = Nenhum favorito ainda. Marque um título com a estrela na página dele, ou escolha vários na biblioteca com Selecionar.
favourites-suwayomi-note = Os favoritos ficam guardados no Mangarove. O Suwayomi e os outros apps dele não os mostram.

## The setup walkthrough, on a first start

setup-title = Configurando o Mangarove
setup-step = Passo { $step } de { $steps }
setup-welcome = Boas-vindas ao Mangarove
setup-welcome-text = Algumas escolhas antes de começar. Cada uma já vem com uma opção escolhida, e todas podem ser alteradas depois em Configurações.
setup-device-note = Idioma e tema ficam guardados neste dispositivo, então cada celular ou computador pode ter os seus.
setup-favourites = Favoritos
setup-favourites-text = Marque com uma estrela os títulos de que você mais gosta. Eles ganham uma fileira própria em cada categoria, um filtro e uma página que os reúne de todas as categorias, com os novos capítulos primeiro. Um título continua nas suas categorias.
setup-other-sites = Detalhes de outros sites
setup-other-sites-text = A página de um título pode mostrar discussões, outros nomes e detalhes do AniList, e o capítulo mais recente e os grupos do MangaUpdates. Para encontrá-los, o Mangarove envia os nomes dos seus títulos a esses sites.
setup-ready = Pronto
setup-ready-text = É só isso. Adicione fontes em Navegar para encontrar títulos, e veja em Configurações os downloads antecipados, as mensagens sobre novos capítulos e mais.
setup-back = Voltar
setup-next = Avançar
setup-finish = Começar a ler

## Background work: a line in the menu, and pages that wait for it

work-dismiss = Ocultar esta mensagem
work-refreshing-one = Atualizando { $title }
work-refreshing = Atualizando títulos: { $done } de { $total }
work-refreshed = { $count ->
    [one] Um título atualizado
   *[other] { $count } títulos atualizados
}
work-refresh-failed = { $count ->
    [one] Um de { $total } não atualizado: { $reason }
   *[other] { $count } de { $total } não atualizados: { $reason }
}
work-refresh-failed-one = Não atualizado: { $reason }
work-refresh-failed-named = Não atualizado: { $title }. { $reason }
work-moving = Migrando { $title }
work-moving-a-title = Migrando um título
work-moved = Migrado para a nova fonte
work-move-failed = Não migrado: { $reason }
work-looking = Pedindo novas fontes aos repositórios
work-looked = A lista de fontes está em dia
work-look-failed = Os repositórios não responderam: { $reason }
work-downloading = Baixando capítulos: { $done } de { $total }
work-downloaded = Downloads concluídos
work-wait-details = Buscando detalhes e capítulos de { $source }
work-wait-chapters = Buscando os capítulos de { $source }
work-wait-note = Isso continua se você sair da página, e o menu mostra o progresso.
