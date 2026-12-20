# maintenance
# The Maintenance page (under Settings), the Downloads page, and the Duplicates pages.

## Maintenance: the top of the page

maintenance-title = Manutenção
# Link back to the Settings page.
maintenance-back = Configurações
maintenance-intro = Manutenção do Suwayomi e do Mangarove. Quase nada disso é necessário com frequência.
# Name of the row of links to the parts of the page, for screen readers.
maintenance-sections = Seções
# The row of links to the parts of the page.
maintenance-nav-backups = Backups
maintenance-nav-clearing = Limpeza
maintenance-nav-version = Versão
maintenance-nav-covers = Capas
maintenance-nav-attention = Precisa de atenção
maintenance-nav-errors = Erros

## Maintenance: backups

maintenance-backup-heading = Backups do Suwayomi
# $warning is maintenance-backup-intro-warning, in bold.
maintenance-backup-intro = Um backup contém sua biblioteca, categorias, o que foi lido e configurações. { $warning } Ele vai direto para este dispositivo como download e não é guardado em nenhum outro lugar.
maintenance-backup-intro-warning = Ele também pode conter logins de rastreadores, então guarde-o em um lugar seguro e não o compartilhe.
# Opens the list of what goes into a backup.
maintenance-backup-choose = Escolher o que entra
maintenance-backup-manga = Títulos da biblioteca
maintenance-backup-categories = Categorias
maintenance-backup-chapters = Capítulos e o que foi lido
maintenance-backup-history = Histórico de leitura
maintenance-backup-tracking = Rastreadores
maintenance-backup-tracking-hint = Pode conter logins de sites de rastreamento.
maintenance-backup-client-data = Dados de apps como o Mangarove
maintenance-backup-client-data-hint = Notas, grupos ocultos e outras configurações guardadas no Suwayomi.
maintenance-backup-server-settings = Configurações do Suwayomi
maintenance-backup-make = Fazer um backup
maintenance-backup-unreadable = Este arquivo não é um backup que o Suwayomi consiga ler. Ele pode estar danificado, incompleto ou ser de outro app.
maintenance-restore-heading = Verificar ou restaurar um backup
# $most is the largest size of a backup file, in MB.
maintenance-restore-hint = Escolha um arquivo de backup. Ele é verificado primeiro; nada muda até você restaurá-lo. Até { $most } MB.
maintenance-restore-choose = Escolher um arquivo de backup
maintenance-restore-start = Restaurar este backup
maintenance-restore-dialog-title = Restaurar este backup?
maintenance-restore-dialog-adds = Os títulos, categorias e o que foi lido no backup são somados ao que o Suwayomi tem agora.
# $replace is maintenance-restore-dialog-replace, in bold.
maintenance-restore-dialog-replaces = { $replace }, assim como os dados de apps como o Mangarove: notas, grupos ocultos e afins.
maintenance-restore-dialog-replace = As configurações do backup substituem as que o Suwayomi tem agora
maintenance-restore-dialog-undo = Isso não pode ser desfeito. Faça um backup antes se quiser poder voltar tudo a como está agora.
maintenance-restore-cancel = Cancelar
maintenance-restore-confirm = Restaurar

## Maintenance: clearing

maintenance-clearing-heading = Limpeza
maintenance-clear-images-heading = Imagens em cache
maintenance-clear-images-hint = Ajuda quando páginas ou capas parecem quebradas ou desatualizadas, ou para liberar espaço no servidor.
# The button that confirms clearing, in the question before it.
maintenance-clear-yes = Limpar
maintenance-clear-images-confirm = Limpar as imagens em cache? Páginas e capas guardadas ao navegar são removidas e buscadas de novo nas fontes quando necessário. Os capítulos baixados e as capas da sua biblioteca ficam.
maintenance-clear-images = Limpar imagens em cache
maintenance-clear-browser-heading = Cookies e cache do navegador embutido
maintenance-clear-browser-hint = O Suwayomi abre alguns sites em um navegador próprio. Limpá-lo ajuda quando uma fonte continua falhando na verificação do site, ou pede login várias vezes.
maintenance-clear-browser-confirm = Limpar os cookies e o cache do navegador embutido? Os logins nas fontes e as verificações de site já passadas são esquecidos.
maintenance-clear-browser = Limpar cookies e cache

