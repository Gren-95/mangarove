# Settings, Automation: what the server does by itself, kept for every device.
# Comments before a text say where it shows when that is not clear by itself.

automation-title = Automação
automation-intro = Guardado no servidor, para todos os dispositivos: o que ele faz sozinho.
# The two choices of many settings here.
automation-off = Desligado
automation-on = Ligado
# Opens the longer explanation under a setting.
automation-more = Saiba mais

## Downloads

automation-downloads = Downloads
automation-ahead = Durante a leitura, manter os próximos capítulos baixados
automation-ahead-help = Funciona para títulos da sua biblioteca.
automation-clean = Excluir esses capítulos depois de ler
automation-keep = Manter
automation-delete = Excluir
automation-clean-help = Capítulos que você mesmo baixou ou marcou com marcador nunca são excluídos.
automation-download-new = Baixar novos capítulos antes de avisar sobre eles
automation-download-new-help = Novos capítulos nas categorias escolhidas em Novos capítulos, ou na biblioteca inteira. Uma mensagem espera por eles até meia hora e depois diz quais não foram salvos. A limpeza depois da leitura também vale para eles.
automation-new-most = No máximo, novos capítulos de um título por verificação
automation-new-most-help = Assim, um título recém-migrado não baixa centenas de capítulos.
automation-limit = No máximo, capítulos que o Mangarove mantém baixados por conta própria
automation-no-limit = Sem limite
automation-at-limit = Quando isso for atingido
automation-at-limit-stop = Parar e avisar
automation-at-limit-oldest = Remover os lidos mais antigos
automation-at-limit-help = Só os downloads dele contam e são removidos. Quando o disco está quase cheio, ele para de qualquer forma, se conseguir ver o disco (DOWNLOADS_DIR).

## Chapters

automation-chapters = Capítulos
automation-notes = Ignorar avisos entre capítulos
automation-notes-only = Só avisos
automation-notes-all = Todos eles
automation-notes-help = Capítulos como 45.5, e o capítulo 0, muitas vezes são só um aviso: uma pausa, um atraso, uma prévia. Depois que sai um capítulo posterior, ou o título termina, eles deixam de contar como não lidos e são pulados ao continuar a leitura. Só avisos ignora os curtos e os que têm esse nome, e mantém as histórias paralelas. Nada é marcado como lido, e cada título pode mantê-los.

## Sources

automation-sources = Fontes
automation-source-checks = Perguntar a cada fonte se ela ainda responde
# How often sources are asked.
automation-every-hours = { $count ->
    [one] A cada hora
   *[other] A cada { $count } horas
}
automation-daily = Diariamente
automation-source-checks-help = Uma fonte por vez, pela primeira página da lista de populares. O resultado aparece como um ponto ao lado de cada fonte.

## Other sites

automation-other-sites = Outros sites
automation-anilist = Mais sobre os títulos, do AniList
automation-anilist-help = Mostra a nota, as resenhas e os tópicos do fórum do AniList e, para um título vinculado lá, seus outros nomes, detalhes e títulos relacionados. Os outros nomes também ajudam a encontrar um título em outras fontes e repetido na sua biblioteca. Quando você procura um título lá, o nome dele é enviado ao AniList, outra empresa; depois disso, só o número dele no AniList. Não é preciso ter conta.
automation-mangaupdates = Capítulos mais recentes e grupos, do MangaUpdates
automation-mangaupdates-help = Mostra na página de um título o capítulo mais recente que o MangaUpdates conhece, para você ver quando sua fonte está atrasada, e quais grupos o traduzem. Quando você procura um título lá, o nome dele é enviado ao MangaUpdates, outra empresa; depois disso, só o número dele no MangaUpdates, a cada poucos dias. Não é preciso ter conta.

## Komga and Kavita

automation-scanners = Komga e Kavita
automation-scan-after = Escanear depois dos downloads
# $link is a link to the guide, named "Komga and Kavita".
automation-scan-help = Quando o Komga ou o Kavita também lê os downloads do Suwayomi, o Mangarove pode pedir que ele escaneie assim que capítulos forem baixados ou excluídos. Configure no servidor: { $link }.
# After the name of a server, such as "Komga: ".
automation-scan-none = escaneia depois dos próximos downloads.
# $ago is a time such as "3 min ago".
automation-scan-last = último escaneamento pedido { $ago }.
automation-scan-now = Escanear agora
automation-read-sync = Marcar capítulos como lidos lá também
# After the name of a server, such as "Kavita: ".
automation-read-sync-none = nada enviado ainda.
automation-read-sync-last = último envio { $ago }.
automation-read-sync-waiting = { $count ->
    [one] { $count } capítulo aguardando.
   *[other] { $count } capítulos aguardando.
}
automation-read-sync-help = Um capítulo que você lê no Mangarove também é marcado como lido no Komga e no Kavita. Eles são encontrados pelos arquivos, então só contam capítulos baixados como CBZ. Um capítulo que um servidor ainda não mostra espera o próximo escaneamento, no máximo uma semana, e nada se perde enquanto um servidor está fora. Ler no Komga ou no Kavita não altera o Mangarove.

