"""The optional connection check: off by default without a request; each state said once after two
failed looks; a short hiccup stays quiet; a hidden tab does not look; and waiting progress is sent
when the connection returns. Looks are started by hand here, so no test waits for a timer."""
import atexit
import subprocess
from common import *

MODE = f"/tmp/connection-mode-{BROWSER}"


def mode(name):
    open(MODE, "w").write(name)


mode("ok")
proxy = subprocess.Popen([sys.executable, "/t/failing_proxy.py", PROXY.rsplit(":", 1)[1], MODE, APP], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
atexit.register(proxy.terminate)
time.sleep(0.5)


def line(g):
    return g.evaluate("(() => { const l = document.getElementById('connection'); return l.hidden ? '' : l.textContent })()")


def look(g, times=1):
    for _ in range(times):
        g.evaluate("lookAtConnection()")


def test(browser):
    mode("ok")
    g = browser.page()
    asked = []
    g.on("request", lambda r: asked.append(r.url) if r.url.endswith("/status") else None)
    g.goto(PROXY + "/updates")
    g.wait_for_timeout(1500)
    ok("off by default: no extra requests", not asked and g.evaluate("document.documentElement.dataset.check") == "off")
    # Looks by hand from here: no timer, so nothing races the test.
    g.evaluate("clearTimeout(connection.timer)")

    # Suwayomi down first: the server remembers Suwayomi's answer for a few seconds.
    mock("/__control", {"down": True})
    look(g)
    ok("one failed look stays quiet", line(g) == "")
    look(g)
    ok("two in a row say that Suwayomi does not answer, and what still works", "Suwayomi is not answering" in line(g) and "still work" in line(g), line(g))
    mock("/__control", {"down": False})

    mode("down")
    look(g, 2)
    ok("a server that does not answer says so", "Cannot reach the server" in line(g), line(g))
    mode("signin")
    look(g, 2)
    ok("a login page means sign in again, not down", "sign in has ended" in line(g) and g.locator("#connection a").count() == 1, line(g))

    # Progress made meanwhile waits, and is sent when the connection returns.
    mode("down")
    look(g, 2)
    g.evaluate(f"saveProgress({{id: {MIXED * 10000 + 33}, page: 2, read: false}})")
    g.wait_for_timeout(500)
    ok("progress waits while the server is away", g.evaluate("Object.keys(unsent.read()).length") == 1)
    mode("ok")
    g.wait_for_timeout(10500)  # until the server asks Suwayomi again
    look(g)
    g.wait_for_function("Object.keys(unsent.read()).length === 0", timeout=5000)
    ok("the line goes away by itself, and the waiting progress is sent", line(g) == "")

    # A short hiccup
    mode("down")
    look(g)
    mode("ok")
    look(g)
    ok("a short hiccup is never shown", line(g) == "")

    # No network
    g.context.set_offline(True)
    look(g, 2)
    ok("no network says so", "No network" in line(g), line(g))
    g.context.set_offline(False)
    look(g)

    # A hidden tab does not look
    before = len(asked)
    g.evaluate("Object.defineProperty(document, 'hidden', {value: true, configurable: true})")
    look(g, 3)
    ok("a hidden tab does not look", len(asked) == before)
    g.evaluate("delete document.hidden")

    # The setting, and About
    g.goto(PROXY + "/settings")
    unfold(g)
    g.check("input[name=check][value='30']", force=True)
    g.wait_for_function("!document.getElementById('connection-state').hidden", timeout=5000)
    ok("switching it on looks at once, and About says how things are", "Mangarove and Suwayomi answer" in g.inner_text("#connection-state"))
    ok("and it is kept on this device", cookie(g, "check") == "30")
    mode("ok")


run(test)