## Maintenance: the version of Suwayomi

maintenance-version-heading = Versão do Suwayomi
maintenance-version-is = Suwayomi { $version }
# $build is the kind of build, such as Stable or Preview.
maintenance-version-is-build = Suwayomi { $version } ({ $build })
maintenance-version-look = Procurar uma versão mais nova
maintenance-version-install = Instalar uma nova versão cabe a quem administra o servidor.
maintenance-version-unknown = O Suwayomi não responde, então a versão dele é desconhecida.

## Maintenance: covers

maintenance-covers-heading = Capas
# $size is a size such as 12.5 MB.
maintenance-covers-kept = { $count ->
    [one] { $count } capa guardada, { $size }.
   *[other] { $count } capas guardadas, { $size }.
}
# $link is maintenance-downloads-see, a link to the Downloads page.
maintenance-downloads-space = Capítulos baixados: { $size }. { $link }
maintenance-downloads-see = Ver Downloads
maintenance-covers-explain = O Mangarove guarda para sempre uma cópia pequena de cada capa, então uma nova capa na fonte não aparece sozinha. Para pegar a nova capa de um título, use Nova capa na página dele, em Outros.
# The button that confirms, in the question before it.
maintenance-covers-again-yes = Refazer
maintenance-covers-again-confirm = Refazer todas as capas? Elas são refeitas a partir do Suwayomi conforme você navega, o que fica mais lento por um tempo.
maintenance-covers-again = Refazer todas as capas

## Maintenance: titles that need attention

maintenance-attention-heading = Títulos que precisam de atenção
# $cause is an error, often in English.
maintenance-attention-unread = Não foi possível ler a última verificação: { $cause }
maintenance-attention-none = Nada precisa de atenção.
maintenance-attention-hint = Migre um título para outra fonte, ou atualize-o para consultar a fonte de novo.
maintenance-attention-move = Migrar
maintenance-attention-refresh = Atualizar
# Under a title, why it needs attention.
maintenance-trouble-no-source = A fonte dele não está instalada
maintenance-trouble-no-chapters = Ele não tem capítulos
maintenance-trouble-failed-check = Ele falhou na última busca por novos capítulos

## Maintenance: the last errors

maintenance-errors-heading = Últimos erros
maintenance-errors-none = Nenhum erro desde que o Mangarove iniciou.
maintenance-errors-count = { $count ->
    [one] { $count } erro desde que o Mangarove iniciou
   *[other] { $count } erros desde que o Mangarove iniciou
}
maintenance-errors-hint = Endereços, chaves e tokens são omitidos, para que possam ser compartilhados em um relato.
# Above an error: when it happened ($when, such as 1 Dec, 14:05) and where ($place, such as Suwayomi).
maintenance-error-at = { $when }, { $place }
# The same, for an error that happened more than once.
maintenance-error-at-times = { $when }, { $place }, { $times } vezes
# When the time of an error is not known.
maintenance-some-time = algum momento
# Takes the place of the name of a hidden title in an error.
maintenance-private-title = um título privado

## Saved files that could not be read, shown in Settings

maintenance-file-newer = { $file } foi gravado por um Mangarove mais novo (formato { $found }, esta versão conhece { $known }). É usado o que esta versão entende; o arquivo original é guardado como { $copy }.
# $cause is an error in English.
maintenance-file-damaged = Não foi possível ler { $file } ({ $cause }), então o Mangarove iniciou sem ele.
maintenance-file-damaged-kept = Não foi possível ler { $file } ({ $cause }), então o Mangarove iniciou sem ele. O arquivo é guardado como { $copy }.

## Maintenance: texts for the page's script

