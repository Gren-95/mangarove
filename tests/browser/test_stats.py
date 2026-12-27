"""Reading statistics: the headline numbers, one chart by day, week or month with a table, and what
was read most."""
from common import *


def test(browser):
    g = browser.page()
    g.goto(APP + "/stats")
    numbers = g.evaluate("[...document.querySelectorAll('.stat-number')].map(n => +n.textContent)")
    ok("four headline numbers", len(numbers) == 4 and numbers[2] > 0 and numbers[0] <= numbers[2], numbers)
    slots = lambda: g.locator(".stat-chart").first.locator(".stat-slot").count()
    ok("by day: the last 14 days", slots() == 14 and "each day" in g.inner_text("#chart-title"))
    peak = g.evaluate("(() => { const bars = [...document.querySelector('.stat-chart').querySelectorAll('.stat-slot')]; return [bars.map(b => +b.dataset.tip.match(/: (\\d+)/)[1]), bars.map(b => +(b.querySelector('.stat-value')?.textContent ?? 0))] })()")
    ok("every bar carries its number", peak[0] == peak[1] and max(peak[0]) > 0, peak)
    axis = lambda: g.evaluate("[...document.querySelector('.stat-axis').children].map(s => s.innerText.trim())")
    ok("every day is labelled, the month once", all(axis()) and axis()[-1].split()[0].isdigit() and 1 <= sum("\n" in a for a in axis()) <= 2, axis())
    ok("this week and month stand beside the last ones", "last week" in g.inner_text(".stat-tiles") and "last month" in g.inner_text(".stat-tiles"))
    tip = g.get_attribute(".stat-chart >> nth=0 >> .stat-slot:last-child", "data-tip")
    ok("each bar says its day and count, for hover, focus and screen readers", tip.startswith("Today: ") and "chapter" in tip, tip)
    g.focus(".stat-chart >> nth=0 >> .stat-slot:last-child")
    ok("focus shows the tooltip", g.evaluate("getComputedStyle(document.querySelector('.stat-chart .stat-slot:last-child'), '::after').display") == "block")
    g.locator("text=Show as a table").first.click()
    ok("the hours as a table", g.locator(".stat-table").first.locator("tbody tr").count() == 24)
    hours = g.locator("[aria-labelledby=hours-title] .stat-slot")
    days = g.locator("[aria-labelledby=weekdays-title] .stat-slot")
    ok("when reading happens: by hour and by day of the week", hours.count() == 24 and days.count() == 7
       and hours.first.get_attribute("data-tip").startswith("00:00 to 01:00: ") and days.first.get_attribute("data-tip").startswith("Monday: "))
    ok("they add up to everything read", sum(int(t.split(": ")[1].split()[0]) for t in hours.evaluate_all("s => s.map(x => x.dataset.tip)")) == numbers[2])
    tag = g.locator("[aria-labelledby=tags-title] li a").first
    ok("the tags read most lead to the library with that tag", "tag=" in tag.get_attribute("href"))
    g.locator("[aria-labelledby=hours-title]").scroll_into_view_if_needed()
    shot(g, "stats")

    g.click(".stat-choice:has-text('Week')")
    g.wait_for_url("**by=week")
    ok("by week: weeks, from the first one with something read", 6 <= slots() <= 12 and all(axis()) and g.get_attribute(".stat-choice[aria-current]", "href").endswith("week"))
    g.click(".stat-choice:has-text('Month')")
    g.wait_for_url("**by=month")
    names = [a.split("\n")[0] for a in axis()]
    ok("by month: one bar for each month, all named", 6 <= slots() <= 12 and len(set(names)) == slots() and all(n.isalpha() for n in names) and "each month" in g.inner_text("#chart-title"), axis())
    shot(g, "stats-month")

    first = g.locator(".ranked").first.locator("li").first
    ok("the titles read most lead to their pages", own(first.locator("a").get_attribute("href")).startswith("/m/") and int(first.locator(".ranked-count").inner_text()) > 0)
    ok("and the sources read most are listed", g.locator(".ranked").nth(1).locator("li").count() >= 1)
    ok("the page says what Suwayomi does not keep", "last time each chapter was read" in g.inner_text("main"))
    hours = g.evaluate("[...document.querySelectorAll('.stat-table')].map(t => [...t.querySelectorAll('tbody tr td:first-child')].map(td => td.textContent.trim())).find(c => c.length === 24) || []")
    ok("the hour table names each hour whole, not cut at its colon", hours[:2] == ["00:00", "01:00"] and hours[-1] == "23:00", hours[:3])
    phone = browser.page(390, 844)
    phone.goto(APP + "/stats")
    ok("nothing is too wide on a phone", not phone.evaluate("document.documentElement.scrollWidth > innerWidth"))
    shot(phone, "stats-phone")


run(test)
