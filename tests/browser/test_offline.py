"""Reading without a connection, the page shown when the server cannot be reached, and moving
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
        g.wait_for_selector("#device-list a", timeout=15000)
        took = time.time() - started
        reason = g.inner_text("#device-reason")
        ok(f"{name}: the kept chapters show within 5 s, saying why", took < 5 and words in reason, f"{took:.1f}s {reason!r}")

    offline("hang", "cannot be reached")
    offline("drop", "cannot be reached")
    offline("down", "not running")
    shot(g, "offline")
    mode("ok")
    g.click("#device-again")
    g.wait_for_function("!document.getElementById('device')")
    ok("Try again opens the page that was asked for", g.url.endswith("/updates"))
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
