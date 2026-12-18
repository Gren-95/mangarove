# Reverse proxy and login

> [!CAUTION]
> **Mangarove has no login of its own.** Anyone who can open the page can read your library,
> change progress, download and delete chapters, install sources (code that runs on the server)
> and restore a Suwayomi backup. Never open it to the internet or a shared network without a
> proxy in front that asks for a login.

Mangarove is made for one reader and leaves signing in to the proxy you already trust. The proxy
does three jobs:

1. **Asks for a login** before anything reaches Mangarove.
2. **Serves HTTPS.** Installing the app, keeping chapters on a device and notifications only work
   over HTTPS.
3. **Lets `/feed/` through without the login**, if you use feeds, the status address or Home
   Assistant. Those addresses carry their own long secret key and only read.
   For e-readers, `/api/opds/` and `/api/v1/` can also go straight to Suwayomi, which then asks for
   its own login: see [E-readers](e-readers.md).

Give Mangarove its own host name, such as `manga.example.com`. It cannot live under a path such as
`example.com/manga`.

Mangarove notices when it listens on an open address and a page arrives without a proxy in
between (no `X-Forwarded-For`, `Forwarded`, `X-Real-IP`, `Remote-User` or `X-Forwarded-User`
header). Then every page shows a warning.

The examples below reach Mangarove as `mangarove:8080`, a container on the same Docker network
with `LISTEN=0.0.0.0:8080`. Change that to your own address.

## Things every proxy needs

- **Uploads up to 64 MB.** Restoring a Suwayomi backup sends the file through the proxy. Caddy and
  Traefik allow that by default. nginx needs `client_max_body_size 64m;`.
- **The same login for the whole site.** The installed app and its service worker fetch pages,
  `/static/manifest.json` and `/sw.js` with the browser's cookies, like any page.
- **A session that lasts.** When the login runs out, the installed app keeps working with what is
  on the device and says so. Open the site once and sign in to get everything back.

## Caddy

### With a password only

The simplest login. Make a hash with `caddy hash-password`, then:

```caddy
manga.example.com {
	@feed path /feed/*
	handle @feed {
		reverse_proxy mangarove:8080
	}
	handle {
		basic_auth {
			reader $2a$14$replace.this.with.the.hash.from.caddy.hash-password
		}
		reverse_proxy mangarove:8080
	}
}
```

### With Authelia

```caddy
manga.example.com {
	@feed path /feed/*
	handle @feed {
		reverse_proxy mangarove:8080
	}
	handle {
		forward_auth authelia:9091 {
			uri /api/authz/forward-auth
			copy_headers Remote-User Remote-Groups Remote-Email Remote-Name
		}
		reverse_proxy mangarove:8080
	}
}
```

