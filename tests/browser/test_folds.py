"""Parts of pages that fold into one line on phones (ui::fold): folded at first, opened by a tap, kept
as they were left, and always open on wide screens."""
from common import *

PARTS = [("/downloads", "stored", "#stored ul"), ("/downloads", "new-chapters", "#auto-download"), ("/offline", "space", "#device-limit"),
         ("/calendar", "legend", ".cal-legend"), ("/stats", "top-titles", "#fold-top-titles .phone-fold"), ("/stats", "top-tags", "#fold-top-tags .phone-fold")]


def test(browser):
    phone, wide = browser.page(390, 844), browser.page()
    for way, key, inside in PARTS:
        phone.goto(APP + way)
        line, part = phone.locator(f"[data-keep={key}]"), phone.locator(inside).first
        folded = line.is_visible() and not part.is_visible()
        shot(phone, f"fold-{key}")
        line.click()
        opened_up = part.is_visible() and line.get_attribute("aria-expanded") == "true"
        phone.reload()
        ok(f"{way}, {key}: folded, opened by a tap, and kept open", folded and opened_up and part.is_visible(), [folded, opened_up])
        ok("and nothing sticks out sideways", phone.evaluate("document.documentElement.scrollWidth <= innerWidth"))
        wide.goto(APP + way)
        ok("on a wide screen it always shows, without the line", wide.locator(inside).first.is_visible() and not wide.locator(f"[data-keep={key}]").is_visible())
    phone.locator("[data-keep=top-tags]").click()
    phone.reload()
    ok("folding one leaves the others open", not phone.locator("#fold-top-tags .phone-fold").is_visible() and phone.locator("#fold-top-titles .phone-fold").is_visible())

    # The switches above results, in the same row
    phone.goto(APP + "/browse/1001")
    switches = phone.locator("[data-switch]")
    ok("the switches above results are behind one button", not switches.first.is_visible())
    shot(phone, "fold-switches")
    phone.click("[data-phone-fold=result-filters]")
    ok("which shows them", switches.first.is_visible())
    ok("on a wide screen they always show", wide.goto(APP + "/browse/1001") and wide.locator("[data-switch]").first.is_visible())

    phone.goto(APP + "/sources")
    shot(phone, "fold-sources")
    phone.goto(APP + "/sources?add=1")
    phone.wait_for_selector("#offered")
    shot(phone, "fold-sources-add")
    phone.goto(APP + "/maintenance")
    shot(phone, "fold-maintenance")
    phone.goto(APP + "/updates")
    shot(phone, "fold-updates")
    phone.goto(APP + "/browse")
    shot(phone, "fold-browse")


run(test)
