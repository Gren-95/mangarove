"""Whether each source still answers: the dots, checking now, and the rules for red."""
import time
from common import *

HARBOR, LANTERN = "1001", "1002"


def dot(g, source):
    """The class and tooltip of a source's dot on Browse."""
    return g.evaluate(f"(d => [d.className, d.title])(document.querySelector('a[href$=\"/browse/{source}\"] .dot'))")


def check_all(g):
    g.goto(APP + "/browse")
    g.click("#sources [data-open=source-checks]")
    g.click("button[data-sources-check='']")
    # First the round starts (the button stops saying Check now), then it ends: waiting only for the
    # end could return before the start, and the next round would meet this one.
    g.wait_for_function("!document.querySelector('button[data-sources-check=\"\"]')?.textContent.includes('Check now')", timeout=10000)
    g.wait_for_function("document.querySelector('button[data-sources-check=\"\"]') && document.querySelector('button[data-sources-check=\"\"]').textContent.includes('Check now')", timeout=60000)


def test(browser):
    g = browser.page()
    g.goto(APP + "/browse")
    ok("before any check the dots are grey", "dot-unknown" in dot(g, HARBOR)[0] and "Not checked yet" in dot(g, HARBOR)[1])

    mock("/__control", {"source_faults": {LANTERN: "fail"}})
    check_all(g)
    ok("a source that answers is green, with how long it took", "dot-answering" in dot(g, HARBOR)[0] and " s." in dot(g, HARBOR)[1], dot(g, HARBOR))
    ok("one failure is not red yet", "dot-slow" in dot(g, LANTERN)[0] and "once" in dot(g, LANTERN)[1], dot(g, LANTERN))
    shot(g, "browse-status")
    check_all(g)
    ok("two failures in a row are red, with the reason", "dot-failing" in dot(g, LANTERN)[0] and "site itself has a fault" in dot(g, LANTERN)[1], dot(g, LANTERN))
    ok("Browse says how many do not answer", "1 source does not answer" in g.inner_text("main"))
    g.click("#sources [data-open]:has-text('does not answer')")
    g.click("text=Only those that answer")
    g.wait_for_url("**answering=1")
    ok("and can leave them out", g.locator(f"a[href$='/browse/{LANTERN}']").count() == 0 and g.locator(f"a[href$='/browse/{HARBOR}']").count() == 1)

    mock("/__control", {"source_faults": {HARBOR: "slow"}})
    started = time.time()
    check_all(g)
    ok("a slow source is yellow", "dot-slow" in dot(g, HARBOR)[0] and "slowly" in dot(g, HARBOR)[1], dot(g, HARBOR))
    ok("one answer makes a failing source green again", "dot-answering" in dot(g, LANTERN)[0])
    # The round's own asks (each source's popular titles, page 1) one after another: the one after the
    # slow source waits for its answer. Other asks of the same app, such as a search left loading by
    # an earlier test, are not the round's.
    asks = [(round(e["at"] - started, 1), e["variables"]["i"]["source"], e["variables"]["i"].get("type"), e["variables"]["i"].get("page"))
            for e in changes("fetchSourceManga") if e["at"] >= started]
    # Each ask is logged when it starts and again when it is answered; the slow source's last entry
    # is its answer. The round must ask the next source only after it: its last ask of LANTERN comes
    # after HARBOR answered. (Asks of the same app from elsewhere, seen in full runs, do not count.)
    harbor = [at for at, source, kind, _ in asks if kind == "POPULAR" and source == HARBOR]
    answered = [at for at in harbor if at >= 10]  # the first is the slow answer; later ones are from elsewhere
    lantern = [at for at, source, kind, _ in asks if kind == "POPULAR" and source == LANTERN]
    ok("sources are never asked two at a time", answered and lantern and max(lantern) >= min(answered), asks)

    # One source, from its own page
    mock("/__control", {"source_faults": {HARBOR: "fail_once"}})
    g.goto(APP + f"/browse/{HARBOR}")
    before = len(changes("fetchSourceManga"))
    g.click(f"button[data-sources-check='{HARBOR}']")
    g.wait_for_load_state()
    g.wait_for_function("document.querySelector('h1 .dot') && !document.querySelector('[data-sources-check]').disabled", timeout=30000)
    asked = [e["variables"]["i"]["source"] for e in changes("fetchSourceManga")[before:]]
    ok("Check on a source asks only that one", LANTERN not in asked and HARBOR in asked, asked)

    # The dot on the page of a title, and the setting
    g.goto(APP + f"/m/{MIXED}")
    ok("the page of a title shows its source's dot", g.locator("main .dot").count() == 1)
    g.goto(APP + "/automation")
    g.select_option("select[name=source_checks]", "6")
    g.wait_for_function("document.getElementById('automation-state').textContent === 'Saved'")
    g.evaluate("document.getElementById('automation-state').textContent = ''")
    g.locator("#automation label:has(input[name=clean][value='1'])").click()  # another setting, saved with it
    g.wait_for_function("document.getElementById('automation-state').textContent === 'Saved'")
    g.reload()
    ok("how often to check is kept, also when other automation settings change", g.input_value("select[name=source_checks]") == "6")


run(test)
