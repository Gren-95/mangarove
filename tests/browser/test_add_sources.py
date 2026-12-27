"""Finding, adding and managing sources without Suwayomi's own page: searching what the repository
offers, installing (and a failing install), choosing languages, switching sources on and off,
their settings, removing one that titles use, and repositories (a wrong address too)."""
from common import *

POST = "([url, body]) => fetch(url, {method: 'POST', headers: {'content-type': 'application/json', 'x-mangarove': '1'}, body: JSON.stringify(body)}).then(r => r.status)"


def names(g):
    return g.eval_on_selector_all("#offered li p.font-medium", "items => items.map(p => p.firstChild.textContent.trim())")


def row(g, pkg):
    return g.locator(f"#offered li[data-pkg='{pkg}']")


def test(browser):
    g = browser.page()

    # Find: what the repository offers, in the languages in use, installed ones first
    g.goto(APP + "/browse")
    ok("Browse has one button for sources", g.locator("main a[href*='/sources']").count() == 1)
    g.click("main a[href$='/sources']")
    folds = {key: g.locator(f"[data-keep={key}]") for key in ("installed", "add", "repos")}
    ok("one page holds the installed ones, those to add and the repositories, each folded", all(f.get_attribute("aria-expanded") == "false" for f in folds.values()) and not g.locator("#installed").is_visible())
    ok("the lines count", "Installed 2" in folds["installed"].inner_text() and "Repositories 1" in folds["repos"].inner_text(), [f.inner_text() for f in folds.values()])
    shot(g, "sources-folded")
    folds["installed"].click()
    folds["repos"].click()
    g.reload()
    ok("parts stay open as they were left, each by itself", g.locator("#installed").is_visible() and g.locator("#repos").is_visible() and not g.locator("#offered").is_visible())
    g.locator("[data-keep=repos]").click()
    g.locator("[data-keep=installed]").click()
    g.goto(APP + "/sources?q=harbor")
    ok("one search goes through the installed ones too", g.locator("#installed > li").count() == 1 and g.locator("#installed").is_visible())
    g.goto(APP + "/sources/add")
    ok("the old address leads here", "/sources?add=1" in g.url, g.url)
    g.wait_for_selector("#offered")
    shown = names(g)
    ok("Add sources lists those not installed yet", "Harbor Comics" not in shown and "Kettle Comics" in shown, shown)
    ok("it starts with the languages in use: many-language ones stay, Spanish ones wait", "Atlas Reader" in shown and "Fjord Scans" not in shown, shown)
    ok("each shows its language, version and repository", "English · 1.4.2 · From Example Repository" in row(g, "org.example.kettle").inner_text())
    ok("icons load only when in view", g.locator("#offered img[loading=lazy]").count() == len(shown))
    g.fill("#find-sources input[name=q]", "kettle")
    g.press("#find-sources input[name=q]", "Enter")
    g.wait_for_url("**q=kettle**")
    ok("searching narrows the list on the server", names(g) == ["Kettle Comics"], names(g))
    g.fill("#find-sources input[name=q]", "")
    g.select_option("select[name=lang]", "es")
    g.wait_for_url("**lang=es**")
    ok("a language can be chosen", names(g) == ["Fjord Scans"], names(g))
    g.select_option("select[name=lang]", "all")
    g.wait_for_url("**lang=all**")
    ok("or all of them", "Harbor Comics" not in names(g) and "Fjord Scans" in names(g), names(g))

    # The content warning: shown, and a filter that is remembered
    g.goto(APP + "/sources/add")
    ok("an extension with a content warning says so", "Content warning" in row(g, "org.example.nightshelf").inner_text())
    g.click("text=Hide content warnings")
    g.wait_for_url("**warn=hide**")
    ok("they can be left out, and the count says how many", "Night Shelf" not in names(g) and "content warning left out" in g.inner_text("#found-count"), g.inner_text("#found-count"))
    g.goto(APP + "/sources/add")
    ok("that choice is remembered", "Night Shelf" not in names(g) and g.locator("a[aria-current]:has-text('Hide content warnings')").count() == 1)
    g.click("text=Hide content warnings")
    g.wait_for_url("**warn=show**")

    # More than a thousand: one page at a time, searched on the server
    mock("/__control", {"many_extensions": True})
    g.goto(APP + "/sources/add?lang=all")
    ok("a long list shows one page at a time", g.locator("#offered li").count() == 50 and "Page 1 of" in g.inner_text("main"), g.locator("#offered li").count())
    g.goto(APP + "/sources/add?lang=all&q=example+source+1234")
    ok("and searching finds one among 1500", names(g) == ["Example Source 1234"], names(g))
    mock("/__control", {"many_extensions": False})

    # Install, then open it
    g.goto(APP + "/sources/add")
    row(g, "org.example.kettle").locator("button[data-ext-install]").click()
    g.wait_for_selector("#offered [data-ready='org.example.kettle']")
    installs = [e["variables"]["i"] for e in changes("updateExtension")]
    ok("Install installs it in Suwayomi", installs == [{"id": "org.example.kettle", "patch": {"install": True}}], installs)
    ok("then offers Open and Browse popular", row(g, "org.example.kettle").locator("a:has-text('Open')").count() == 1)
    with g.expect_navigation():
        row(g, "org.example.kettle").locator("a:has-text('Browse popular')").click()
    ok("Browse popular opens the new source", "Kettle Comics" in g.inner_text("h1"), g.inner_text("h1"))

    # A failing install says why, and can be tried again
    g.goto(APP + "/sources/add")
    row(g, "org.example.broken").locator("button[data-ext-install]").click()
    g.wait_for_selector("#offered li[data-pkg='org.example.broken'] [role=alert]")
    reason = row(g, "org.example.broken").locator("[role=alert]").inner_text()
    ok("a failing install gives the reason", "did not install" in reason and "HTTP error 404" in reason, reason)
    ok("and Try again", row(g, "org.example.broken").locator("button:has-text('Try again')").is_enabled())

    # One extension, many languages: only the chosen ones are switched on
    row(g, "org.example.atlas").locator("button[data-ext-install]").click()
    g.wait_for_selector("#offered form[data-languages]")
    boxes = row(g, "org.example.atlas").locator("input[name=source]")
    checked = [boxes.nth(i).is_checked() for i in range(boxes.count())]
    ok("it asks which languages, with the ones in use chosen", boxes.count() == 4 and checked == [True, False, False, False], checked)
    shot(g, "add-sources-languages")
    boxes.nth(1).check()
    row(g, "org.example.atlas").locator("form[data-languages] button").click()
    g.wait_for_selector("#offered [data-ready='org.example.atlas']")
    g.goto(APP + "/browse")
    listed = g.inner_text("main")
    ok("only those show up in Browse", "Atlas Reader (en)" in listed and "Atlas Reader (es)" in listed and "Atlas Reader (fr)" not in listed, listed[:300])

    # Manage: on and off, with Suwayomi's own setting
    g.goto(APP + "/browse")
    g.click("main a[href$='/sources']")
    g.click("[data-keep=installed]")
    order = g.eval_on_selector_all("#installed > li", "items => items.map(li => li.dataset.pkg)")
    ok("installed ones are listed, those with the most titles first", order[:2] == ["org.example.harbor", "org.example.lantern"], order)
    ok("each says how many titles use it", "titles in your library" in g.inner_text("#installed li[data-pkg='org.example.harbor']"))
    lantern = g.locator("#installed li[data-pkg='org.example.lantern']")
    lantern.locator("summary").click()
    before = len(changes("setSourceMeta"))
    lantern.locator("input[data-source-enable]").uncheck()
    until(g, lambda: len(changes("setSourceMeta")) > before)
    meta = [e["variables"]["i"]["meta"] for e in changes("setSourceMeta")]
    ok("switching off uses the setting of Suwayomi's own page", meta[-1:] == [{"sourceId": "1002", "key": "webUI_isEnabled", "value": "false"}], meta)
    g.goto(APP + "/browse")
    ok("a source switched off leaves Browse", g.locator("a[href$='/browse/1002']").count() == 0)
    g.goto(APP + "/sources?open=org.example.lantern")
    g.locator("#installed li[data-pkg='org.example.lantern'] input[data-source-enable]").check()
    until(g, lambda: changes("setSourceMeta")[-1]["variables"]["i"]["meta"]["value"] == "true")
    ok("and on again", changes("setSourceMeta")[-1]["variables"]["i"]["meta"]["value"] == "true")
    ok("a source without settings has no Settings button", g.locator("#installed li[data-pkg='org.example.lantern'] a:has-text('Settings')").count() == 0)

    # The settings of a source
    g.goto(APP + "/sources?open=org.example.harbor")
    g.click("#installed li[data-pkg='org.example.harbor'] a:has-text('Settings')")
    g.wait_for_selector("#source-settings")
    ok("a source's settings are listed, hidden ones left out", g.locator("#source-settings [data-position]").count() == 4 and "Never shown" not in g.inner_text("main"))
    g.check("#source-settings [data-position='0'] input")
    g.wait_for_function("document.getElementById('settings-state').textContent === 'Saved'")
    g.select_option("#source-settings [data-position='1'] select", "backup")
    until(g, lambda: len(changes("updateSourcePreference")) == 2)
    g.check("#source-settings [data-position='4'] input[value=horror]")
    until(g, lambda: len(changes("updateSourcePreference")) == 3)
    made = [e["variables"]["i"]["change"] for e in changes("updateSourcePreference")]
    ok("each change is saved in Suwayomi, by its place in the list",
       made == [{"position": 0, "switchState": True}, {"position": 1, "listState": "backup"}, {"position": 4, "multiSelectState": ["horror"]}], made)
    g.reload()
    ok("and shows when the page opens again", g.locator("#source-settings [data-position='1'] select").input_value() == "backup")

    # Removing one that titles use: says how many, and offers to move them first
    g.goto(APP + "/sources?open=org.example.harbor")
    harbor = g.locator("#installed li[data-pkg='org.example.harbor']")
    harbor.locator("button[data-ext-remove]").click()
    warning = harbor.locator("[data-remove-warning]")
    ok("removing one in use warns first, with how many titles", warning.is_visible() and "titles in your library use Harbor Comics" in warning.inner_text(), warning.inner_text())
    ok("and offers to move them first", warning.locator("a[href$='/move?extension=org.example.harbor']").count() == 1)
    ok("nothing is removed yet", not [e for e in changes("updateExtension") if e["variables"]["i"]["patch"].get("uninstall")])
    status = g.evaluate(POST, ["/api/sources/remove", {"pkg": "org.example.harbor"}])
    ok("the server refuses too, unless asked to remove it anyway", status == 409, status)
    with g.expect_navigation():
        warning.locator("button:has-text('Remove anyway')").click()
    removed = [e["variables"]["i"]["id"] for e in changes("updateExtension") if e["variables"]["i"]["patch"].get("uninstall")]
    ok("Remove anyway removes it", removed == ["org.example.harbor"] and g.locator("#installed li[data-pkg='org.example.harbor']").count() == 0, removed)
    kettle = g.locator("#installed li[data-pkg='org.example.kettle']")
    kettle.locator("summary").click()
    with g.expect_navigation():
        kettle.locator("button[data-ext-remove]").click()  # unused: only the site's question
        agree(g)
    ok("one nobody uses is removed after a question", g.locator("#installed li[data-pkg='org.example.kettle']").count() == 0)

    # Repositories
    g.goto(APP + "/sources/repos")
    ok("repositories are listed, with how many extensions came from each", "Example Repository" in g.inner_text("#repos") and "come from it" in g.inner_text("#repos"))
    g.fill("#repo-url", "not an address")
    g.click("#repo-add button")
    g.wait_for_selector("#repo-error:not([hidden])")
    ok("a wrong address says why", "not a web address" in g.inner_text("#repo-error"), g.inner_text("#repo-error"))
    g.fill("#repo-url", "https://example.org/missing.json")
    g.click("#repo-add button")
    g.wait_for_function("document.getElementById('repo-error').textContent.includes('could not read')")
    ok("an address without a repository gives Suwayomi's reason", "HTTP error 404" in g.inner_text("#repo-error"), g.inner_text("#repo-error"))
    g.fill("#repo-url", "https://example.org/second/index.min.json")
    with g.expect_navigation():
        g.click("#repo-add button")
    ok("a good address is added", g.locator("#repos li").count() == 2)
    g.goto(APP + "/sources/add?lang=all")
    ok("its extensions can be added, marked with where they come from", "From Second Repository" in row(g, "org.example.second").inner_text())
    g.goto(APP + "/sources/repos")
    for _ in range(2):
        with g.expect_navigation():
            g.click("#repos button[data-repo-remove] >> nth=0")
            agree(g)
    ok("repositories can be removed", g.locator("#repos").count() == 0 and len(changes("removeExtensionStore")) == 2)
    ok("before the first one, it explains that extensions are code from others, run on the server",
       "code written by other people" in g.inner_text("#repo-warning") and "does not suggest" in g.inner_text("#repo-warning"))
    g.fill("#repo-url", "https://example.org/repo/index.min.json")
    g.click("#repo-add button")
    g.wait_for_timeout(300)
    ok("and asks to confirm that first", len(changes("addExtensionStore")) == 2)
    g.goto(APP + "/sources/add")
    ok("with no repository, Add sources says one is needed first", "repository is needed first" in g.inner_text("#no-repos"))
    g.click("#no-repos a")
    g.check("input[name=understood]")
    g.fill("#repo-url", "https://example.org/repo/index.min.json")
    with g.expect_navigation():
        g.click("#repo-add button")
    ok("once confirmed, it is added", g.locator("#repos li").count() == 1)

    # On a phone
    p = browser.page(width=390, height=844)
    p.goto(APP + "/sources/add")
    ok("fits a phone", p.evaluate("document.documentElement.scrollWidth <= innerWidth"), p.evaluate("[document.documentElement.scrollWidth, innerWidth]"))
    shot(p, "add-sources-phone")
    p.goto(APP + "/sources?open=org.example.lantern")
    ok("managing fits a phone too", p.evaluate("document.documentElement.scrollWidth <= innerWidth"))


run(test)
