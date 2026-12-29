"""Saved data: exporting and importing settings, and damaged storage on the device."""
import json, tempfile
from common import *


def export(g):
    unfold(g)  # after a reload
    with g.expect_download() as download:
        g.click("#export")
    return json.loads(open(download.value.path()).read())


def import_file(g, content):
    path = tempfile.mktemp(suffix=".json")
    with open(path, "w") as out:
        out.write(content if isinstance(content, str) else json.dumps(content))
    g.set_input_files("#import", path)


def answer(g):
    """What the site's own dialog says, answered with its main button."""
    g.wait_for_selector("#ask[open]")
    text = g.inner_text("#ask-text")
    g.click("#ask-yes")
    return text


def automation(g):
    return json.loads(g.locator("#export").get_attribute("data-automation"))


def test(browser):
    g = browser.page()
    g.goto(APP + "/settings")
    unfold(g)
    g.select_option("select[name=theme]", "light")
    g.locator("#automation-form label:has(input[name=ahead][value='5'])").click()
    g.wait_for_timeout(300)
    g.reload()
    saved = export(g)
    ok("the export holds automation and this device's settings", saved["mangarove"] == "settings" and saved["automation"]["ahead"] == 5
       and saved["device"].get("mangarove_theme") == "light", saved)

    g.select_option("select[name=theme]", "dark")
    g.locator("#automation-form label:has(input[name=ahead][value='2'])").click()
    g.wait_for_timeout(300)
    g.reload()
    unfold(g)
    with g.expect_navigation():
        import_file(g, saved)
        agree(g)
    ok("importing brings both back", g.evaluate("document.documentElement.dataset.theme") == "light" and automation(g)["ahead"] == 5,
       (g.evaluate("document.documentElement.dataset.theme"), automation(g)))

    import_file(g, "{not json")
    said = answer(g)
    ok("a file that is not ours is refused", "not a settings file" in said, said)
    import_file(g, dict(saved, format=99))
    said = answer(g)
    ok("one from a newer Mangarove is refused", "newer" in said, said)
    import_file(g, dict(saved, automation=dict(saved["automation"], ahead=7), device={"mangarove_theme": "black"}))
    asked = answer(g)
    said = answer(g)
    ok("settings the server does not accept change nothing", "Replace" in asked and "not accepted" in said and cookie(g, "theme") == "light", said)
    with g.expect_navigation():
        import_file(g, dict(saved, device={"mangarove_theme": "dark", "mangarove_gap": "x; domain=example.com", "other": "1"}))
        agree(g)
    ok("only Mangarove's own settings with plain values are taken", cookie(g, "theme") == "dark" and cookie(g, "gap") == ""
       and "other=" not in g.evaluate("document.cookie"), g.evaluate("document.cookie"))

    # Damaged storage on the device: kept aside, and the pages go on.
    g.evaluate("localStorage.setItem('places', '{broken'); localStorage.setItem('on-device', '[1, 2]')")
    g.goto(APP + f"/r/{LONG_STRIP * 10000 + 1}")
    reader_ready(g)
    g.mouse.wheel(0, 1500)
    g.wait_for_timeout(500)
    ok("the reader works with damaged storage, which is kept aside",
       g.evaluate("localStorage.getItem('places-damaged')") == "{broken" and g.evaluate("typeof JSON.parse(localStorage.getItem('places') || '{}')") == "object")
    g.goto(APP + "/offline")
    ok("so does the page of chapters on this device", g.evaluate("localStorage.getItem('on-device-damaged')") == "[1, 2]")
    shot(g, "saved-data")


run(test)
