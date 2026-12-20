# Security

## Reporting a problem

Please do not open a public issue. Use GitHub's private vulnerability reporting instead: on this
repository, **Security**, then **Report a vulnerability**. You get an answer within a week. A fix,
and a release with a note in the changelog, follow as soon as possible, and you are credited unless
you prefer not to be.

## Scope

Mangarove is a reader for one person. It signs that person in with its own login (one name and
password, or through an identity provider by OpenID Connect) or runs behind a reverse proxy that
does. In scope:

- Anything another web site can make a signed-in browser do: cross-site requests, script
  injection, clickjacking.
- Text or images from manga sources or Suwayomi that run script, change state or crash the server.
- `/feed/<key>/…`, the only part meant to be reachable without the proxy's login.
- Requests the server makes by itself (Suwayomi, webhooks, Telegram, AniList, Web Push) going
  somewhere they should not.
- Secrets (the Telegram token, webhook secrets, the feed key, the Suwayomi login, the push key)
  reaching logs, pages or other people.
- Titles of private categories showing while they are hidden, in pages, feeds or messages.
- The container image and the dependencies.

Out of scope:

- The built-in login: getting past it, guessing faster than its limit allows, a session that
  outlives signing out, or an identity provider's answer taken that should not be (another
  browser's sign in, a token for another client, an expired one, one outside the allowed groups).
- Running Mangarove where it can be reached with neither login. The page warns about this.
- What Suwayomi itself shows or allows.
- Private categories as protection against someone who can use Suwayomi or the server. They keep
  titles out of sight, nothing more.

Only the latest release is supported.
