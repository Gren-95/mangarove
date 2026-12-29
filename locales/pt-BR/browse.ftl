# Browse: searching sources, adding and managing them, and moving titles to other sources.
# Source names, titles and the names of filters come from the sources and are not translated here.

## Browse, the list of sources

browse-title = Navegar
# The label of the search buttons, for screen readers.
browse-search = Buscar
browse-back = Voltar
# The button that opens the page of installed sources.
browse-manage = Gerenciar fontes
browse-manage-hint = Adicionar fontes, ativá-las e desativá-las, alterar as configurações delas ou removê-las
browse-search-all = Buscar em todas as fontes
# The button on Browse, and the page it opens: a row of covers for each source.
browse-latest-titles = Títulos recentes
browse-latest-hint = O que suas fontes adicionaram ou atualizaram por último
browse-latest-none = Nenhuma das suas fontes lista os títulos recentes, ou nenhuma responde agora.
# A switch: leaves out sources whose titles are all for adults.
browse-hide-mature = Ocultar adultas
browse-hide-mature-hint = Deixar de fora fontes só para adultos
browse-hide-source = Deixar { $source } fora dos Títulos recentes
browse-saved = Buscas salvas
browse-no-sources = Nenhuma fonte ainda
browse-no-sources-text = Fontes são os sites de onde vêm os títulos. Cada uma vem em uma extensão, e as extensões vêm de um repositório.
# In bold, before browse-not-answering-sentence.
browse-not-answering = { $count ->
    [one] { $count } fonte não responde
   *[other] { $count } fontes não respondem
}
# $failing is browse-not-answering, in bold.
browse-not-answering-sentence = { $failing }.
browse-asked-note = De tempos em tempos, cada uma é consultada para ver se ainda responde.
browse-only-answering = Só as que respondem
browse-checking = Verificando…
browse-check-now = Verificar agora
# While a search through every source runs; the page counts up as they answer.
browse-searching = Buscando em { $count } fontes

## Source updates, at the top of Browse

browse-up-to-date = As fontes estão atualizadas.
browse-updates = { $count ->
    [one] { $count } atualização de fonte
   *[other] { $count } atualizações de fontes
}
# $when is a date and time, such as 1 Dec, 14:05.
browse-looked = Verificado em { $when }.
browse-not-looked = Nenhuma busca por atualizações desde que o Mangarove iniciou.
browse-look-hint = Perguntar às lojas de extensões por novas versões
browse-look-now = Verificar agora
browse-update-all = Atualizar todas
# The state of one source update.
browse-update-waiting = Na fila
browse-update-running = Atualizando…
browse-update-failed = Falhou
browse-try-again = Tentar de novo
browse-update-available = Atualização disponível
# Shown when an update waited too long for Suwayomi.
browse-update-busy = O Suwayomi ficou ocupado com esta fonte; tente de novo mais tarde
browse-obsolete = { $count ->
    [one] { $count } extensão não recebe mais atualizações
   *[other] { $count } extensões não recebem mais atualizações
}
browse-obsolete-text = Quando os sites delas mudarem, elas param de funcionar de vez. Migre os títulos delas para outra fonte.
browse-move-all = Migrar todos
browse-move = Migrar
browse-obsolete-unused = Nenhum título da sua biblioteca a usa.

## Results of a search

# For screen readers: the switch between exact matches and all results.
browse-matches = Correspondências
browse-exact = Correspondências exatas
browse-all-results = Todos os resultados
browse-in-library = Na sua biblioteca
browse-show = Mostrar
browse-show-all = Todos
browse-show-owned = Na biblioteca
browse-show-not-owned = Fora da biblioteca
browse-elsewhere = Na sua biblioteca por outra fonte
browse-hide = Ocultar ao navegar
browse-hide-title = Ocultar { $title } ao navegar
browse-hide-dupes = Ocultar duplicados
browse-hide-dupes-hint = Deixar de fora títulos que você já tem de outra fonte
browse-show-hidden = Mostrar ocultos
# Under a title found under another of its names.
browse-other-name = Outro nome, segundo o AniList
browse-saved-remove = Remover a busca salva { $name }
browse-remove = Remover

## One source

