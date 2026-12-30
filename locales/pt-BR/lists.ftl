# lists: Updates, History, Bookmarks, Statistics, the Calendar, On this device, and the
# Categories and Private categories sections of Settings.

## Updates

lists-updates = Atualizações
lists-updates-none-unread = Nenhum capítulo não lido aqui.
lists-updates-none = Nenhum capítulo novo ainda. Use Verificar agora para procurar.
lists-show-older = Mostrar mais antigos
lists-unread-only = Só não lidos
# After the name of a chapter already read, for screen readers.
lists-chapter-read = (lido)
# After the chapters shown of a title: how many more there are.
lists-more = mais { $count }
lists-titles = { $count ->
    [one] { $count } título
   *[other] { $count } títulos
}
# $first and $last are chapter names, the oldest and the newest of one day.
lists-chapter-span = { $first } a { $last }
lists-all-chapters = { $count ->
    [one] { $count } capítulo
   *[other] Todos os { $count } capítulos
}
lists-read = Ler
lists-read-again = Reler
# Headings of the days in Updates and History.
lists-today = Hoje
lists-yesterday = Ontem

## Checking for new chapters, at the top of Updates

lists-checking = Verificando { $finished } de { $total }
lists-stuck = Sem progresso há { $time }: esperando { $title } ({ $source }).
lists-stuck-unknown = Sem progresso há { $time }.
lists-stuck-hint = Uma fonte que nunca responde segura os outros títulos dela, e o Suwayomi não desiste. Pare a verificação; se acontecer de novo, reinicie o Suwayomi.
# $date is like "1 Dec, 14:05".
lists-last-checked = Última verificação: { $date }
lists-not-checked = Ainda não verificado
lists-check-now = Verificar agora
lists-check-stop = Parar
lists-failed = { $count ->
    [one] { $count } título não pôde ser verificado
   *[other] { $count } títulos não puderam ser verificados
}
lists-failed-move-all = Migrar todos
lists-failed-move = Migrar

## What is checked: Suwayomi's own rules, a fold under the check

lists-checked-what = O que é verificado, e com que frequência
# Next to the heading above, after a dot.
lists-checked-never = nunca automaticamente
lists-checked-every = a cada { $hours } horas
# $date is like "1 Dec, 14:05".
lists-checked-every-next = a cada { $hours } horas, a próxima por volta de { $date }
lists-checked-in-suwayomi = Estas são configurações do Suwayomi, então valem lá também.
lists-check-by-itself = Verificar automaticamente
# Choices for how often Suwayomi checks.
lists-check-never = Nunca
lists-check-daily = Diariamente
lists-check-weekly = Semanalmente
lists-check-every = A cada { $hours } horas
lists-leave-out = Ignorar títulos que estão
lists-leave-out-completed = Completos
lists-leave-out-not-started = Não iniciados
lists-leave-out-unread = Ainda com capítulos não lidos
lists-categories = Categorias
# A button next to each category.
lists-check-category = Verificar
lists-check-only = Verificar só { $category } agora
lists-skipped = Ignorados na última verificação
# Why a title was left out. Several reasons are joined with commas, and the first letter of the
# whole is made a capital.
lists-skipped-in-category = em { $category }, que nunca é verificada
lists-skipped-completed = completo
lists-skipped-not-started = não iniciado
lists-skipped-unread = tem capítulos não lidos
lists-skipped-separator = { ", " }
lists-skipped-not-in-library = Fora da biblioteca
lists-skipped-by-suwayomi = Ignorado pelo Suwayomi

## History and Bookmarks

lists-history = Histórico
lists-history-none = Os capítulos que você ler aparecem aqui.
lists-continue = Continuar { $title }
# A chapter read part of the way.
lists-chapter-at-page = { $chapter }, página { $page }
lists-bookmarks = Marcadores
lists-bookmarks-none = Adicione um marcador a um capítulo pelo menu dele ou pelo leitor para encontrá-lo aqui.

## Scripts on these pages

js-lists-failed = Não funcionou. Tente de novo.

## Statistics