js-maintenance-backup-making = Fazendo o backup. Com uma biblioteca grande, isso pode levar um minuto.
js-maintenance-backup-failed = Não foi possível fazer o backup. O Suwayomi pode estar ocupado ou fora do ar. Tente de novo.
# $size is a size such as 1.2 MB.
js-maintenance-backup-made = Backup feito: { $name }, { $size }. Guarde-o em um lugar seguro.
js-maintenance-file-too-big = { $name } tem { $size }, mais do que um backup pode ter.
js-maintenance-checking = Verificando { $name }…
js-maintenance-not-sent = Não foi possível enviar o arquivo. Tente de novo.
js-maintenance-too-large = Este arquivo é grande demais para ser um backup.
js-maintenance-no-answer = O Suwayomi não respondeu. Tente de novo.
js-maintenance-readable = { $name } é um backup que o Suwayomi consegue ler.
# $list is a list of names.
js-maintenance-missing-sources = Fontes que ele usa e não estão instaladas: { $list }. Os títulos delas voltam, mas não recebem novos capítulos até a fonte ser instalada.
js-maintenance-missing-trackers = Rastreadores que ele usa e não estão conectados: { $list }.
# Steps of restoring a backup.
js-maintenance-step-idle = Aguardando o início
js-maintenance-step-categories = Restaurando categorias
js-maintenance-step-manga = Restaurando títulos
js-maintenance-step-meta = Restaurando os dados de apps
js-maintenance-step-settings = Restaurando configurações
js-maintenance-step-other = Restaurando
# $step is one of the steps above.
js-maintenance-step = { $step }…
# $done titles of $total are restored.
js-maintenance-step-count = { $step }: { $done } de { $total }…
js-maintenance-restored = O backup foi restaurado.
js-maintenance-restore-failed = A restauração falhou no meio. O que foi restaurado até agora fica.
js-maintenance-sending = Enviando o backup…
js-maintenance-restore-not-started = Não foi possível iniciar a restauração. Tente de novo.
js-maintenance-cleared-images = As imagens em cache foram limpas.
js-maintenance-cleared-browser = Os cookies e o cache do navegador embutido foram limpos.
# While looking for a newer version of Suwayomi.
js-maintenance-looking = Procurando…
js-maintenance-version-failed = Não foi possível procurar uma versão mais nova. O Suwayomi pode estar sem conexão com a internet.
js-maintenance-newest = Esta é a versão mais nova.
# A link, js-maintenance-what-is-new, follows after the space at the end.
js-maintenance-newer = Há uma versão mais nova: { $tag }.{ " " }
js-maintenance-what-is-new = O que há de novo
js-maintenance-covers-again = As capas são refeitas conforme você navega.

## Downloads: the page