# When a scan was asked for, or chapters were last sent.
automation-ago-now = agora mesmo
automation-ago-minutes = há { $count } min
automation-ago-hours = há { $count } h
automation-ago-days = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}

## New chapters: messages and notifications

automation-new-chapters = Novos capítulos
automation-notify = Avisar sobre novos capítulos
automation-notify-help = Como notificações nos dispositivos ativados abaixo, e no Telegram quando estiver conectado. Uma mensagem por verificação, assim que os capítulos realmente abrirem.
automation-categories = Só para estas categorias
automation-categories-help = Não marque nenhuma para receber avisos da biblioteca inteira.
automation-quiet = Não perturbe
# Before and between the two times of Do not disturb: "From 22:00 to 08:00".
automation-quiet-from = De
automation-quiet-to = até
automation-quiet-help = As mensagens esperam até lá, e os capítulos que chegarem nesse meio-tempo vêm em uma só mensagem. Os horários são os do servidor.
automation-private = Categorias privadas
automation-private-count = Só contar
automation-private-names = Mostrar os títulos
automation-private-help = Sem nomes, uma mensagem diz "1 novo capítulo em categorias privadas".
# The language of Telegram messages, notifications and webhooks, which are not tied to a device.
automation-language = Idioma das mensagens
automation-language-default = Padrão (inglês)
# A language whose translation is not finished yet.
automation-language-unfinished = { $name } (incompleto)
automation-language-help = Para o Telegram, notificações nos dispositivos e webhooks, que saem sem um dispositivo de onde pegar o idioma.

## Notifications on this device

automation-push = Notificações neste dispositivo
automation-push-no-key = O servidor não conseguiu criar a chave dele para notificações. O log dele diz o porquê.
automation-push-looking = Verificando…
automation-push-switch-on = Ativar
automation-push-test = Enviar uma notificação de teste
automation-push-help = Novos capítulos, conforme definido acima, também quando o Mangarove está fechado. No iPhone ou iPad, adicione o Mangarove à tela inicial primeiro. As notificações passam pelo serviço de push do fabricante do seu navegador (Google, Mozilla, Apple ou Microsoft), mas não levam títulos: quando uma chega, o app pergunta ao Mangarove o que há de novo.
automation-push-devices = Dispositivos
# After the name of a device, such as "Firefox on Android". $day is a date such as "18 December 2026".
automation-push-since = , desde { $day }
automation-push-some-time = algum tempo
automation-push-remove = Remover
automation-push-remove-label = Remover { $device }
# The name of a device that switched notifications on, such as "Firefox on Android".
automation-push-device = { $browser } no { $system }
automation-push-device-unknown = Um navegador
automation-push-unknown = O serviço de push deste navegador não é um que o Mangarove conhece
automation-push-not-on = Este dispositivo não está ativado

## Telegram

automation-telegram-refused = O Telegram recusou a última mensagem de vez: { $why }. O bot pode ter sido bloqueado, ou o token dele trocado.
automation-telegram-test = Enviar uma mensagem de teste
automation-telegram-unset = Defina TELEGRAM_BOT_TOKEN e TELEGRAM_CHAT_ID no servidor para receber mensagens sobre novos capítulos.
automation-telegram-server = Definido no servidor com TELEGRAM_BOT_TOKEN e TELEGRAM_CHAT_ID, então não pode ser alterado aqui.
# $bot is the bot's name with @, $chat the person or group it writes to.
automation-telegram-connected = Conectado: { $bot } envia mensagens para { $chat }.
automation-telegram-token-end = Token terminado em …{ $end }
automation-telegram-disconnect = Desconectar
# Steps to connect a bot. $botfather is a link named @BotFather, $command is /newbot.
automation-telegram-step-bot = Crie um bot: no Telegram, abra { $botfather }, envie { $command } e escolha um nome e um nome de usuário terminado em bot. Ele responde com um token.
automation-telegram-step-token = Cole o token aqui. Ele fica no servidor, e só os últimos quatro caracteres são mostrados.
automation-telegram-token-label = Token do bot
automation-telegram-check = Verificar
# $open is a button that opens the bot.
automation-telegram-step-start = Abra o bot e toque em Start: { $open }
automation-telegram-open = Abrir @{ $bot }
automation-telegram-group = Para um grupo, adicione o bot a ele e envie { $code } lá. O código funciona uma vez, por dez minutos.
automation-telegram-waiting = Esperando você tocar em Start…
automation-telegram-chat-example = ID do chat, como 123456789
automation-telegram-chat-label = ID do chat
automation-telegram-connect = Conectar
# Why a bot could not be connected.
automation-telegram-on-server = O Telegram está configurado no servidor
automation-telegram-not-token = Isto não parece um token de bot. Ele tem dois-pontos, como 123456:ABC-DEF…
automation-telegram-token-refused = O Telegram não aceitou este token. Copie-o de novo do @BotFather.
automation-telegram-webhook = Este bot repassa as mensagens dele para outro programa (um webhook), então o Mangarove não consegue ver o código. Digite o ID do chat em vez disso.
automation-telegram-other-reader = Outro programa lê as mensagens deste bot, então o Mangarove não consegue ver o código. Digite o ID do chat em vez disso.
automation-telegram-expired = O código expirou. Comece de novo.
automation-telegram-not-chat = Um ID de chat é um número, como 123456789 ou -1001234567890, ou um nome de canal como @meucanal
automation-telegram-token-first = Cole o token do bot primeiro
# $why is Telegram's answer.
automation-telegram-no-welcome = A mensagem de boas-vindas não chegou: { $why }
# The name of a chat that has none of its own.
automation-telegram-your-chat = seu chat