stats-title = Estatísticas
# Under the big numbers at the top; $count is that number.
stats-this-week = { $count ->
    [one] capítulo esta semana
   *[other] capítulos esta semana
}
stats-this-month = este mês
stats-last-week = { $count } na semana passada
stats-last-month = { $count } no mês passado
stats-total = lidos no total
stats-finished = { $count ->
    [one] título concluído
   *[other] títulos concluídos
}
stats-streak = { $count ->
    [one] Você leu algo { $count } dia seguido.
   *[other] Você leu algo { $count } dias seguidos.
}
stats-chart-days = Capítulos lidos por dia, nos últimos { $days } dias
stats-chart-weeks = Capítulos lidos por semana, nas últimas { $weeks } semanas
stats-chart-months = Capítulos lidos por mês, nos últimos { $months } meses
stats-group-by = Agrupar por
stats-by-day = Dia
stats-by-week = Semana
stats-by-month = Mês
# A bar of a chart, on hover and in the table: $name is a day, a month or a weekday.
stats-bar = { $name }: { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# $date is the Monday of the week, like "1 Dec".
stats-bar-week = Semana de { $date }: { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# $from and $to are like "14:00".
stats-bar-hour = { $from } a { $to }: { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
stats-today = Hoje
stats-nothing-in-time = Nada lido neste período ainda.
stats-as-table = Mostrar como tabela
# Column headings of the tables under the charts.
stats-column-chapters = Capítulos
stats-column-hour = Hora
stats-by-hour = Por hora do dia
stats-by-weekday = Por dia da semana
stats-top-titles = Mais lidos
stats-top-sources = Fontes mais lidas
stats-top-tags = Tags mais lidas
stats-nothing-yet = Nada lido ainda.
stats-only-last-reading = O Suwayomi guarda só a última vez que cada capítulo foi lido. Um capítulo lido de novo conta nesse dia mais recente, e as leituras anteriores não são contadas.
stats-marked-together = Capítulos marcados como lidos de uma só vez contam nos totais e nas listas, mas não nos gráficos, porque não se sabe quando foram lidos.

# Short month name under the bars of the months chart: Dec.
date-mon = { $mon }

## Calendar

calendar-title = Calendário
calendar-which-titles = Quais títulos
calendar-whole-library = Biblioteca inteira
calendar-estimated = As fontes não publicam datas, então os próximos capítulos são estimados a partir dos anteriores.
# $time is like "14:05".
calendar-worked-out = Calculado às { $time }.
calendar-legend = Como ler as capas
calendar-legend-sure = mantém o dia
calendar-legend-rough = por volta disso
calendar-legend-out = lançado
calendar-this-week = Esta semana
calendar-earlier-this-week = No início desta semana
# $from and $to are days such as "21 Dec"; the week shown.
calendar-weeks = Semanas
calendar-previous-week = Semana anterior
calendar-next-week = Próxima semana
calendar-week-range = { $from } a { $to }
calendar-week-empty = Nada saiu nem é esperado nesta semana.
# Over today's column, in place of the weekday.
calendar-today-heading = Hoje
calendar-nothing-due = Nada previsto
calendar-nothing = Nenhum título sai com regularidade suficiente para estimar ainda. Os títulos precisam de alguns lançamentos primeiro.
calendar-late = Esperado antes
calendar-days-late = { $count ->
    [one] { $count } dia de atraso
   *[other] { $count } dias de atraso
}
# What is expected of a title.
calendar-chapter = Capítulo { $number }
calendar-next-chapter = Próximo capítulo
# Several chapters of one title that came out on one day.
calendar-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
# A chapter that came out, for screen readers.
calendar-out = lançado

## How a title repeats, in the calendar and on the page of a title

calendar-around-then = por volta disso
# $weekday is the name of the day; $day is its number, Monday being 1, for languages that need
# another form of the name here.
calendar-every-weekday = { $day ->
    [6] todo { $weekday }
    [7] todo { $weekday }
   *[other] toda { $weekday }
}
calendar-every-weeks = a cada { $count } semanas
calendar-every-days = a cada { $count } dias
# $day is one of the days below, a weekday, or a date like "20 December".
calendar-on-day-every-days = { $day }, a cada { $count } dias
calendar-around-day = por volta de { $day }
calendar-today = hoje
calendar-tomorrow = amanhã
# On the page of a title. $when is one of the texts above, like "every Friday".
calendar-next = Próximo capítulo: { $when }
calendar-next-late = Próximo capítulo: esperado antes, { $day }

## On this device

offline-title = Neste dispositivo
# After the reason there is no connection, such as "This device has no network."
offline-still-works = Você pode ler o que está guardado aqui; seu progresso é enviado depois.
offline-try-again = Tentar de novo
offline-lost-title = Sem conexão
offline-lost-waiting = A página abre sozinha quando o servidor responder. As páginas que você já abriu continuam no menu, como estavam.
offline-empty = Nada aqui ainda. Abra o menu de um capítulo e escolha Manter neste dispositivo.
offline-remove-read = Remover capítulos lidos
offline-remove = Remover deste dispositivo
offline-space = Espaço neste dispositivo
offline-limit = Guardar no máximo
offline-no-limit = Sem limite
offline-when-full = Quando isso for atingido
offline-full-stop = Parar e avisar
offline-full-oldest = Remover os lidos mais antigos
offline-drop-read = Remover um capítulo deste dispositivo assim que for lido

# Shown at the old address of the site, on the way to the new one.
offline-moved-title = O Mangarove mudou
offline-moved-heading = O Mangarove tem um novo endereço
offline-moved-text = Levando você para lá agora. Os capítulos guardados neste dispositivo ficam no endereço antigo; guarde-os de novo lá.
offline-moved-go = Ir agora

## Keeping chapters on this device (scripts)

js-lists-device-no-room-to-save = Este dispositivo não tem mais espaço para salvar isso. Remova alguns capítulos guardados nele.
js-lists-device-full = Não há mais espaço neste dispositivo.
# While a chapter is saved: $done of $total pages.
js-lists-saving = Salvando { $name }: { $done } de { $total }
js-lists-cannot-keep = Este navegador não consegue guardar capítulos.
js-lists-limit-reached = O limite deste dispositivo foi atingido. Altere-o em Neste dispositivo.
js-lists-limit-reached-some = O limite deste dispositivo foi atingido: { $kept } de { $count } capítulos foram salvos. Altere-o em Neste dispositivo.
js-lists-saved = { $n ->
    [one] Salvo neste dispositivo
   *[other] { $n } capítulos salvos neste dispositivo
}
js-lists-saving-stopped = O salvamento parou. { $kept } de { $count } capítulos foram salvos.
# Above the list of chapters kept; $size is like "12 MB".
js-lists-device-total = { $count ->
    [one] { $count } capítulo, { $size }
   *[other] { $count } capítulos, { $size }
}
# Under Space on this device. $kept, $limit and $left are sizes, like "120 MB".
js-lists-space = { $kept } guardados.
js-lists-space-limit = { $kept } guardados de { $limit } no máximo.
js-lists-space-left = { $kept } guardados, { $left } livres para este site.
js-lists-space-limit-left = { $kept } guardados de { $limit } no máximo, { $left } livres para este site.
# Why the page asked for could not be loaded.
js-lists-offline-network = Este dispositivo está sem rede.
js-lists-offline-unreachable = Não é possível acessar o servidor. Fora de casa, a VPN pode estar desligada.
js-lists-offline-down = O servidor responde, mas o Mangarove não está rodando.
js-lists-offline-slow = O servidor está demorando demais.
js-lists-copy = A página estava assim: { $when }.
js-lists-try-again = Tentar de novo
js-lists-lost-kept = Ler o que está guardado aqui ({ $count })

## The connection check (Settings, This device)

js-lists-connection-network = Sem rede. Os capítulos guardados neste dispositivo ainda abrem.
js-lists-connection-unreachable = Não é possível acessar o servidor. Os capítulos guardados neste dispositivo ainda abrem.
js-lists-connection-suwayomi = O Suwayomi não está respondendo. As páginas já abertas continuam funcionando.
js-lists-connection-signin = Sua sessão terminou.
js-lists-sign-in = Entrar
js-lists-connection-ok = O Mangarove e o Suwayomi respondem.
# $time is like "14:05"; $state is one of the texts above.
js-lists-connection-checked = Conexão, verificada às { $time }: { $state }

## Categories, a section of Settings

categories-title = Categorias
categories-kept-in-suwayomi = Guardadas no Suwayomi, para todos os dispositivos.
categories-new = Nova categoria
categories-add = Adicionar
categories-none = Adicione uma categoria para organizar sua biblioteca.
categories-choose-icon = Escolher um ícone
categories-is-private = Privada: os títulos dela ficam ocultos até serem mostrados
categories-make-private = Tornar privada
categories-order = Ordem de { $category }
categories-order-hint = Arraste ou use as setas para cima e para baixo
categories-more = Mais de { $category }
categories-not-private = Deixar de ser privada
categories-use-finished = Usar para títulos terminados
categories-not-finished = Deixar de usar para títulos terminados
categories-is-finished = Para títulos terminados
categories-rename = Renomear
categories-delete = Excluir
# The dialog for choosing the icon of a category.
categories-icon = Ícone
categories-icon-where = Mostrado ao lado da categoria no menu.
categories-no-icon = Sem ícone
js-lists-category-new-name = Novo nome para { $name }
js-lists-category-rename = Renomear
js-lists-category-delete-sure = Excluir "{ $name }"? Os títulos dela continuam na sua biblioteca.
js-lists-category-delete = Excluir
js-lists-category-icon-for = Ícone para { $name }

## Private categories, a section of Settings

privacy-title = Categorias privadas
privacy-about = Os títulos de uma categoria privada ficam fora da biblioteca, de Atualizações, Histórico, Marcadores, Downloads, feeds e mensagens até você escolher Mostrar privadas no menu. Marque uma categoria como privada com o cadeado ao lado dela em Categorias.
privacy-no-protection = Isso mantém as coisas fora de vista em uma tela compartilhada. Não é uma proteção: depois de mostrados, os títulos são enviados normalmente, e o próprio Suwayomi mostra tudo.
privacy-change-pin = Alterar o PIN
privacy-ask-pin = Pedir um PIN antes de mostrá-las
privacy-new-pin = Novo PIN
privacy-pin = PIN
privacy-save = Salvar
privacy-no-pin = Sem PIN
privacy-show-first = Mostre as categorias privadas primeiro para alterar isso.
js-lists-category-moved = { $name } agora é a número { $place }