browse-check = Verificar
browse-check-hint = Perguntar agora a esta fonte se ela responde
browse-move-source = Migrar todos os títulos
browse-move-source-hint = Migrar todos os títulos da sua biblioteca desta fonte para outras
# For screen readers: the tabs Popular and Latest.
browse-lists = Listas
browse-popular = Populares
browse-latest = Recentes
browse-search-source = Buscar em { $source }
browse-filters = Filtros
browse-filters-count = Filtros ({ $count })
browse-save-search = Salvar busca
browse-save-search-hint = Guardar esta busca e os filtros dela com um nome, para todos os dispositivos
# $filters are the names of the filters, as the source calls them.
browse-lost = Esta fonte não tem mais alguns filtros da busca salva, então eles foram deixados de fora: { $filters }.
browse-asking = Pedindo títulos a { $source }
browse-no-exact-page = Nenhuma correspondência exata nesta página. { $count } resultados menos exatos estão em Todos os resultados.
browse-nothing = Nada encontrado. Tente menos palavras.
browse-nothing-here = Esta fonte não tem nada para mostrar aqui.
# For screen readers: the links to other pages of results.
browse-pages = Páginas
browse-previous = Anterior
browse-more = Mais títulos
browse-next = Próxima
browse-loading = Carregando
browse-clear = Limpar
browse-show-results = Mostrar resultados

## Sources: installed extensions, adding them, and repositories

sources-title = Fontes
sources-tab-installed = Instaladas
sources-add = Adicionar fontes
sources-repos = Repositórios
sources-browse = Navegar
sources-settings = Configurações
sources-remove = Remover
sources-cancel = Cancelar
sources-no-extensions = Nenhuma extensão instalada ainda. As fontes vêm em extensões.
sources-installed-text = Cada extensão contém uma fonte ou mais. Uma fonte desativada continua instalada, mas sai de Navegar.
sources-titles = { $count ->
    [0] Nenhum título na sua biblioteca
    [one] { $count } título na sua biblioteca
   *[other] { $count } títulos na sua biblioteca
}
# $repo is the name or address of a repository.
sources-from = De { $repo }
sources-obsolete = Não recebe mais atualizações
# Opens the list of sources of one extension.
sources-own = { $count ->
    [one] A fonte dela
   *[other] { $count } fontes
}
sources-switch-on = Ativar { $source }
# Before removing an extension that titles use. $titles is sources-titles-short, in bold.
sources-titles-short = { $count ->
    [0] Nenhum título
    [one] { $count } título
   *[other] { $count } títulos
}
sources-remove-warning = { $titles } da sua biblioteca usam { $extension }. Sem ela, não recebem novos capítulos, e os capítulos não baixados não abrem. Migre-os para outra fonte primeiro.
sources-move-first = Migrar primeiro
sources-remove-anyway = Remover mesmo assim
sources-in-use = { $count ->
    [one] { $count } título da sua biblioteca a usa. Migre-o primeiro, ou remova-a mesmo assim.
   *[other] { $count } títulos da sua biblioteca a usam. Migre-os primeiro, ou remova-a mesmo assim.
}
sources-remove-failed = Não foi removida. O Suwayomi disse: { $cause }
sources-failed = Não funcionou. O Suwayomi disse: { $cause }

## Adding sources

sources-need-repo = É preciso um repositório primeiro
sources-need-repo-text = As fontes vêm em extensões, e as extensões vêm de repositórios: listas mantidas por outras pessoas. Adicione um, e o que ele oferece aparece aqui.
sources-add-repo = Adicionar um repositório
sources-search = Buscar extensões
sources-language = Idioma
sources-languages-in-use = Idiomas que você usa
# $languages are the names of the languages, such as English, French.
sources-languages-in-use-list = Idiomas que você usa ({ $languages })
sources-all-languages = Todos os idiomas
sources-found = { $count ->
    [one] { $count } extensão
   *[other] { $count } extensões
}
sources-found-left-out = { $count ->
    [one] { $count } extensão
   *[other] { $count } extensões
}. { $left } com aviso de conteúdo deixadas de fora.
sources-hide-warned = Ocultar avisos de conteúdo
# $cause is the error, as Suwayomi gives it, or sources-look-timeout.
sources-look-failed = Os repositórios não responderam agora, então esta lista pode estar desatualizada. { $cause }
sources-look-timeout = sem resposta em 30 segundos
sources-nothing-offered = Os repositórios ainda não oferecem nada. Verifique de novo mais tarde, ou confira os endereços deles em Repositórios.
sources-nothing-fits = Nada corresponde. Tente menos palavras, ou Todos os idiomas.
sources-page = Página { $page } de { $pages }
sources-warning = Aviso de conteúdo
sources-warning-adults = Os títulos dela são só para adultos
sources-warning-some-adults = Alguns dos títulos dela são só para adultos
# That an extension is installed.
sources-installed = Instalada
sources-install = Instalar
sources-install-failed = Não foi instalada. O Suwayomi disse: { $cause }
# Shown after sources-install-failed, when Suwayomi says nothing went wrong but the extension is not there.
sources-install-missing = O Suwayomi não a instalou. O repositório dela pode não tê-la mais: procure novas versões e tente de novo.
sources-install-unread = Foi instalada, mas as fontes dela não puderam ser lidas: { $cause }
sources-languages-question = Instalada. Ela tem fontes em { $count } idiomas. Quais você quer?
sources-languages-others = As outras continuam instaladas, mas desativadas. Você pode mudar isso depois em Instaladas.
sources-switch-on-chosen = Ativar
sources-browse-popular = Ver populares
sources-open = Abrir
sources-choose-language = Escolha pelo menos um idioma.