## Webhooks

automation-webhooks = Webhooks
automation-webhooks-intro = O Mangarove chama estes endereços quando algo acontece: para Home Assistant, ntfy, Discord, n8n e outros. Cada chamada é assinada com o segredo do webhook; o arquivo docs/automation.md no repositório do Mangarove mostra como verificá-lo. Títulos de categorias privadas são só contados, como nas mensagens.
automation-webhook-test = Testar
automation-webhook-copy-title = Copiar o segredo que assina as chamadas
automation-webhook-copy = Copiar segredo
automation-webhook-remove-label = Remover webhook
automation-webhook-remove = Remover
automation-webhook-local = Nesta máquina ou na sua própria rede: confira se este é o endereço que você quer.
automation-webhook-switch-on = Ativar
# $since is a date such as "18 Dec 14:05 UTC".
automation-webhook-failing = Falhando desde { $since }. Ele é tentado de novo algumas vezes e desativado depois de três dias.
# 18 Dec 14:05 UTC
date-day-mon-time-utc = { $day } de { $mon }, { $time } UTC
automation-webhook-address = Endereço
# The kind of message a webhook gets.
automation-webhook-form = Formulário
automation-webhook-json = JSON (Home Assistant, n8n e outros)
# Which events call the webhook.
automation-webhook-when = Quando
automation-webhook-categories = Só títulos em
automation-webhook-categories-help = Não marque nenhuma para a biblioteca inteira.
automation-webhook-add = Adicionar webhook
automation-webhook-choose-event = Escolha pelo menos um evento
automation-webhook-most = No máximo { $count } webhooks
automation-webhook-none = Esse webhook não existe
automation-webhook-not-address = Use um endereço que comece com http:// ou https://
# Why a webhook was switched off. $why is what went wrong.
automation-webhook-switched-off = Desativado depois de falhar por três dias: { $why }
# What went wrong in a call to a webhook.
automation-webhook-no-answer = sem resposta em 10 segundos
automation-webhook-redirect = { $status }: um redirecionamento para outro endereço não foi seguido
automation-webhook-status = o receptor respondeu { $status }

## Scripts on the Automation settings

js-automation-failed = Não funcionou. Tente de novo.
js-automation-saved = Salvo
js-automation-sent-telegram = Enviado. Confira o Telegram.
js-automation-push-ios = No iPhone ou iPad, adicione o Mangarove à tela inicial e ative as notificações lá.
js-automation-push-none = Este navegador não pode receber notificações.
js-automation-push-blocked = As notificações estão bloqueadas para este site. Permita-as nas configurações do navegador para este site e volte aqui.
js-automation-push-switch-off = Desativar
js-automation-push-switch-on = Ativar
js-automation-push-on = Ativado neste dispositivo.
js-automation-push-off = Desativado neste dispositivo.
# $why is what went wrong.
js-automation-failed-because = Não funcionou: { $why }
js-automation-push-sent = Enviada. Deve aparecer em instantes.
# On the button after copying a secret.
js-automation-copied = Copiado
js-automation-webhook-remove = Remover este webhook?
js-automation-webhook-remove-yes = Remover
js-automation-webhook-sent = Enviado. O receptor respondeu.
js-automation-webhook-failed = Não chegou: { $why }
js-automation-telegram-stop = Parar de enviar mensagens para o Telegram? O bot continua como está.
js-automation-telegram-stop-yes = Parar

## Favourites

automation-favourites-heading = Favoritos
automation-favourites = Favoritos
automation-favourites-help = Uma estrela nos títulos de que você mais gosta, uma fileira e um filtro para eles na biblioteca, e uma página própria. Os títulos continuam nas suas categorias.
automation-favourite-ahead = Capítulos a manter baixados para favoritos
automation-favourite-ahead-same = Igual aos outros
automation-favourite-ahead-help = Para favoritos, no lugar do número acima, assim os títulos que você mais acompanha estão sempre prontos.
automation-favourites-only = Só sobre favoritos
automation-favourites-only-help = Mensagens e notificações avisam só sobre novos capítulos de favoritos, nas categorias escolhidas.
