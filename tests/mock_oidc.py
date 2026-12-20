"""A stand-in identity provider at /oidc, for test_oidc: discovery, signing keys, authorize and token
endpoints. Its RSA key is made at start, in plain Python, and signs RS256 ID tokens. It checks the
client's secret and the PKCE verifier, and remembers what it was asked.

POST /__oidc changes what it does next: {"user", "groups", "nonce": "wrong", "expired": true,
"audience": "...", "state": "wrong", "refuse": true, "down": true, "short": true (name and groups
only from userinfo, as Authelia since 4.39), "other_person": true (userinfo for someone else)}. GET /__oidc says what it saw."""
import base64, hashlib, json, secrets, time, urllib.parse

CLIENT, SECRET = "mangarove", "client-secret"


def _prime(bits):
    while True:
        # The top two bits set, so the product of two is a full 2048 bits, as aws-lc wants at least.
        n = secrets.randbits(bits) | (3 << (bits - 2)) | 1
        if all(n % p for p in (3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)) and _probably_prime(n):
            return n


def _probably_prime(n, rounds=24):
    d, r = n - 1, 0
    while d % 2 == 0:
        d, r = d // 2, r + 1
    for _ in range(rounds):
        x = pow(secrets.randbelow(n - 3) + 2, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(r - 1):
            x = pow(x, 2, n)
            if x == n - 1:
                break
        else:
            return False
    return True


def _key():
    e = 65537
    while True:
        p, q = _prime(1024), _prime(1024)
        phi = (p - 1) * (q - 1)
        if p != q and phi % e:
            return p * q, e, pow(e, -1, phi)


N, E, D = _key()
KID = "test-key"
SCENARIO = {}
SEEN = {}
CODES = {}
ACCESS = {}  # access token: the claims userinfo answers with


def reset():
    SCENARIO.clear()
    SEEN.clear()
    CODES.clear()
    ACCESS.clear()


def b64(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def number(n):
    return b64(n.to_bytes((n.bit_length() + 7) // 8, "big"))


def sign(claims):
    header = b64(json.dumps({"alg": "RS256", "typ": "JWT", "kid": KID}).encode())
    body = b64(json.dumps(claims).encode())
    signed = f"{header}.{body}".encode()
    # RSASSA-PKCS1-v1_5 with SHA-256
    digest_info = bytes.fromhex("3031300d060960864801650304020105000420") + hashlib.sha256(signed).digest()
    size = (N.bit_length() + 7) // 8
    message = b"\x00\x01" + b"\xff" * (size - len(digest_info) - 3) + b"\x00" + digest_info
    signature = pow(int.from_bytes(message, "big"), D, N).to_bytes(size, "big")
    return f"{header}.{body}.{b64(signature)}"


def handle(handler, method):
    """Answers a request under /oidc or /__oidc; False when it is not one."""
    path, _, query = handler.path.partition("?")
    args = dict(urllib.parse.parse_qsl(query))
    base = f"http://{handler.headers.get('Host')}/oidc"
    if path == "/__oidc":
        if method == "POST":
            SCENARIO.clear()
            SCENARIO.update(handler.body())
        return handler.send(200, SEEN) or True
    if not path.startswith("/oidc/"):
        return False
    if SCENARIO.get("down"):
        return handler.send(503, {"error": "down"}) or True
    if path == "/oidc/.well-known/openid-configuration":
        return handler.send(200, {
            "issuer": base, "authorization_endpoint": f"{base}/authorize", "token_endpoint": f"{base}/token",
            "jwks_uri": f"{base}/jwks", "response_types_supported": ["code"], "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["RS256"], "code_challenge_methods_supported": ["S256"],
            "userinfo_endpoint": f"{base}/userinfo",
            "token_endpoint_auth_methods_supported": ["client_secret_basic", "client_secret_post"]}) or True
    if path == "/oidc/userinfo":
        token = handler.headers.get("Authorization", "")[7:]
        SEEN["userinfo"] = True
        info = ACCESS.get(token)
        if info is None:
            return handler.send(401, {"error": "invalid_token"}) or True
        return handler.send(200, info) or True
    if path == "/oidc/jwks":
        return handler.send(200, {"keys": [{"kty": "RSA", "kid": KID, "use": "sig", "alg": "RS256", "n": number(N), "e": number(E)}]}) or True
    if path == "/oidc/authorize":
        SEEN["authorize"] = args
        target = args.get("redirect_uri", "")
        if SCENARIO.get("refuse"):
            back = {"error": "access_denied", "state": args.get("state", "")}
        else:
            code = secrets.token_hex(8)
            CODES[code] = {"nonce": args.get("nonce"), "challenge": args.get("code_challenge"), "redirect_uri": target}
            back = {"code": code, "state": "not-the-state" if SCENARIO.get("state") == "wrong" else args.get("state", "")}
        handler.send_response(302)
        handler.send_header("Location", f"{target}?{urllib.parse.urlencode(back)}")
        handler.send_header("Content-Length", "0")
        handler.end_headers()
        return True
    if path == "/oidc/token" and method == "POST":
        form = dict(urllib.parse.parse_qsl(handler.rfile.read(int(handler.headers.get("Content-Length", 0))).decode()))
        auth = handler.headers.get("Authorization", "")
        # RFC 6749 2.3.1: the id and secret are form-encoded before base64, so decode each.
        basic = base64.b64decode(auth[6:]).decode() if auth.startswith("Basic ") else ""
        basic = ":".join(urllib.parse.unquote_plus(part) for part in basic.split(":", 1)) if basic else ""
        SEEN["token"] = {"basic": bool(basic), "grant_type": form.get("grant_type")}
        if basic != f"{CLIENT}:{SECRET}" and form.get("client_secret") != SECRET:
            return handler.send(401, {"error": "invalid_client"}) or True
        started = CODES.pop(form.get("code", ""), None)
        verifier = form.get("code_verifier", "")
        pkce = started is not None and b64(hashlib.sha256(verifier.encode()).digest()) == started["challenge"]
        SEEN["token"]["pkce"] = pkce
        if not started or not pkce or form.get("redirect_uri") != started["redirect_uri"]:
            return handler.send(400, {"error": "invalid_grant"}) or True
        now = int(time.time())
        person = {"preferred_username": SCENARIO.get("user", "kim"), "groups": SCENARIO.get("groups", ["readers"])}
        access = secrets.token_hex(8)
        ACCESS[access] = {"sub": "person-2" if SCENARIO.get("other_person") else "person-1", **person}
        claims = {
            "iss": base, "aud": SCENARIO.get("audience", CLIENT), "sub": "person-1", "iat": now,
            "exp": now - 600 if SCENARIO.get("expired") else now + 300,
            "nonce": "not-the-nonce" if SCENARIO.get("nonce") == "wrong" else started["nonce"],
            **({} if SCENARIO.get("short") else person),
        }
        return handler.send(200, {"access_token": access, "token_type": "Bearer", "expires_in": 300, "id_token": sign(claims)}) or True
    return handler.send(404, {"error": "not found"}) or True