## The settings of one source

sources-settings-text = Configurações desta fonte, guardadas no Suwayomi. Cada alteração é salva na hora.
sources-no-settings = Esta fonte não tem configurações.
sources-not-saved = Não salvo. O Suwayomi disse: { $cause }

## Repositories

sources-repo-warning = As fontes vêm em extensões, e as extensões vêm de repositórios. Uma extensão é código escrito por outras pessoas, e roda no servidor, onde está o Suwayomi. Só adicione um repositório em que você confia.
sources-repo-no-suggestions = O Mangarove não sugere nenhum. O endereço de um repositório geralmente termina em index.min.json.
sources-repo-before = Antes de adicionar um
sources-repo-used = { $count ->
    [0] Nenhuma das suas extensões vem dele
    [one] { $count } das suas extensões vem dele
   *[other] { $count } das suas extensões vêm dele
}
sources-repo-remove-hint = Remover este repositório
sources-repo-what = O que é um repositório?
sources-repo-add-label = Adicionar um repositório pelo endereço
sources-repo-add = Adicionar
sources-repo-understood = Entendo que extensões são código de outras pessoas, que roda no servidor.
sources-repo-not-address = Isso não é um endereço da web. O endereço de um repositório começa com https://
sources-repo-added-already = Esse repositório já foi adicionado.
sources-repo-unreadable = O Suwayomi não conseguiu ler um repositório nesse endereço. Ele disse: { $cause }

## Names of the languages of extensions

sources-lang-many = Vários idiomas
sources-lang-en = Inglês
sources-lang-es = Espanhol
sources-lang-es-419 = Espanhol (América Latina)
sources-lang-fr = Francês
sources-lang-de = Alemão
sources-lang-it = Italiano
sources-lang-pt = Português
sources-lang-pt-br = Português (Brasil)
sources-lang-ru = Russo
sources-lang-uk = Ucraniano
sources-lang-pl = Polonês
sources-lang-tr = Turco
sources-lang-ar = Árabe
sources-lang-ja = Japonês
sources-lang-ko = Coreano
sources-lang-zh = Chinês
sources-lang-zh-hans = Chinês (simplificado)
sources-lang-zh-hant = Chinês (tradicional)
sources-lang-id = Indonésio
sources-lang-vi = Vietnamita
sources-lang-th = Tailandês

## Moving one title to another source

moving-title = Migrar para outra fonte
# $title is the title being moved.
moving-heading = Migrar { $title }
moving-text = Escolha o mesmo título em outra fonte. Capítulos lidos, marcadores e categorias vão junto.
moving-look-for = Título a procurar
# $names are other names of the title, from AniList.
moving-other-names = Quando este nome não encontra nada, também procura por { $names }.
moving-to-itself = Um título não pode ser migrado para ele mesmo
moving-no-chapters-short = A nova fonte não tem capítulos
moving-confirm = Migrar este título?
# Above the old and the new title.
moving-from = De
moving-to = Para
moving-not-installed = Fonte não instalada
moving-chapters = { $count } capítulos
moving-plan-read = Capítulos a marcar como lidos: { $count }. Lidos na fonte antiga: { $read }.
moving-plan-started = Capítulos iniciados que mantêm a página: { $count }.
moving-plan-bookmarks = Marcadores que vão junto: { $count }.
moving-plan-leaves = O título antigo sai da sua biblioteca. Os capítulos já baixados dele continuam no servidor.
moving-no-chapters = A nova fonte não tem capítulos para este título, então ele não pode ser migrado para lá.
moving-use-in-list = Usar este na lista de migração
moving-move = Migrar título

