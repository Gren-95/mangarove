"""A check for new chapters that stops moving on says on what it waits, and what to do."""
from common import *


def test(browser):
    g = browser.page()
    g.goto(APP + "/m/10")
    title = g.inner_text("main h1").strip()
    mock("/__control", {"stuck_check": 10})
    g.goto(APP + "/updates")
    ok("a running check shows how far it is", "Checking 7 of 10" in g.inner_text("#check"))
    ok("not called stuck at once", g.locator("#check [data-stalled]").count() == 0)
    g.wait_for_selector("#check [data-stalled]", timeout=15000)
    text = g.inner_text("#check [data-stalled]")
    ok("held up, it names the title and its source", title in text and ("Harbor Comics" in text or "Lantern Scans" in text), text)
    ok("and says what to do", "restart Suwayomi" in text)
    shot(g, "updates-stuck")
    g.click("button[data-check=stop]")
    until(g, lambda: g.locator("#check [data-stalled]").count() == 0, 10)
    ok("stopped, the warning goes", g.locator("#check [data-stalled]").count() == 0)


run(test)
