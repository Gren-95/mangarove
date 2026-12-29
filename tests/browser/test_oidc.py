"""Signing in through an identity provider (#2), against the stand-in at /oidc (tests/mock_oidc.py)
and an app started with OIDC_* (tests/run.sh): the whole flow with PKCE, and a wrong state, a wrong
nonce, an expired token, another audience, someone outside the allowed groups, a refusal and a
provider that is down, which leaves sessions from before working."""
import json, os
from common import *

APP_OIDC = os.environ["OIDC_APP"] + BASE


def scenario(g, **what):
    g.request.post(MOCK + "/__oidc", data=json.dumps(what), headers={"content-type": "application/json"})


def provider_sign_in(g, path=f"/m/{MIXED}"):
    g.goto(APP_OIDC + path)  # with only the provider, the login page sends the browser straight there
    g.wait_for_load_state()


def test(browser):
    g = browser.page()
    scenario(g, down=True)
    provider_sign_in(g)
    ok("a provider that is down: the login page says so", "did not answer" in g.inner_text("main") and "/login" in g.url, g.url)
    scenario(g)

    ok("after a problem the login page stays, with the provider's button and no password form",
       "Sign in with Test ID" in g.inner_text("main") and g.locator("input[type=password]").count() == 0)
    provider_sign_in(g)
    ok("with only the provider, opening a page goes there and back without a login page in between", g.url.endswith(f"/m/{MIXED}"), g.url)
    seen = g.request.get(MOCK + "/__oidc").json()
    asked = seen.get("authorize", {})
    ok("it asked with PKCE (S256), a state, a nonce and the groups scope",
       asked.get("code_challenge_method") == "S256" and asked.get("state") and asked.get("nonce") and "groups" in asked.get("scope", ""), asked)
    ok("and the provider found the verifier and the client's secret right", seen.get("token", {}).get("pkce") is True and seen["token"]["basic"], seen)
    names = [c["name"] for c in g.context.cookies()]
    ok("a session of Mangarove's own, and the sign in's cookie gone", "mangarove_session" in names and "mangarove_oidc" not in names, names)
    g.goto(APP_OIDC + "/settings")
    ok("the menu names who signed in", "kim" in g.inner_text("aside form[action$='/logout']"))
    scenario(g, down=True)
    g.goto(APP_OIDC + "/updates")
    ok("while the provider is down, the session keeps working", "/updates" in g.url and g.locator("h1").count() > 0, g.url)
    scenario(g)
    g.goto(APP_OIDC + "/settings")
    g.click("aside form[action$='/logout'] button")
    g.wait_for_load_state()
    ok("signing out stays on the login page, rather than going straight back to the provider",
       "/login" in g.url and "You are signed out." in g.inner_text("main") and "Sign in with Test ID" in g.inner_text("main"), g.url)

    for what, words, settings in [
        ("a wrong state", "started elsewhere", {"state": "wrong"}),
        ("a wrong nonce", "did not check out", {"nonce": "wrong"}),
        ("an expired token", "did not check out", {"expired": True}),
        ("a token for another client", "did not check out", {"audience": "someone-else"}),
        ("someone outside the allowed groups", "not in a group", {"groups": ["others"]}),
        ("a refusal", "did not let you in", {"refuse": True}),
        ("userinfo for someone else than the token", "did not check out", {"short": True, "other_person": True}),
        ("a short token whose userinfo is outside the groups", "not in a group", {"short": True, "groups": ["others"]}),
    ]:
        scenario(g, **settings)
        provider_sign_in(g)
        names = [c["name"] for c in g.context.cookies()]
        ok(f"{what} is refused, and says so", words in g.inner_text("main") and "mangarove_session" not in names, (g.url, g.inner_text("main")[:200]))
    scenario(g)
    g.goto(APP_OIDC + "/login/oidc/callback?code=abc&state=def")
    ok("an answer this browser did not ask for is refused", "started elsewhere" in g.inner_text("main") and "/login" in g.url)
    scenario(g, short=True)
    provider_sign_in(g)
    ok("a short token, as Authelia gives: the name and groups come from userinfo", g.url.endswith(f"/m/{MIXED}"), g.url)
    g.goto(APP_OIDC + "/settings")
    ok("and the name shown is from there", "kim" in g.inner_text("aside form[action$='/logout']") and g.request.get(MOCK + "/__oidc").json().get("userinfo"))


if __name__ == "__main__":
    run(test)