downloads-title = Downloads
# Link to the Automation page, inside downloads-held and downloads-new-explain.
downloads-automation = Automação
downloads-stored-heading = No servidor
# $why says why, as a sentence. $link is downloads-automation.
downloads-held = O Mangarove parou de baixar sozinho. { $why } Altere o limite em { $link }.
downloads-own = { $count ->
    [one] O Mangarove baixou { $count } capítulo destes sozinho.
   *[other] O Mangarove baixou { $count } capítulos destes sozinho.
}
# $limit is the most chapters Mangarove keeps downloaded.
downloads-own-limit = { $count ->
    [one] O Mangarove baixou { $count } capítulo destes sozinho, de { $limit } no máximo.
   *[other] O Mangarove baixou { $count } capítulos destes sozinho, de { $limit } no máximo.
}
# $free and $total are sizes such as 120 GB.
downloads-disk = O disco tem { $free } livres de { $total }.
# $warning is downloads-disk-nearly-full, highlighted.
downloads-disk-full = O disco tem { $free } livres de { $total }, { $warning }.
downloads-disk-nearly-full = quase cheio
downloads-stored-none = Nenhum capítulo baixado.
downloads-stored-summary = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
} de { $titles ->
    [one] { $titles } título
   *[other] { $titles } títulos
}, lidos: { $read }.
# The button that confirms deleting, in the question before it.
downloads-delete-yes = Excluir
downloads-delete-read-confirm = { $count ->
    [one] Excluir { $count } capítulo que você já leu? Os que têm marcador ficam.
   *[other] Excluir { $count } capítulos que você já leu? Os que têm marcador ficam.
}
downloads-delete-read-title = Excluir capítulos lidos
downloads-delete-read = Excluir lidos
downloads-delete-all-confirm = { $count ->
    [one] Excluir { $count } capítulo do servidor?
   *[other] Excluir todos os { $count } capítulos do servidor?
}
downloads-delete-all-title = Excluir todos os downloads
downloads-delete-all = Excluir todos
# Under each title: its downloaded chapters, and how many of them are read.
downloads-title-chapters = { $read ->
    [0] { $count ->
        [one] { $count } capítulo
       *[other] { $count } capítulos
    }
   *[other] { $count ->
        [one] { $count } capítulo, { $read } lido
       *[other] { $count } capítulos, { $read } lidos
    }
}
# $facts is downloads-title-chapters; $size is the space they take, such as 85 MB.
downloads-title-size = { $facts }, { $size }
downloads-title-delete-read-confirm = Excluir os capítulos lidos de { $title }?
downloads-title-delete-read-label = Excluir capítulos lidos de { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-read = Lidos
downloads-title-delete-all-confirm = Excluir todos os capítulos baixados de { $title }?
downloads-title-delete-all-label = Excluir todos os downloads de { $title }
# Short button beside each title, next to its icon.
downloads-title-delete-all = Todos

## Downloads: new chapters

downloads-new-heading = Novos capítulos
downloads-new-who = Quem baixa novos capítulos sozinho
# $suwayomi and $mangarove are the names in bold; $link is downloads-automation. $ahead is how many
# chapters Mangarove keeps downloaded ahead; 0 is off.
downloads-new-explain = { $ahead ->
    [0] Duas coisas baixam capítulos sozinhas. O { $suwayomi } pode baixar novos capítulos conforme uma verificação os encontra, para as categorias escolhidas aqui. Estas são configurações do Suwayomi, então valem lá também. O { $mangarove } pode manter os próximos capítulos baixados enquanto você lê, em { $link } (agora desligado).
   *[other] Duas coisas baixam capítulos sozinhas. O { $suwayomi } pode baixar novos capítulos conforme uma verificação os encontra, para as categorias escolhidas aqui. Estas são configurações do Suwayomi, então valem lá também. O { $mangarove } mantém os próximos { $ahead } capítulos baixados enquanto você lê, em { $link }.
}
downloads-new-suwayomi = O Suwayomi baixa novos capítulos
# Whether Suwayomi checks a category for new chapters, or downloads them.
downloads-include-unset = Como de costume
downloads-include-always = Sempre
downloads-include-never = Nunca

## Downloads: the queue

downloads-queue-empty = Nada na fila.
downloads-queue-waiting = { $count } na fila
# $failed is downloads-queue-failed, highlighted.
downloads-queue-waiting-failed = { $count } na fila, { $failed }
downloads-queue-failed = { $count } com falha
# $waiting is downloads-queue-waiting or downloads-queue-waiting-failed.
downloads-queue-paused = { $waiting }. Pausado.
downloads-queue-pause = Pausar
# Starts the paused queue again.
downloads-queue-resume = Continuar
downloads-queue-retry-all = Tentar todos de novo
# The button that confirms, in the question before it.
downloads-queue-clear-yes = Limpar
downloads-queue-clear-confirm = { $count ->
    [one] Tirar o { $count } capítulo da fila?
   *[other] Tirar todos os { $count } capítulos da fila?
}
downloads-queue-clear = Limpar
downloads-queue-hint = Abra um título para salvar capítulos no servidor.
downloads-queue-first-title = Baixar estes primeiro
downloads-queue-first = Primeiro
downloads-queue-cancel-title = Cancelar tudo deste título
downloads-queue-cancel-label = Cancelar tudo de { $title }
# After the name of a chapter that failed to download.
downloads-item-failed = · falhou
downloads-item-failed-after = { $tries ->
    [one] · falhou após { $tries } tentativa
   *[other] · falhou após { $tries } tentativas
}
downloads-item-retry = Tentar de novo
# For screen readers: moves a chapter up or down the queue.
downloads-item-earlier = Antes: { $chapter }
downloads-item-later = Depois: { $chapter }
downloads-item-cancel = Cancelar { $chapter }

## Downloads: texts for the page's script

js-downloads-not-done = Não funcionou. Tente de novo.

## Duplicates: the list

duplicates-title = Duplicados
duplicates-intro = Títulos que provavelmente estão duas vezes na sua biblioteca, geralmente de duas fontes. Assim o progresso fica dividido, e os dois são verificados por novos capítulos. Compare-os e mantenha um: o que foi lido vai junto.
duplicates-none = Nenhum título parece estar duas vezes na sua biblioteca.
# Why titles are thought to be the same.
duplicates-same-name = Mesmo nome
duplicates-by-anilist = Outros nomes correspondem, segundo o AniList
duplicates-similar = Nomes parecidos, menos certo
duplicates-no-source = Fonte não instalada
duplicates-unread = { $count ->
    [one] { $count } não lido
   *[other] { $count } não lidos
}
duplicates-compare = Comparar
# Marks a group as not being the same title.
duplicates-dismiss = Não são o mesmo

## Duplicates: comparing

duplicates-compare-title = Comparar
duplicates-nothing-to-compare = Nada para comparar
# $link is duplicates-title, a link to the Duplicates page.
duplicates-choose = Escolha de dois a seis títulos da sua biblioteca em { $link }.
# Before a box for a chapter number and duplicates-open-from-each: "Open chapter [12] from each".
duplicates-open-chapter-label = Abrir o capítulo
duplicates-open-from-each = de cada um
# Labels of the facts about each title.
duplicates-fact-source = Fonte
duplicates-fact-status = Status
duplicates-fact-author = Autor
duplicates-fact-chapters = Capítulos
duplicates-fact-newest = Mais recente
duplicates-fact-missing = Faltando
duplicates-fact-read = Lidos
duplicates-fact-bookmarked = Com marcador
duplicates-fact-downloaded = Baixados
# The source of a title is not installed.
duplicates-not-installed = Não instalada
duplicates-author-unknown = Desconhecido
# The newest chapter and how long ago it came out ($age, such as 3 days ago).
duplicates-newest = { $chapter }, { $age }
# No newest chapter, or no missing chapters.
duplicates-none-value = Nenhum
duplicates-more-gaps = e mais { $count } lacunas
duplicates-date-unknown = data desconhecida
duplicates-today = hoje
duplicates-yesterday = ontem
duplicates-days-ago = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}
duplicates-months-ago = { $count ->
    [one] há { $count } mês
   *[other] há { $count } meses
}
duplicates-years-ago = { $count ->
    [one] há { $count } ano
   *[other] há { $count } anos
}
duplicates-open = Abrir { $chapter }
duplicates-no-chapter = Nenhum capítulo { $number } aqui
duplicates-keep-this = Manter este

