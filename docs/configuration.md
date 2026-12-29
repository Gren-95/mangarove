# Configuration

Mangarove is set up with environment variables on the container. Everything else is chosen in
the app: settings of one device under **Settings**, and what the server does by itself under
**Settings > Automation**.

Every variable is optional. Most setups only need `SUWAYOMI_URL` and `LISTEN`.

## Suwayomi

| Variable | Default | Example |
|---|---|---|
| `SUWAYOMI_URL` | `http://127.0.0.1:4567` | `http://suwayomi:4567` |
| `SUWAYOMI_AUTH` | empty | `simple` |
| `SUWAYOMI_USER` | empty | `reader` |
| `SUWAYOMI_PASSWORD` | empty | `a long password` |
| `SUWAYOMI_PASSWORD_FILE` | not set | `/run/secrets/suwayomi_password` |

- **`SUWAYOMI_URL`** is where Suwayomi answers, as Mangarove sees it. Inside Compose that is
  usually the service name. Mangarove was tested with Suwayomi v2.4 builds 2373 to 2373. When yours
  is another build, the About page and the log say so; it may still work.
- **`SUWAYOMI_AUTH`** is only needed when Suwayomi asks for a login. Use the same mode as
  Suwayomi: `basic`, `simple` or `ui` (Suwayomi calls them `BASIC_AUTH`, `SIMPLE_LOGIN` and
  `UI_LOGIN`). A user name without a mode means `basic`. Any other value turns signing in off and
  says so in the log.
- **`SUWAYOMI_USER`** and **`SUWAYOMI_PASSWORD`** are that login. The password is never shown or
  logged, and an expired session is renewed by itself.
- **`SUWAYOMI_PASSWORD_FILE`** reads the password from a file instead, such as a Docker secret. A
  line break at the end is ignored. When it is set, `SUWAYOMI_PASSWORD` is not used.

## Where Mangarove listens and keeps its data

| Variable | Default | Example |
|---|---|---|
| `LISTEN` | `unix:/run/mangarove/mangarove.sock` in the image, `127.0.0.1:8080` outside it | `0.0.0.0:8080` |
| `DATA_DIR` | `/data` | `/data` |
| `DOWNLOADS_DIR` | empty | `/suwayomi/downloads` |

