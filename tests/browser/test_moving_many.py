"""Moving many titles to another source at once."""
from common import *

SAME, MORE, FEWER, TWO_MATCHES, NONE = 10, 11, 13, 14, 16   # their copies: 60, 61, 62, 63 (and 64), none


def state(g, old):
    return g.inner_text(f"#moves li[data-old='{old}']")


def test(browser):
    g = browser.page()
    titles = [SAME, MORE, FEWER, TWO_MATCHES, NONE]
    g.goto(APP + "/move?titles=" + ",".join(map(str, titles)))
    ok("the move page names the titles and offers the other sources", "Move 5 titles" in g.inner_text("h1") and g.locator("#move-sources li").count() == 1)
    mock("/__control", {"source_faults": {}})
    g.click("text=Look for them")
    g.wait_for_url("**/moves")
    g.wait_for_function("!document.querySelector('#moves [data-busy]')", timeout=60000)
    shot(g, "moves")
    ok("a title with the same chapters is found", "Lantern Scans" in state(g, SAME) and "missing" not in state(g, SAME))
    ok("one with fewer chapters says how many are missing", "2 chapters missing" in state(g, FEWER), state(g, FEWER))
    ok("of two matches, the one by the same author is suggested", "1 other match" in state(g, TWO_MATCHES) and "Someone Else" not in state(g, TWO_MATCHES), state(g, TWO_MATCHES))
    ok("a title that is not there says so", "No title with this name" in state(g, NONE), state(g, NONE))
    ok("nothing moved before it is accepted", not changes("updateMangas") and not [e for e in changes("updateManga") if e["variables"].get("in")])

    accept_all = g.locator("[data-moves-all=accept_sure]")
    ok("Accept all takes only exact matches that keep every chapter", "Accept 3 exact matches" in accept_all.inner_text(), accept_all.inner_text())
    accept_all.click()
    g.wait_for_function(f"document.querySelector(\"#moves li[data-old='{SAME}']\").innerText.includes('Moved')", timeout=30000)
    g.wait_for_function("!document.querySelector('#moves [data-busy]')", timeout=30000)
    moved_in = sorted(e["variables"]["id"] for e in changes("updateManga") if e["variables"]["in"])
    ok("those three moved, the one missing chapters did not", moved_in == [60, 61, 63], moved_in)
    ok("what was read comes along", any(e["variables"]["ids"] and e["variables"]["ids"][0] // 10000 == 60 for e in changes("updateChapters")))

    # The one with fewer chapters, by hand: accept it anyway
    g.locator(f"#moves li[data-old='{FEWER}'] [data-move-item=accept]").click()
    g.wait_for_function(f"document.querySelector(\"#moves li[data-old='{FEWER}']\").innerText.includes('Moved')", timeout=30000)
    ok("a title can still be accepted one by one", any(e["variables"] == {"id": 62, "in": True} for e in changes("updateManga")))

    # The one that was not found: look by hand, and use it in the list
    g.locator(f"#moves li[data-old='{NONE}'] >> text=Look by hand").click()
    g.wait_for_url(f"**/m/{NONE}/move?list=1")
    ok("looking by hand keeps to the list", "list=1" in g.url)
    g.goto(APP + f"/m/{NONE}/move/50?list=1")
    ok("before deciding, the new title's page and a way out are there", g.get_attribute("#move-cancel", "href") == "/moves" and g.locator("main a[href='/m/50']").count() == 2)
    g.click("main a[href='/m/50'] >> nth=1")
    g.wait_for_url("**/m/50")
    g.go_back()
    g.wait_for_url("**/move/50?list=1")
    g.click("text=Use this one in the move list")
    g.wait_for_url("**/moves")
    g.wait_for_function(f"document.querySelector(\"#moves li[data-old='{NONE}']\").innerText.includes('Moved')", timeout=30000)
    ok("a title picked by hand is moved from the list", any(e["variables"] == {"id": 50, "in": True} for e in changes("updateManga")))
    g.click("[data-moves-all=clear]")
    g.wait_for_function("document.getElementById('moves').innerText.includes('Nothing is being moved')")
    ok("a finished list can be cleared", True)

    # A source that does not answer
    mock("/__control", {"source_faults": {"1002": "fail"}})
    g.goto(APP + f"/move?titles={SAME + 10}")
    g.click("text=Look for them")
    g.wait_for_url("**/moves")
    g.wait_for_function("!document.querySelector('#moves [data-busy]')", timeout=60000)
    ok("a source that does not answer is named", "Lantern Scans" in g.inner_text("#moves") and "site itself has a fault" in g.inner_text("#moves"), g.inner_text("#moves")[:200])

    # Cancelled while it looks: what is left is skipped, and stays so once the source answers
    mock("/__control", {"source_faults": {"1002": "slow"}})
    g.click("[data-moves-all=clear]")
    g.wait_for_function("document.getElementById('moves').innerText.includes('Nothing is being moved')")
    g.goto(APP + f"/move?titles={SAME + 10},{SAME + 12},{SAME + 13}")
    g.click("text=Look for them")
    g.wait_for_url("**/moves")
    g.click("[data-moves-all=stop]")
    g.wait_for_function("document.querySelector('#moves').innerText.includes('3 skipped')")
    g.wait_for_timeout(4000)
    g.reload()
    ok("the rest of a list can be cancelled", "3 skipped" in g.inner_text("#moves") and not g.locator("[data-moves-all=stop]").count(), g.inner_text("#moves")[:200])
    mock("/__control", {"source_faults": {}})

    # One title: the question can be left again
    moved = len(changes("updateManga"))
    g.goto(APP + f"/m/{SAME + 10}/move/50")
    g.wait_for_selector("#move-cancel")
    g.click("#move-cancel")
    g.wait_for_url(f"**/m/{SAME + 10}")
    ok("one title: Cancel goes back to it, and nothing moved", len(changes("updateManga")) == moved)

    # From the selection bar of the library
    g.goto(APP + "/?sort=title")
    g.click("#select-start")
    g.locator("#cards .card").first.click()
    g.click("[data-select=move]")
    g.wait_for_url("**/move?titles=**")
    ok("Move in the selection bar opens the move page", True)


run(test)