## Duplicates: keeping one

duplicates-keep-title = Manter um
duplicates-keep-heading = Manter este?
duplicates-keep-counts = { $count ->
    [one] { $count } capítulo, lidos: { $read }
   *[other] { $count } capítulos, lidos: { $read }
}
# A title merged into the one kept, and its source.
duplicates-from = De { $title } ({ $source })
duplicates-from-no-source = De { $title } (fonte não instalada)
duplicates-plan-read = Capítulos a marcar como lidos: { $count }.
duplicates-plan-started = Capítulos iniciados que mantêm a página: { $count }.
duplicates-plan-bookmarked = Marcadores que vão junto: { $count }.
duplicates-plan-leaves = As categorias dele vão junto, e ele sai da sua biblioteca.
duplicates-plan-nothing-unread = Nada do que foi lido volta a ser não lido.
duplicates-keep-no-chapters = Este título não tem capítulos, então nada pode ser mesclado nele. Mantenha outro.
duplicates-delete-downloads = { $count ->
    [one] Excluir também o { $count } capítulo baixado dos outros. Caso contrário, ele fica no servidor.
   *[other] Excluir também os { $count } capítulos baixados dos outros. Caso contrário, eles ficam no servidor.
}

## Duplicates: texts for the page's script

js-duplicates-none = Nenhum título parece estar duas vezes na sua biblioteca.
