"""Reading statistics: the headline numbers, one chart by day, week or month with a table, and what
was read most."""
from common import *


def test(browser):
    g = browser.page()
    g.goto(APP + "/stats")
    numbers = g.evaluate("[...document.querySelectorAll('.stat-number')].map(n => +n.textContent)")
    ok("four headline numbers", len(numbers) == 4 and numbers[2] > 0 and numbers[0] <= numbers[2], numbers)
    slots = lambda: g.locator(".stat-slot").count()
    ok("by day: the last 30 days", slots() == 30 and "each day" in g.inner_text("#chart-title"))
    peak = g.evaluate("(() => { const bars = [...document.querySelectorAll('.stat-slot')]; const n = bars.map(b => +b.dataset.tip.match(/: (\\d+)/)[1]); return [Math.max(...n), +document.querySelector('.stat-peak').textContent] })()")
    ok("the highest bar carries its number", peak[0] == peak[1] and peak[0] > 0, peak)
    tip = g.get_attribute(".stat-slot:last-child", "data-tip")
    ok("each bar says its day and count, for hover, focus and screen readers", tip.startswith("Today: ") and "chapter" in tip, tip)
    g.focus(".stat-slot:last-child")
    ok("focus shows the tooltip", g.evaluate("getComputedStyle(document.querySelector('.stat-slot:last-child'), '::after').display") == "block")
    g.click("text=Show as a table")
    ok("the same numbers as a table", g.locator(".stat-table tbody tr").count() == 30)
    shot(g, "stats")

    g.click(".stat-choice:has-text('Week')")
    g.wait_for_url("**by=week")
    ok("by week: 26 weeks", slots() == 26 and g.get_attribute(".stat-choice[aria-current]", "href").endswith("week"))
    g.click(".stat-choice:has-text('Month')")
    g.wait_for_url("**by=month")
    ok("by month: 12 months", slots() == 12)

    first = g.locator(".ranked").first.locator("li").first
    ok("the titles read most lead to their pages", first.locator("a").get_attribute("href").startswith("/m/") and int(first.locator(".ranked-count").inner_text()) > 0)
    ok("and the sources read most are listed", g.locator(".ranked").nth(1).locator("li").count() >= 1)
    ok("the page says what Suwayomi does not keep", "last time each chapter was read" in g.inner_text("main"))
    phone = browser.page(390, 844)
    phone.goto(APP + "/stats")
    ok("nothing is too wide on a phone", not phone.evaluate("document.documentElement.scrollWidth > innerWidth"))
    shot(phone, "stats-phone")


run(test)
