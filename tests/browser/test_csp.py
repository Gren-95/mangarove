"""The pages keep to their own Content-Security-Policy, as a real browser enforces it: no inline
styles or scripts. Other tests switch the policy off to drive the pages, so this one keeps it on."""
from common import *

PAGES = ["/", f"/m/{MIXED}", f"/r/{MIXED * 10000 + 3}", "/browse", "/updates", "/history", "/bookmarks", "/downloads", "/not-connected",
         "/settings", "/calendar?", "/stats", "/stats?by=month", "/offline", "/duplicates", "/duplicates/compare?ids=26,38",
         "/duplicates/keep?keep=26&ids=26,38", "/m/60", "/maintenance",
         "/sources", "/sources/add", "/sources/repos", "/sources/s/1001"]
WATCH = "window.violations = []; document.addEventListener('securitypolicyviolation', e => window.violations.push(e.violatedDirective + ' ' + (e.sample || e.blockedURI)));"


def test(browser):
    g = browser.page(csp=True)
    g.add_init_script(WATCH)
    g.goto(APP + "/settings")
    unfold(g)
    g.evaluate("document.body.insertAdjacentHTML('beforeend', '<span style=\"color: red\">x</span>')")
    g.wait_for_timeout(300)
    ok("the policy is really enforced here: an inline style is refused", len(g.evaluate("window.violations")) == 1, g.evaluate("window.violations"))
    for path in PAGES:
        g.goto(APP + path)
        g.wait_for_timeout(600)
        found = g.evaluate("window.violations")
        ok(f"{path} keeps to its Content-Security-Policy", not found, found[:3])
    g.goto(APP + "/stats")
    g.wait_for_timeout(300)
    sizes = g.evaluate("[document.querySelector('.stat-bar.ph-100').getBoundingClientRect().height, document.querySelector('.ranked-bar span').getBoundingClientRect().width]")
    ok("with it, the bars of the statistics still have their length", sizes[0] > 50 and sizes[1] > 50, sizes)


run(test)