Add an access control rule for `manga.example.com` in Authelia's configuration, such as
`policy: one_factor` for your own user or group. See
[Authelia's Caddy guide](https://www.authelia.com/integration/proxies/caddy/).

### With Authentik

Make a **Proxy Provider** in **Forward auth (single application)** mode for
`https://manga.example.com`, add it to an application, and to the embedded outpost. Then:

```caddy
manga.example.com {
	@feed path /feed/*
	handle @feed {
		reverse_proxy mangarove:8080
	}
	handle /outpost.goauthentik.io/* {
		reverse_proxy authentik-server:9000
	}
	handle {
		forward_auth authentik-server:9000 {
			uri /outpost.goauthentik.io/auth/caddy
			copy_headers X-Authentik-Username X-Authentik-Groups X-Authentik-Email
			trusted_proxies private_ranges
		}
		reverse_proxy mangarove:8080
	}
}
```

See [Authentik's Caddy guide](https://docs.goauthentik.io/add-secure-apps/providers/proxy/server_caddy/).

## nginx

Both examples go inside a `server` block for `manga.example.com` with your TLS settings.

### With a password only

Make the password file with `htpasswd -c /etc/nginx/mangarove.htpasswd reader` (from
`apache2-utils`), then:

```nginx
client_max_body_size 64m;

location /feed/ {
    proxy_pass http://mangarove:8080;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
}

location / {
    auth_basic "Mangarove";
    auth_basic_user_file /etc/nginx/mangarove.htpasswd;
    proxy_pass http://mangarove:8080;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
}
```

### With Authelia

```nginx
client_max_body_size 64m;

location /internal/authelia/authz {
    internal;
    proxy_pass http://authelia:9091/api/authz/auth-request;
    proxy_set_header X-Original-Method $request_method;
    proxy_set_header X-Original-URL $scheme://$http_host$request_uri;
    proxy_set_header X-Forwarded-For $remote_addr;
    proxy_set_header Content-Length "";
    proxy_set_header Connection "";
    proxy_pass_request_body off;
}

location /feed/ {
    proxy_pass http://mangarove:8080;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
}

location / {
    auth_request /internal/authelia/authz;
    auth_request_set $user $upstream_http_remote_user;
    auth_request_set $redirection_url $upstream_http_location;
    error_page 401 =302 $redirection_url;

    proxy_pass http://mangarove:8080;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
    proxy_set_header Remote-User $user;
}
```

See [Authelia's nginx guide](https://www.authelia.com/integration/proxies/nginx/). For Authentik,
see [its nginx guide](https://docs.goauthentik.io/add-secure-apps/providers/proxy/server_nginx/);
the `/feed/` location stays the same.

## Traefik

Labels on the Mangarove service in Compose. The second router lets `/feed/` through; Traefik
tries the longer rule first, so it wins for those addresses.

```yaml
services:
  mangarove:
    environment:
      LISTEN: 0.0.0.0:8080
    labels:
      - traefik.enable=true
      - traefik.http.services.mangarove.loadbalancer.server.port=8080
      - traefik.http.routers.mangarove.rule=Host(`manga.example.com`)
      - traefik.http.routers.mangarove.entrypoints=websecure
      - traefik.http.routers.mangarove.tls=true
      - traefik.http.routers.mangarove.middlewares=login@docker
      - traefik.http.routers.mangarove-feed.rule=Host(`manga.example.com`) && PathPrefix(`/feed/`)
      - traefik.http.routers.mangarove-feed.entrypoints=websecure
      - traefik.http.routers.mangarove-feed.tls=true
      - traefik.http.routers.mangarove-feed.service=mangarove
```

Then define the `login` middleware, for example on the service of the login provider.

**With Authelia:**

```yaml
      - traefik.http.middlewares.login.forwardauth.address=http://authelia:9091/api/authz/forward-auth
      - traefik.http.middlewares.login.forwardauth.trustForwardHeader=true
      - traefik.http.middlewares.login.forwardauth.authResponseHeaders=Remote-User,Remote-Groups,Remote-Email,Remote-Name
```

**With Authentik** (a Proxy Provider in forward auth mode, as for Caddy above):

```yaml
      - traefik.http.middlewares.login.forwardauth.address=http://authentik-server:9000/outpost.goauthentik.io/auth/traefik
      - traefik.http.middlewares.login.forwardauth.trustForwardHeader=true
      - traefik.http.middlewares.login.forwardauth.authResponseHeaders=X-authentik-username,X-authentik-groups,X-authentik-email
```

Authentik also needs a router for
``Host(`manga.example.com`) && PathPrefix(`/outpost.goauthentik.io/`)`` that points at its own
service. See
[Authentik's Traefik guide](https://docs.goauthentik.io/add-secure-apps/providers/proxy/server_traefik/)
and [Authelia's](https://www.authelia.com/integration/proxies/traefik/).

**With a password only:** a `basicauth` middleware, such as
`traefik.http.middlewares.login.basicauth.users=reader:<hash from htpasswd -nB reader>`.
In Compose labels, write every `$` in the hash as `$$`.

## A unix socket instead of a port

With a socket, Mangarove does not listen on the network at all: only a proxy that can open the
file reaches it. The image listens on `unix:/run/mangarove/mangarove.sock` unless `LISTEN` says
otherwise.

Share the folder with the proxy as a volume:

```yaml
services:
  mangarove:
    # no LISTEN and no ports: the image's socket is used
    volumes:
      - mangarove-data:/data
      - mangarove-socket:/run/mangarove

  caddy:
    image: caddy:2
    volumes:
      - mangarove-socket:/run/mangarove

volumes:
  mangarove-data:
  mangarove-socket:
```

Then point the proxy at the file:

- **Caddy:** `reverse_proxy unix//run/mangarove/mangarove.sock`
- **nginx:** `proxy_pass http://unix:/run/mangarove/mangarove.sock;`

The socket belongs to the user Mangarove runs as (id 3000), and only that user or root may open
it. The official Caddy image runs as root, so it works as it is. nginx's workers run as their own
user and cannot open it; use a port on a private Docker network there. Traefik reaches services
over the network only, so it needs a port too.

The health check uses the same socket, and Mangarove removes an old socket file when it starts.

## Checking that the login works

1. Open `https://manga.example.com` in a private window. The login page of your proxy must come
   first.
2. Ask Mangarove directly from another machine on your network, such as
   `curl http://<server>:8080/`. It must fail: the port should only be published on `127.0.0.1`,
   or not at all.
3. If you use feeds, open your `status.json` address from **Settings > Feeds** in the private
   window. It must answer without a login.