- **`LISTEN`** is `ip:port`, or `unix:/path` for a socket the reverse proxy shares (see
  [Reverse proxy](reverse-proxy.md#a-unix-socket-instead-of-a-port)). The built in health check asks
  the same address. When it is an open address (not a socket, not `127.x`, `localhost` or
  `[::1]`) and a page is opened without a proxy in between, every page shows a warning.
- **`DATA_DIR`** holds Mangarove's own files: see [Backups](install.md#backups). In the image it
  belongs to the user with id 3000, which the server runs as.
- **`DOWNLOADS_DIR`** is Suwayomi's downloads folder, mounted read only. With it, Downloads shows
  the space each title uses and what is left, and Mangarove stops downloading by itself when the
  disk is nearly full: less than 2 GB or 5% free.

## Login

| Variable | Default | Example |
|---|---|---|
| `AUTH_USER` | empty | `reader` |
| `AUTH_PASSWORD_HASH` | empty | `$argon2id$v=19$m=19456,t=2,p=1$…` |

With both set, Mangarove asks for this name and password before anything else: one account, for
the one library. Make the hash with the image's own command, which reads the password from its
input and prints the hash:

```sh
docker run --rm -i mangarove mangarove --hash-password
```

Type the password and press Enter (it shows as you type, so do it where nobody watches), then put
the line it prints in `AUTH_PASSWORD_HASH`. The hash is full of `$` signs, which Compose would
read as variables: in a Compose file or its env file, put it in single quotes,
`AUTH_PASSWORD_HASH='$argon2id$…'`.

- A login lasts 30 days, also across restarts. **Sign out** is at the bottom of the menu (on
  phones under More) and ends that session at once. Changing the password does not end other sessions: delete `sessions.json` in
  the data folder for that.
- After five wrong tries in 15 minutes, signing in waits until the first of them is 15 minutes old.
  A wrong name and a wrong password get the same answer.
- The session cookie is `HttpOnly` and `SameSite=Lax`, and `Secure` when `PUBLIC_URL` starts with
  `https://` or the proxy says the page came over HTTPS. Over plain HTTP the password travels
  readable, so use HTTPS for anything but your own network.
- Without a session, opening a page goes to the login page and back; anything else (pictures,
  scripts, the API) is refused, so a chapter kept for offline reading is never a login page, and
  progress made offline waits for the next login. Only the health check, the login page with its
  styles, and feeds (which have their own key in their address) stay open.
- Neither set means no login, as before. Then keep Mangarove on `127.0.0.1` or behind a proxy that
  asks for one: on an open address the server log and every page warn about it. Only one of them
  set stops the server with a message.

### Signing in through your identity provider

| Variable | Default | Example |
|---|---|---|
| `OIDC_ISSUER` | empty | `https://auth.example.com` |
| `OIDC_CLIENT_ID` | empty | `mangarove` |
| `OIDC_CLIENT_SECRET` | empty | the client's secret |
| `OIDC_ALLOWED_GROUPS` | empty: anyone the provider signs in | `readers,admins` |
| `OIDC_PROVIDER_NAME` | the issuer's host | `Authelia` |

Any provider that speaks OpenID Connect works: Authelia, Authentik, Keycloak, Pocket ID, Kanidm
and others. With only the provider set up, opening Mangarove goes straight to it and back; with
`AUTH_USER` set too, the login page has a **Sign in with …** button beside the password form.
After signing out, the login page stays, so the provider does not sign you straight back in. `PUBLIC_URL` is needed: the provider sends the browser
back to `PUBLIC_URL/login/oidc/callback`, which is the redirect address to register with it.

- Mangarove uses the authorization code flow with PKCE, and checks the ID token's signature against
  the provider's keys, its issuer, audience, expiry and nonce. After that the session is
  Mangarove's own, as with the password: the provider's tokens are not kept.
- `OIDC_ALLOWED_GROUPS` lets in only people in one of these groups, from the token's `groups`
  claim (Mangarove asks for the `groups` scope then).
- When the ID token holds no name or no groups, as Authelia's do since 4.39, Mangarove asks the
  provider's userinfo endpoint for them, and checks that it answers for the same person.
- The provider is only asked when someone signs in. When it is down, sessions from before keep
  working and the login page says what is wrong.
- Everyone who signs in shares the one library and its progress, as Suwayomi has only one.

For example, with Authelia, a client in its `configuration.yml`:

```yaml
identity_providers:
  oidc:
    clients:
      - client_id: mangarove
        client_name: Mangarove
        # A hash of the secret: authelia crypto hash generate pbkdf2 --random
        client_secret: '$pbkdf2-sha512$...'
        authorization_policy: two_factor
        require_pkce: true
        pkce_challenge_method: S256
        redirect_uris:
          - https://manga.example.com/login/oidc/callback
        scopes: [openid, profile, email, groups]
        token_endpoint_auth_method: client_secret_basic
```

and for Mangarove:

```sh
PUBLIC_URL=https://manga.example.com
OIDC_ISSUER=https://auth.example.com
OIDC_CLIENT_ID=mangarove
OIDC_CLIENT_SECRET=the-secret-before-hashing
OIDC_PROVIDER_NAME=Authelia
```

## Address and time

| Variable | Default | Example |
|---|---|---|
| `PUBLIC_URL` | empty | `https://manga.example.com` |
| `BASE_PATH` | empty | `/manga` |
| `TZ` | `UTC` | `Europe/Berlin` |

- **`PUBLIC_URL`** is the address of this site. It is used for links in Telegram messages and
  webhooks, as the sender's address for notifications, and when [moving to a new
  address](install.md#moving-to-a-new-address).
- **`BASE_PATH`** runs Mangarove under a path of an address, such as `https://example.com/manga`,
  for when it cannot have an address of its own. The proxy in front may pass the path on or take
  it off: both work. Set `PUBLIC_URL` with the path in it too (`https://example.com/manga`).
  Cookies are kept for that path only. Changing it later is like [moving to a new
  address](install.md#moving-to-a-new-address): the app installed on a phone and chapters kept on
  a device stay with the old one.
- **`TZ`** is the time zone for the Updates page, the calendar and the do not disturb hours.

## Telegram

| Variable | Default | Example |
|---|---|---|
| `TELEGRAM_BOT_TOKEN` | empty | `123456:ABC-DEF...` |
| `TELEGRAM_CHAT_ID` | empty | `123456789` |
| `TELEGRAM_API` | `https://api.telegram.org` | `http://telegram-bot-api:8081` |

You do not need these: **Settings > Automation > Telegram** connects a bot step by step (see
[Automation](automation.md#telegram)). When both `TELEGRAM_BOT_TOKEN` and `TELEGRAM_CHAT_ID` are
set, they win, and the page cannot change them.

`TELEGRAM_API` is the address of the Telegram Bot API. Change it only for your own Bot API
server; the tests point it at a stand-in.

## Komga and Kavita

| Variable | Default | Example |
|---|---|---|
| `KOMGA_URL` | empty | `http://komga:25600` |
| `KOMGA_API_KEY` | empty | made in Komga, under your account's settings |
| `KOMGA_LIBRARIES` | empty: all | `Manga` |
| `KAVITA_URL` | empty | `http://kavita:5000` |
| `KAVITA_API_KEY` | empty | made in Kavita, under your account's settings |
| `KAVITA_LIBRARIES` | empty: all | `Manga, 3` |

With an address and an API key, Mangarove asks Komga or Kavita to scan as soon as chapters are
downloaded or deleted, once for a batch. `*_LIBRARIES` names the libraries to scan, by name or id,
comma separated. Keep the keys in an env file, as with other secrets. Settings > Automation shows
how the last scan went and has a Scan now button. There too, "Mark chapters read there too"
marks chapters you read in Mangarove read in Komga and Kavita as well; it is off until you switch
it on. The API key's account is the one they are marked read for. See
[Komga and Kavita](komga-kavita.md).

## Rarely needed

These exist mostly for the tests. Leave them unset unless you know you need them.

| Variable | Default | Example | Meaning |
|---|---|---|---|
| `ANILIST_API` | `https://graphql.anilist.co` | `http://127.0.0.1:18295/anilist` | Where AniList's API is |
| `MANGAUPDATES_API` | `https://api.mangaupdates.com/v1` | `http://127.0.0.1:18295/mangaupdates` | Where MangaUpdates' API is |
| `PUSH_ENDPOINTS` | empty | `http://127.0.0.1:18295/push/` | More address beginnings that notifications may be sent to, comma separated, besides the push services of the browser makers |
| `NEW_CHAPTERS_EVERY` | `120` | `2` | Seconds between looks for new chapters that Suwayomi found, for messages, notifications and webhooks |
| `SCAN_CHECK_EVERY` | `120` | `2` | Seconds between looks at the number of downloaded chapters, for asking Komga and Kavita to scan |
| `TRACK_RETRY_EVERY` | `600` | `2` | Seconds between tries for progress that did not reach a tracker |

## Set by the image

The `Dockerfile` also sets these. You do not need to touch them.

| Variable | Value | Why |
|---|---|---|
| `MALLOC_ARENA_MAX` | `2` | Decoding images would otherwise keep much more memory than it uses |
| `MALLOC_MMAP_THRESHOLD_` | `1048576` | Large buffers go back to the system right away |

## Example

A Compose service with the common settings:

```yaml
services:
  mangarove:
    environment:
      TZ: Europe/Berlin
      SUWAYOMI_URL: http://suwayomi:4567
      LISTEN: 0.0.0.0:8080
      PUBLIC_URL: https://manga.example.com
      DOWNLOADS_DIR: /suwayomi/downloads
    env_file: mangarove.env   # SUWAYOMI_PASSWORD, TELEGRAM_BOT_TOKEN and other secrets
```

Keep passwords and tokens in an `env_file` or a Docker secret, not in the Compose file itself.