## Moving many titles at once

moving-many-title = Migrar títulos
moving-many-heading = { $count ->
    [one] Migrar { $count } título para outras fontes
   *[other] Migrar { $count } títulos para outras fontes
}
moving-many-none = Nenhum título para migrar.
# $titles are the first five titles.
moving-titles-and-more = { $titles } e mais { $count }
moving-sources-order = Procurar nestas fontes, nesta ordem
moving-sources-order-text = Cada título é procurado na primeira fonte; se não estiver lá, na seguinte. Nada é migrado antes de você aceitar.
moving-source-up = Mover { $source } para cima
moving-source-down = Mover { $source } para baixo
moving-look = Procurar
moving-list-title = Migrando títulos
moving-list-empty = Nada está sendo migrado. Escolha títulos na biblioteca e selecione Migrar.
moving-list-count = { $count ->
    [one] { $count } título.
   *[other] { $count } títulos.
}
moving-list-looking = Procurando mais { $count }.
moving-list-summary = Migrados: { $moved }, a conferir: { $check }, não encontrados: { $missing }, com falha: { $failed }, pulados: { $skipped }.
moving-accept-sure = Aceitar { $count } correspondências exatas que mantêm todos os capítulos
moving-clear = Limpar a lista
# Under a title being moved: its source, how many chapters it has, and how many are read.
moving-item = { $source }, { $chapters } capítulos, lidos: { $read }
moving-looking = Procurando…
moving-did-not-move = Não migrado: { $why }
moving-skipped = Pulado
# The match found for a title: its source and how many chapters it has.
moving-candidate = { $source }, { $chapters } capítulos
moving-candidate-author = { $source }, { $chapters } capítulos, { $author }
moving-similar = Um nome parecido
moving-missing = { $count } capítulos faltando
moving-other-matches = { $count ->
    [one] { $count } outra correspondência
   *[other] { $count } outras correspondências
}
moving-moving = Migrando…
moving-moved = Migrado
moving-no-match = Sem correspondência
moving-accept = Aceitar
moving-choose-another = Escolher outro
moving-by-hand = Procurar manualmente
moving-skip = Pular
# Why a title was not found. $errors are the sources that failed, with their errors.
moving-not-found = Não encontrado. { $errors }
moving-not-in-sources = Nenhum título com este nome nas fontes escolhidas
moving-gone = O título sumiu do Suwayomi
moving-source-no-answer = { $source }: sem resposta

## Texts for scripts

js-browse-failed = Não funcionou. Tente de novo.
js-browse-loading = Carregando mais títulos
js-browse-the-end = Não há mais títulos
js-browse-hidden = Oculto ao navegar. Ainda aparece ao migrar um título.
js-browse-source-hidden = Fora dos Títulos recentes. Mostrar os ocultos traz de volta.
js-browse-searched = Buscado em { $done } de { $total } fontes
js-browse-found-in = Encontrado em { $count } de { $total } fontes
js-browse-no-exact = Nenhuma correspondência exata
js-browse-nothing = Nada encontrado. Tente menos palavras.
# After a search through every source, joined to the texts above by a full stop.
js-browse-looser = { $count ->
    [one] { $count } resultado menos exato está em Todos os resultados
   *[other] { $count } resultados menos exatos estão em Todos os resultados
}
js-browse-no-answer = { $count ->
    [one] { $count } não respondeu
   *[other] { $count } não responderam
}
js-browse-no-filters = Esta fonte não tem filtros.
js-browse-filters-failed = Os filtros não carregaram. Feche isto e tente de novo.
js-browse-checking = Verificando…
js-browse-save-as = Salvar esta busca como:
js-browse-save = Salvar
js-browse-updating = Atualizando…
js-browse-installing = Instalando…
js-browse-installed = Instalada
js-browse-try-again = Tentar de novo
js-browse-choose-language = Escolha pelo menos um idioma.
js-browse-remove-extension = Remover { $name }?
js-browse-remove = Remover
js-browse-saving = Salvando…
js-browse-saved = Salvo
js-browse-adding = Adicionando…
js-browse-add = Adicionar
js-browse-remove-repo = Remover este repositório?
js-browse-remove-repo-used = { $count ->
    [one] Remover este repositório? A extensão que veio dele continua, mas não recebe mais atualizações.
   *[other] Remover este repositório? As { $count } extensões que vieram dele continuam, mas não recebem mais atualizações.
}
js-browse-choose-source = Escolha pelo menos uma fonte.
