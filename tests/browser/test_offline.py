"""Reading without a connection, copies of pages, the page shown when the server cannot be reached, and moving
to a new address. Goes through tests/failing_proxy.py, which fails on purpose."""
import atexit, json, subprocess, sys, time
from common import *

KEPT = SPARE * 10000 + 1
MODE = f"/tmp/mode-{BROWSER}"


def mode(name):
    open(MODE, "w").write(name)


mode("ok")
proxy = subprocess.Popen([sys.executable, "/t/failing_proxy.py", PROXY_PORT, MODE, APP_ROOT], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
atexit.register(proxy.terminate)
time.sleep(0.5)


def test(browser):
    g = browser.page(workers="allow")
    g.goto(PROXY + "/offline")
    g.wait_for_function("navigator.serviceWorker.ready.then(() => true)")
    g.reload()
    g.wait_for_function("navigator.serviceWorker.controller !== null", timeout=15000)
    g.evaluate(f"keepChapters(['{KEPT}'])")
    g.wait_for_function(f"'{KEPT}' in JSON.parse(localStorage.getItem('on-device') || '{{}}')", timeout=60000)
    ok("a chapter can be kept on the device", True)

    def offline(name, words, path="/updates"):
        mode(name)
        started = time.time()
        g.goto(PROXY + path, wait_until="commit", timeout=20000)
        g.wait_for_selector("#lost-kept", timeout=15000)
        took = time.time() - started
        reason = g.inner_text("#lost-reason")
        ok(f"{name}: a page says within 5 s why the one asked for is not there, at its address", took < 5 and words in reason and g.url.endswith(path), f"{took:.1f}s {reason!r} {g.url}")
        ok(f"{name}: and leads to the kept chapters", g.inner_text("#lost-kept") == "Read what is kept here (1)", g.inner_text("#lost-kept"))

    def copy(name, words, path, inside):
        mode(name)
        started = time.time()
        g.goto(PROXY + path, wait_until="commit", timeout=20000)
        g.wait_for_selector("#connection:not([hidden])", timeout=15000)
        took, said = time.time() - started, g.inner_text("#connection")
        ok(f"{name}: {path} shows as it last was, saying so", took < 5 and words in said and "how the page was" in said and g.locator(inside).count() > 0, f"{took:.1f}s {said!r}")

    offline("hang", "cannot be reached")
    offline("drop", "cannot be reached")
    offline("down", "not running")
    shot(g, "offline")
    g.click("#lost-kept")
    g.wait_for_selector("#device-list a")
    ok("On this device lists them, saying why there is no more", "not running" in g.inner_text("#device-reason"))
    offline("down", "not running")
    mode("ok")
    g.click("#lost-again")
    g.wait_for_selector(".upd")
    ok("Try again opens the page that was asked for", g.url.endswith("/updates"))
    offline("drop", "cannot be reached", "/history")
    mode("ok")
    g.wait_for_function("!document.getElementById('lost') && !document.documentElement.dataset.offline", timeout=15000)
    ok("once the server answers, the page opens by itself", g.url.endswith("/history"))

    # Pages opened before show as they last were
    for path in ["/", f"/m/{MIXED}"]:
        g.goto(PROXY + path)
    g.wait_for_function(f"caches.keys().then(async (names) => (await (await caches.open(names.find(n => n.startsWith('pages-')))).keys()).some(k => k.url.endsWith('/m/{MIXED}')))", timeout=10000)
    copy("hang", "cannot be reached", "/", ".card")
    copy("drop", "cannot be reached", "/updates", ".upd")
    copy("down", "not running", f"/m/{MIXED}", ".chapter")
    shot(g, "offline-copy")
    copy("drop", "cannot be reached", "/?sort=title", ".card")
    g.evaluate("markChanged()")
    g.goto(PROXY + "/updates", wait_until="commit")
    g.wait_for_selector("#connection:not([hidden])")
    made = g.evaluate("performance.timeOrigin")
    g.wait_for_timeout(2500)
    ok("a copy out of date is not loaded over and over", g.evaluate("performance.timeOrigin") == made)
    mode("ok")
    g.wait_for_function("!document.documentElement.dataset.offline", timeout=15000)
    ok("a copy gives way to the page itself once the server answers", g.locator(".upd").count() > 0 and g.url.endswith("/updates"))
    g.evaluate("fetch(at('/logout'), { method: 'POST' }).catch(() => {})")
    g.wait_for_function("caches.keys().then((names) => !names.some((n) => n.startsWith('pages-')))", timeout=5000)
    ok("signing out leaves no copies", True)
    mode("slow")
    started = time.time()
    g.goto(PROXY + "/history", timeout=30000)
    ok("a slow page is not cut off while the server answers", g.locator("#device").count() == 0 and time.time() - started > 5.5, f"{time.time() - started:.1f}s")
    # A full connection: the question whether the server is there comes back late, while covers
    # still arrive. As when moving a title, with every source's results loading.
    mode("busy")
    g.evaluate(f"setInterval(() => fetch('{at('/cover/1')}?n=' + Math.random()), 300)")
    started = time.time()
    g.goto(PROXY + "/history", timeout=30000)
    ok("nor on a busy connection whose answers come late", g.locator("#device").count() == 0 and time.time() - started > 5.5, f"{time.time() - started:.1f}s")
    mode("ok")
    g.goto(PROXY + "/m/999999")
    ok("the app's own error page is still shown", g.locator("h1").first.inner_text() != "On this device", g.inner_text("h1"))

    # Reading without any connection, progress sent once it is back
    g.context.set_offline(True)
    g.goto(PROXY + f"/r/{KEPT}", wait_until="commit")
    reader_ready(g)
    g.mouse.move(640, 300)
    g.mouse.wheel(0, 300)
    g.evaluate("scrollBy(0, document.querySelector('.part .page').getBoundingClientRect().height + 500)")
    g.wait_for_function("document.getElementById('count').textContent.startsWith('2 ')")
    g.wait_for_function(f"'{KEPT}' in JSON.parse(localStorage.getItem('unsent') || '{{}}')", timeout=5000)
    ok("without a connection a kept chapter opens, and progress waits on the device", not changes("updateChapter"))
    g.context.set_offline(False)
    g.evaluate("dispatchEvent(new Event('online'))")
    until(g, lambda: changes("updateChapter"), 10)
    sent = [e["variables"] for e in changes("updateChapter")]
    ok("once back, the progress reaches the server", sent and sent[-1]["id"] == KEPT and sent[-1]["p"]["lastPageRead"] >= 1, sent[-1:])

    # An old address: unsent progress goes first, then the same page at the new one
    m = browser.page()
    m.route("https://new.example/**", lambda r: r.fulfill(status=200, content_type="text/html", body="<h1>new home</h1>"))
    m.goto(APP + "/offline")
    m.evaluate(f"localStorage.setItem('unsent', JSON.stringify({{ {KEPT + 1}: {{ id: {KEPT + 1}, page: 3, read: false }} }}))")
    m.goto(APP + "/moved/m/2?order=old")
    m.wait_for_url("https://new.example/**", timeout=8000)
    sent = [e["variables"]["id"] for e in changes("updateChapter")]
    ok("moving to a new address sends what the device still holds", sent.count(KEPT + 1) == 1, sent)
    ok("and opens the same page there", m.url == "https://new.example/m/2?order=old", m.url)


run(test)
