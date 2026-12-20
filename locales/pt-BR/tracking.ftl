# tracking
# Trackers keep reading lists on other sites up to date: signing in under Settings, and a title's
# links on its page, under Other. $tracker is the name of a tracker, such as AniList.

## Signing in, under Settings

# Title of the page a tracker's site sends the browser back to.
tracking-signing-in-title = Entrando
tracking-signing-in = Entrando…
tracking-trackers = Rastreadores
tracking-settings-intro = Mantém suas listas de leitura nesses sites em dia enquanto você lê. Vincule um título a eles na página dele, em Outros.
tracking-no-tracker-list = O Suwayomi não informou quais rastreadores tem. Tente de novo mais tarde.
tracking-none = Este Suwayomi não tem rastreadores.
tracking-expired = O login expirou. Entre de novo.
tracking-signed-in = Conectado
tracking-not-signed-in = Não conectado
tracking-sign-out = Sair
# A button that opens the tracker's site to sign in there.
tracking-sign-in-on = Entrar no { $tracker }
# The name to sign in with, as a hint in the field.
tracking-name = Nome
tracking-name-on = Nome no { $tracker }
tracking-password = Senha
tracking-password-on = Senha no { $tracker }
tracking-sign-in = Entrar
tracking-kept-by-suwayomi = Nomes, senhas e logins vão para o Suwayomi, que os guarda. O Mangarove não.
tracking-sign-in-refused = O rastreador não aceitou o login
tracking-password-refused = O rastreador não aceitou o nome ou a senha

## A title's links, on its page under Other

tracking-heading = Rastreamento
tracking-not-reached = Isso não chegou ao rastreador. Tente de novo mais tarde.
tracking-no-records = O Suwayomi não informou o que está sendo rastreado. Tente de novo mais tarde.
# $link is tracking-sign-in-first-link, a link to Settings.
tracking-sign-in-first = Mantenha sua lista de leitura no AniList e em outros sites em dia: entre neles em { $link }.
tracking-sign-in-first-link = Configurações, em Rastreadores
tracking-find-on = Procurar no { $tracker }
# Under a linked tracker. $status is the tracker's own word, such as Reading; $total is how many
# chapters the tracker knows of; $score is as the tracker writes it.
tracking-summary = { $status }, capítulo { $chapter }
tracking-summary-of = { $status }, capítulo { $chapter } de { $total }
tracking-summary-score = { $status }, capítulo { $chapter }, nota { $score }
tracking-summary-of-score = { $status }, capítulo { $chapter } de { $total }, nota { $score }
# $link is tracking-sign-in-again, a link to Settings.
tracking-expired-waits = O login no { $tracker } expirou, então o progresso está aguardando. { $link }.
tracking-sign-in-again = Entre de novo
# $link is tracking-sign-in, a link to Settings.
tracking-not-signed-in-waits = Você não entrou no { $tracker }, então o progresso está aguardando. { $link }.
tracking-behind = Lido aqui até o capítulo { $chapter }, mas o { $tracker } ainda não recebeu.
tracking-send-now = Enviar agora
# The tracker has more chapters read than are read here.
tracking-ahead = O { $tracker } está mais adiante, no capítulo { $chapter }.
tracking-take-over = Marcar como lidos aqui
# Asked before marking chapters read up to the tracker's progress.
tracking-take-over-what = { $count ->
    [one] Marca o capítulo { $first } como lido aqui.
   *[other] Marca { $count } capítulos como lidos aqui, do capítulo { $first } ao { $last }.
}
tracking-change = Alterar
tracking-status = Status
tracking-last-chapter = Último capítulo lido
tracking-score = Nota
# No score given.
tracking-score-none = Nenhuma
# Dates of reading.
tracking-started = Início
tracking-finished = Fim
tracking-private-on = Privado no { $tracker }
tracking-save = Salvar
tracking-read-again = Ler de novo do { $tracker }
tracking-unlink = Desvincular

## Finding a title on a tracker

tracking-find = Procurar
tracking-keep-private = Manter privado no { $tracker }
tracking-no-answer = O { $tracker } não respondeu. Tente de novo mais tarde.
tracking-nothing-found = Nada encontrado. Tente outro nome.
tracking-pick = Escolha o que corresponde a este título. Nada é vinculado até você escolher.
tracking-best-match = Melhor correspondência
# How many chapters a title found on a tracker has.
tracking-found-chapters = { $count ->
    [one] { $count } capítulo
   *[other] { $count } capítulos
}
tracking-see-on = Ver no { $tracker }
tracking-link = Vincular

## AniList, on a title's page

# How a related title relates to this one.
anilist-relation-sequel = Continuação
anilist-relation-prequel = Prelúdio
anilist-relation-parent = História principal
anilist-relation-side-story = História paralela
anilist-relation-spin-off = Spin-off
anilist-relation-alternative = Outra versão
anilist-relation-character = Mesmos personagens
anilist-relation-summary = Resumo
anilist-relation-compilation = Coletânea
anilist-relation-contains = Parte dele
anilist-relation-source = Baseado em
anilist-relation-adaptation = Adaptação
anilist-relation-other = Relacionado
# Whether a title is still coming out, inside the line of facts (see title-facts-first).
anilist-status-finished = finalizado
anilist-status-releasing = em lançamento
anilist-status-not-yet-released = ainda não lançado
anilist-status-cancelled = cancelado
anilist-status-hiatus = em pausa
# The status when it starts the line, with nothing before it.
anilist-status-finished-alone = Finalizado
anilist-status-releasing-alone = Em lançamento
anilist-status-not-yet-released-alone = Ainda não lançado
anilist-status-cancelled-alone = Cancelado
anilist-status-hiatus-alone = Em pausa
# The kind of comic, at the start of the line of facts (see title-facts-first).
anilist-kind-novel = Novel
anilist-kind-one-shot = One-shot
anilist-kind-manhwa = Manhwa
anilist-kind-manhua = Manhua
anilist-kind-manga = Mangá
