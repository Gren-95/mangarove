"""The built-in login (#1), against a second app started with AUTH_USER and AUTH_PASSWORD_HASH
(tests/run.sh): pages go to the login page and back, everything else is refused without a session,
a wrong name and a wrong password get the same answer, sign out really ends the session, and five
wrong tries rest the login."""
import os
from common import *

AUTH = os.environ["AUTH_APP"] + BASE
LOGIN_FAILED = "That name and password do not match."


def sign_in(g, user, password):
    g.fill("input[name=user]", user)
    g.fill("input[name=password]", password)
    g.click("form button")
    g.wait_for_load_state()


def test(browser):
    g = browser.page()
    g.goto(AUTH + f"/m/{MIXED}")
    ok("a page goes to the login page first", "/login?next=" in g.url and g.locator("input[type=password]").count() == 1, g.url)
    ok("which loads no scripts", g.locator("script").count() == 0)
    shot(g, "login")
    plain = {"accept": "*/*"}
    for path in [f"/cover/{MIXED}", "/static/nav.js", "/status", f"/r/{MIXED * 10000 + 3}", "/settings", "/api/library", "/static/manifest.json"]:
        status = g.request.get(AUTH + path, headers=plain, max_redirects=0).status
        ok(f"{path} is refused without a session", status == 401, status)
    ok("so is a change", g.request.post(AUTH + "/api/progress", data="{}", headers={"x-mangarove": "1", "content-type": "application/json"}).status == 401)
    for path in ["/healthz", "/static/app.css", "/login"]:
        ok(f"{path} stays open", g.request.get(AUTH + path).status == 200)

    sign_in(g, "reader", "wrong")
    ok("a wrong password says so", LOGIN_FAILED in g.inner_text("main") and "/login" in g.url)
    sign_in(g, "someone", "open sesame")
    ok("a wrong name gets the very same answer", LOGIN_FAILED in g.inner_text("main"))
    sign_in(g, "reader", "open sesame")
    ok("the right ones go back to the page asked for", g.url.endswith(f"/m/{MIXED}") and g.locator("h1").count() > 0, g.url)
    session = next((c for c in g.context.cookies() if c["name"] == "mangarove_session"), None)
    ok("the session cookie cannot be read by scripts and stays on this site",
       session and session["httpOnly"] and session["sameSite"] == "Lax" and len(session["value"]) == 64, session)
    ok("with it, the rest opens", g.request.get(AUTH + "/static/nav.js", headers=plain).status == 200)

    g.context.clear_cookies()
    g.evaluate("() => { fetch(at('/status')); }")
    g.wait_for_url("**/login?next=*", timeout=5000)
    ok("signed out while a page is open: what a script asks for goes to the login page, and back after",
       "next=%2Fm%2F" in g.url and g.locator("input[type=password]").count() == 1, g.url)
    sign_in(g, "reader", "open sesame")
    ok("which comes back to that page", g.url.endswith(f"/m/{MIXED}"), g.url)
    g.goto(AUTH + "/updates")
    g.context.clear_cookies()
    g.locator("main a[href*='/r/']:visible").first.click()
    g.wait_for_url("**/login?next=*")
    sign_in(g, "reader", "open sesame")
    reader_ready(g)
    with g.expect_navigation():
        g.evaluate("document.querySelector('#top a[data-back]').click()")
    ok("back from a chapter signed in for leads to its title", "/m/" in g.url and "/login" not in g.url, g.url)
    with g.expect_navigation():
        g.evaluate("document.querySelector('main a[data-back]').click()")
    ok("and that to the page before, not to the login", g.url.endswith("/updates"), g.url)
    session = next((c for c in g.context.cookies() if c["name"] == "mangarove_session"), None)
    refusal = browser.page().request.get(AUTH + "/static/nav.js", headers={"accept": "*/*"}, max_redirects=0)
    ok("the refusal itself is a page that forwards to the login page", 'http-equiv="refresh"' in refusal.text() and "/login?next=" in refusal.text())
    g.goto(AUTH + "/settings")
    ok("the menu says who is signed in", "reader" in g.inner_text("aside form[action$='/logout']"))
    ok("on a phone, More has the way out too", g.locator("dialog#more form[action$='/logout'] button").count() == 1)
    g.click("aside form[action$='/logout'] button")
    g.wait_for_load_state()
    ok("signing out goes to the login page", "/login" in g.url, g.url)
    g.context.add_cookies([{"name": "mangarove_session", "value": session["value"], "url": AUTH}])
    ok("and the old session no longer opens anything", g.request.get(AUTH + "/static/nav.js", headers=plain).status == 401)

    g.goto(AUTH + "/login?next=https://elsewhere.example/")
    sign_in(g, "reader", "open sesame")
    ok("after signing in it only goes back to this site", g.url.rstrip("/") == AUTH.rstrip("/") or g.url.startswith(AUTH + "/?"), g.url)

    other = browser.page()
    refused = other.request.post(AUTH + "/login", form={"user": "reader", "password": "open sesame", "next": "/"}, headers={"sec-fetch-site": "cross-site"}, max_redirects=0)
    ok("a form sent from another site is refused", refused.status == 403, refused.status)
    for _ in range(5):
        other.request.post(AUTH + "/login", form={"user": "reader", "password": "guess"}, max_redirects=0)
    resting = other.request.post(AUTH + "/login", form={"user": "reader", "password": "open sesame"}, max_redirects=0)
    ok("after five wrong tries even the right password waits", resting.status == 429 and "Too many tries" in resting.text(), resting.status)
    ok("while a session from before keeps working", g.request.get(AUTH + "/static/nav.js", headers=plain).status == 200)


if __name__ == "__main__":
    run(test)
